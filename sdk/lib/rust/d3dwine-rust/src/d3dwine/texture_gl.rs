use crate::d3dwine::context_gl::context_gl_apply_texture_draw_state;
use crate::d3dwine::context_gl::context_gl_resource_released;
use crate::d3dwine::context::context_invalidate_compute_state;
use crate::d3dwine::context::context_invalidate_state;
use crate::d3dwine::context::context_restore;
use crate::d3dwine::context_gl::wined3d_context_gl_apply_clear_state;
use crate::d3dwine::context_gl::wined3d_context_gl_apply_fbo_state_explicit;
use crate::d3dwine::context_gl::wined3d_context_gl_bind_texture;
use crate::d3dwine::context_gl::wined3d_context_gl_check_fbo_status;
use crate::d3dwine::context_gl::wined3d_context_gl_map_bo_address;
use crate::d3dwine::context_gl::wined3d_context_gl_texture_update;
use crate::d3dwine::context_gl::wined3d_context_gl_unmap_bo_address;
use crate::d3dwine::context_vk::wined3d_context_vk_create_image;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_image;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_vk_framebuffer;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_vk_image_view;
use crate::d3dwine::context_vk::wined3d_context_vk_get_render_pass;
use crate::d3dwine::context_vk::wined3d_context_vk_image_barrier;
use crate::d3dwine::context_vk::wined3d_context_vk_submit_command_buffer;
use crate::d3dwine::context_vk::wined3d_context_vk_wait_command_buffer;
use crate::d3dwine::cs::wined3d_cs_emit_add_dirty_texture_region;
use crate::d3dwine::cs::wined3d_cs_emit_set_color_key;
use crate::d3dwine::cs::wined3d_cs_emit_unload_resource;
use crate::d3dwine::cs::wined3d_cs_init_object;
use crate::d3dwine::cs::wined3d_device_context_emit_blt_sub_resource;
use crate::d3dwine::resource::wined3d_resource_get_decompress_format;
use crate::d3dwine::resource::wined3d_resource_memory_colour_fill;
use crate::d3dwine::resource::wined3d_resource_update_draw_binding;
use crate::prelude::*;

#[no_mangle]
pub unsafe extern "C" fn wined3d_rendertarget_view_is_full_clear(
    rtv: *const wined3d_rendertarget_view,
    draw_rect: *const RECT,
    clear_rect: *const RECT,
) -> bool {
    let height: u32 = (*rtv).height;
    let width: u32 = (*rtv).width;

    if (*draw_rect).left != 0
        || (*draw_rect).top != 0
        || ((*draw_rect).right as u32) < width
        || ((*draw_rect).bottom as u32) < height
    {
        return false;
    }

    if !clear_rect.is_null()
        && ((*clear_rect).left > 0
            || (*clear_rect).top > 0
            || ((*clear_rect).right as u32) < width
            || ((*clear_rect).bottom as u32) < height)
    {
        return false;
    }

    true
}

unsafe extern "C" fn ffp_blitter_clear_rendertargets(
    device: *mut wined3d_device,
    rt_count: ::core::ffi::c_uint,
    fb: *const wined3d_fb_state,
    rect_count: ::core::ffi::c_uint,
    clear_rect: *const RECT,
    draw_rect: *const RECT,
    flags: uint32_t,
    colour: *const wined3d_color,
    depth: ::core::ffi::c_float,
    stencil: ::core::ffi::c_uint,
) {
    let mut colour = colour;
    let mut rtv: *mut wined3d_rendertarget_view = if rt_count != 0 {
        (*fb).render_targets[0 as usize]
    } else {
        core::ptr::null_mut::<wined3d_rendertarget_view>()
    };
    let mut dsv: *mut wined3d_rendertarget_view = (*fb).depth_stencil;
    let state: *const wined3d_state = &raw mut (*(*device).cs).state;
    let mut depth_stencil: *mut wined3d_texture = core::ptr::null_mut::<wined3d_texture>();
    let mut drawable_width: ::core::ffi::c_uint = 0;
    let mut drawable_height: ::core::ffi::c_uint = 0;
    let mut gl_info: *const wined3d_gl_info = core::ptr::null::<wined3d_gl_info>();
    let mut context_gl: *mut wined3d_context_gl = core::ptr::null_mut::<wined3d_context_gl>();
    let mut target: *mut wined3d_texture = core::ptr::null_mut::<wined3d_texture>();
    let mut colour_srgb: wined3d_color = wined3d_color {
        r: 0.,
        g: 0.,
        b: 0.,
        a: 0.,
    };
    let mut context: *mut wined3d_context = core::ptr::null_mut::<wined3d_context>();
    let mut clear_mask: GLbitfield = 0 as GLbitfield;
    let mut render_offscreen: bool = false;
    let mut i: ::core::ffi::c_uint = 0;

    if !rtv.is_null() && (*(*rtv).resource).type_ as ::core::ffi::c_uint
        != WINED3D_RTYPE_BUFFER as ::core::ffi::c_uint
    {
        target = texture_from_resource((*rtv).resource);
        context = context_acquire(device, target, (*rtv).sub_resource_idx);
    } else {
        context = context_acquire(
            device,
            core::ptr::null_mut::<wined3d_texture>(),
            0 as ::core::ffi::c_uint,
        );
    }
    context_gl = wined3d_context_gl(context);

    if !dsv.is_null() && (*(*dsv).resource).type_ as ::core::ffi::c_uint
        != WINED3D_RTYPE_BUFFER as ::core::ffi::c_uint
    {
        depth_stencil = texture_from_resource((*dsv).resource);
    }

    if (*context_gl).valid() == 0 {
        context_release(context);
        WARN!(b"Invalid context, skipping clear.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return;
    }
    gl_info = (*context_gl).gl_info;

    i = 0 as ::core::ffi::c_uint;
    while i < rt_count {
        let rtv_0: *mut wined3d_rendertarget_view = (*fb).render_targets[i as usize];
        if !rtv_0.is_null()
            && (*(*rtv_0).format).id as ::core::ffi::c_uint
                != WINED3DFMT_NULL as ::core::ffi::c_uint
        {
            if flags & WINED3DCLEAR_TARGET as uint32_t != 0
                && !wined3d_rendertarget_view_is_full_clear(
                    rtv_0,
                    draw_rect,
                    if rect_count != 0 {
                        clear_rect
                    } else {
                        core::ptr::null::<RECT>()
                    },
                )
            {
                wined3d_rendertarget_view_load_location(
                    rtv_0,
                    context,
                    (*(*rtv_0).resource).draw_binding as uint32_t,
                );
            } else {
                wined3d_rendertarget_view_prepare_location(
                    rtv_0,
                    context,
                    (*(*rtv_0).resource).draw_binding as uint32_t,
                );
            }
        }
        i = i.wrapping_add(1);
    }

    if !target.is_null() {
        render_offscreen = wined3d_resource_is_offscreen(&raw mut (*target).resource) != 0;
        wined3d_rendertarget_view_get_drawable_size(
            rtv,
            context,
            &raw mut drawable_width,
            &raw mut drawable_height,
        );
    } else {
        let ds_level: ::core::ffi::c_uint = (*dsv)
            .sub_resource_idx
            .wrapping_rem((*depth_stencil).level_count);
        render_offscreen = true;
        drawable_width = wined3d_texture_get_level_width(depth_stencil, ds_level);
        drawable_height = wined3d_texture_get_level_height(depth_stencil, ds_level);
    }

    if !depth_stencil.is_null() {
        let ds_location: DWORD = if render_offscreen {
            (*(*dsv).resource).draw_binding as DWORD
        } else {
            WINED3D_LOCATION_DRAWABLE as DWORD
        };
        if flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL) as uint32_t != 0
            && !wined3d_rendertarget_view_is_full_clear(
                dsv,
                draw_rect,
                if rect_count != 0 {
                    clear_rect
                } else {
                    core::ptr::null::<RECT>()
                },
            )
        {
            wined3d_rendertarget_view_load_location(dsv, context, ds_location as uint32_t);
        } else {
            wined3d_rendertarget_view_prepare_location(dsv, context, ds_location as uint32_t);
        }
        if flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL) as uint32_t != 0 {
            wined3d_rendertarget_view_validate_location(dsv, ds_location as uint32_t);
            wined3d_rendertarget_view_invalidate_location(dsv, !(ds_location as uint32_t));
        }
    }

    if wined3d_context_gl_apply_clear_state(context_gl, state, rt_count, fb) == 0 {
        context_release(context);
        WARN!(b"Failed to apply clear state, skipping clear.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return;
    }

    if flags & WINED3DCLEAR_STENCIL as uint32_t != 0 {
        if (*gl_info).supported[EXT_STENCIL_TWO_SIDE as usize] != 0 {
            (*gl_info)
                .gl_ops
                .gl
                .p_glDisable
                .unwrap_unchecked()(GL_STENCIL_TEST_TWO_SIDE_EXT as GLenum);
        }
        (*gl_info)
            .gl_ops
            .gl
            .p_glStencilMask
            .unwrap_unchecked()(!(0 as GLuint));
        context_invalidate_state(context, STATE_DEPTH_STENCIL as ::core::ffi::c_uint);
        (*gl_info)
            .gl_ops
            .gl
            .p_glClearStencil
            .unwrap_unchecked()(stencil as GLint);
        checkGLcall!(gl_info, b"glClearStencil\0".as_ptr() as *const ::core::ffi::c_char);
        clear_mask = clear_mask | GL_STENCIL_BUFFER_BIT as GLbitfield;
    }

    if flags & WINED3DCLEAR_ZBUFFER as uint32_t != 0 {
        (*gl_info)
            .gl_ops
            .gl
            .p_glDepthMask
            .unwrap_unchecked()(GL_TRUE as GLboolean);
        context_invalidate_state(context, STATE_DEPTH_STENCIL as ::core::ffi::c_uint);
        if (*gl_info).supported[ARB_ES2_COMPATIBILITY as usize] != 0 {
            ((*gl_info).gl_ops.ext.p_glClearDepthf.unwrap_unchecked())(depth);
        } else {
            (*gl_info)
                .gl_ops
                .gl
                .p_glClearDepth
                .unwrap_unchecked()(depth as GLdouble);
        }
        checkGLcall!(gl_info, b"glClearDepth\0".as_ptr() as *const ::core::ffi::c_char);
        clear_mask = clear_mask | GL_DEPTH_BUFFER_BIT as GLbitfield;
    }

    if flags & WINED3DCLEAR_TARGET as uint32_t != 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < rt_count {
            let rtv_1: *mut wined3d_rendertarget_view = (*fb).render_targets[i as usize];
            if !rtv_1.is_null() {
                if (*(*rtv_1).resource).type_ as ::core::ffi::c_uint
                    == WINED3D_RTYPE_BUFFER as ::core::ffi::c_uint
                {
                    FIXME!(b"Not supported on buffer resources.\n\0".as_ptr() as *const ::core::ffi::c_char);
                } else {
                    wined3d_rendertarget_view_validate_location(rtv_1, (*(*rtv_1).resource).draw_binding as uint32_t);
                    wined3d_rendertarget_view_invalidate_location(
                        rtv_1,
                        !((*(*rtv_1).resource).draw_binding as ::core::ffi::c_int) as uint32_t,
                    );
                }
            }
            i = i.wrapping_add(1);
        }

        if (*gl_info).supported[ARB_FRAMEBUFFER_SRGB as usize] == 0
            && needs_srgb_write((*context).d3d_info, state, fb) != 0
        {
            if rt_count > 1 as ::core::ffi::c_uint {
                WARN!(b"Clearing multiple sRGB render targets without GL_ARB_framebuffer_sRGB support, this might cause graphical issues.\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            wined3d_colour_srgb_from_linear(&raw mut colour_srgb, colour);
            colour = &raw mut colour_srgb;
        }

        (*gl_info)
            .gl_ops
            .gl
            .p_glColorMask
            .unwrap_unchecked()(
            GL_TRUE as GLboolean,
            GL_TRUE as GLboolean,
            GL_TRUE as GLboolean,
            GL_TRUE as GLboolean,
        );
        context_invalidate_state(context, STATE_BLEND as ::core::ffi::c_uint);
        (*gl_info)
            .gl_ops
            .gl
            .p_glClearColor
            .unwrap_unchecked()(
            (*colour).r as GLfloat,
            (*colour).g as GLfloat,
            (*colour).b as GLfloat,
            (*colour).a as GLfloat,
        );
        checkGLcall!(gl_info, b"glClearColor\0".as_ptr() as *const ::core::ffi::c_char);
        clear_mask = clear_mask | GL_COLOR_BUFFER_BIT as GLbitfield;
    }

    if rect_count == 0 {
        if render_offscreen {
            (*gl_info)
                .gl_ops
                .gl
                .p_glScissor
                .unwrap_unchecked()(
                (*draw_rect).left as GLint,
                (*draw_rect).top as GLint,
                (*draw_rect).right as GLsizei - (*draw_rect).left as GLsizei,
                (*draw_rect).bottom as GLsizei - (*draw_rect).top as GLsizei,
            );
        } else {
            (*gl_info)
                .gl_ops
                .gl
                .p_glScissor
                .unwrap_unchecked()(
                (*draw_rect).left as GLint,
                drawable_height.wrapping_sub((*draw_rect).bottom as ::core::ffi::c_uint) as GLint,
                (*draw_rect).right as GLsizei - (*draw_rect).left as GLsizei,
                (*draw_rect).bottom as GLsizei - (*draw_rect).top as GLsizei,
            );
        }
        (*gl_info)
            .gl_ops
            .gl
            .p_glClear
            .unwrap_unchecked()(clear_mask);
    } else {
        let mut current_rect: RECT = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        i = 0 as ::core::ffi::c_uint;
        while i < rect_count {
            IntersectRect(
                &raw mut current_rect,
                draw_rect as LPCRECT,
                clear_rect.offset(i as isize) as LPCRECT,
            );
            TRACE!(
                b"clear_rect[%u] %s, current_rect %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
                i,
                wine_dbgstr_rect(clear_rect.offset(i as isize) as *const RECT),
                wine_dbgstr_rect(&raw mut current_rect),
            );
            if current_rect.left > current_rect.right || current_rect.top > current_rect.bottom {
                TRACE!(b"Rectangle with negative dimensions, ignoring.\n\0".as_ptr() as *const ::core::ffi::c_char);
            } else {
                if render_offscreen {
                    (*gl_info)
                        .gl_ops
                        .gl
                        .p_glScissor
                        .unwrap_unchecked()(
                        current_rect.left as GLint,
                        current_rect.top as GLint,
                        current_rect.right as GLsizei - current_rect.left as GLsizei,
                        current_rect.bottom as GLsizei - current_rect.top as GLsizei,
                    );
                } else {
                    (*gl_info)
                        .gl_ops
                        .gl
                        .p_glScissor
                        .unwrap_unchecked()(
                        current_rect.left as GLint,
                        drawable_height.wrapping_sub(current_rect.bottom as ::core::ffi::c_uint)
                            as GLint,
                        current_rect.right as GLsizei - current_rect.left as GLsizei,
                        current_rect.bottom as GLsizei - current_rect.top as GLsizei,
                    );
                }
                (*gl_info)
                    .gl_ops
                    .gl
                    .p_glClear
                    .unwrap_unchecked()(clear_mask);
            }
            i = i.wrapping_add(1);
        }
    }

    (*context).scissor_rect_count = WINED3D_MAX_VIEWPORTS as ::core::ffi::c_uint;
    checkGLcall!(gl_info, b"clear\0".as_ptr() as *const ::core::ffi::c_char);

    if flags & WINED3DCLEAR_TARGET as uint32_t != 0
        && !(*target).swapchain.is_null()
        && (*(*target).swapchain).front_buffer == target
    {
        (*gl_info)
            .gl_ops
            .gl
            .p_glFlush
            .unwrap_unchecked()();
    }

    context_release(context);
}

pub unsafe extern "C" fn ffp_blitter_clear(
    blitter: *mut wined3d_blitter,
    device: *mut wined3d_device,
    mut rt_count: ::core::ffi::c_uint,
    fb: *const wined3d_fb_state,
    rect_count: ::core::ffi::c_uint,
    clear_rects: *const RECT,
    draw_rect: *const RECT,
    mut flags: uint32_t,
    colour: *const wined3d_color,
    depth: ::core::ffi::c_float,
    stencil: ::core::ffi::c_uint,
) {
    let mut view: *mut wined3d_rendertarget_view = core::ptr::null_mut();
    let mut previous: *mut wined3d_rendertarget_view = core::ptr::null_mut();
    let mut have_identical_size: bool = TRUE != 0;
    let mut tmp_fb: wined3d_fb_state = wined3d_fb_state {
        render_targets: [core::ptr::null_mut(); 8],
        depth_stencil: core::ptr::null_mut(),
    };
    let mut next_rt_count: ::core::ffi::c_uint = 0;
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    let mut next_flags: DWORD = 0;
    let mut i: ::core::ffi::c_uint = 0;

    if (flags & WINED3DCLEAR_TARGET) != 0 {
        i = 0;
        while i < rt_count {
            view = (*fb).render_targets[i as usize];
            if !view.is_null() {
                if (wined3d_rendertarget_view_use_cpu_clear(view)) as ::core::ffi::c_int != 0
                    || (((*(*view).resource).bind_flags & WINED3D_BIND_RENDER_TARGET) == 0
                        && ((*view).format_caps & WINED3D_FORMAT_CAP_FBO_ATTACHABLE) == 0)
                {
                    next_flags |= WINED3DCLEAR_TARGET;
                    flags &= !WINED3DCLEAR_TARGET;
                    next_rt_count = rt_count;
                    rt_count = 0;
                    break;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    if (flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL)) != 0
        && {
            view = (*fb).depth_stencil;
            !view.is_null()
        }
        && ((*(*view).format).depth_size == 0 || (flags & WINED3DCLEAR_ZBUFFER) != 0)
        && ((*(*view).format).stencil_size == 0 || (flags & WINED3DCLEAR_STENCIL) != 0)
        && (wined3d_rendertarget_view_use_cpu_clear(view)) as ::core::ffi::c_int != 0
    {
        next_flags |= flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL);
        flags &= !(WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL);
    }

    if flags != 0 {
        i = 0;
        while i < rt_count {
            view = (*fb).render_targets[i as usize];
            if !view.is_null() {
                if !previous.is_null()
                    && ((*previous).width != (*view).width || (*previous).height != (*view).height)
                {
                    have_identical_size = false;
                }
                previous = view;
            }
            i = i.wrapping_add(1);
        }
        if (flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL)) != 0 {
            view = (*fb).depth_stencil;

            if !previous.is_null()
                && ((*previous).width != (*view).width || (*previous).height != (*view).height)
            {
                have_identical_size = false;
            }
        }

        if have_identical_size {
            ffp_blitter_clear_rendertargets(
                device,
                rt_count,
                fb,
                rect_count,
                clear_rects,
                draw_rect,
                flags,
                colour,
                depth,
                stencil,
            );
        } else {
            i = 0;
            while i < rt_count {
                view = (*fb).render_targets[i as usize];
                if !view.is_null() {
                    tmp_fb.render_targets[0 as usize] = view;
                    tmp_fb.depth_stencil = core::ptr::null_mut();
                    ffp_blitter_clear_rendertargets(
                        device,
                        1,
                        core::ptr::addr_of_mut!(tmp_fb),
                        rect_count,
                        clear_rects,
                        draw_rect,
                        WINED3DCLEAR_TARGET,
                        colour,
                        depth,
                        stencil,
                    );
                }
                i = i.wrapping_add(1);
            }
            if (flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL)) != 0 {
                tmp_fb.render_targets[0 as usize] = core::ptr::null_mut();
                tmp_fb.depth_stencil = (*fb).depth_stencil;
                ffp_blitter_clear_rendertargets(
                    device,
                    0,
                    core::ptr::addr_of_mut!(tmp_fb),
                    rect_count,
                    clear_rects,
                    draw_rect,
                    flags & !WINED3DCLEAR_TARGET,
                    colour,
                    depth,
                    stencil,
                );
            }
        }
    }

    if next_flags != 0 && {
        next = (*blitter).next;
        !next.is_null()
    } {
        (*(*next).ops)
            .blitter_clear
            .unwrap_unchecked()(
            next,
            device,
            next_rt_count,
            fb,
            rect_count,
            clear_rects,
            draw_rect,
            next_flags as uint32_t,
            colour,
            depth,
            stencil,
        );
    }
}

unsafe extern "C" fn raw_blitter_supported(
    op: wined3d_blit_op,
    src_texture: *mut wined3d_texture,
    src_location: uint32_t,
    dst_texture: *mut wined3d_texture,
    dst_location: uint32_t,
) -> bool {
    if (op as ::core::ffi::c_uint) != (WINED3D_BLIT_OP_RAW_BLIT as ::core::ffi::c_uint) {
        return false;
    }

    if !gl_formats_compatible(src_texture, src_location, dst_texture, dst_location) {
        return false;
    }

    if ((*src_texture).resource.format_attrs | (*dst_texture).resource.format_attrs)
        & (WINED3D_FORMAT_ATTR_HEIGHT_SCALE as ::core::ffi::c_uint)
        != 0
    {
        return false;
    }

    if wined3d_resource_get_sample_count(core::ptr::addr_of_mut!((*src_texture).resource))
        != wined3d_resource_get_sample_count(core::ptr::addr_of_mut!((*dst_texture).resource))
    {
        return false;
    }

    /* If we would need to copy from a renderbuffer or drawable, we'd probably
     * be better off using the FBO blitter directly, since we'd need to use it
     * to copy the resource contents to the texture anyway. */
    if (*(*src_texture).resource.format).id == (*(*dst_texture).resource.format).id
        && ((src_location
            & ((WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB) as uint32_t))
            == 0
            || (dst_location
                & ((WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB) as uint32_t))
                == 0)
    {
        return false;
    }

    true
}

pub unsafe extern "C" fn raw_blitter_blit(
    blitter: *mut wined3d_blitter,
    op: wined3d_blit_op,
    context: *mut wined3d_context,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: core::ffi::c_uint,
    src_location: DWORD,
    src_rect: *const RECT,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: core::ffi::c_uint,
    dst_location: DWORD,
    dst_rect: *const RECT,
    colour_key: *const wined3d_color_key,
    filter: wined3d_texture_filter_type,
    resolve_format: *const wined3d_format,
) -> DWORD {
    let src_texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(src_texture);
    let dst_texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(dst_texture);
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut src_level: core::ffi::c_uint;
    let mut src_layer: core::ffi::c_uint;
    let mut dst_level: core::ffi::c_uint;
    let mut dst_layer: core::ffi::c_uint;
    let mut next: *mut wined3d_blitter;
    let mut src_name: GLuint;
    let mut dst_name: GLuint;
    let mut location: DWORD;

    if !raw_blitter_supported(
        op,
        src_texture,
        src_location as uint32_t,
        dst_texture,
        dst_location as uint32_t,
    ) {
        next = (*blitter).next;
        if next.is_null() {
            ERR!(
                b"No blitter to handle blit op %#x.\n\0".as_ptr() as PCHAR,
                op as core::ffi::c_uint,
            );
            return dst_location;
        }

        return ((*(*next).ops).blitter_blit).unwrap_unchecked()(
            next,
            op,
            context,
            src_texture,
            src_sub_resource_idx,
            src_location,
            src_rect,
            dst_texture,
            dst_sub_resource_idx,
            dst_location,
            dst_rect,
            colour_key,
            filter,
            resolve_format,
        );
    }

    src_level = src_sub_resource_idx.wrapping_rem((*src_texture).level_count);
    src_layer = src_sub_resource_idx.wrapping_div((*src_texture).level_count);

    dst_level = dst_sub_resource_idx.wrapping_rem((*dst_texture).level_count);
    dst_layer = dst_sub_resource_idx.wrapping_div((*dst_texture).level_count);

    location = src_location & ((WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB) as DWORD);
    if location == 0 {
        location = (if (*src_texture).flags & WINED3D_TEXTURE_IS_SRGB as uint32_t != 0 {
            WINED3D_LOCATION_TEXTURE_SRGB
        } else {
            WINED3D_LOCATION_TEXTURE_RGB
        }) as DWORD;
    }
    if wined3d_texture_load_location(src_texture, src_sub_resource_idx, context, location as uint32_t) == 0
    {
        ERR!(
            b"Failed to load the source sub-resource into %s.\n\0".as_ptr() as PCHAR,
            wined3d_debug_location(location as uint32_t),
        );
    }
    src_name = wined3d_texture_gl_get_texture_name(
        src_texture_gl,
        context,
        location == (WINED3D_LOCATION_TEXTURE_SRGB as DWORD),
    );

    location = dst_location & ((WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB) as DWORD);
    if location == 0 {
        location = (if (*dst_texture).flags & WINED3D_TEXTURE_IS_SRGB as uint32_t != 0 {
            WINED3D_LOCATION_TEXTURE_SRGB
        } else {
            WINED3D_LOCATION_TEXTURE_RGB
        }) as DWORD;
    }
    if wined3d_texture_is_full_rect(dst_texture, dst_level, dst_rect) {
        if wined3d_texture_prepare_location(dst_texture, dst_sub_resource_idx, context, location as uint32_t)
            == 0
        {
            ERR!(
                b"Failed to prepare the destination sub-resource into %s.\n\0".as_ptr() as PCHAR,
                wined3d_debug_location(location as uint32_t),
            );
        }
    } else {
        if wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, location as uint32_t)
            == 0
        {
            ERR!(
                b"Failed to load the destination sub-resource into %s.\n\0".as_ptr() as PCHAR,
                wined3d_debug_location(location as uint32_t),
            );
        }
    }
    dst_name = wined3d_texture_gl_get_texture_name(
        dst_texture_gl,
        context,
        location == (WINED3D_LOCATION_TEXTURE_SRGB as DWORD),
    );

    ((*gl_info).gl_ops.ext.p_glCopyImageSubData.unwrap_unchecked())(
        src_name,
        (*src_texture_gl).target,
        src_level as GLint,
        (*src_rect).left as GLint,
        (*src_rect).top as GLint,
        src_layer as GLint,
        dst_name,
        (*dst_texture_gl).target,
        dst_level as GLint,
        (*dst_rect).left as GLint,
        (*dst_rect).top as GLint,
        dst_layer as GLint,
        ((*src_rect).right as GLsizei) - ((*src_rect).left as GLsizei),
        ((*src_rect).bottom as GLsizei) - ((*src_rect).top as GLsizei),
        1 as GLsizei,
    );
    checkGLcall!(gl_info, b"copy image data\0".as_ptr() as PCHAR);

    wined3d_texture_validate_location(dst_texture, dst_sub_resource_idx, location as uint32_t);
    wined3d_texture_invalidate_location(dst_texture, dst_sub_resource_idx, !(location as uint32_t));
    if wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, dst_location as uint32_t)
        == 0
    {
        ERR!(
            b"Failed to load the destination sub-resource into %s.\n\0".as_ptr() as PCHAR,
            wined3d_debug_location(dst_location as uint32_t),
        );
    }

    dst_location | location
}

unsafe extern "C" fn fbo_blitter_supported(
    mut blit_op: wined3d_blit_op,
    gl_info: *const wined3d_gl_info,
    src_resource: *const wined3d_resource,
    src_location: DWORD,
    dst_resource: *const wined3d_resource,
    dst_location: DWORD,
) -> bool {
    let src_format: *const wined3d_format = (*src_resource).format;
    let dst_format: *const wined3d_format = (*dst_resource).format;
    let mut src_ds: bool;
    let mut dst_ds: bool;

    if ((*src_resource).format_attrs | (*dst_resource).format_attrs) & WINED3D_FORMAT_ATTR_HEIGHT_SCALE != 0 {
        return false;
    }

    if (*src_resource).access & (*dst_resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0 {
        return false;
    }

    if (*src_resource).type_ as ::core::ffi::c_uint != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint {
        return false;
    }

    src_ds = (*src_format).depth_size as ::core::ffi::c_int != 0
        || (*src_format).stencil_size as ::core::ffi::c_int != 0;
    dst_ds = (*dst_format).depth_size as ::core::ffi::c_int != 0
        || (*dst_format).stencil_size as ::core::ffi::c_int != 0;
    if src_ds != dst_ds {
        return false;
    }

    if blit_op as ::core::ffi::c_uint == WINED3D_BLIT_OP_RAW_BLIT as ::core::ffi::c_uint
        && (*src_resource).multisample_type as ::core::ffi::c_uint != WINED3D_MULTISAMPLE_NONE as ::core::ffi::c_uint
        && (*dst_resource).multisample_type as ::core::ffi::c_uint == WINED3D_MULTISAMPLE_NONE as ::core::ffi::c_uint
    {
        blit_op = (if src_ds {
            WINED3D_BLIT_OP_DEPTH_BLIT
        } else {
            WINED3D_BLIT_OP_COLOR_BLIT
        }) as wined3d_blit_op;
    }

    match blit_op as ::core::ffi::c_uint {
        WINED3D_BLIT_OP_COLOR_BLIT => {
            if !(((*src_format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize] & WINED3D_FORMAT_CAP_FBO_ATTACHABLE != 0)
                || ((*src_resource).bind_flags & WINED3D_BIND_RENDER_TARGET != 0))
            {
                return false;
            }
            if !(((*dst_format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize] & WINED3D_FORMAT_CAP_FBO_ATTACHABLE != 0)
                || ((*dst_resource).bind_flags & WINED3D_BIND_RENDER_TARGET != 0))
            {
                return false;
            }
            if ((*src_format).id as ::core::ffi::c_uint != (*dst_format).id as ::core::ffi::c_uint
                || dst_location == WINED3D_LOCATION_DRAWABLE)
                && (is_identity_fixup((*src_format).color_fixup) == 0
                    || is_identity_fixup((*dst_format).color_fixup) == 0)
            {
                return false;
            }
        }
        WINED3D_BLIT_OP_DEPTH_BLIT => {
            if (*src_format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize] & WINED3D_FORMAT_CAP_DEPTH_STENCIL == 0 {
                return false;
            }
            if (*dst_format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize] & WINED3D_FORMAT_CAP_DEPTH_STENCIL == 0 {
                return false;
            }
            if is_complex_fixup((*src_format).color_fixup) != 0
                || is_complex_fixup((*dst_format).color_fixup) != 0
                || is_scaling_fixup((*src_format).color_fixup) != 0
                || is_scaling_fixup((*dst_format).color_fixup) != 0
            {
                return false;
            }
        }
        _ => return false,
    }

    true
}

unsafe extern "C" fn texture2d_blt_fbo(
    device: *mut wined3d_device,
    mut context: *mut wined3d_context,
    blit_op: wined3d_blit_op,
    filter: wined3d_texture_filter_type,
    mut src_texture: *mut wined3d_texture,
    mut src_sub_resource_idx: ::core::ffi::c_uint,
    mut src_location: DWORD,
    mut src_rect: *const RECT,
    mut dst_texture: *mut wined3d_texture,
    mut dst_sub_resource_idx: ::core::ffi::c_uint,
    mut dst_location: DWORD,
    mut dst_rect: *const RECT,
    resolve_format: *const wined3d_format,
) {
    let mut required_texture: *mut wined3d_texture = core::ptr::null_mut();
    let mut restore_texture: *mut wined3d_texture = core::ptr::null_mut();
    let dst_save_texture: *mut wined3d_texture = dst_texture;
    let mut restore_idx: ::core::ffi::c_uint = 0;
    let dst_save_sub_resource_idx: ::core::ffi::c_uint = dst_sub_resource_idx;
    let mut resolve: bool = false;
    let mut scaled_resolve: bool = false;
    let mut restore_context: bool = false;
    let mut src_staging_texture: *mut wined3d_texture = core::ptr::null_mut();
    let mut gl_info: *const wined3d_gl_info = core::ptr::null();
    let mut context_gl: *mut wined3d_context_gl = core::ptr::null_mut();
    let mut enable_srgb: BOOL = (FALSE) as BOOL;
    let mut gl_filter: GLenum = 0;
    let mut buffer: GLenum = 0;
    let mut s: RECT = core::mem::zeroed();
    let mut d: RECT = core::mem::zeroed();

    TRACE!(
        b"device %p, context %p, filter %s, src_texture %p, src_sub_resource_idx %u, src_location %s, src_rect %s, dst_texture %p, dst_sub_resource_idx %u, dst_location %s, dst_rect %s, resolve format %p.\n\0"
            .as_ptr() as PCHAR,
        device,
        context,
        debug_d3dtexturefiltertype(filter),
        src_texture,
        src_sub_resource_idx,
        wined3d_debug_location(src_location),
        wine_dbgstr_rect(src_rect),
        dst_texture,
        dst_sub_resource_idx,
        wined3d_debug_location(dst_location),
        wine_dbgstr_rect(dst_rect),
        resolve_format,
    );

    resolve = wined3d_texture_gl_is_multisample_location(wined3d_texture_gl(src_texture), src_location);
    scaled_resolve = resolve
        && (abs((*src_rect).bottom - (*src_rect).top)
            != abs((*dst_rect).bottom - (*dst_rect).top)
            || abs((*src_rect).right - (*src_rect).left)
                != abs((*dst_rect).right - (*dst_rect).left));

    if resolve && blit_op == WINED3D_BLIT_OP_COLOR_BLIT {
        if (scaled_resolve && (*(*context).d3d_info).scaled_resolve() == 0)
            || (*(*src_texture).resource.format).id != (*(*dst_texture).resource.format).id
        {
            src_location = WINED3D_LOCATION_RB_RESOLVED;
            scaled_resolve = false;
            resolve = false;
        }
    }

    if filter == WINED3D_TEXF_LINEAR {
        gl_filter = if scaled_resolve { GL_SCALED_RESOLVE_NICEST_EXT } else { GL_LINEAR };
    } else {
        gl_filter = if scaled_resolve { GL_SCALED_RESOLVE_FASTEST_EXT } else { GL_NEAREST };
    }

    'done: {
        if resolve {
            let mut resolve_internal: GLint = 0;
            let mut src_internal: GLint;
            let mut dst_internal: GLint;
            let mut resolve_format_id: wined3d_format_id;

            src_internal = wined3d_gl_get_internal_format(
                core::ptr::addr_of_mut!((*src_texture).resource),
                wined3d_format_gl((*src_texture).resource.format),
                src_location == WINED3D_LOCATION_TEXTURE_SRGB,
            ) as GLint;
            dst_internal = wined3d_gl_get_internal_format(
                core::ptr::addr_of_mut!((*dst_texture).resource),
                wined3d_format_gl((*dst_texture).resource.format),
                dst_location == WINED3D_LOCATION_TEXTURE_SRGB,
            ) as GLint;

            if !resolve_format.is_null() {
                resolve_internal = (*wined3d_format_gl(resolve_format)).internal;
                resolve_format_id = (*resolve_format).id;

                match resolve_format_id as ::core::ffi::c_uint {
                    WINED3DFMT_R8G8B8A8_UNORM_SRGB | WINED3DFMT_B8G8R8A8_UNORM_SRGB | WINED3DFMT_B8G8R8X8_UNORM_SRGB => {
                        enable_srgb = (TRUE) as BOOL;
                    }
                    _ => {}
                }
            } else if wined3d_format_is_typeless((*src_texture).resource.format) == 0 {
                resolve_internal = src_internal;
                resolve_format_id = (*(*src_texture).resource.format).id;
            } else {
                resolve_internal = dst_internal;
                resolve_format_id = (*(*dst_texture).resource.format).id;
            }

            if src_internal != resolve_internal {
                let mut desc: wined3d_resource_desc = core::mem::zeroed();
                let src_level: ::core::ffi::c_uint;
                let hr: HRESULT;

                src_level = src_sub_resource_idx % (*src_texture).level_count;
                desc.resource_type = WINED3D_RTYPE_TEXTURE_2D;
                desc.format = resolve_format_id;
                desc.multisample_type = (*src_texture).resource.multisample_type;
                desc.multisample_quality =
                    (*src_texture).resource.multisample_quality as ::core::ffi::c_uint;
                desc.usage = WINED3DUSAGE_CS;
                desc.bind_flags = 0;
                desc.access = WINED3D_RESOURCE_ACCESS_GPU;
                desc.width = wined3d_texture_get_level_width(src_texture, src_level);
                desc.height = wined3d_texture_get_level_height(src_texture, src_level);
                desc.depth = 1;
                desc.size = 0;

                hr = wined3d_texture_create(
                    device,
                    core::ptr::addr_of_mut!(desc),
                    1,
                    1,
                    0,
                    core::ptr::null::<wined3d_sub_resource_data>(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(wined3d_null_parent_ops),
                    core::ptr::addr_of_mut!(src_staging_texture),
                );
                if hr < 0 {
                    ERR!(
                        b"Failed to create staging texture, hr %#lx.\n\0".as_ptr() as PCHAR,
                        hr,
                    );
                    break 'done;
                }

                if src_location == WINED3D_LOCATION_DRAWABLE {
                    FIXME!(
                        b"WINED3D_LOCATION_DRAWABLE not supported for the source of a typeless resolve.\n\0"
                            .as_ptr() as PCHAR,
                    );
                }

                (*(*(*device).blitter).ops).blitter_blit.unwrap_unchecked()(
                    (*device).blitter,
                    WINED3D_BLIT_OP_RAW_BLIT,
                    context,
                    src_texture,
                    src_sub_resource_idx,
                    src_location,
                    src_rect,
                    src_staging_texture,
                    0,
                    src_location,
                    src_rect,
                    core::ptr::null::<wined3d_color_key>(),
                    WINED3D_TEXF_NONE,
                    core::ptr::null::<wined3d_format>(),
                );

                src_texture = src_staging_texture;
                src_sub_resource_idx = 0;
            }

            if dst_internal != resolve_internal {
                let mut desc_0: wined3d_resource_desc = core::mem::zeroed();
                let dst_level: ::core::ffi::c_uint;
                let hr_0: HRESULT;

                dst_level = dst_sub_resource_idx % (*dst_texture).level_count;
                desc_0.resource_type = WINED3D_RTYPE_TEXTURE_2D;
                desc_0.format = resolve_format_id;
                desc_0.multisample_type = (*dst_texture).resource.multisample_type;
                desc_0.multisample_quality =
                    (*dst_texture).resource.multisample_quality as ::core::ffi::c_uint;
                desc_0.usage = WINED3DUSAGE_CS;
                desc_0.bind_flags = 0;
                desc_0.access = WINED3D_RESOURCE_ACCESS_GPU;
                desc_0.width = wined3d_texture_get_level_width(dst_texture, dst_level);
                desc_0.height = wined3d_texture_get_level_height(dst_texture, dst_level);
                desc_0.depth = 1;
                desc_0.size = 0;

                hr_0 = wined3d_texture_create(
                    device,
                    core::ptr::addr_of_mut!(desc_0),
                    1,
                    1,
                    0,
                    core::ptr::null::<wined3d_sub_resource_data>(),
                    core::ptr::null_mut(),
                    core::ptr::addr_of!(wined3d_null_parent_ops),
                    core::ptr::addr_of_mut!(dst_texture),
                );
                if hr_0 < 0 {
                    ERR!(
                        b"Failed to create staging texture, hr %#lx.\n\0".as_ptr() as PCHAR,
                        hr_0,
                    );
                    break 'done;
                }

                wined3d_texture_load_location(dst_texture, 0, context, dst_location);
                dst_sub_resource_idx = 0;
            }
        }

        wined3d_texture_load_location(src_texture, src_sub_resource_idx, context, src_location);
        if !wined3d_texture_is_full_rect(
            dst_texture,
            dst_sub_resource_idx % (*dst_texture).level_count,
            dst_rect,
        ) {
            wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, dst_location);
        } else {
            wined3d_texture_prepare_location(dst_texture, dst_sub_resource_idx, context, dst_location);
        }

        if src_location == WINED3D_LOCATION_DRAWABLE {
            required_texture = (*(*src_texture).swapchain).front_buffer;
        } else if dst_location == WINED3D_LOCATION_DRAWABLE {
            required_texture = (*(*dst_texture).swapchain).front_buffer;
        } else {
            required_texture = core::ptr::null_mut();
        }

        restore_texture = (*context).current_rt.texture;
        restore_idx = (*context).current_rt.sub_resource_idx;
        if restore_texture != required_texture {
            context = context_acquire(device, required_texture, 0);
            restore_context = true;
        }

        context_gl = wined3d_context_gl(context);
        if (*context_gl).valid() == 0 {
            context_release(context);
            WARN!(b"Invalid context, skipping blit.\n\0".as_ptr() as PCHAR);
            restore_context = false;
            break 'done;
        }

        gl_info = (*context_gl).gl_info;

        if src_location == WINED3D_LOCATION_DRAWABLE {
            TRACE!(
                b"Source texture %p is onscreen.\n\0".as_ptr() as PCHAR,
                src_texture,
            );
            buffer = wined3d_texture_get_gl_buffer(src_texture);
            s = *src_rect;
            wined3d_texture_translate_drawable_coords(src_texture, (*context_gl).window, core::ptr::addr_of_mut!(s));
            src_rect = core::ptr::addr_of!(s);
        } else {
            TRACE!(
                b"Source texture %p is offscreen.\n\0".as_ptr() as PCHAR,
                src_texture,
            );
            buffer = GL_COLOR_ATTACHMENT0;
        }

        wined3d_context_gl_apply_fbo_state_explicit(
            context_gl,
            GL_READ_FRAMEBUFFER,
            core::ptr::addr_of_mut!((*src_texture).resource),
            src_sub_resource_idx,
            core::ptr::null_mut(),
            0,
            src_location,
        );
        (*gl_info).gl_ops.gl.p_glReadBuffer.unwrap_unchecked()(buffer);
        checkGLcall!(gl_info, b"glReadBuffer()\0".as_ptr() as PCHAR);
        wined3d_context_gl_check_fbo_status(context_gl, GL_READ_FRAMEBUFFER);

        context_gl_apply_texture_draw_state(context_gl, dst_texture, dst_sub_resource_idx, dst_location);

        if dst_location == WINED3D_LOCATION_DRAWABLE {
            d = *dst_rect;
            wined3d_texture_translate_drawable_coords(dst_texture, (*context_gl).window, core::ptr::addr_of_mut!(d));
            dst_rect = core::ptr::addr_of!(d);
        }

        (*gl_info).gl_ops.gl.p_glColorMask.unwrap_unchecked()(
            (GL_TRUE as u8),
            (GL_TRUE as u8),
            (GL_TRUE as u8),
            (GL_TRUE as u8),
        );
        context_invalidate_state(context, (STATE_BLEND as u32));

        (*gl_info).gl_ops.gl.p_glDisable.unwrap_unchecked()(GL_SCISSOR_TEST);
        context_invalidate_state(context, (STATE_RASTERIZER as u32));

        if (*gl_info).supported[(ARB_FRAMEBUFFER_SRGB) as usize] != 0 {
            if enable_srgb != 0 {
                (*gl_info).gl_ops.gl.p_glEnable.unwrap_unchecked()(
                    GL_FRAMEBUFFER_SRGB,
                );
            } else {
                (*gl_info).gl_ops.gl.p_glDisable.unwrap_unchecked()(
                    GL_FRAMEBUFFER_SRGB,
                );
            }
            context_invalidate_state(context, STATE_SHADER!(WINED3D_SHADER_TYPE_PIXEL));
        }

        (*gl_info).fbo_ops.glBlitFramebuffer.unwrap_unchecked()(
            (*src_rect).left,
            (*src_rect).top,
            (*src_rect).right,
            (*src_rect).bottom,
            (*dst_rect).left,
            (*dst_rect).top,
            (*dst_rect).right,
            (*dst_rect).bottom,
            GL_COLOR_BUFFER_BIT,
            gl_filter,
        );
        checkGLcall!(gl_info, b"glBlitFramebuffer()\0".as_ptr() as PCHAR);

        if dst_location == WINED3D_LOCATION_DRAWABLE && (*(*dst_texture).swapchain).front_buffer == dst_texture {
            (*gl_info).gl_ops.gl.p_glFlush.unwrap_unchecked()();
        }

        if dst_texture != dst_save_texture {
            if dst_location == WINED3D_LOCATION_DRAWABLE {
                FIXME!(
                    b"WINED3D_LOCATION_DRAWABLE not supported for the destination of a typeless resolve.\n\0"
                        .as_ptr() as PCHAR,
                );
            }

            (*(*(*device).blitter).ops).blitter_blit.unwrap_unchecked()(
                (*device).blitter,
                WINED3D_BLIT_OP_RAW_BLIT,
                context,
                dst_texture,
                0,
                dst_location,
                dst_rect,
                dst_save_texture,
                dst_save_sub_resource_idx,
                dst_location,
                dst_rect,
                core::ptr::null::<wined3d_color_key>(),
                WINED3D_TEXF_NONE,
                core::ptr::null::<wined3d_format>(),
            );
        }
    }

    if dst_texture != dst_save_texture {
        wined3d_texture_decref(dst_texture);
    }

    if !src_staging_texture.is_null() {
        wined3d_texture_decref(src_staging_texture);
    }

    if restore_context {
        context_restore(context, restore_texture, restore_idx);
    }
}

pub unsafe extern "C" fn fbo_blitter_blit(
    blitter: *mut wined3d_blitter,
    op: wined3d_blit_op,
    context: *mut wined3d_context,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: ::core::ffi::c_uint,
    src_location: DWORD,
    src_rect: *const RECT,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: ::core::ffi::c_uint,
    dst_location: DWORD,
    dst_rect: *const RECT,
    colour_key: *const wined3d_color_key,
    filter: wined3d_texture_filter_type,
    resolve_format: *const wined3d_format,
) -> DWORD {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let mut src_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut dst_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut blit_op: wined3d_blit_op = op;
    let mut device: *mut wined3d_device = core::ptr::null_mut();
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();

    src_resource = core::ptr::addr_of_mut!((*src_texture).resource);
    dst_resource = core::ptr::addr_of_mut!((*dst_texture).resource);

    device = (*dst_resource).device;

    if blit_op == WINED3D_BLIT_OP_RAW_BLIT
        && (*(*dst_resource).format).id == (*(*src_resource).format).id
    {
        if (*(*dst_resource).format).depth_size != 0
            || (*(*dst_resource).format).stencil_size != 0
        {
            blit_op = WINED3D_BLIT_OP_DEPTH_BLIT;
        } else {
            blit_op = WINED3D_BLIT_OP_COLOR_BLIT;
        }
    }

    if !fbo_blitter_supported(
        blit_op,
        (*context_gl).gl_info,
        src_resource,
        src_location,
        dst_resource,
        dst_location,
    ) {
        next = (*blitter).next;
        if next.is_null() {
            ERR!(
                b"No blitter to handle blit op %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                op as ::core::ffi::c_uint,
            );
            return dst_location;
        }

        return (*(*next).ops)
            .blitter_blit
            .unwrap_unchecked()(
            next,
            op,
            context,
            src_texture,
            src_sub_resource_idx,
            src_location,
            src_rect,
            dst_texture,
            dst_sub_resource_idx,
            dst_location,
            dst_rect,
            colour_key,
            filter,
            resolve_format,
        );
    }

    if blit_op == WINED3D_BLIT_OP_COLOR_BLIT || blit_op == WINED3D_BLIT_OP_RAW_BLIT {
        texture2d_blt_fbo(
            device,
            context,
            blit_op,
            filter,
            src_texture,
            src_sub_resource_idx,
            src_location,
            src_rect,
            dst_texture,
            dst_sub_resource_idx,
            dst_location,
            dst_rect,
            resolve_format,
        );
        return dst_location;
    }

    if blit_op == WINED3D_BLIT_OP_DEPTH_BLIT {
        texture2d_depth_blt_fbo(
            device,
            context,
            src_texture,
            src_sub_resource_idx,
            src_location,
            src_rect,
            dst_texture,
            dst_sub_resource_idx,
            dst_location,
            dst_rect,
        );
        return dst_location;
    }

    ERR!(
        b"This blitter does not implement blit op %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        blit_op as ::core::ffi::c_uint,
    );
    return dst_location;
}

unsafe extern "C" fn cube_coords_float(r: *const RECT, w: core::ffi::c_uint, h: core::ffi::c_uint, f: *mut wined3d_rect_f) {
    (*f).l = ((*r).left as f32 * 2.0f32) / w as f32 - 1.0f32;
    (*f).t = ((*r).top as f32 * 2.0f32) / h as f32 - 1.0f32;
    (*f).r = ((*r).right as f32 * 2.0f32) / w as f32 - 1.0f32;
    (*f).b = ((*r).bottom as f32 * 2.0f32) / h as f32 - 1.0f32;
}

unsafe extern "C" fn gltexture_delete(device: *mut wined3d_device, gl_info: *const wined3d_gl_info, tex: *mut gl_texture) {
    context_gl_resource_released(device, (*tex).name, (FALSE) as BOOL);
    (*gl_info).gl_ops.gl.p_glDeleteTextures.unwrap_unchecked()(1, core::ptr::addr_of_mut!((*tex).name));
    (*tex).name = 0;
}

unsafe extern "C" fn wined3d_texture_gl_allocate_mutable_storage(
    texture_gl: *mut wined3d_texture_gl,
    gl_internal_format: GLenum,
    format: *const wined3d_format_gl,
    gl_info: *const wined3d_gl_info,
) {
    let mut level_count: ::core::ffi::c_uint;
    let mut layer_count: ::core::ffi::c_uint;
    let mut width: GLsizei;
    let mut height: GLsizei;
    let mut depth: GLsizei;
    let mut target: GLenum;

    level_count = (*texture_gl).t.level_count;
    if (*texture_gl).target == GL_TEXTURE_1D_ARRAY || (*texture_gl).target == GL_TEXTURE_2D_ARRAY {
        layer_count = 1;
    } else {
        layer_count = (*texture_gl).t.layer_count as ::core::ffi::c_uint;
    }

    ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(GL_PIXEL_UNPACK_BUFFER, 0);
    checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as PCHAR);

    let mut layer: ::core::ffi::c_uint = 0;
    while layer < layer_count {
        target = wined3d_texture_gl_get_sub_resource_target(texture_gl, layer.wrapping_mul(level_count));

        let mut level: ::core::ffi::c_uint = 0;
        while level < level_count {
            width = wined3d_texture_get_level_width(&raw mut (*texture_gl).t, level) as GLsizei;
            height = wined3d_texture_get_level_height(&raw mut (*texture_gl).t, level) as GLsizei;
            if ((*texture_gl).t.resource.format_attrs & WINED3D_FORMAT_ATTR_HEIGHT_SCALE) != 0 {
                height = (height as UINT).wrapping_mul((*format).f.height_scale.numerator) as GLsizei;
                height = (height as UINT).wrapping_div((*format).f.height_scale.denominator) as GLsizei;
            }

            if target == GL_TEXTURE_3D || target == GL_TEXTURE_2D_ARRAY {
                depth = wined3d_texture_get_level_depth(&raw mut (*texture_gl).t, level) as GLsizei;
                ((*gl_info).gl_ops.ext.p_glTexImage3D.unwrap_unchecked())(
                    target,
                    level as GLint,
                    gl_internal_format as GLint,
                    width,
                    height,
                    if target == GL_TEXTURE_2D_ARRAY {
                        (*texture_gl).t.layer_count as GLsizei
                    } else {
                        depth
                    },
                    0,
                    (*format).format as GLenum,
                    (*format).type_ as GLenum,
                    core::ptr::null(),
                );
                checkGLcall!(gl_info, b"glTexImage3D\0".as_ptr() as PCHAR);
            } else if target == GL_TEXTURE_1D {
                (*gl_info).gl_ops.gl.p_glTexImage1D.unwrap_unchecked()(
                    target,
                    level as GLint,
                    gl_internal_format as GLint,
                    width,
                    0,
                    (*format).format as GLenum,
                    (*format).type_ as GLenum,
                    core::ptr::null(),
                );
            } else {
                (*gl_info).gl_ops.gl.p_glTexImage2D.unwrap_unchecked()(
                    target,
                    level as GLint,
                    gl_internal_format as GLint,
                    width,
                    if target == GL_TEXTURE_1D_ARRAY {
                        (*texture_gl).t.layer_count as GLsizei
                    } else {
                        height
                    },
                    0,
                    (*format).format as GLenum,
                    (*format).type_ as GLenum,
                    core::ptr::null(),
                );
                checkGLcall!(gl_info, b"glTexImage2D\0".as_ptr() as PCHAR);
            }
            level = level.wrapping_add(1);
        }
        layer = layer.wrapping_add(1);
    }
}

unsafe extern "C" fn wined3d_texture_gl_allocate_immutable_storage(
    texture_gl: *mut wined3d_texture_gl,
    gl_internal_format: GLenum,
    gl_info: *const wined3d_gl_info,
) {
    let samples: core::ffi::c_uint = wined3d_resource_get_sample_count(core::ptr::addr_of_mut!((*texture_gl).t.resource));
    let standard_pattern: GLboolean = ((*texture_gl).t.resource.multisample_type != WINED3D_MULTISAMPLE_NON_MASKABLE
        && (*texture_gl).t.resource.multisample_quality == WINED3D_STANDARD_MULTISAMPLE_PATTERN) as GLboolean;
    let height: GLsizei = wined3d_texture_get_level_height(core::ptr::addr_of_mut!((*texture_gl).t), 0) as GLsizei;
    let width: GLsizei = wined3d_texture_get_level_width(core::ptr::addr_of_mut!((*texture_gl).t), 0) as GLsizei;

    match (*texture_gl).target {
        GL_TEXTURE_3D => {
            ((*gl_info).gl_ops.ext.p_glTexStorage3D.unwrap_unchecked())((*texture_gl).target, (*texture_gl).t.level_count as GLsizei,
                    gl_internal_format, width, height, wined3d_texture_get_level_depth(core::ptr::addr_of_mut!((*texture_gl).t), 0) as GLsizei);
        }
        GL_TEXTURE_2D_ARRAY => {
            ((*gl_info).gl_ops.ext.p_glTexStorage3D.unwrap_unchecked())((*texture_gl).target, (*texture_gl).t.level_count as GLsizei,
                    gl_internal_format, width, height, (*texture_gl).t.layer_count as GLsizei);
        }
        GL_TEXTURE_2D_MULTISAMPLE => {
            ((*gl_info).gl_ops.ext.p_glTexStorage2DMultisample.unwrap_unchecked())((*texture_gl).target, samples as GLsizei,
                    gl_internal_format, width, height, standard_pattern);
        }
        GL_TEXTURE_2D_MULTISAMPLE_ARRAY => {
            ((*gl_info).gl_ops.ext.p_glTexStorage3DMultisample.unwrap_unchecked())((*texture_gl).target, samples as GLsizei,
                    gl_internal_format, width, height, (*texture_gl).t.layer_count as GLsizei, standard_pattern);
        }
        GL_TEXTURE_1D_ARRAY => {
            ((*gl_info).gl_ops.ext.p_glTexStorage2D.unwrap_unchecked())((*texture_gl).target, (*texture_gl).t.level_count as GLsizei,
                    gl_internal_format, width, (*texture_gl).t.layer_count as GLsizei);
        }
        GL_TEXTURE_1D => {
            ((*gl_info).gl_ops.ext.p_glTexStorage1D.unwrap_unchecked())((*texture_gl).target, (*texture_gl).t.level_count as GLsizei, gl_internal_format, width);
        }
        _ => {
            ((*gl_info).gl_ops.ext.p_glTexStorage2D.unwrap_unchecked())((*texture_gl).target, (*texture_gl).t.level_count as GLsizei,
                    gl_internal_format, width, height);
        }
    }

    checkGLcall!(gl_info, b"allocate immutable storage\0".as_ptr() as PCHAR);
}

unsafe extern "C" fn wined3d_texture_gl_upload_bo(
    src_format: *const wined3d_format,
    target: GLenum,
    level: ::core::ffi::c_uint,
    src_row_pitch: ::core::ffi::c_uint,
    src_slice_pitch: ::core::ffi::c_uint,
    dst_x: ::core::ffi::c_uint,
    dst_y: ::core::ffi::c_uint,
    dst_z: ::core::ffi::c_uint,
    mut update_w: ::core::ffi::c_uint,
    mut update_h: ::core::ffi::c_uint,
    mut update_d: ::core::ffi::c_uint,
    addr: *const BYTE,
    srgb: bool,
    dst_texture: *mut wined3d_texture,
    gl_info: *const wined3d_gl_info,
) {
    let format_gl: *const wined3d_format_gl = wined3d_format_gl(src_format);

    if (*src_format).attrs & WINED3D_FORMAT_ATTR_COMPRESSED != 0 {
        let internal: GLenum = wined3d_gl_get_internal_format(
            core::ptr::addr_of_mut!((*dst_texture).resource),
            format_gl,
            srgb,
        ) as GLenum;
        let mut dst_row_pitch: ::core::ffi::c_uint = 0;
        let mut dst_slice_pitch: ::core::ffi::c_uint = 0;

        wined3d_format_calculate_pitch(
            src_format,
            1,
            update_w,
            update_h,
            &mut dst_row_pitch,
            &mut dst_slice_pitch,
        );

        if target == GL_TEXTURE_1D {
            ((*gl_info).gl_ops.ext.p_glCompressedTexSubImage1D.unwrap_unchecked())(
                target,
                (level) as i32,
                (dst_x) as i32,
                (update_w) as i32,
                internal,
                (dst_row_pitch) as i32,
                (addr).cast(),
            );
        } else {
            let mut slice_count: ::core::ffi::c_uint = 1;
            let mut row_count: ::core::ffi::c_uint = 1;

            /* glCompressedTexSubImage2D() ignores pixel store state, so we
             * can't use the unpack row length like for glTexSubImage2D. */
            if dst_row_pitch != src_row_pitch {
                row_count = (update_h.wrapping_add((*src_format).block_height)
                    .wrapping_sub(1))
                    / (*src_format).block_height;
                update_h = (*src_format).block_height;
                wined3d_format_calculate_pitch(
                    src_format,
                    1,
                    update_w,
                    update_h,
                    &mut dst_row_pitch,
                    &mut dst_slice_pitch,
                );
            }

            if dst_slice_pitch != src_slice_pitch {
                slice_count = update_d;
                update_d = 1;
            }

            let mut slice: ::core::ffi::c_uint = 0;
            while slice < slice_count {
                let mut row: ::core::ffi::c_uint = 0;
                let mut y: ::core::ffi::c_uint = dst_y;
                while row < row_count {
                    let upload_addr: *const BYTE = addr.add(
                        slice
                            .wrapping_mul(src_slice_pitch)
                            .wrapping_add(row.wrapping_mul(src_row_pitch))
                            as usize,
                    );

                    if target == GL_TEXTURE_2D_ARRAY || target == GL_TEXTURE_3D {
                        ((*gl_info).gl_ops.ext.p_glCompressedTexSubImage3D.unwrap_unchecked())(
                            target,
                            (level) as i32,
                            (dst_x) as i32,
                            (y) as i32,
                            (dst_z.wrapping_add(slice)) as i32,
                            (update_w) as i32,
                            (update_h) as i32,
                            (update_d) as i32,
                            internal,
                            (update_d.wrapping_mul(dst_slice_pitch)) as i32,
                            (upload_addr).cast(),
                        );
                    } else {
                        ((*gl_info).gl_ops.ext.p_glCompressedTexSubImage2D.unwrap_unchecked())(
                            target,
                            (level) as i32,
                            (dst_x) as i32,
                            (y) as i32,
                            (update_w) as i32,
                            (update_h) as i32,
                            internal,
                            (dst_slice_pitch) as i32,
                            (upload_addr).cast(),
                        );
                    }

                    y = y.wrapping_add((*src_format).block_height);
                    row = row.wrapping_add(1);
                }
                slice = slice.wrapping_add(1);
            }
        }
        checkGLcall!(gl_info, "Upload compressed texture data");
    } else {
        let mut y_count: ::core::ffi::c_uint;
        let mut z_count: ::core::ffi::c_uint;
        let mut unpacking_rows: bool = false;

        if src_row_pitch != 0 && (src_row_pitch as UINT).wrapping_rem((*src_format).byte_count) == 0 {
            ((*gl_info).gl_ops.gl.p_glPixelStorei.unwrap_unchecked())(
                GL_UNPACK_ROW_LENGTH,
                (src_row_pitch as UINT).wrapping_div((*src_format).byte_count) as GLint,
            );
            y_count = 1;
            unpacking_rows = true;
        } else {
            y_count = update_h;
            update_h = 1;
        }

        if src_slice_pitch != 0
            && unpacking_rows
            && src_slice_pitch.wrapping_rem(src_row_pitch) == 0
        {
            ((*gl_info).gl_ops.gl.p_glPixelStorei.unwrap_unchecked())(
                GL_UNPACK_IMAGE_HEIGHT,
                src_slice_pitch.wrapping_div(src_row_pitch) as GLint,
            );
            z_count = 1;
        } else if src_slice_pitch != 0
            && !unpacking_rows
            && (src_slice_pitch as UINT)
                .wrapping_rem((update_w as UINT).wrapping_mul((*src_format).byte_count))
                == 0
        {
            ((*gl_info).gl_ops.gl.p_glPixelStorei.unwrap_unchecked())(
                GL_UNPACK_IMAGE_HEIGHT,
                (src_slice_pitch as UINT)
                    .wrapping_div((update_w as UINT).wrapping_mul((*src_format).byte_count))
                    as GLint,
            );
            z_count = 1;
        } else {
            z_count = update_d;
            update_d = 1;
        }

        let mut z: ::core::ffi::c_uint = 0;
        while z < z_count {
            let mut y: ::core::ffi::c_uint = 0;
            while y < y_count {
                let upload_addr: *const BYTE = addr.add(
                    z.wrapping_mul(src_slice_pitch)
                        .wrapping_add(y.wrapping_mul(src_row_pitch))
                        as usize,
                );
                if target == GL_TEXTURE_2D_ARRAY || target == GL_TEXTURE_3D {
                    ((*gl_info).gl_ops.ext.p_glTexSubImage3D.unwrap_unchecked())(
                        target,
                        (level) as i32,
                        (dst_x) as i32,
                        (dst_y.wrapping_add(y)) as i32,
                        (dst_z.wrapping_add(z)) as i32,
                        (update_w) as i32,
                        (update_h) as i32,
                        (update_d) as i32,
                        ((*format_gl).format) as u32,
                        ((*format_gl).type_) as u32,
                        (upload_addr).cast(),
                    );
                } else if target == GL_TEXTURE_1D {
                    ((*gl_info).gl_ops.gl.p_glTexSubImage1D.unwrap_unchecked())(
                        target,
                        level as GLint,
                        dst_x as GLint,
                        update_w as GLsizei,
                        (*format_gl).format as GLenum,
                        (*format_gl).type_ as GLenum,
                        upload_addr as *const ::core::ffi::c_void,
                    );
                } else {
                    ((*gl_info).gl_ops.gl.p_glTexSubImage2D.unwrap_unchecked())(
                        target,
                        level as GLint,
                        dst_x as GLint,
                        dst_y.wrapping_add(y) as GLint,
                        update_w as GLsizei,
                        update_h as GLsizei,
                        (*format_gl).format as GLenum,
                        (*format_gl).type_ as GLenum,
                        upload_addr as *const ::core::ffi::c_void,
                    );
                }
                y = y.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        ((*gl_info).gl_ops.gl.p_glPixelStorei.unwrap_unchecked())(
            GL_UNPACK_ROW_LENGTH,
            0,
        );
        ((*gl_info).gl_ops.gl.p_glPixelStorei.unwrap_unchecked())(
            GL_UNPACK_IMAGE_HEIGHT,
            0,
        );
        checkGLcall!(gl_info, "Upload texture data");
    }
}

unsafe extern "C" fn wined3d_get_alpha_fixup_format(
    format_id: wined3d_format_id,
    dst_format: *const wined3d_format,
) -> wined3d_format_id {
    if ((*dst_format).attrs & WINED3D_FORMAT_ATTR_COMPRESSED) == 0 && (*dst_format).alpha_size == 0 {
        return WINED3DFMT_UNKNOWN;
    }

    let mut i: core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(formats_src_alpha_fixup) as usize {
        if formats_src_alpha_fixup[i as usize].format_id == format_id {
            return formats_src_alpha_fixup[i as usize].conv_format_id;
        }
        i = i.wrapping_add(1);
    }

    WINED3DFMT_UNKNOWN
}

unsafe extern "C" fn wined3d_fixup_alpha(
    format: *const wined3d_format,
    src: *const u8,
    src_row_pitch: u32,
    dst: *mut u8,
    dst_row_pitch: u32,
    width: u32,
    height: u32,
) {
    let byte_count: u32;
    let alpha_mask: u32;

    byte_count = (*format).byte_count as u32;
    alpha_mask = wined3d_mask_from_size((*format).alpha_size as u32) << ((*format).alpha_offset as u32);

    match byte_count {
        2 => {
            let mut y: u32 = 0;
            while y < height {
                let src_row = src.add(y.wrapping_mul(src_row_pitch) as usize) as *const u16;
                let dst_row = dst.add(y.wrapping_mul(dst_row_pitch) as usize) as *mut u16;
                let mut x: u32 = 0;
                while x < width {
                    *dst_row.add(x as usize) = (*src_row.add(x as usize) as u32 | alpha_mask) as u16;
                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }
        }
        4 => {
            let mut y: u32 = 0;
            while y < height {
                let src_row = src.add(y.wrapping_mul(src_row_pitch) as usize) as *const u32;
                let dst_row = dst.add(y.wrapping_mul(dst_row_pitch) as usize) as *mut u32;
                let mut x: u32 = 0;
                while x < width {
                    *dst_row.add(x as usize) = *src_row.add(x as usize) | alpha_mask;
                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }
        }
        _ => {
            ERR!(b"Unsupported byte count %u.\n\0".as_ptr() as *const core::ffi::c_char, byte_count);
        }
    }
}

pub unsafe extern "C" fn wined3d_texture_gl_upload_data(
    context: *mut wined3d_context,
    src_bo_addr: *const wined3d_const_bo_address,
    mut src_format: *const wined3d_format,
    src_box: *const wined3d_box,
    src_row_pitch: ::core::ffi::c_uint,
    src_slice_pitch: ::core::ffi::c_uint,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: ::core::ffi::c_uint,
    dst_location: uint32_t,
    mut dst_x: ::core::ffi::c_uint,
    mut dst_y: ::core::ffi::c_uint,
    mut dst_z: ::core::ffi::c_uint,
) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let mut alpha_fixup_format_id: wined3d_format_id = WINED3DFMT_UNKNOWN;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut update_w: ::core::ffi::c_uint = ((*src_box).right as ::core::ffi::c_uint)
        .wrapping_sub((*src_box).left as ::core::ffi::c_uint);
    let mut update_h: ::core::ffi::c_uint = ((*src_box).bottom as ::core::ffi::c_uint)
        .wrapping_sub((*src_box).top as ::core::ffi::c_uint);
    let mut update_d: ::core::ffi::c_uint = ((*src_box).back as ::core::ffi::c_uint)
        .wrapping_sub((*src_box).front as ::core::ffi::c_uint);
    let mut bo: wined3d_bo_address = wined3d_bo_address {
        buffer_object: core::ptr::null_mut(),
        addr: core::ptr::null_mut(),
    };
    let mut level: ::core::ffi::c_uint = 0;
    let mut srgb: bool = false;
    let mut decompress: BOOL = 0;
    let mut target: GLenum = 0;

    if dst_location == WINED3D_LOCATION_TEXTURE_SRGB as uint32_t {
        srgb = true;
    } else if dst_location != WINED3D_LOCATION_TEXTURE_RGB as uint32_t {
        FIXME!(b"Unhandled location %s.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return;
    }

    wined3d_texture_gl_bind_and_dirtify(
        wined3d_texture_gl(dst_texture),
        wined3d_context_gl(context),
        srgb as BOOL,
    );

    if (*(*dst_texture).sub_resources.offset(dst_sub_resource_idx as isize)).map_count != 0 {
        WARN!(b"Uploading a texture that is currently mapped, pinning sysmem.\n\0".as_ptr()
            as *const ::core::ffi::c_char);
        (*dst_texture).resource.set_pin_sysmem((1) as _);
    }

    if (*src_format).attrs & WINED3D_FORMAT_ATTR_HEIGHT_SCALE != 0 {
        update_h = update_h.wrapping_mul((*src_format).height_scale.numerator as ::core::ffi::c_uint);
        update_h = update_h.wrapping_div((*src_format).height_scale.denominator as ::core::ffi::c_uint);
    }

    target = wined3d_texture_gl_get_sub_resource_target(wined3d_texture_gl(dst_texture), dst_sub_resource_idx);
    level = dst_sub_resource_idx.wrapping_rem((*dst_texture).level_count);

    match target {
        GL_TEXTURE_1D_ARRAY => {
            dst_y = dst_sub_resource_idx.wrapping_div((*dst_texture).level_count);
            update_h = 1;
        }
        GL_TEXTURE_2D_ARRAY => {
            dst_z = dst_sub_resource_idx.wrapping_div((*dst_texture).level_count);
            update_d = 1;
        }
        GL_TEXTURE_2D_MULTISAMPLE | GL_TEXTURE_2D_MULTISAMPLE_ARRAY => {
            FIXME!(b"Not supported for multisample textures.\n\0".as_ptr() as *const ::core::ffi::c_char);
            return;
        }
        _ => {}
    }

    bo.buffer_object = (*src_bo_addr).buffer_object;
    bo.addr = ((*src_bo_addr).addr as *mut BYTE)
        .offset(((*src_box).front as ::core::ffi::c_uint).wrapping_mul(src_slice_pitch) as isize);
    if (*dst_texture).resource.format_attrs & WINED3D_FORMAT_ATTR_BLOCKS != 0 {
        bo.addr = bo.addr.offset(
            ((*src_box).top as ::core::ffi::c_uint)
                .wrapping_div((*src_format).block_height as ::core::ffi::c_uint)
                .wrapping_mul(src_row_pitch) as isize,
        );
        bo.addr = bo.addr.offset(
            ((*src_box).left as ::core::ffi::c_uint)
                .wrapping_div((*src_format).block_width as ::core::ffi::c_uint)
                .wrapping_mul((*src_format).block_byte_count as ::core::ffi::c_uint) as isize,
        );
    } else {
        bo.addr = bo
            .addr
            .offset(((*src_box).top as ::core::ffi::c_uint).wrapping_mul(src_row_pitch) as isize);
        bo.addr = bo
            .addr
            .offset(((*src_box).left as ::core::ffi::c_uint).wrapping_mul((*src_format).byte_count as ::core::ffi::c_uint) as isize);
    }

    decompress = (((*dst_texture).resource.format_caps & WINED3D_FORMAT_CAP_DECOMPRESS != 0)
        || ((*src_format).decompress.is_some()
            && (*src_format).id != (*(*dst_texture).resource.format).id)) as BOOL;

    if (*src_format).upload.is_some() || decompress != 0 || {
        alpha_fixup_format_id =
            wined3d_get_alpha_fixup_format((*src_format).id, (*dst_texture).resource.format);
        alpha_fixup_format_id != WINED3DFMT_UNKNOWN
    } {
        let compressed_format: *const wined3d_format = src_format;
        let mut dst_row_pitch: ::core::ffi::c_uint = 0;
        let mut dst_slice_pitch: ::core::ffi::c_uint = 0;
        let mut f: wined3d_format_gl = core::mem::zeroed();
        let mut converted_mem: *mut ::core::ffi::c_void = core::ptr::null_mut();
        let mut src_mem: *mut BYTE = core::ptr::null_mut();

        if decompress != 0 {
            src_format = wined3d_resource_get_decompress_format(core::ptr::addr_of_mut!((*dst_texture).resource));
        } else if alpha_fixup_format_id != WINED3DFMT_UNKNOWN {
            src_format = wined3d_get_format(
                (*(*context).device).adapter,
                alpha_fixup_format_id,
                0,
            );
            assert!(!src_format.is_null());
        } else {
            if (*dst_texture).resource.format_attrs & WINED3D_FORMAT_ATTR_BLOCKS != 0 {
                ERR!(b"Converting a block-based format.\n\0".as_ptr() as *const ::core::ffi::c_char);
            }
            f = *wined3d_format_gl(src_format);
            f.f.byte_count = (*src_format).conv_byte_count;
            src_format = core::ptr::addr_of_mut!(f.f);
        }

        wined3d_format_calculate_pitch(
            src_format,
            1,
            update_w,
            update_h,
            core::ptr::addr_of_mut!(dst_row_pitch),
            core::ptr::addr_of_mut!(dst_slice_pitch),
        );

        converted_mem = malloc(dst_slice_pitch as size_t);
        if converted_mem.is_null() {
            ERR!(b"Failed to allocate upload buffer.\n\0".as_ptr() as *const ::core::ffi::c_char);
            return;
        }

        src_mem = wined3d_context_gl_map_bo_address(
            context_gl,
            core::ptr::addr_of_mut!(bo),
            src_slice_pitch.wrapping_mul(update_d) as size_t,
            WINED3D_MAP_READ as uint32_t,
        ) as *mut BYTE;

        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(GL_PIXEL_UNPACK_BUFFER, 0);
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);

        let mut z: ::core::ffi::c_uint = 0;
        while z < update_d {
            if decompress != 0 {
                (*compressed_format).decompress.unwrap_unchecked()(
                    src_mem,
                    converted_mem as *mut BYTE,
                    src_row_pitch,
                    src_slice_pitch,
                    dst_row_pitch,
                    dst_slice_pitch,
                    update_w,
                    update_h,
                    1,
                );
            } else if alpha_fixup_format_id != WINED3DFMT_UNKNOWN {
                wined3d_fixup_alpha(
                    src_format,
                    src_mem,
                    src_row_pitch,
                    converted_mem as *mut uint8_t,
                    dst_row_pitch,
                    update_w,
                    update_h,
                );
            } else {
                (*src_format).upload.unwrap_unchecked()(
                    src_mem,
                    converted_mem as *mut BYTE,
                    src_row_pitch,
                    src_slice_pitch,
                    dst_row_pitch,
                    dst_slice_pitch,
                    update_w,
                    update_h,
                    1,
                );
            }

            wined3d_texture_gl_upload_bo(
                src_format,
                target,
                level,
                dst_row_pitch,
                dst_slice_pitch,
                dst_x,
                dst_y,
                dst_z.wrapping_add(z),
                update_w,
                update_h,
                1,
                converted_mem as *const BYTE,
                srgb,
                dst_texture,
                gl_info,
            );

            z = z.wrapping_add(1);
            src_mem = src_mem.offset(src_slice_pitch as isize);
        }

        wined3d_context_gl_unmap_bo_address(context_gl, core::ptr::addr_of_mut!(bo), 0, core::ptr::null());
        free(converted_mem);
    } else {
        let mut offset: *const uint8_t = bo.addr;

        if !bo.buffer_object.is_null() {
            ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
                GL_PIXEL_UNPACK_BUFFER,
                (*wined3d_bo_gl(bo.buffer_object)).id,
            );
            checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
            offset = offset.offset((*bo.buffer_object).buffer_offset as isize);
        } else {
            ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(GL_PIXEL_UNPACK_BUFFER, 0);
            checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
        }

        wined3d_texture_gl_upload_bo(
            src_format,
            target,
            level,
            src_row_pitch,
            src_slice_pitch,
            dst_x,
            dst_y,
            dst_z,
            update_w,
            update_h,
            update_d,
            offset as *const BYTE,
            srgb,
            dst_texture,
            gl_info,
        );

        if !bo.buffer_object.is_null() {
            ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(GL_PIXEL_UNPACK_BUFFER, 0);
            wined3d_context_gl_reference_bo(context_gl, wined3d_bo_gl(bo.buffer_object));
            checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
        }
    }

    if (*gl_info).quirks & WINED3D_QUIRK_FBO_TEX_UPDATE != 0 {
        let device: *mut wined3d_device = (*dst_texture).resource.device;
        let mut i: ::core::ffi::c_uint = 0;
        while i < (*device).context_count {
            wined3d_context_gl_texture_update(
                wined3d_context_gl(*(*device).contexts.offset(i as isize)),
                wined3d_texture_gl(dst_texture),
            );
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe extern "C" fn wined3d_texture_gl_download_data(
    context: *mut wined3d_context,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: core::ffi::c_uint,
    src_location: core::ffi::c_uint,
    src_box: *const wined3d_box,
    dst_bo_addr: *const wined3d_bo_address,
    dst_format: *const wined3d_format,
    dst_x: core::ffi::c_uint,
    dst_y: core::ffi::c_uint,
    dst_z: core::ffi::c_uint,
    dst_row_pitch: core::ffi::c_uint,
    dst_slice_pitch: core::ffi::c_uint,
) {
    let src_texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(src_texture);
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut src_level: core::ffi::c_uint = 0;
    let mut src_width: core::ffi::c_uint = 0;
    let mut src_height: core::ffi::c_uint = 0;
    let mut src_depth: core::ffi::c_uint = 0;
    let mut src_row_pitch: core::ffi::c_uint = 0;
    let mut src_slice_pitch: core::ffi::c_uint = 0;
    let mut format_gl: *const wined3d_format_gl = core::ptr::null();
    let mut offset: *mut u8 = (*dst_bo_addr).addr as *mut u8;
    let mut dst_bo: *mut wined3d_bo = core::ptr::null_mut();
    let mut srgb: bool = false;
    let mut target: GLenum = 0;

    if src_location == WINED3D_LOCATION_TEXTURE_SRGB {
        srgb = true;
    } else if src_location != WINED3D_LOCATION_TEXTURE_RGB {
        return;
    }

    src_level = src_sub_resource_idx % (*src_texture).level_count;
    src_width = wined3d_texture_get_level_width(src_texture, src_level);
    src_height = wined3d_texture_get_level_height(src_texture, src_level);
    src_depth = wined3d_texture_get_level_depth(src_texture, src_level);
    if (*src_box).left != 0
        || (*src_box).top != 0
        || (*src_box).right != src_width
        || (*src_box).bottom != src_height
        || (*src_box).front != 0
        || (*src_box).back != src_depth
    {
        return;
    }

    if dst_x != 0 || dst_y != 0 || dst_z != 0 {
        return;
    }

    if (*dst_format).id as core::ffi::c_uint
        != (*(*src_texture).resource.format).id as core::ffi::c_uint
    {
        return;
    }

    wined3d_texture_get_pitch(src_texture, src_level, &mut src_row_pitch, &mut src_slice_pitch);
    if src_row_pitch != dst_row_pitch || src_slice_pitch != dst_slice_pitch {
        return;
    }

    wined3d_texture_gl_bind_and_dirtify(src_texture_gl, context_gl, srgb as BOOL);

    format_gl = wined3d_format_gl((*src_texture).resource.format);
    target = wined3d_texture_gl_get_sub_resource_target(src_texture_gl, src_sub_resource_idx);

    if ((*src_texture).resource.type_ == WINED3D_RTYPE_TEXTURE_2D
        && (target == GL_TEXTURE_2D_ARRAY
            || (*format_gl).f.conv_byte_count != 0
            || (*src_texture).flags & WINED3D_TEXTURE_CONVERTED != 0))
        || target == GL_TEXTURE_1D_ARRAY
    {
        wined3d_texture_gl_download_data_slow_path(src_texture_gl, src_sub_resource_idx, context_gl, dst_bo_addr);
        return;
    }

    if (*format_gl).f.conv_byte_count != 0 {
        return;
    }

    dst_bo = (*dst_bo_addr).buffer_object;
    if !dst_bo.is_null() {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
            GL_PIXEL_PACK_BUFFER,
            (*wined3d_bo_gl(dst_bo)).id,
        );
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as PCHAR);
        offset = offset.offset((*dst_bo).buffer_offset as isize);
    } else {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(GL_PIXEL_PACK_BUFFER, 0);
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as PCHAR);
    }

    if (*src_texture).resource.format_attrs & WINED3D_FORMAT_ATTR_COMPRESSED != 0 {
        ((*gl_info).gl_ops.ext.p_glGetCompressedTexImage.unwrap_unchecked())(target, (src_level) as i32, (offset).cast());
        checkGLcall!(gl_info, b"glGetCompressedTexImage\0".as_ptr() as PCHAR);
    } else {
        (*gl_info).gl_ops.gl.p_glGetTexImage.unwrap_unchecked()(
            target,
            src_level as GLint,
            (*format_gl).format as GLenum,
            (*format_gl).type_ as GLenum,
            offset as *mut core::ffi::c_void,
        );
        checkGLcall!(gl_info, b"glGetTexImage\0".as_ptr() as PCHAR);
    }

    if !dst_bo.is_null() {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(GL_PIXEL_PACK_BUFFER, 0);
        wined3d_context_gl_reference_bo(context_gl, wined3d_bo_gl(dst_bo));
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as PCHAR);
    }
}

unsafe extern "C" fn wined3d_texture_gl_load_sysmem(
    texture_gl: *mut wined3d_texture_gl,
    sub_resource_idx: core::ffi::c_uint,
    context_gl: *mut wined3d_context_gl,
    dst_location: uint32_t,
) -> BOOL {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture_gl).t.sub_resources.add(sub_resource_idx as usize);

    if wined3d_texture_gl_is_multisample_location(texture_gl, WINED3D_LOCATION_TEXTURE_RGB) != false
        || (*sub_resource).locations & WINED3D_LOCATION_RB_MULTISAMPLE != 0
    {
        wined3d_texture_load_location(
            core::ptr::addr_of_mut!((*texture_gl).t),
            sub_resource_idx,
            core::ptr::addr_of_mut!((*context_gl).c),
            WINED3D_LOCATION_RB_RESOLVED,
        );
    }

    if (*sub_resource).locations & WINED3D_LOCATION_RB_RESOLVED != 0 {
        texture2d_read_from_framebuffer(
            core::ptr::addr_of_mut!((*texture_gl).t),
            sub_resource_idx,
            core::ptr::addr_of_mut!((*context_gl).c),
            WINED3D_LOCATION_RB_RESOLVED,
            dst_location,
        );
        return (TRUE) as BOOL;
    }

    if (*sub_resource).locations & (WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB) != 0 {
        let mut row_pitch: core::ffi::c_uint = 0;
        let mut slice_pitch: core::ffi::c_uint = 0;
        let mut level: core::ffi::c_uint = 0;
        let mut data: wined3d_bo_address = wined3d_bo_address {
            buffer_object: core::ptr::null_mut(),
            addr: core::ptr::null_mut(),
        };
        let mut src_box: wined3d_box = wined3d_box {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
            front: 0,
            back: 0,
        };
        let mut src_location: uint32_t = 0;

        level = sub_resource_idx % (*texture_gl).t.level_count;
        wined3d_texture_get_bo_address(
            core::ptr::addr_of_mut!((*texture_gl).t),
            sub_resource_idx,
            core::ptr::addr_of_mut!(data),
            dst_location,
        );
        src_location = if (*sub_resource).locations & WINED3D_LOCATION_TEXTURE_RGB != 0 {
            WINED3D_LOCATION_TEXTURE_RGB
        } else {
            WINED3D_LOCATION_TEXTURE_SRGB
        };
        wined3d_texture_get_level_box(
            core::ptr::addr_of_mut!((*texture_gl).t),
            level,
            core::ptr::addr_of_mut!(src_box),
        );
        wined3d_texture_get_pitch(
            core::ptr::addr_of_mut!((*texture_gl).t),
            level,
            core::ptr::addr_of_mut!(row_pitch),
            core::ptr::addr_of_mut!(slice_pitch),
        );
        wined3d_texture_gl_download_data(
            core::ptr::addr_of_mut!((*context_gl).c),
            core::ptr::addr_of_mut!((*texture_gl).t),
            sub_resource_idx,
            src_location as core::ffi::c_uint,
            core::ptr::addr_of_mut!(src_box),
            core::ptr::addr_of_mut!(data),
            (*texture_gl).t.resource.format,
            0,
            0,
            0,
            row_pitch,
            slice_pitch,
        );

        (*texture_gl).t.download_count += 1;
        return (TRUE) as BOOL;
    }

    if (*sub_resource).locations & WINED3D_LOCATION_DRAWABLE != 0 {
        texture2d_read_from_framebuffer(
            core::ptr::addr_of_mut!((*texture_gl).t),
            sub_resource_idx,
            core::ptr::addr_of_mut!((*context_gl).c),
            ((*texture_gl).t.resource.draw_binding) as DWORD,
            dst_location,
        );
        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}

unsafe extern "C" fn wined3d_texture_load_drawable(
    texture: *mut wined3d_texture,
    sub_resource_idx: u32,
    context: *mut wined3d_context,
) -> BOOL {
    let mut device: *mut wined3d_device = core::ptr::null_mut();
    let mut level: u32;
    let mut r: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    if (*texture).resource.bind_flags & WINED3D_BIND_DEPTH_STENCIL != 0 {
        let current: uint32_t = (*(*texture).sub_resources.offset(sub_resource_idx as isize)).locations as uint32_t;
        let _ = current;
        return (FALSE) as BOOL;
    }

    if wined3d_resource_is_offscreen(core::ptr::addr_of_mut!((*texture).resource)) != 0 {
        ERR!(b"Trying to load offscreen texture into WINED3D_LOCATION_DRAWABLE.\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }

    device = (*texture).resource.device;
    level = sub_resource_idx % (*texture).level_count;
    SetRect(
        core::ptr::addr_of_mut!(r),
        0,
        0,
        wined3d_texture_get_level_width(texture, level) as i32,
        wined3d_texture_get_level_height(texture, level) as i32,
    );
    wined3d_texture_load_location(texture, sub_resource_idx, context, WINED3D_LOCATION_TEXTURE_RGB);
    (*(*(*device).blitter).ops).blitter_blit.unwrap_unchecked()(
        (*device).blitter,
        WINED3D_BLIT_OP_COLOR_BLIT,
        context,
        texture,
        sub_resource_idx,
        WINED3D_LOCATION_TEXTURE_RGB,
        core::ptr::addr_of_mut!(r),
        texture,
        sub_resource_idx,
        WINED3D_LOCATION_DRAWABLE,
        core::ptr::addr_of_mut!(r),
        core::ptr::null(),
        WINED3D_TEXF_POINT,
        core::ptr::null(),
    );

    (TRUE as i32)
}

unsafe extern "C" fn wined3d_texture_load_renderbuffer(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    context: *mut wined3d_context,
    dst_location: uint32_t,
) -> BOOL {
    let level: ::core::ffi::c_uint = sub_resource_idx.wrapping_rem((*texture).level_count);
    let rect: RECT = RECT {
        left: 0 as LONG,
        top: 0 as LONG,
        right: wined3d_texture_get_level_width(texture, level) as LONG,
        bottom: wined3d_texture_get_level_height(texture, level) as LONG,
    };
    let mut sub_resource: *mut wined3d_texture_sub_resource =
        ::core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut src_location: uint32_t = 0;
    let mut locations: uint32_t = 0;

    sub_resource = (*texture).sub_resources.offset(sub_resource_idx as isize);
    locations = (*sub_resource).locations as uint32_t;

    if ((*texture).resource.bind_flags & (WINED3D_BIND_DEPTH_STENCIL as ::core::ffi::c_uint)) != 0 {
        WINE_FIXME!("Unimplemented copy from %s for depth/stencil buffers.\n", wined3d_debug_location(locations));
        return (FALSE) as BOOL;
    }

    if (locations & (WINED3D_LOCATION_RB_MULTISAMPLE as uint32_t)) != 0 {
        src_location = WINED3D_LOCATION_RB_MULTISAMPLE as uint32_t;
    } else if (locations & (WINED3D_LOCATION_RB_RESOLVED as uint32_t)) != 0 {
        src_location = WINED3D_LOCATION_RB_RESOLVED as uint32_t;
    } else if (locations & (WINED3D_LOCATION_TEXTURE_SRGB as uint32_t)) != 0 {
        src_location = WINED3D_LOCATION_TEXTURE_SRGB as uint32_t;
    } else if (locations & (WINED3D_LOCATION_TEXTURE_RGB as uint32_t)) != 0 {
        src_location = WINED3D_LOCATION_TEXTURE_RGB as uint32_t;
    } else if (locations & (WINED3D_LOCATION_DRAWABLE as uint32_t)) != 0 {
        src_location = WINED3D_LOCATION_DRAWABLE as uint32_t;
    } else {
        src_location = WINED3D_LOCATION_TEXTURE_RGB as uint32_t;
    }

    texture2d_blt_fbo(
        (*texture).resource.device,
        context,
        WINED3D_BLIT_OP_COLOR_BLIT,
        WINED3D_TEXF_POINT,
        texture,
        sub_resource_idx,
        src_location as DWORD,
        core::ptr::addr_of!(rect),
        texture,
        sub_resource_idx,
        dst_location as DWORD,
        core::ptr::addr_of!(rect),
        ::core::ptr::null::<wined3d_format>(),
    );

    return (TRUE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_gl_load_texture(
    texture_gl: *mut wined3d_texture_gl,
    sub_resource_idx: ::core::ffi::c_uint,
    context_gl: *mut wined3d_context_gl,
    srgb: bool,
) -> BOOL {
    let device: *mut wined3d_device = (*texture_gl).t.resource.device;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut level: ::core::ffi::c_uint = 0;
    let mut src_row_pitch: ::core::ffi::c_uint = 0;
    let mut src_slice_pitch: ::core::ffi::c_uint = 0;
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut format: *const wined3d_format = core::ptr::null();
    let mut data: wined3d_bo_address = core::mem::zeroed();
    let mut src_box: wined3d_box = core::mem::zeroed();
    let mut dst_location: uint32_t = 0;
    let depth: bool = (*texture_gl).t.resource.bind_flags
        & (WINED3D_BIND_DEPTH_STENCIL as ::core::ffi::c_uint)
        != 0;

    sub_resource = (*texture_gl)
        .t
        .sub_resources
        .offset(sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;
    level = sub_resource_idx % (*texture_gl).t.level_count;
    wined3d_texture_get_level_box(&raw mut (*texture_gl).t, level, &raw mut src_box);

    if !depth
        && (*sub_resource).locations
            & ((WINED3D_LOCATION_TEXTURE_SRGB | WINED3D_LOCATION_TEXTURE_RGB) as DWORD)
            != 0
        && (*texture_gl).t.resource.format_caps
            & (WINED3D_FORMAT_CAP_FBO_ATTACHABLE_SRGB as ::core::ffi::c_uint)
            != 0
        && fbo_blitter_supported(
            WINED3D_BLIT_OP_COLOR_BLIT,
            gl_info,
            &raw mut (*texture_gl).t.resource,
            WINED3D_LOCATION_TEXTURE_RGB as DWORD,
            &raw mut (*texture_gl).t.resource,
            WINED3D_LOCATION_TEXTURE_SRGB as DWORD,
        )
    {
        let mut src_rect: RECT = core::mem::zeroed();

        SetRect(
            &raw mut src_rect,
            src_box.left as ::core::ffi::c_int,
            src_box.top as ::core::ffi::c_int,
            src_box.right as ::core::ffi::c_int,
            src_box.bottom as ::core::ffi::c_int,
        );
        if srgb {
            texture2d_blt_fbo(
                device,
                &raw mut (*context_gl).c,
                WINED3D_BLIT_OP_COLOR_BLIT,
                WINED3D_TEXF_POINT,
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                WINED3D_LOCATION_TEXTURE_RGB as DWORD,
                &raw mut src_rect,
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                WINED3D_LOCATION_TEXTURE_SRGB as DWORD,
                &raw mut src_rect,
                core::ptr::null(),
            );
        } else {
            texture2d_blt_fbo(
                device,
                &raw mut (*context_gl).c,
                WINED3D_BLIT_OP_COLOR_BLIT,
                WINED3D_TEXF_POINT,
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                WINED3D_LOCATION_TEXTURE_SRGB as DWORD,
                &raw mut src_rect,
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                WINED3D_LOCATION_TEXTURE_RGB as DWORD,
                &raw mut src_rect,
                core::ptr::null(),
            );
        }

        return (TRUE) as BOOL;
    }

    if !depth
        && (*sub_resource).locations
            & ((WINED3D_LOCATION_RB_MULTISAMPLE | WINED3D_LOCATION_RB_RESOLVED) as DWORD)
            != 0
        && (!srgb
            || (*texture_gl).t.resource.format_caps
                & (WINED3D_FORMAT_CAP_FBO_ATTACHABLE_SRGB as ::core::ffi::c_uint)
                != 0)
    {
        let src_location: uint32_t = if (*sub_resource).locations
            & (WINED3D_LOCATION_RB_RESOLVED as DWORD)
            != 0
        {
            WINED3D_LOCATION_RB_RESOLVED as uint32_t
        } else {
            WINED3D_LOCATION_RB_MULTISAMPLE as uint32_t
        };
        let mut src_rect: RECT = core::mem::zeroed();

        SetRect(
            &raw mut src_rect,
            src_box.left as ::core::ffi::c_int,
            src_box.top as ::core::ffi::c_int,
            src_box.right as ::core::ffi::c_int,
            src_box.bottom as ::core::ffi::c_int,
        );
        dst_location = if srgb {
            WINED3D_LOCATION_TEXTURE_SRGB as uint32_t
        } else {
            WINED3D_LOCATION_TEXTURE_RGB as uint32_t
        };
        if fbo_blitter_supported(
            WINED3D_BLIT_OP_COLOR_BLIT,
            gl_info,
            &raw mut (*texture_gl).t.resource,
            src_location as DWORD,
            &raw mut (*texture_gl).t.resource,
            dst_location as DWORD,
        ) {
            texture2d_blt_fbo(
                device,
                &raw mut (*context_gl).c,
                WINED3D_BLIT_OP_COLOR_BLIT,
                WINED3D_TEXF_POINT,
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                src_location as DWORD,
                &raw mut src_rect,
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                dst_location as DWORD,
                &raw mut src_rect,
                core::ptr::null(),
            );
        }

        return (TRUE) as BOOL;
    }

    /* Upload from system memory */

    if srgb {
        dst_location = WINED3D_LOCATION_TEXTURE_SRGB as uint32_t;
        if ((*sub_resource).locations
            & ((WINED3D_LOCATION_TEXTURE_RGB as ::core::ffi::c_int
                | (*texture_gl).t.resource.map_binding as ::core::ffi::c_int)
                as DWORD))
            == (WINED3D_LOCATION_TEXTURE_RGB as DWORD)
        {
            WINE_FIXME_!(__wine_dbch_d3d_perf,
                b"Downloading RGB texture %p, %u to reload it as sRGB.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                texture_gl,
                sub_resource_idx,
            );
            wined3d_texture_load_location(
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                &raw mut (*context_gl).c,
                (*texture_gl).t.resource.map_binding as uint32_t,
            );
        }
    } else {
        dst_location = WINED3D_LOCATION_TEXTURE_RGB as uint32_t;
        if ((*sub_resource).locations
            & ((WINED3D_LOCATION_TEXTURE_SRGB as ::core::ffi::c_int
                | (*texture_gl).t.resource.map_binding as ::core::ffi::c_int)
                as DWORD))
            == (WINED3D_LOCATION_TEXTURE_SRGB as DWORD)
        {
            WINE_FIXME_!(__wine_dbch_d3d_perf,
                b"Downloading sRGB texture %p, %u to reload it as RGB.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                texture_gl,
                sub_resource_idx,
            );
            wined3d_texture_load_location(
                &raw mut (*texture_gl).t,
                sub_resource_idx,
                &raw mut (*context_gl).c,
                (*texture_gl).t.resource.map_binding as uint32_t,
            );
        }
    }

    if ((*sub_resource).locations as uint32_t & wined3d_texture_sysmem_locations) == 0 {
        WARN!(
            b"Trying to load a texture from sysmem, but no simple location is valid.\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        /* Lets hope we get it from somewhere... */
        wined3d_texture_load_location(
            &raw mut (*texture_gl).t,
            sub_resource_idx,
            &raw mut (*context_gl).c,
            WINED3D_LOCATION_SYSMEM as uint32_t,
        );
    }

    wined3d_texture_get_pitch(
        &raw mut (*texture_gl).t,
        level,
        &raw mut src_row_pitch,
        &raw mut src_slice_pitch,
    );

    format = (*texture_gl).t.resource.format;

    wined3d_texture_get_memory(
        &raw mut (*texture_gl).t,
        sub_resource_idx,
        &raw mut (*context_gl).c,
        &raw mut data,
    );
    wined3d_texture_gl_upload_data(
        &raw mut (*context_gl).c,
        wined3d_const_bo_address(&raw mut data),
        format,
        &raw mut src_box,
        src_row_pitch,
        src_slice_pitch,
        &raw mut (*texture_gl).t,
        sub_resource_idx,
        dst_location,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
    );
    return (TRUE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_gl_prepare_buffer_object(
    texture_gl: *mut wined3d_texture_gl,
    sub_resource_idx: ::core::ffi::c_uint,
    context_gl: *mut wined3d_context_gl,
) {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture_gl).t.sub_resources.add(sub_resource_idx as usize);
    if !(*sub_resource).bo.is_null() {
        return;
    }
    let bo: *mut wined3d_bo_gl =
        malloc(core::mem::size_of::<wined3d_bo_gl>() as size_t) as *mut wined3d_bo_gl;
    if bo.is_null() {
        return;
    }
    if !wined3d_device_gl_create_bo(
        wined3d_device_gl((*texture_gl).t.resource.device),
        context_gl,
        (*sub_resource).size as GLsizeiptr,
        GL_PIXEL_UNPACK_BUFFER as GLenum,
        GL_STREAM_DRAW as GLenum,
        true,
        (GL_MAP_READ_BIT | GL_MAP_WRITE_BIT | GL_CLIENT_STORAGE_BIT) as GLbitfield,
        bo,
    ) {
        free(bo as *mut ::core::ffi::c_void);
        return;
    }
    (*sub_resource).bo = core::ptr::addr_of_mut!((*bo).b);
}

unsafe extern "C" fn wined3d_texture_use_immutable_storage(
    texture: *const wined3d_texture,
    gl_info: *const wined3d_gl_info,
) -> bool {
    /* We don't expect to create texture views for textures with height-scaled formats.
     * Besides, ARB_texture_storage doesn't allow specifying exact sizes for all levels. */
    (*gl_info).supported[(ARB_TEXTURE_STORAGE) as usize] != 0
        && ((*texture).resource.format_attrs & (WINED3D_FORMAT_ATTR_HEIGHT_SCALE as ::core::ffi::c_uint)) == 0
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_gl_prepare_texture(texture_gl: *mut wined3d_texture_gl, context_gl: *mut wined3d_context_gl, srgb: bool) {
    let alloc_flag: uint32_t = if srgb {
        WINED3D_TEXTURE_SRGB_ALLOCATED
    } else {
        WINED3D_TEXTURE_RGB_ALLOCATED
    } as uint32_t;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let resource: *mut wined3d_resource = core::ptr::addr_of_mut!((*texture_gl).t.resource);
    let mut format: *const wined3d_format = (*resource).format;
    let format_gl: *const wined3d_format_gl;
    let internal: GLenum;

    if (*texture_gl).t.flags & alloc_flag != 0 {
        return;
    }

    if (*resource).format_caps & WINED3D_FORMAT_CAP_DECOMPRESS != 0 {
        (*texture_gl).t.flags |= WINED3D_TEXTURE_CONVERTED as uint32_t;
        format = wined3d_resource_get_decompress_format(resource);
    } else if (*format).conv_byte_count != 0 {
        (*texture_gl).t.flags |= WINED3D_TEXTURE_CONVERTED as uint32_t;
    }
    format_gl = wined3d_format_gl(format);

    wined3d_texture_gl_bind_and_dirtify(texture_gl, context_gl, srgb as BOOL);

    internal = wined3d_gl_get_internal_format(resource, format_gl, srgb) as GLenum;
    if internal == 0 {
        let _ = debug_d3dformat((*format).id);
    }

    if wined3d_texture_use_immutable_storage(core::ptr::addr_of_mut!((*texture_gl).t), gl_info) {
        wined3d_texture_gl_allocate_immutable_storage(texture_gl, internal, gl_info);
    } else {
        wined3d_texture_gl_allocate_mutable_storage(texture_gl, internal, format_gl, gl_info);
    }
    (*texture_gl).t.flags |= alloc_flag;
}

unsafe extern "C" fn wined3d_texture_gl_prepare_rb(
    texture_gl: *mut wined3d_texture_gl,
    gl_info: *const wined3d_gl_info,
    multisample: bool,
) {
    let format_gl: *const wined3d_format_gl = wined3d_format_gl((*texture_gl).t.resource.format);
    if multisample {
        if (*texture_gl).rb_multisample != 0 {
            return;
        }
        (*gl_info)
            .fbo_ops
            .glGenRenderbuffers
            .unwrap_unchecked()(
            1 as GLsizei,
            &raw mut (*texture_gl).rb_multisample,
        );
        (*gl_info)
            .fbo_ops
            .glBindRenderbuffer
            .unwrap_unchecked()(
            GL_RENDERBUFFER as GLenum,
            (*texture_gl).rb_multisample,
        );
        (*gl_info)
            .fbo_ops
            .glRenderbufferStorageMultisample
            .unwrap_unchecked()(
            GL_RENDERBUFFER as GLenum,
            wined3d_resource_get_sample_count(&raw mut (*texture_gl).t.resource) as GLsizei,
            (*format_gl).internal as GLenum,
            (*texture_gl).t.resource.width as GLsizei,
            (*texture_gl).t.resource.height as GLsizei,
        );
        checkGLcall!(gl_info, b"glRenderbufferStorageMultisample()\0".as_ptr() as *const ::core::ffi::c_char);
    } else {
        if (*texture_gl).rb_resolved != 0 {
            return;
        }
        (*gl_info)
            .fbo_ops
            .glGenRenderbuffers
            .unwrap_unchecked()(
            1 as GLsizei,
            &raw mut (*texture_gl).rb_resolved,
        );
        (*gl_info)
            .fbo_ops
            .glBindRenderbuffer
            .unwrap_unchecked()(
            GL_RENDERBUFFER as GLenum,
            (*texture_gl).rb_resolved,
        );
        (*gl_info)
            .fbo_ops
            .glRenderbufferStorage
            .unwrap_unchecked()(
            GL_RENDERBUFFER as GLenum,
            (*format_gl).internal as GLenum,
            (*texture_gl).t.resource.width as GLsizei,
            (*texture_gl).t.resource.height as GLsizei,
        );
        checkGLcall!(gl_info, b"glRenderbufferStorage()\0".as_ptr() as *const ::core::ffi::c_char);
    }
}

pub unsafe extern "C" fn wined3d_texture_gl_prepare_location(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    context: *mut wined3d_context,
    location: ::core::ffi::c_uint,
) -> BOOL {
    let texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(texture);
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);

    match location {
        WINED3D_LOCATION_SYSMEM => {
            return if !(*(*texture).sub_resources.offset(sub_resource_idx as isize))
                .user_memory
                .is_null()
            {
                (TRUE as i32)
            } else {
                wined3d_resource_prepare_sysmem(core::ptr::addr_of_mut!((*texture).resource))
            };
        }
        WINED3D_LOCATION_BUFFER => {
            wined3d_texture_gl_prepare_buffer_object(texture_gl, sub_resource_idx, context_gl);
            return (TRUE) as BOOL;
        }
        WINED3D_LOCATION_TEXTURE_RGB => {
            wined3d_texture_gl_prepare_texture(texture_gl, context_gl, false);
            return (TRUE) as BOOL;
        }
        WINED3D_LOCATION_TEXTURE_SRGB => {
            wined3d_texture_gl_prepare_texture(texture_gl, context_gl, true);
            return (TRUE) as BOOL;
        }
        WINED3D_LOCATION_DRAWABLE => {
            if (*texture).swapchain.is_null() {
                ERR!(b"Texture %p does not have a drawable.\n\0".as_ptr() as PCHAR, texture);
            }
            return (TRUE) as BOOL;
        }
        WINED3D_LOCATION_RB_MULTISAMPLE => {
            wined3d_texture_gl_prepare_rb(texture_gl, (*context_gl).gl_info, true);
            return (TRUE) as BOOL;
        }
        WINED3D_LOCATION_RB_RESOLVED => {
            wined3d_texture_gl_prepare_rb(texture_gl, (*context_gl).gl_info, false);
            return (TRUE) as BOOL;
        }
        _ => {
            ERR!(
                b"Invalid location %s.\n\0".as_ptr() as PCHAR,
                wined3d_debug_location(location as uint32_t),
            );
            return (FALSE) as BOOL;
        }
    }
}

unsafe extern "C" fn wined3d_texture_remove_buffer_object(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    context_gl: *mut wined3d_context_gl,
) {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture).sub_resources.add(sub_resource_idx as usize);
    let bo_gl: *mut wined3d_bo_gl = wined3d_bo_gl((*sub_resource).bo);

    wined3d_context_gl_destroy_bo(context_gl, bo_gl);
    wined3d_texture_invalidate_location(texture, sub_resource_idx, WINED3D_LOCATION_BUFFER);
    (*sub_resource).bo = core::ptr::null_mut();
    free(bo_gl as *mut ::core::ffi::c_void);
}

pub unsafe extern "C" fn wined3d_texture_gl_unload_location(
    texture: *mut wined3d_texture,
    context: *mut wined3d_context,
    location: ::core::ffi::c_uint,
) {
    let texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(texture);
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let mut entry: *mut wined3d_renderbuffer_entry = core::ptr::null_mut();
    let mut entry2: *mut wined3d_renderbuffer_entry = core::ptr::null_mut();
    let mut sub_count: ::core::ffi::c_uint;

    match location {
        WINED3D_LOCATION_BUFFER => {
            sub_count = ((*texture).level_count as ::core::ffi::c_uint)
                .wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);
            let mut i: ::core::ffi::c_uint = 0;
            while i < sub_count {
                if !(*(*texture_gl).t.sub_resources.offset(i as isize)).bo.is_null() {
                    wined3d_texture_remove_buffer_object(&mut (*texture_gl).t, i, context_gl);
                }
                i = i.wrapping_add(1);
            }
        }

        WINED3D_LOCATION_TEXTURE_RGB => {
            if (*texture_gl).texture_rgb.name != 0 {
                gltexture_delete(
                    (*texture_gl).t.resource.device,
                    (*context_gl).gl_info,
                    &mut (*texture_gl).texture_rgb,
                );
            }
        }

        WINED3D_LOCATION_TEXTURE_SRGB => {
            if (*texture_gl).texture_srgb.name != 0 {
                gltexture_delete(
                    (*texture_gl).t.resource.device,
                    (*context_gl).gl_info,
                    &mut (*texture_gl).texture_srgb,
                );
            }
        }

        WINED3D_LOCATION_RB_MULTISAMPLE => {
            if (*texture_gl).rb_multisample != 0 {
                context_gl_resource_released(
                    (*texture_gl).t.resource.device,
                    (*texture_gl).rb_multisample,
                    (TRUE) as BOOL,
                );
                (*(*context_gl).gl_info)
                    .fbo_ops
                    .glDeleteRenderbuffers
                    .unwrap_unchecked()(
                    1,
                    &mut (*texture_gl).rb_multisample,
                );
                (*texture_gl).rb_multisample = 0;
            }
        }

        WINED3D_LOCATION_RB_RESOLVED => {
            entry = ((*texture_gl).renderbuffers.next as *mut u8).sub(
                core::mem::offset_of!(wined3d_renderbuffer_entry, entry),
            ) as *mut wined3d_renderbuffer_entry;
            entry2 = ((*entry).entry.next as *mut u8).sub(
                core::mem::offset_of!(wined3d_renderbuffer_entry, entry),
            ) as *mut wined3d_renderbuffer_entry;
            while core::ptr::addr_of_mut!((*entry).entry)
                != core::ptr::addr_of_mut!((*texture_gl).renderbuffers)
            {
                context_gl_resource_released(
                    (*texture_gl).t.resource.device,
                    (*entry).id,
                    (TRUE) as BOOL,
                );
                (*(*context_gl).gl_info)
                    .fbo_ops
                    .glDeleteRenderbuffers
                    .unwrap_unchecked()(
                    1,
                    &mut (*entry).id,
                );
                list_remove(core::ptr::addr_of_mut!((*entry).entry));
                free(entry as *mut ::core::ffi::c_void);
                entry = entry2;
                entry2 = ((*entry).entry.next as *mut u8).sub(
                    core::mem::offset_of!(wined3d_renderbuffer_entry, entry),
                ) as *mut wined3d_renderbuffer_entry;
            }
            list_init(core::ptr::addr_of_mut!((*texture_gl).renderbuffers));
            (*texture_gl).current_renderbuffer = core::ptr::null();

            if (*texture_gl).rb_resolved != 0 {
                context_gl_resource_released(
                    (*texture_gl).t.resource.device,
                    (*texture_gl).rb_resolved,
                    (TRUE) as BOOL,
                );
                (*(*context_gl).gl_info)
                    .fbo_ops
                    .glDeleteRenderbuffers
                    .unwrap_unchecked()(
                    1,
                    &mut (*texture_gl).rb_resolved,
                );
                (*texture_gl).rb_resolved = 0;
            }
        }

        _ => {
            ERR!(
                b"Unhandled location %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
                wined3d_debug_location(location as uint32_t),
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_gl_bind(texture_gl: *mut wined3d_texture_gl, context_gl: *mut wined3d_context_gl, mut srgb: BOOL) {
    let format: *const wined3d_format = (*texture_gl).t.resource.format;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let fixup: color_fixup_desc = (*format).color_fixup;
    let mut gl_tex: *mut gl_texture;
    let mut target: GLenum;

    if needs_separate_srgb_gl_texture(&raw mut (*context_gl).c, &raw mut (*texture_gl).t) == 0 {
        srgb = (FALSE as i32);
    }

    if srgb != 0 {
        (*texture_gl).t.flags |= WINED3D_TEXTURE_IS_SRGB;
    } else {
        (*texture_gl).t.flags &= !(WINED3D_TEXTURE_IS_SRGB);
    }

    gl_tex = wined3d_texture_gl_get_gl_texture(texture_gl, srgb != 0);
    target = (*texture_gl).target;

    if (*gl_tex).name != 0 {
        wined3d_context_gl_bind_texture(context_gl, target, (*gl_tex).name);
        return;
    }

    (*gl_info).gl_ops.gl.p_glGenTextures.unwrap_unchecked()(
        1,
        &raw mut (*gl_tex).name,
    );
    checkGLcall!(gl_info, b"glGenTextures\0".as_ptr() as *const core::ffi::c_char);

    if (*gl_tex).name == 0 {
        ERR!("Failed to generate a texture name.\n");
        return;
    }

    (*gl_tex).sampler_desc.address_u = WINED3D_TADDRESS_WRAP;
    (*gl_tex).sampler_desc.address_v = WINED3D_TADDRESS_WRAP;
    (*gl_tex).sampler_desc.address_w = WINED3D_TADDRESS_WRAP;
    memset(
        core::ptr::addr_of_mut!((*gl_tex).sampler_desc.border_color) as *mut core::ffi::c_void,
        0,
        core::mem::size_of_val(&(*gl_tex).sampler_desc.border_color),
    );
    (*gl_tex).sampler_desc.mag_filter = WINED3D_TEXF_LINEAR;
    (*gl_tex).sampler_desc.min_filter = WINED3D_TEXF_POINT;
    (*gl_tex).sampler_desc.mip_filter = WINED3D_TEXF_LINEAR;
    (*gl_tex).sampler_desc.lod_bias = 0.0f32;
    (*gl_tex).sampler_desc.min_lod = -1000.0f32;
    (*gl_tex).sampler_desc.max_lod = 1000.0f32;
    (*gl_tex).sampler_desc.max_anisotropy = 1;
    (*gl_tex).sampler_desc.reduction_mode = WINED3D_FILTER_REDUCTION_WEIGHTED_AVERAGE;
    (*gl_tex).sampler_desc.comparison_func = WINED3D_CMP_LESSEQUAL;
    if (*gl_info).supported[EXT_TEXTURE_SRGB_DECODE as usize] != 0 {
        (*gl_tex).sampler_desc.srgb_decode = (TRUE as i32);
    } else {
        (*gl_tex).sampler_desc.srgb_decode = srgb;
    }
    (*gl_tex).sampler_desc.mip_base_level = 0;
    wined3d_texture_set_dirty(&raw mut (*texture_gl).t);

    wined3d_context_gl_bind_texture(context_gl, target, (*gl_tex).name);

    (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
        target,
        GL_TEXTURE_MAX_LEVEL,
        ((*texture_gl).t.level_count.wrapping_sub(1)) as i32,
    );
    checkGLcall!(gl_info,
        b"glTexParameteri(target, GL_TEXTURE_MAX_LEVEL, texture->level_count)\0".as_ptr()
            as *const core::ffi::c_char,
    );

    if target == GL_TEXTURE_CUBE_MAP_ARB {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_S,
            (GL_CLAMP_TO_EDGE as i32),
        );
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_T,
            (GL_CLAMP_TO_EDGE as i32),
        );
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_R,
            (GL_CLAMP_TO_EDGE as i32),
        );
    }

    if (*texture_gl).t.flags & WINED3D_TEXTURE_COND_NP2 != 0
        && target != GL_TEXTURE_2D_MULTISAMPLE
        && target != GL_TEXTURE_2D_MULTISAMPLE_ARRAY
    {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_S,
            (GL_CLAMP_TO_EDGE as i32),
        );
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_T,
            (GL_CLAMP_TO_EDGE as i32),
        );
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_MIN_FILTER,
            (GL_NEAREST as i32),
        );
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_MAG_FILTER,
            (GL_NEAREST as i32),
        );
        checkGLcall!(gl_info, b"glTexParameteri\0".as_ptr() as *const core::ffi::c_char);
        (*gl_tex).sampler_desc.address_u = WINED3D_TADDRESS_CLAMP;
        (*gl_tex).sampler_desc.address_v = WINED3D_TADDRESS_CLAMP;
        (*gl_tex).sampler_desc.mag_filter = WINED3D_TEXF_POINT;
        (*gl_tex).sampler_desc.min_filter = WINED3D_TEXF_POINT;
        (*gl_tex).sampler_desc.mip_filter = WINED3D_TEXF_NONE;
    }

    if (*gl_info).supported[WINED3D_GL_LEGACY_CONTEXT as usize] != 0
        && (*gl_info).supported[ARB_DEPTH_TEXTURE as usize] != 0
    {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_DEPTH_TEXTURE_MODE_ARB,
            (GL_INTENSITY as i32),
        );
        checkGLcall!(gl_info,
            b"glTexParameteri(GL_DEPTH_TEXTURE_MODE_ARB, GL_INTENSITY)\0".as_ptr()
                as *const core::ffi::c_char,
        );
    }

    if is_identity_fixup(fixup) == 0 && can_use_texture_swizzle((*context_gl).c.d3d_info, format) != 0 {
        let mut swizzle: [GLint; 4] = [0; 4];

        wined3d_gl_texture_swizzle_from_color_fixup(swizzle.as_mut_ptr(), fixup);
        (*gl_info).gl_ops.gl.p_glTexParameteriv.unwrap_unchecked()(
            target,
            GL_TEXTURE_SWIZZLE_RGBA,
            swizzle.as_mut_ptr(),
        );
        checkGLcall!(gl_info, b"set format swizzle\0".as_ptr() as *const core::ffi::c_char);
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_gl_apply_sampler_desc(
    texture_gl: *mut wined3d_texture_gl,
    sampler_desc: *const wined3d_sampler_desc,
    context_gl: *const wined3d_context_gl,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let target: GLenum = (*texture_gl).target;
    let mut gl_tex: *mut gl_texture = core::ptr::null_mut();
    let mut state: c_uint;

    gl_tex = wined3d_texture_gl_get_gl_texture(
        texture_gl,
        (*texture_gl).t.flags & WINED3D_TEXTURE_IS_SRGB as uint32_t != 0,
    );

    state = (*sampler_desc).address_u as c_uint;
    if state != (*gl_tex).sampler_desc.address_u as c_uint {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_S as GLenum,
            (*gl_info).wrap_lookup[state.wrapping_sub(WINED3D_TADDRESS_WRAP as c_uint) as usize],
        );
        (*gl_tex).sampler_desc.address_u = state as wined3d_texture_address;
    }

    state = (*sampler_desc).address_v as c_uint;
    if state != (*gl_tex).sampler_desc.address_v as c_uint {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_T as GLenum,
            (*gl_info).wrap_lookup[state.wrapping_sub(WINED3D_TADDRESS_WRAP as c_uint) as usize],
        );
        (*gl_tex).sampler_desc.address_v = state as wined3d_texture_address;
    }

    state = (*sampler_desc).address_w as c_uint;
    if state != (*gl_tex).sampler_desc.address_w as c_uint {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_WRAP_R as GLenum,
            (*gl_info).wrap_lookup[state.wrapping_sub(WINED3D_TADDRESS_WRAP as c_uint) as usize],
        );
        (*gl_tex).sampler_desc.address_w = state as wined3d_texture_address;
    }

    if memcmp(
        core::ptr::addr_of_mut!((*gl_tex).sampler_desc.border_color) as *const c_void,
        core::ptr::addr_of!((*sampler_desc).border_color) as *const c_void,
        core::mem::size_of::<[c_float; 4]>() as size_t,
    ) != 0
    {
        (*gl_info).gl_ops.gl.p_glTexParameterfv.unwrap_unchecked()(
            target,
            GL_TEXTURE_BORDER_COLOR as GLenum,
            core::ptr::addr_of!((*sampler_desc).border_color[0 as usize])
                as *const GLfloat,
        );
        memcpy(
            core::ptr::addr_of_mut!((*gl_tex).sampler_desc.border_color) as *mut c_void,
            core::ptr::addr_of!((*sampler_desc).border_color) as *const c_void,
            core::mem::size_of::<[c_float; 4]>() as size_t,
        );
    }

    state = (*sampler_desc).mag_filter as c_uint;
    if state != (*gl_tex).sampler_desc.mag_filter as c_uint {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_MAG_FILTER as GLenum,
            wined3d_gl_mag_filter(state as wined3d_texture_filter_type) as GLint,
        );
        (*gl_tex).sampler_desc.mag_filter = state as wined3d_texture_filter_type;
    }

    if (*sampler_desc).min_filter as c_uint != (*gl_tex).sampler_desc.min_filter as c_uint
        || (*sampler_desc).mip_filter as c_uint != (*gl_tex).sampler_desc.mip_filter as c_uint
    {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_MIN_FILTER as GLenum,
            wined3d_gl_min_mip_filter((*sampler_desc).min_filter, (*sampler_desc).mip_filter)
                as GLint,
        );
        (*gl_tex).sampler_desc.min_filter = (*sampler_desc).min_filter;
        (*gl_tex).sampler_desc.mip_filter = (*sampler_desc).mip_filter;
    }

    state = (*sampler_desc).max_anisotropy;
    if state != (*gl_tex).sampler_desc.max_anisotropy {
        if (*gl_info).supported[ARB_TEXTURE_FILTER_ANISOTROPIC as usize] != 0 {
            (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
                target,
                GL_TEXTURE_MAX_ANISOTROPY as GLenum,
                state as GLint,
            );
        } else {
            WARN!(b"Anisotropic filtering not supported.\n\0".as_ptr() as PCHAR);
        }
        (*gl_tex).sampler_desc.max_anisotropy = state;
    }

    if ((*sampler_desc).srgb_decode == 0) as c_int != ((*gl_tex).sampler_desc.srgb_decode == 0) as c_int
        && ((*(*context_gl).c.d3d_info).wined3d_creation_flags
            & WINED3D_SRGB_READ_WRITE_CONTROL as uint32_t)
            != 0
        && (*gl_info).supported[EXT_TEXTURE_SRGB_DECODE as usize] != 0
    {
        (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
            target,
            GL_TEXTURE_SRGB_DECODE_EXT as GLenum,
            if (*sampler_desc).srgb_decode != 0 {
                (GL_DECODE_EXT as i32)
            } else {
                (GL_SKIP_DECODE_EXT as i32)
            },
        );
        (*gl_tex).sampler_desc.srgb_decode = (*sampler_desc).srgb_decode;
    }

    if (*sampler_desc).reduction_mode as c_uint
        != (*gl_tex).sampler_desc.reduction_mode as c_uint
    {
        let reduction_mode: GLenum = wined3d_gl_filter_reduction_mode((*sampler_desc).reduction_mode);

        if (*sampler_desc).reduction_mode as c_uint == WINED3D_FILTER_REDUCTION_COMPARISON as c_uint {
            (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
                target,
                GL_TEXTURE_COMPARE_MODE_ARB as GLenum,
                GL_COMPARE_R_TO_TEXTURE_ARB as GLint,
            );
        } else {
            (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
                target,
                GL_TEXTURE_COMPARE_MODE_ARB as GLenum,
                GL_NONE as GLint,
            );
        }

        if (*gl_info).supported[ARB_TEXTURE_FILTER_MINMAX as usize] != 0 {
            (*gl_info).gl_ops.gl.p_glTexParameteri.unwrap_unchecked()(
                target,
                GL_TEXTURE_REDUCTION_MODE_ARB as GLenum,
                reduction_mode as GLint,
            );
        } else if reduction_mode != GL_WEIGHTED_AVERAGE_ARB as GLenum {
            WARN!(b"Sampler min/max reduction filtering is not supported.\n\0".as_ptr() as PCHAR);
        }

        (*gl_tex).sampler_desc.reduction_mode = (*sampler_desc).reduction_mode;
    }

    checkGLcall!(gl_info, b"Texture parameter application\0".as_ptr() as PCHAR);

    if (*gl_info).supported[EXT_TEXTURE_LOD_BIAS as usize] != 0 {
        (*gl_info).gl_ops.gl.p_glTexEnvf.unwrap_unchecked()(
            GL_TEXTURE_FILTER_CONTROL_EXT as GLenum,
            GL_TEXTURE_LOD_BIAS_EXT as GLenum,
            (*sampler_desc).lod_bias as GLfloat,
        );
        checkGLcall!(gl_info, b"glTexEnvf(GL_TEXTURE_LOD_BIAS_EXT, ...)\0".as_ptr() as PCHAR);
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_gl_buffer(texture: *const wined3d_texture) -> GLenum {
    let swapchain: *const wined3d_swapchain = (*texture).swapchain;

    if swapchain.is_null() {
        ERR!("Texture %p is not part of a swapchain.\n", texture);
        return GL_NONE;
    }

    if texture == (*swapchain).front_buffer as *const wined3d_texture {
        TRACE!("Returning GL_FRONT.\n");
        return GL_FRONT;
    }

    if texture == *(*swapchain).back_buffers.offset(0 as isize) as *const wined3d_texture {
        TRACE!("Returning GL_BACK.\n");
        return GL_BACK;
    }

    FIXME!("Higher back buffer, returning GL_BACK.\n");
    return GL_BACK;
}

pub unsafe extern "C" fn ffp_blitter_destroy(
    blitter: *mut wined3d_blitter,
    context: *mut wined3d_context,
) {
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    next = (*blitter).next;
    if !next.is_null() {
        (((*(*next).ops).blitter_destroy).unwrap_unchecked())(next, context);
    }
    free(blitter as *mut core::ffi::c_void);
}

pub unsafe extern "C" fn ffp_blitter_blit(blitter: *mut wined3d_blitter, op: wined3d_blit_op, context: *mut wined3d_context, src_texture: *mut wined3d_texture, src_sub_resource_idx: u32, src_location: DWORD, src_rect: *const RECT, dst_texture: *mut wined3d_texture, dst_sub_resource_idx: u32, dst_location: DWORD, dst_rect: *const RECT, colour_key: *const wined3d_color_key, filter: wined3d_texture_filter_type, resolve_format: *const wined3d_format) -> DWORD {
    let mut next: *mut wined3d_blitter;
    next = (*blitter).next;
    if next.is_null() {
        ERR!("No blitter to handle blit op %#x.\n", op);
        return dst_location;
    }
    return (((*(*next).ops).blitter_blit).unwrap_unchecked())(next, op, context, src_texture, src_sub_resource_idx, src_location, src_rect, dst_texture, dst_sub_resource_idx, dst_location, dst_rect, colour_key, filter, resolve_format);
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_ffp_blitter_create(next: *mut *mut wined3d_blitter, gl_info: *const wined3d_gl_info) {
    let mut blitter: *mut wined3d_blitter = core::ptr::null_mut();

    blitter = malloc(core::mem::size_of::<wined3d_blitter>()) as *mut wined3d_blitter;
    if blitter.is_null() {
        return;
    }

    (*blitter).ops = core::ptr::addr_of!(ffp_blitter_ops);
    (*blitter).next = *next;
    *next = blitter;
}

pub unsafe extern "C" fn raw_blitter_destroy(
    blitter: *mut wined3d_blitter,
    context: *mut wined3d_context,
) {
    let mut next: *mut wined3d_blitter;

    next = (*blitter).next;
    if !next.is_null() {
        (((*(*next).ops).blitter_destroy).unwrap_unchecked())(next, context);
    }

    free(blitter as *mut core::ffi::c_void);
}

pub unsafe extern "C" fn raw_blitter_clear(blitter: *mut wined3d_blitter, device: *mut wined3d_device, rt_count: u32, fb: *const wined3d_fb_state, rect_count: u32, clear_rects: *const RECT, draw_rect: *const RECT, flags: u32, colour: *const wined3d_color, depth: f32, stencil: u32) {
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();

    next = (*blitter).next;
    if next.is_null() {
        ERR!("No blitter to handle clear.\n");
        return;
    }

    (((*(*next).ops).blitter_clear).unwrap_unchecked())(next, device, rt_count, fb, rect_count, clear_rects, draw_rect, flags, colour, depth, stencil);
}

unsafe extern "C" fn gl_formats_compatible(
    src_texture: *mut wined3d_texture,
    src_location: DWORD,
    dst_texture: *mut wined3d_texture,
    dst_location: DWORD,
) -> bool {
    let mut src_internal: GLuint = 0;
    let mut dst_internal: GLuint = 0;
    let mut src_ds: bool = false;
    let mut dst_ds: bool = false;
    src_ds = (*(*src_texture).resource.format).depth_size as ::core::ffi::c_int != 0
        || (*(*src_texture).resource.format).stencil_size as ::core::ffi::c_int != 0;
    dst_ds = (*(*dst_texture).resource.format).depth_size as ::core::ffi::c_int != 0
        || (*(*dst_texture).resource.format).stencil_size as ::core::ffi::c_int != 0;
    if src_ds as ::core::ffi::c_int == dst_ds as ::core::ffi::c_int {
        return true;
    }
    src_internal = wined3d_gl_get_internal_format(
        core::ptr::addr_of_mut!((*src_texture).resource),
        wined3d_format_gl((*src_texture).resource.format),
        src_location == WINED3D_LOCATION_TEXTURE_SRGB,
    );
    dst_internal = wined3d_gl_get_internal_format(
        core::ptr::addr_of_mut!((*dst_texture).resource),
        wined3d_format_gl((*dst_texture).resource.format),
        dst_location == WINED3D_LOCATION_TEXTURE_SRGB,
    );
    return src_internal == dst_internal;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_raw_blitter_create(next: *mut *mut wined3d_blitter, gl_info: *const wined3d_gl_info) {
    let mut blitter: *mut wined3d_blitter = core::ptr::null_mut();

    if (*gl_info).supported[ARB_COPY_IMAGE as usize] == 0 {
        return;
    }

    blitter = malloc(core::mem::size_of::<wined3d_blitter>()) as *mut wined3d_blitter;
    if blitter.is_null() {
        return;
    }

    (*blitter).ops = core::ptr::addr_of!(raw_blitter_ops);
    (*blitter).next = *next;
    *next = blitter;
}

unsafe extern "C" fn texture2d_depth_blt_fbo(device: *const wined3d_device, context: *mut wined3d_context, src_texture: *mut wined3d_texture, src_sub_resource_idx: core::ffi::c_uint, src_location: DWORD, src_rect: *const RECT, dst_texture: *mut wined3d_texture, dst_sub_resource_idx: core::ffi::c_uint, dst_location: DWORD, dst_rect: *const RECT) {
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut src_mask: GLbitfield;
    let mut dst_mask: GLbitfield;
    let mut gl_mask: GLbitfield;

    TRACE!("device %p, src_texture %p, src_sub_resource_idx %u, src_location %s, src_rect %s, dst_texture %p, dst_sub_resource_idx %u, dst_location %s, dst_rect %s.\n",
            device,
            src_texture,
            src_sub_resource_idx,
            wined3d_debug_location(src_location as uint32_t),
            wine_dbgstr_rect(src_rect),
            dst_texture,
            dst_sub_resource_idx,
            wined3d_debug_location(dst_location as uint32_t),
            wine_dbgstr_rect(dst_rect));

    src_mask = 0 as GLbitfield;
    if (*(*src_texture).resource.format).depth_size != 0 {
        src_mask |= GL_DEPTH_BUFFER_BIT as GLbitfield;
    }
    if (*(*src_texture).resource.format).stencil_size != 0 {
        src_mask |= GL_STENCIL_BUFFER_BIT as GLbitfield;
    }

    dst_mask = 0 as GLbitfield;
    if (*(*dst_texture).resource.format).depth_size != 0 {
        dst_mask |= GL_DEPTH_BUFFER_BIT as GLbitfield;
    }
    if (*(*dst_texture).resource.format).stencil_size != 0 {
        dst_mask |= GL_STENCIL_BUFFER_BIT as GLbitfield;
    }

    if src_mask != dst_mask {
        ERR!("Incompatible formats %s and %s.\n",
                debug_d3dformat((*(*src_texture).resource.format).id),
                debug_d3dformat((*(*dst_texture).resource.format).id));
        return;
    }

    if src_mask == 0 {
        ERR!("Not a depth / stencil format: %s.\n",
                debug_d3dformat((*(*src_texture).resource.format).id));
        return;
    }
    gl_mask = src_mask;

    /* Make sure the locations are up-to-date. Loading the destination
     * surface isn't required if the entire surface is overwritten. */
    wined3d_texture_load_location(src_texture, src_sub_resource_idx, context, src_location as uint32_t);
    if !wined3d_texture_is_full_rect(dst_texture, dst_sub_resource_idx % (*dst_texture).level_count, dst_rect) {
        wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, dst_location as uint32_t);
    } else {
        wined3d_texture_prepare_location(dst_texture, dst_sub_resource_idx, context, dst_location as core::ffi::c_uint);
    }

    wined3d_context_gl_apply_fbo_state_explicit(context_gl, GL_READ_FRAMEBUFFER as GLenum, core::ptr::null_mut::<wined3d_resource>(), 0 as core::ffi::c_uint,
            core::ptr::addr_of_mut!((*src_texture).resource), src_sub_resource_idx, src_location as uint32_t);
    wined3d_context_gl_check_fbo_status(context_gl, GL_READ_FRAMEBUFFER as GLenum);

    context_gl_apply_texture_draw_state(context_gl, dst_texture, dst_sub_resource_idx, dst_location as core::ffi::c_uint);

    if (gl_mask & (GL_DEPTH_BUFFER_BIT as GLbitfield)) != 0 {
        ((*gl_info).gl_ops.gl.p_glDepthMask.unwrap_unchecked())(GL_TRUE as GLboolean);
        context_invalidate_state(context, STATE_DEPTH_STENCIL as core::ffi::c_uint);
    }
    if (gl_mask & (GL_STENCIL_BUFFER_BIT as GLbitfield)) != 0 {
        if (*gl_info).supported[EXT_STENCIL_TWO_SIDE as usize] != 0 {
            ((*gl_info).gl_ops.gl.p_glDisable.unwrap_unchecked())(GL_STENCIL_TEST_TWO_SIDE_EXT as GLenum);
        }
        ((*gl_info).gl_ops.gl.p_glStencilMask.unwrap_unchecked())(!(0 as GLuint));
        context_invalidate_state(context, STATE_DEPTH_STENCIL as core::ffi::c_uint);
    }

    ((*gl_info).gl_ops.gl.p_glDisable.unwrap_unchecked())(GL_SCISSOR_TEST as GLenum);
    context_invalidate_state(context, STATE_RASTERIZER as core::ffi::c_uint);

    ((*gl_info).fbo_ops.glBlitFramebuffer.unwrap_unchecked())(
            (*src_rect).left as GLint,
            (*src_rect).top as GLint,
            (*src_rect).right as GLint,
            (*src_rect).bottom as GLint,
            (*dst_rect).left as GLint,
            (*dst_rect).top as GLint,
            (*dst_rect).right as GLint,
            (*dst_rect).bottom as GLint,
            gl_mask,
            GL_NEAREST as GLenum);
    checkGLcall!(gl_info, "glBlitFramebuffer()");
}

pub unsafe extern "C" fn fbo_blitter_destroy(
    blitter: *mut wined3d_blitter,
    context: *mut wined3d_context,
) {
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    next = (*blitter).next;
    if !next.is_null() {
        (((*(*next).ops).blitter_destroy).unwrap_unchecked())(next, context);
    }
    free(blitter as *mut core::ffi::c_void);
}

pub unsafe extern "C" fn fbo_blitter_clear(
    blitter: *mut wined3d_blitter,
    device: *mut wined3d_device,
    rt_count: core::ffi::c_uint,
    fb: *const wined3d_fb_state,
    rect_count: core::ffi::c_uint,
    clear_rects: *const RECT,
    draw_rect: *const RECT,
    flags: u32,
    colour: *const wined3d_color,
    depth: f32,
    stencil: core::ffi::c_uint,
) {
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    next = (*blitter).next;
    if !next.is_null() {
        (*(*next).ops).blitter_clear.unwrap_unchecked()(
            next,
            device,
            rt_count,
            fb,
            rect_count,
            clear_rects,
            draw_rect,
            flags,
            colour,
            depth,
            stencil,
        );
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_fbo_blitter_create(
    next: *mut *mut wined3d_blitter,
    gl_info: *const wined3d_gl_info,
) {
    let mut blitter: *mut wined3d_blitter = core::ptr::null_mut();

    blitter = malloc(core::mem::size_of::<wined3d_blitter>()) as *mut wined3d_blitter;
    if blitter.is_null() {
        return;
    }

    (*blitter).ops = core::ptr::addr_of!(fbo_blitter_ops);
    (*blitter).next = *next;
    *next = blitter;
}

#[no_mangle]
pub unsafe extern "C" fn texture2d_get_blt_info(
    texture_gl: *const wined3d_texture_gl,
    sub_resource_idx: ::core::ffi::c_uint,
    rect: *const RECT,
    info: *mut wined3d_blt_info,
) {
    let coords: *mut wined3d_vec3 = core::ptr::addr_of_mut!((*info).texcoords) as *mut wined3d_vec3;
    let mut f: wined3d_rect_f = wined3d_rect_f {
        l: 0.0,
        t: 0.0,
        r: 0.0,
        b: 0.0,
    };
    let mut level: ::core::ffi::c_uint;
    let mut target: GLenum;
    let mut w: GLsizei;
    let mut h: GLsizei;

    level = sub_resource_idx % (*texture_gl).t.level_count;
    w = wined3d_texture_get_level_width(core::ptr::addr_of!((*texture_gl).t), level) as GLsizei;
    h = wined3d_texture_get_level_height(core::ptr::addr_of!((*texture_gl).t), level) as GLsizei;
    target = wined3d_texture_gl_get_sub_resource_target(texture_gl, sub_resource_idx);

    let go_2d: bool = match target {
        GL_TEXTURE_CUBE_MAP_POSITIVE_X => {
            (*info).bind_target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            cube_coords_float(rect, w as UINT, h as UINT, core::ptr::addr_of_mut!(f));

            (*coords.offset(0 as isize)).x = 1.0f32;
            (*coords.offset(0 as isize)).y = -f.t;
            (*coords.offset(0 as isize)).z = -f.l;
            (*coords.offset(1 as isize)).x = 1.0f32;
            (*coords.offset(1 as isize)).y = -f.t;
            (*coords.offset(1 as isize)).z = -f.r;
            (*coords.offset(2 as isize)).x = 1.0f32;
            (*coords.offset(2 as isize)).y = -f.b;
            (*coords.offset(2 as isize)).z = -f.l;
            (*coords.offset(3 as isize)).x = 1.0f32;
            (*coords.offset(3 as isize)).y = -f.b;
            (*coords.offset(3 as isize)).z = -f.r;
            false
        }
        GL_TEXTURE_CUBE_MAP_NEGATIVE_X => {
            (*info).bind_target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            cube_coords_float(rect, w as UINT, h as UINT, core::ptr::addr_of_mut!(f));

            (*coords.offset(0 as isize)).x = -1.0f32;
            (*coords.offset(0 as isize)).y = -f.t;
            (*coords.offset(0 as isize)).z = f.l;
            (*coords.offset(1 as isize)).x = -1.0f32;
            (*coords.offset(1 as isize)).y = -f.t;
            (*coords.offset(1 as isize)).z = f.r;
            (*coords.offset(2 as isize)).x = -1.0f32;
            (*coords.offset(2 as isize)).y = -f.b;
            (*coords.offset(2 as isize)).z = f.l;
            (*coords.offset(3 as isize)).x = -1.0f32;
            (*coords.offset(3 as isize)).y = -f.b;
            (*coords.offset(3 as isize)).z = f.r;
            false
        }
        GL_TEXTURE_CUBE_MAP_POSITIVE_Y => {
            (*info).bind_target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            cube_coords_float(rect, w as UINT, h as UINT, core::ptr::addr_of_mut!(f));

            (*coords.offset(0 as isize)).x = f.l;
            (*coords.offset(0 as isize)).y = 1.0f32;
            (*coords.offset(0 as isize)).z = f.t;
            (*coords.offset(1 as isize)).x = f.r;
            (*coords.offset(1 as isize)).y = 1.0f32;
            (*coords.offset(1 as isize)).z = f.t;
            (*coords.offset(2 as isize)).x = f.l;
            (*coords.offset(2 as isize)).y = 1.0f32;
            (*coords.offset(2 as isize)).z = f.b;
            (*coords.offset(3 as isize)).x = f.r;
            (*coords.offset(3 as isize)).y = 1.0f32;
            (*coords.offset(3 as isize)).z = f.b;
            false
        }
        GL_TEXTURE_CUBE_MAP_NEGATIVE_Y => {
            (*info).bind_target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            cube_coords_float(rect, w as UINT, h as UINT, core::ptr::addr_of_mut!(f));

            (*coords.offset(0 as isize)).x = f.l;
            (*coords.offset(0 as isize)).y = -1.0f32;
            (*coords.offset(0 as isize)).z = -f.t;
            (*coords.offset(1 as isize)).x = f.r;
            (*coords.offset(1 as isize)).y = -1.0f32;
            (*coords.offset(1 as isize)).z = -f.t;
            (*coords.offset(2 as isize)).x = f.l;
            (*coords.offset(2 as isize)).y = -1.0f32;
            (*coords.offset(2 as isize)).z = -f.b;
            (*coords.offset(3 as isize)).x = f.r;
            (*coords.offset(3 as isize)).y = -1.0f32;
            (*coords.offset(3 as isize)).z = -f.b;
            false
        }
        GL_TEXTURE_CUBE_MAP_POSITIVE_Z => {
            (*info).bind_target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            cube_coords_float(rect, w as UINT, h as UINT, core::ptr::addr_of_mut!(f));

            (*coords.offset(0 as isize)).x = f.l;
            (*coords.offset(0 as isize)).y = -f.t;
            (*coords.offset(0 as isize)).z = 1.0f32;
            (*coords.offset(1 as isize)).x = f.r;
            (*coords.offset(1 as isize)).y = -f.t;
            (*coords.offset(1 as isize)).z = 1.0f32;
            (*coords.offset(2 as isize)).x = f.l;
            (*coords.offset(2 as isize)).y = -f.b;
            (*coords.offset(2 as isize)).z = 1.0f32;
            (*coords.offset(3 as isize)).x = f.r;
            (*coords.offset(3 as isize)).y = -f.b;
            (*coords.offset(3 as isize)).z = 1.0f32;
            false
        }
        GL_TEXTURE_CUBE_MAP_NEGATIVE_Z => {
            (*info).bind_target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            cube_coords_float(rect, w as UINT, h as UINT, core::ptr::addr_of_mut!(f));

            (*coords.offset(0 as isize)).x = -f.l;
            (*coords.offset(0 as isize)).y = -f.t;
            (*coords.offset(0 as isize)).z = -1.0f32;
            (*coords.offset(1 as isize)).x = -f.r;
            (*coords.offset(1 as isize)).y = -f.t;
            (*coords.offset(1 as isize)).z = -1.0f32;
            (*coords.offset(2 as isize)).x = -f.l;
            (*coords.offset(2 as isize)).y = -f.b;
            (*coords.offset(2 as isize)).z = -1.0f32;
            (*coords.offset(3 as isize)).x = -f.r;
            (*coords.offset(3 as isize)).y = -f.b;
            (*coords.offset(3 as isize)).z = -1.0f32;
            false
        }
        GL_TEXTURE_2D => true,
        _ => {
            FIXME!("Unsupported texture target %#x.\n", target);
            true
        }
    };

    if go_2d {
        (*info).bind_target = GL_TEXTURE_2D as GLenum;
        (*coords.offset(0 as isize)).x =
            (*rect).left as ::core::ffi::c_float / w as ::core::ffi::c_float;
        (*coords.offset(0 as isize)).y =
            (*rect).top as ::core::ffi::c_float / h as ::core::ffi::c_float;
        (*coords.offset(0 as isize)).z = 0.0f32;

        (*coords.offset(1 as isize)).x =
            (*rect).right as ::core::ffi::c_float / w as ::core::ffi::c_float;
        (*coords.offset(1 as isize)).y =
            (*rect).top as ::core::ffi::c_float / h as ::core::ffi::c_float;
        (*coords.offset(1 as isize)).z = 0.0f32;

        (*coords.offset(2 as isize)).x =
            (*rect).left as ::core::ffi::c_float / w as ::core::ffi::c_float;
        (*coords.offset(2 as isize)).y =
            (*rect).bottom as ::core::ffi::c_float / h as ::core::ffi::c_float;
        (*coords.offset(2 as isize)).z = 0.0f32;

        (*coords.offset(3 as isize)).x =
            (*rect).right as ::core::ffi::c_float / w as ::core::ffi::c_float;
        (*coords.offset(3 as isize)).y =
            (*rect).bottom as ::core::ffi::c_float / h as ::core::ffi::c_float;
        (*coords.offset(3 as isize)).z = 0.0f32;
    }
}

unsafe extern "C" fn wined3d_texture_gl_download_data_slow_path(
    texture_gl: *mut wined3d_texture_gl,
    sub_resource_idx: ::core::ffi::c_uint,
    context_gl: *mut wined3d_context_gl,
    data: *const wined3d_bo_address,
) {
    let bo: *mut wined3d_bo_gl = wined3d_bo_gl((*data).buffer_object);
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut sub_resource: *mut wined3d_texture_sub_resource =
        ::core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut dst_row_pitch: ::core::ffi::c_uint = 0;
    let mut dst_slice_pitch: ::core::ffi::c_uint = 0;
    let mut src_row_pitch: ::core::ffi::c_uint = 0;
    let mut src_slice_pitch: ::core::ffi::c_uint = 0;
    let mut format_gl: *const wined3d_format_gl = ::core::ptr::null::<wined3d_format_gl>();
    let mut temporary_mem: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut level: ::core::ffi::c_uint = 0;
    let mut target: GLenum = 0;
    let mut mem: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    format_gl = wined3d_format_gl((*texture_gl).t.resource.format);

    /* Only support read back of converted P8 textures. */
    if ((*texture_gl).t.flags & WINED3D_TEXTURE_CONVERTED) != 0
        && (*format_gl).f.id as ::core::ffi::c_uint != WINED3DFMT_P8_UINT
        && (*format_gl).f.download.is_none()
    {
        ERR!(
            "Trying to read back converted texture %p, %u with format %s.\n",
            texture_gl,
            sub_resource_idx,
            debug_d3dformat((*format_gl).f.id)
        );
        return;
    }

    sub_resource = (*texture_gl)
        .t
        .sub_resources
        .offset(sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;
    target = wined3d_texture_gl_get_sub_resource_target(texture_gl, sub_resource_idx);
    level = sub_resource_idx % (*texture_gl).t.level_count;

    if target == GL_TEXTURE_1D_ARRAY || target == GL_TEXTURE_2D_ARRAY {
        if (*format_gl).f.download.is_some() {
            return;
        }

        WINE_WARN_!(__wine_dbch_d3d_perf,
            "Downloading all miplevel layers to get the data for a single sub-resource.\n"
        );

        temporary_mem = calloc(
            ((*texture_gl).t.layer_count as usize) as _,
            ((*sub_resource).size as usize) as _,
        ) as *mut BYTE;
        if temporary_mem.is_null() {
            ERR!("Out of memory.\n");
            return;
        }
    }

    if (*format_gl).f.download.is_some() {
        let mut f: wined3d_format = core::mem::zeroed();

        if !bo.is_null() {
            ERR!("Converted texture %p uses PBO unexpectedly.\n", texture_gl);
        }

        WINE_WARN_!(__wine_dbch_d3d_perf,
            "Downloading converted texture %p, %u with format %s.\n",
            texture_gl,
            sub_resource_idx,
            debug_d3dformat((*format_gl).f.id)
        );

        f = (*format_gl).f;
        f.byte_count = (*format_gl).f.conv_byte_count;
        wined3d_texture_get_pitch(
            core::ptr::addr_of_mut!((*texture_gl).t),
            level,
            core::ptr::addr_of_mut!(dst_row_pitch),
            core::ptr::addr_of_mut!(dst_slice_pitch),
        );
        wined3d_format_calculate_pitch(
            core::ptr::addr_of_mut!(f),
            (*(*texture_gl).t.resource.device).surface_alignment as ::core::ffi::c_uint,
            wined3d_texture_get_level_width(core::ptr::addr_of_mut!((*texture_gl).t), level),
            wined3d_texture_get_level_height(core::ptr::addr_of_mut!((*texture_gl).t), level),
            core::ptr::addr_of_mut!(src_row_pitch),
            core::ptr::addr_of_mut!(src_slice_pitch),
        );

        temporary_mem = malloc(src_slice_pitch as usize) as *mut BYTE;
        if temporary_mem.is_null() {
            ERR!("Failed to allocate memory.\n");
            return;
        }
    }

    if !temporary_mem.is_null() {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
            GL_PIXEL_PACK_BUFFER,
            0,
        );
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
        mem = temporary_mem as *mut ::core::ffi::c_void;
    } else if !bo.is_null() {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
            GL_PIXEL_PACK_BUFFER,
            (*bo).id,
        );
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
        mem = ((*data).addr as *mut u8).add((*bo).b.buffer_offset) as *mut ::core::ffi::c_void;
    } else {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
            GL_PIXEL_PACK_BUFFER,
            0,
        );
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
        mem = (*data).addr as *mut ::core::ffi::c_void;
    }

    if ((*texture_gl).t.resource.format_attrs & WINED3D_FORMAT_ATTR_COMPRESSED) != 0 {
        ((*gl_info).gl_ops.ext.p_glGetCompressedTexImage.unwrap_unchecked())(target, (level) as i32, mem);
        checkGLcall!(gl_info, b"glGetCompressedTexImage\0".as_ptr() as *const ::core::ffi::c_char);
    } else {
        (*gl_info)
            .gl_ops
            .gl
            .p_glGetTexImage
            .unwrap_unchecked()(
            target,
            level as GLint,
            (*format_gl).format as GLenum,
            (*format_gl).type_ as GLenum,
            mem,
        );
        checkGLcall!(gl_info, b"glGetTexImage\0".as_ptr() as *const ::core::ffi::c_char);
    }

    if (*format_gl).f.download.is_some() {
        (*format_gl).f.download.unwrap_unchecked()(
            mem as *const BYTE,
            (*data).addr,
            src_row_pitch,
            src_slice_pitch,
            dst_row_pitch,
            dst_slice_pitch,
            wined3d_texture_get_level_width(core::ptr::addr_of_mut!((*texture_gl).t), level),
            wined3d_texture_get_level_height(core::ptr::addr_of_mut!((*texture_gl).t), level),
            1,
        );
    } else if !temporary_mem.is_null() {
        let layer: ::core::ffi::c_uint = sub_resource_idx / (*texture_gl).t.level_count;
        let src_data: *mut ::core::ffi::c_void = temporary_mem
            .add(layer as usize * (*sub_resource).size as usize)
            as *mut ::core::ffi::c_void;
        if !bo.is_null() {
            ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
                GL_PIXEL_PACK_BUFFER,
                (*bo).id,
            );
            checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
            ((*gl_info).gl_ops.ext.p_glBufferSubData.unwrap_unchecked())(
                GL_PIXEL_PACK_BUFFER,
                ((*data).addr as usize).wrapping_add((*bo).b.buffer_offset) as _,
                (*sub_resource).size as usize as _,
                src_data,
            );
            checkGLcall!(gl_info, b"glBufferSubData\0".as_ptr() as *const ::core::ffi::c_char);
        } else {
            memcpy(
                (*data).addr as *mut ::core::ffi::c_void,
                src_data,
                (*sub_resource).size as usize,
            );
        }
    }

    if !bo.is_null() {
        ((*gl_info).gl_ops.ext.p_glBindBuffer.unwrap_unchecked())(
            GL_PIXEL_PACK_BUFFER,
            0,
        );
        wined3d_context_gl_reference_bo(context_gl, bo);
        checkGLcall!(gl_info, b"glBindBuffer\0".as_ptr() as *const ::core::ffi::c_char);
    }

    free(temporary_mem as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn use_ffp_clear(
    texture: *const wined3d_texture,
    location: ::core::ffi::c_uint,
) -> bool {
    if location == WINED3D_LOCATION_DRAWABLE as ::core::ffi::c_uint {
        return true;
    }

    if location == WINED3D_LOCATION_TEXTURE_RGB as ::core::ffi::c_uint
        && ((*texture).resource.format_caps
            & (WINED3D_FORMAT_CAP_FBO_ATTACHABLE as ::core::ffi::c_uint))
            == 0
    {
        return false;
    }
    if location == WINED3D_LOCATION_TEXTURE_SRGB as ::core::ffi::c_uint
        && ((*texture).resource.format_caps
            & (WINED3D_FORMAT_CAP_FBO_ATTACHABLE_SRGB as ::core::ffi::c_uint))
            == 0
    {
        return false;
    }

    return (location
        & ((WINED3D_LOCATION_RB_MULTISAMPLE
            | WINED3D_LOCATION_RB_RESOLVED
            | WINED3D_LOCATION_TEXTURE_RGB
            | WINED3D_LOCATION_TEXTURE_SRGB) as ::core::ffi::c_uint))
        != 0;
}

unsafe extern "C" fn wined3d_texture_gl_clear(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    context_gl: *mut wined3d_context_gl,
    location: ::core::ffi::c_uint,
) -> bool {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture).sub_resources.offset(sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;
    let format: *const wined3d_format = (*texture).resource.format;
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut addr: wined3d_bo_address = wined3d_bo_address {
        buffer_object: core::ptr::null_mut(),
        addr: core::ptr::null_mut(),
    };

    if (*format).depth_size == 0 && (*format).stencil_size == 0 {
        if (*sub_resource).clear_value.colour.r != 0.
            || (*sub_resource).clear_value.colour.g != 0.
            || (*sub_resource).clear_value.colour.b != 0.
            || (*sub_resource).clear_value.colour.a != 0.
        {
            ERR!(
                "Unexpected color clear value r=%08e, g=%08e, b=%08e, a=%08e.\n",
                (*sub_resource).clear_value.colour.r as core::ffi::c_double,
                (*sub_resource).clear_value.colour.g as core::ffi::c_double,
                (*sub_resource).clear_value.colour.b as core::ffi::c_double,
                (*sub_resource).clear_value.colour.a as core::ffi::c_double
            );
        }
    } else {
        if (*format).depth_size != 0 && (*sub_resource).clear_value.__bindgen_anon_1.depth != 0. {
            ERR!(
                "Unexpected depth clear value %08e.\n",
                (*sub_resource).clear_value.__bindgen_anon_1.depth as core::ffi::c_double
            );
        }
        if (*format).stencil_size != 0 && (*sub_resource).clear_value.__bindgen_anon_1.stencil != 0 {
            ERR!(
                "Unexpected stencil clear value %x.\n",
                (*sub_resource).clear_value.__bindgen_anon_1.stencil
            );
        }
    }

    if use_ffp_clear(texture, location) {
        let mut clear_mask: GLbitfield = 0 as GLbitfield;

        context_gl_apply_texture_draw_state(context_gl, texture, sub_resource_idx, location);

        (*gl_info).gl_ops.gl.p_glDisable.unwrap_unchecked()(
            GL_SCISSOR_TEST as GLenum,
        );
        context_invalidate_state(
            &raw mut (*context_gl).c,
            STATE_RASTERIZER as ::core::ffi::c_uint,
        );

        if (*format).depth_size != 0 {
            (*gl_info).gl_ops.gl.p_glDepthMask.unwrap_unchecked()(
                GL_TRUE as GLboolean,
            );
            context_invalidate_state(
                &raw mut (*context_gl).c,
                STATE_DEPTH_STENCIL as ::core::ffi::c_uint,
            );

            if (*gl_info).supported[ARB_ES2_COMPATIBILITY as usize] != 0 {
                ((*gl_info).gl_ops.ext.p_glClearDepthf.unwrap_unchecked())(0.0f32);
            } else {
                (*gl_info).gl_ops.gl.p_glClearDepth.unwrap_unchecked()(0.0f64);
            }
            clear_mask |= GL_DEPTH_BUFFER_BIT as GLbitfield;
        }

        if (*format).stencil_size != 0 {
            if (*gl_info).supported[EXT_STENCIL_TWO_SIDE as usize] != 0 {
                (*gl_info).gl_ops.gl.p_glDisable.unwrap_unchecked()(
                    GL_STENCIL_TEST_TWO_SIDE_EXT as GLenum,
                );
            }
            (*gl_info).gl_ops.gl.p_glStencilMask.unwrap_unchecked()(
                !(0 as GLuint),
            );
            context_invalidate_state(
                &raw mut (*context_gl).c,
                STATE_DEPTH_STENCIL as ::core::ffi::c_uint,
            );
            (*gl_info).gl_ops.gl.p_glClearStencil.unwrap_unchecked()(
                0 as GLint,
            );
            clear_mask |= GL_STENCIL_BUFFER_BIT as GLbitfield;
        }

        if (*format).depth_size == 0 && (*format).stencil_size == 0 {
            (*gl_info).gl_ops.gl.p_glColorMask.unwrap_unchecked()(
                GL_TRUE as GLboolean,
                GL_TRUE as GLboolean,
                GL_TRUE as GLboolean,
                GL_TRUE as GLboolean,
            );
            context_invalidate_state(
                &raw mut (*context_gl).c,
                STATE_BLEND as ::core::ffi::c_uint,
            );
            (*gl_info).gl_ops.gl.p_glClearColor.unwrap_unchecked()(
                0.0f32, 0.0f32, 0.0f32, 0.0f32,
            );
            clear_mask |= GL_COLOR_BUFFER_BIT as GLbitfield;
        }

        (*gl_info).gl_ops.gl.p_glClear.unwrap_unchecked()(clear_mask);
        checkGLcall!(gl_info, "clear texture");

        wined3d_texture_validate_location(texture, sub_resource_idx, location);
        return true;
    }

    if wined3d_texture_prepare_location(
        texture,
        sub_resource_idx,
        &raw mut (*context_gl).c,
        WINED3D_LOCATION_SYSMEM as ::core::ffi::c_uint,
    ) == 0
    {
        return false;
    }
    wined3d_texture_get_bo_address(
        texture,
        sub_resource_idx,
        &raw mut addr,
        WINED3D_LOCATION_SYSMEM as uint32_t,
    );
    memset(
        addr.addr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (*sub_resource).size as size_t,
    );
    wined3d_texture_validate_location(
        texture,
        sub_resource_idx,
        WINED3D_LOCATION_SYSMEM as uint32_t,
    );
    return true;
}

pub unsafe extern "C" fn wined3d_texture_gl_load_location(
    texture: *mut wined3d_texture,
    sub_resource_idx: u32,
    context: *mut wined3d_context,
    location: u32,
) -> BOOL {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture).sub_resources.offset(sub_resource_idx as isize);
    let texture_gl: *mut wined3d_texture_gl = wined3d_texture_gl(texture);
    let context_gl: *mut wined3d_context_gl = wined3d_context_gl(context);

    if wined3d_texture_gl_prepare_location(texture, sub_resource_idx, context, location) == 0 {
        return (FALSE) as BOOL;
    }

    if (*sub_resource).locations & WINED3D_LOCATION_CLEARED != 0 {
        if !wined3d_texture_gl_clear(texture, sub_resource_idx, context_gl, location) {
            return (FALSE) as BOOL;
        }

        if (*sub_resource).locations & location != 0 {
            return (TRUE) as BOOL;
        }
    }

    match location {
        WINED3D_LOCATION_SYSMEM | WINED3D_LOCATION_BUFFER => {
            return wined3d_texture_gl_load_sysmem(texture_gl, sub_resource_idx, context_gl, location);
        }
        WINED3D_LOCATION_DRAWABLE => {
            return wined3d_texture_load_drawable(texture, sub_resource_idx, context);
        }
        WINED3D_LOCATION_RB_RESOLVED | WINED3D_LOCATION_RB_MULTISAMPLE => {
            return wined3d_texture_load_renderbuffer(texture, sub_resource_idx, context, location);
        }
        WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB => {
            return wined3d_texture_gl_load_texture(
                texture_gl,
                sub_resource_idx,
                context_gl,
                (((location == WINED3D_LOCATION_TEXTURE_SRGB) as BOOL) != 0),
            );
        }
        _ => {
            FIXME!(
                "Unhandled %s load from %s.\n",
                wined3d_debug_location(location),
                wined3d_debug_location((*sub_resource).locations)
            );
            return (FALSE) as BOOL;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_gl_init(mut texture_gl: *mut wined3d_texture_gl, mut device: *mut wined3d_device, mut desc: *const wined3d_resource_desc, mut layer_count: ::core::ffi::c_uint, mut level_count: ::core::ffi::c_uint, mut flags: uint32_t, mut parent: *mut ::core::ffi::c_void, mut parent_ops: *const wined3d_parent_ops) -> HRESULT {
    let gl_info: *const wined3d_gl_info = core::ptr::addr_of!(
        (*wined3d_adapter_gl((*device).adapter)).gl_info
    );
    let mut hr: HRESULT;

    if ((*desc).usage & WINED3DUSAGE_LEGACY_CUBEMAP) == 0
        && layer_count > 1
        && (*gl_info).supported[EXT_TEXTURE_ARRAY as usize] == 0
    {
        WARN!("OpenGL implementation does not support array textures.\n");
        return WINED3DERR_INVALIDCALL;
    }

    match (*desc).resource_type as ::core::ffi::c_uint {
        WINED3D_RTYPE_TEXTURE_1D => {
            if layer_count > 1 {
                (*texture_gl).target = GL_TEXTURE_1D_ARRAY as GLenum;
            } else {
                (*texture_gl).target = GL_TEXTURE_1D as GLenum;
            }
        }
        WINED3D_RTYPE_TEXTURE_2D => {
            if (*desc).usage & WINED3DUSAGE_LEGACY_CUBEMAP != 0 {
                (*texture_gl).target = GL_TEXTURE_CUBE_MAP_ARB as GLenum;
            } else if (*desc).multisample_type as ::core::ffi::c_uint != 0
                && (*gl_info).supported[ARB_TEXTURE_MULTISAMPLE as usize] != 0
            {
                if layer_count > 1 {
                    (*texture_gl).target = GL_TEXTURE_2D_MULTISAMPLE_ARRAY as GLenum;
                } else {
                    (*texture_gl).target = GL_TEXTURE_2D_MULTISAMPLE as GLenum;
                }
            } else {
                if layer_count > 1 {
                    (*texture_gl).target = GL_TEXTURE_2D_ARRAY as GLenum;
                } else {
                    (*texture_gl).target = GL_TEXTURE_2D as GLenum;
                }
            }
        }
        WINED3D_RTYPE_TEXTURE_3D => {
            if (*gl_info).supported[EXT_TEXTURE3D as usize] == 0 {
                WARN!("OpenGL implementation does not support 3D textures.\n");
                return WINED3DERR_INVALIDCALL;
            }
            (*texture_gl).target = GL_TEXTURE_3D as GLenum;
        }
        _ => {
            ERR!(
                "Invalid resource type %s.\n",
                debug_d3dresourcetype((*desc).resource_type)
            );
            return WINED3DERR_INVALIDCALL;
        }
    }

    list_init(core::ptr::addr_of_mut!((*texture_gl).renderbuffers));

    hr = wined3d_texture_init(
        core::ptr::addr_of_mut!((*texture_gl).t),
        desc,
        layer_count,
        level_count,
        flags,
        device,
        parent,
        parent_ops,
        texture_gl.offset(1 as isize) as *mut ::core::ffi::c_void,
        core::ptr::addr_of!(texture_gl_ops),
    );
    if hr < 0 {
        return hr;
    }

    if (*texture_gl).target == GL_TEXTURE_2D_MULTISAMPLE_ARRAY as GLenum
        || (*texture_gl).target == GL_TEXTURE_2D_MULTISAMPLE as GLenum
    {
        (*texture_gl).t.flags &= !(WINED3D_TEXTURE_DOWNLOADABLE) as uint32_t;
    }

    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_gl_texture_swizzle_from_color_fixup(swizzle: *mut GLint, fixup: color_fixup_desc) {
    static swizzle_source: [GLenum; 6] = [
        GL_ZERO as GLenum, /* CHANNEL_SOURCE_ZERO */
        GL_ONE as GLenum, /* CHANNEL_SOURCE_ONE */
        GL_RED as GLenum, /* CHANNEL_SOURCE_X */
        GL_GREEN as GLenum, /* CHANNEL_SOURCE_Y */
        GL_BLUE as GLenum, /* CHANNEL_SOURCE_Z */
        GL_ALPHA as GLenum, /* CHANNEL_SOURCE_W */
    ];

    *swizzle.offset(0 as isize) = swizzle_source[fixup.x_source() as usize] as GLint;
    *swizzle.offset(1 as isize) = swizzle_source[fixup.y_source() as usize] as GLint;
    *swizzle.offset(2 as isize) = swizzle_source[fixup.z_source() as usize] as GLint;
    *swizzle.offset(3 as isize) = swizzle_source[fixup.w_source() as usize] as GLint;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_gl_bind_and_dirtify(texture_gl: *mut wined3d_texture_gl, context_gl: *mut wined3d_context_gl, srgb: BOOL) {
    /* FIXME: Ideally we'd only do this when touching a binding that's used by
     * a shader. */
    context_invalidate_compute_state(core::ptr::addr_of_mut!((*context_gl).c), (STATE_COMPUTE_SHADER_RESOURCE_BINDING) as DWORD);
    context_invalidate_state(core::ptr::addr_of_mut!((*context_gl).c), (STATE_GRAPHICS_SHADER_RESOURCE_BINDING as u32));

    wined3d_texture_gl_bind(texture_gl, context_gl, srgb);
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_gl_set_compatible_renderbuffer(
    texture_gl: *mut wined3d_texture_gl,
    context_gl: *mut wined3d_context_gl,
    level: core::ffi::c_uint,
    rt: *const wined3d_rendertarget_info,
) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;
    let mut entry: *mut wined3d_renderbuffer_entry = core::ptr::null_mut();
    let mut src_width: core::ffi::c_uint = 0;
    let mut src_height: core::ffi::c_uint = 0;
    let mut width: core::ffi::c_uint = 0;
    let mut height: core::ffi::c_uint = 0;
    let mut renderbuffer: GLuint = 0;

    if (*gl_info).supported[ARB_FRAMEBUFFER_OBJECT as usize] != 0 {
        return;
    }

    if !rt.is_null()
        && (*(*(*rt).resource).format).id as core::ffi::c_uint
            != WINED3DFMT_NULL as core::ffi::c_uint
    {
        let mut rt_texture: *mut wined3d_texture = core::ptr::null_mut();
        let mut rt_level: core::ffi::c_uint = 0;

        if (*(*rt).resource).type_ as core::ffi::c_uint
            == WINED3D_RTYPE_BUFFER as core::ffi::c_uint
        {
            FIXME!(
                "Unsupported resource type %s.\n",
                debug_d3dresourcetype((*(*rt).resource).type_)
            );
            return;
        }
        rt_texture = wined3d_texture_from_resource((*rt).resource);
        rt_level = (*rt).sub_resource_idx % (*rt_texture).level_count;

        width = wined3d_texture_get_level_width(rt_texture, rt_level);
        height = wined3d_texture_get_level_height(rt_texture, rt_level);
    } else {
        width = wined3d_texture_get_level_width(core::ptr::addr_of_mut!((*texture_gl).t), level);
        height = wined3d_texture_get_level_height(core::ptr::addr_of_mut!((*texture_gl).t), level);
    }

    src_width = wined3d_texture_get_level_width(core::ptr::addr_of_mut!((*texture_gl).t), level);
    src_height = wined3d_texture_get_level_height(core::ptr::addr_of_mut!((*texture_gl).t), level);

    /* A depth stencil smaller than the render target is not valid */
    if width > src_width || height > src_height {
        return;
    }

    /* Remove any renderbuffer set if the sizes match */
    if width == src_width && height == src_height {
        (*texture_gl).current_renderbuffer = core::ptr::null_mut();
        return;
    }

    /* Look if we've already got a renderbuffer of the correct dimensions */
    entry = ((*texture_gl).renderbuffers.next as *mut u8).offset(
        -(core::mem::offset_of!(wined3d_renderbuffer_entry, entry) as isize),
    ) as *mut wined3d_renderbuffer_entry;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*texture_gl).renderbuffers) {
        if (*entry).width == width && (*entry).height == height {
            renderbuffer = (*entry).id;
            (*texture_gl).current_renderbuffer = entry;
            break;
        } else {
            entry = ((*entry).entry.next as *mut u8).offset(
                -(core::mem::offset_of!(wined3d_renderbuffer_entry, entry) as isize),
            ) as *mut wined3d_renderbuffer_entry;
        }
    }

    if renderbuffer == 0 {
        let mut format_gl: *const wined3d_format_gl = core::ptr::null();

        format_gl = wined3d_format_gl((*texture_gl).t.resource.format);
        (*gl_info).fbo_ops.glGenRenderbuffers.unwrap_unchecked()(
            1 as GLsizei,
            core::ptr::addr_of_mut!(renderbuffer),
        );
        (*gl_info).fbo_ops.glBindRenderbuffer.unwrap_unchecked()(
            GL_RENDERBUFFER as GLenum,
            renderbuffer,
        );
        (*gl_info).fbo_ops.glRenderbufferStorage.unwrap_unchecked()(
            GL_RENDERBUFFER as GLenum,
            (*format_gl).internal as GLenum,
            width as GLsizei,
            height as GLsizei,
        );

        entry = malloc(core::mem::size_of::<wined3d_renderbuffer_entry>() as size_t)
            as *mut wined3d_renderbuffer_entry;
        (*entry).width = width;
        (*entry).height = height;
        (*entry).id = renderbuffer;
        list_add_head(
            core::ptr::addr_of_mut!((*texture_gl).renderbuffers),
            core::ptr::addr_of_mut!((*entry).entry),
        );

        (*texture_gl).current_renderbuffer = entry;
    }

    checkGLcall!(gl_info, b"set compatible renderbuffer\0".as_ptr() as *const core::ffi::c_char);
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dfmt_alpha_fixup {
    pub format_id: wined3d_format_id,
    pub conv_format_id: wined3d_format_id,
}

static mut fbo_blitter_ops: wined3d_blitter_ops = unsafe {
    wined3d_blitter_ops {
        blitter_destroy: Some(
            fbo_blitter_destroy
                as unsafe extern "C" fn(*mut wined3d_blitter, *mut wined3d_context) -> (),
        ),
        blitter_clear: Some(
            fbo_blitter_clear
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    *mut wined3d_device,
                    ::core::ffi::c_uint,
                    *const wined3d_fb_state,
                    ::core::ffi::c_uint,
                    *const RECT,
                    *const RECT,
                    uint32_t,
                    *const wined3d_color,
                    ::core::ffi::c_float,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        blitter_blit: Some(
            fbo_blitter_blit
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    wined3d_blit_op,
                    *mut wined3d_context,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *const wined3d_color_key,
                    wined3d_texture_filter_type,
                    *const wined3d_format,
                ) -> DWORD,
        ),
    }
};

static mut ffp_blitter_ops: wined3d_blitter_ops = unsafe {
    wined3d_blitter_ops {
        blitter_destroy: Some(
            ffp_blitter_destroy
                as unsafe extern "C" fn(*mut wined3d_blitter, *mut wined3d_context) -> (),
        ),
        blitter_clear: Some(
            ffp_blitter_clear
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    *mut wined3d_device,
                    ::core::ffi::c_uint,
                    *const wined3d_fb_state,
                    ::core::ffi::c_uint,
                    *const RECT,
                    *const RECT,
                    uint32_t,
                    *const wined3d_color,
                    ::core::ffi::c_float,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        blitter_blit: Some(
            ffp_blitter_blit
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    wined3d_blit_op,
                    *mut wined3d_context,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *const wined3d_color_key,
                    wined3d_texture_filter_type,
                    *const wined3d_format,
                ) -> DWORD,
        ),
    }
};

static mut formats_src_alpha_fixup: [d3dfmt_alpha_fixup; 3] = [
    d3dfmt_alpha_fixup {
        format_id: WINED3DFMT_B8G8R8X8_UNORM,
        conv_format_id: WINED3DFMT_B8G8R8A8_UNORM,
    },
    d3dfmt_alpha_fixup {
        format_id: WINED3DFMT_B5G5R5X1_UNORM,
        conv_format_id: WINED3DFMT_B5G5R5A1_UNORM,
    },
    d3dfmt_alpha_fixup {
        format_id: WINED3DFMT_B4G4R4X4_UNORM,
        conv_format_id: WINED3DFMT_B4G4R4A4_UNORM,
    },
];

static mut raw_blitter_ops: wined3d_blitter_ops = unsafe {
    wined3d_blitter_ops {
        blitter_destroy: Some(
            raw_blitter_destroy
                as unsafe extern "C" fn(*mut wined3d_blitter, *mut wined3d_context) -> (),
        ),
        blitter_clear: Some(
            raw_blitter_clear
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    *mut wined3d_device,
                    ::core::ffi::c_uint,
                    *const wined3d_fb_state,
                    ::core::ffi::c_uint,
                    *const RECT,
                    *const RECT,
                    uint32_t,
                    *const wined3d_color,
                    ::core::ffi::c_float,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        blitter_blit: Some(
            raw_blitter_blit
                as unsafe extern "C" fn(
                    *mut wined3d_blitter,
                    wined3d_blit_op,
                    *mut wined3d_context,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    DWORD,
                    *const RECT,
                    *const wined3d_color_key,
                    wined3d_texture_filter_type,
                    *const wined3d_format,
                ) -> DWORD,
        ),
    }
};

static mut texture_gl_ops: wined3d_texture_ops = unsafe {
    wined3d_texture_ops {
        texture_prepare_location: Some(
            wined3d_texture_gl_prepare_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut wined3d_context,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
        texture_load_location: Some(
            wined3d_texture_gl_load_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut wined3d_context,
                    uint32_t,
                ) -> BOOL,
        ),
        texture_unload_location: Some(
            wined3d_texture_gl_unload_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    *mut wined3d_context,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        texture_upload_data: Some(
            wined3d_texture_gl_upload_data
                as unsafe extern "C" fn(
                    *mut wined3d_context,
                    *const wined3d_const_bo_address,
                    *const wined3d_format,
                    *const wined3d_box,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    uint32_t,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        texture_download_data: Some(
            wined3d_texture_gl_download_data
                as unsafe extern "C" fn(
                    *mut wined3d_context,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *const wined3d_box,
                    *const wined3d_bo_address,
                    *const wined3d_format,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
    }
};
