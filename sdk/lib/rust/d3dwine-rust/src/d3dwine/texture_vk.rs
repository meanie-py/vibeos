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

unsafe extern "C" fn wined3d_texture_vk_upload_plane(context: *mut wined3d_context, vk_aspect: VkImageAspectFlags, src_bo_addr: *const wined3d_const_bo_address, plane_format: *const wined3d_format, src_box: *const wined3d_box, mut src_row_pitch: core::ffi::c_uint, mut src_slice_pitch: core::ffi::c_uint, dst_texture: *mut wined3d_texture, dst_sub_resource_idx: core::ffi::c_uint, dst_x: core::ffi::c_uint, dst_y: core::ffi::c_uint, dst_z: core::ffi::c_uint) {
    let dst_texture_vk: *mut wined3d_texture_vk = wined3d_texture_vk(dst_texture);
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context);
    let mut dst_level: core::ffi::c_uint = 0;
    let mut dst_row_pitch: core::ffi::c_uint = 0;
    let mut dst_slice_pitch: core::ffi::c_uint = 0;
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut src_width: core::ffi::c_uint = 0;
    let mut src_height: core::ffi::c_uint = 0;
    let mut src_depth: core::ffi::c_uint = 0;
    let mut staging_bo_addr: wined3d_bo_address = core::mem::zeroed();
    let mut bo_stage_flags: VkPipelineStageFlags = 0;
    let mut vk_info: *const wined3d_vk_info = core::ptr::null();
    let mut vk_command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut vk_barrier: VkBufferMemoryBarrier = core::mem::zeroed();
    let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut staging_bo: wined3d_bo_vk = core::mem::zeroed();
    let mut src_bo: *mut wined3d_bo_vk = core::ptr::null_mut();
    let mut range: wined3d_range = core::mem::zeroed();
    let mut region: VkBufferImageCopy = core::mem::zeroed();
    let mut src_offset: size_t = 0;
    let mut map_ptr: *mut core::ffi::c_void = core::ptr::null_mut();

    dst_level = dst_sub_resource_idx % (*dst_texture).level_count;
    wined3d_texture_get_pitch(dst_texture, dst_level, &mut dst_row_pitch, &mut dst_slice_pitch);
    if (*dst_texture).resource.type_ == WINED3D_RTYPE_TEXTURE_1D {
        dst_row_pitch = 0;
        src_row_pitch = dst_row_pitch;
    }
    if (*dst_texture).resource.type_ != WINED3D_RTYPE_TEXTURE_3D {
        dst_slice_pitch = 0;
        src_slice_pitch = dst_slice_pitch;
    }

    sub_resource = (*dst_texture_vk).t.sub_resources.offset(dst_sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;
    vk_info = (*context_vk).vk_info;

    src_width = (*src_box).right.wrapping_sub((*src_box).left);
    src_height = (*src_box).bottom.wrapping_sub((*src_box).top);
    src_depth = (*src_box).back.wrapping_sub((*src_box).front);

    src_offset = (*src_box).front.wrapping_mul(src_slice_pitch) as size_t
        + (*src_box).top.wrapping_div((*plane_format).block_height).wrapping_mul(src_row_pitch) as size_t
        + (*src_box).left.wrapping_div((*plane_format).block_width).wrapping_mul((*plane_format).block_byte_count) as size_t;

    vk_command_buffer = wined3d_context_vk_get_command_buffer(context_vk);
    if vk_command_buffer.is_null() {
        ERR!("Failed to get command buffer.\n");
        return;
    }

    /* We need to be outside of a render pass for vkCmdPipelineBarrier() and vkCmdCopyBufferToImage() calls below. */
    wined3d_context_vk_end_current_render_pass(context_vk);
    if (*src_bo_addr).buffer_object.is_null() {
        let mut staging_row_pitch: core::ffi::c_uint = 0;
        let mut staging_slice_pitch: core::ffi::c_uint = 0;
        let mut staging_size: core::ffi::c_uint = 0;

        wined3d_format_calculate_pitch(plane_format, ((*(*context).device).surface_alignment) as _, src_width, src_height,
                &mut staging_row_pitch, &mut staging_slice_pitch);
        staging_size = staging_slice_pitch.wrapping_mul(src_depth);

        if wined3d_context_vk_create_bo(context_vk, staging_size as VkDeviceSize,
                VK_BUFFER_USAGE_TRANSFER_SRC_BIT, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT, &mut staging_bo) == 0 {
            ERR!("Failed to create staging bo.\n");
            return;
        }

        staging_bo_addr.buffer_object = &mut staging_bo.b;
        staging_bo_addr.addr = core::ptr::null_mut();
        map_ptr = wined3d_context_map_bo_address(context, &mut staging_bo_addr,
                staging_size as size_t, (WINED3D_MAP_DISCARD | WINED3D_MAP_WRITE) as uint32_t);
        if map_ptr.is_null() {
            ERR!("Failed to map staging bo.\n");
            wined3d_context_vk_destroy_bo(context_vk, &mut staging_bo);
            return;
        }

        wined3d_format_copy_data(plane_format, (*src_bo_addr).addr.offset(src_offset as isize), src_row_pitch, src_slice_pitch,
                map_ptr as *mut uint8_t, staging_row_pitch, staging_slice_pitch, src_width, src_height, src_depth);

        range.offset = 0;
        range.size = staging_size;
        wined3d_context_unmap_bo_address(context, &mut staging_bo_addr, 1, &mut range);

        src_bo = &mut staging_bo;

        src_offset = 0;
        src_row_pitch = staging_row_pitch;
        src_slice_pitch = staging_slice_pitch;
    } else {
        src_bo = wined3d_bo_vk((*src_bo_addr).buffer_object);

        vk_barrier.sType = VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER;
        vk_barrier.pNext = core::ptr::null();
        vk_barrier.srcAccessMask = vk_access_mask_from_buffer_usage((*src_bo).usage) & !WINED3D_READ_ONLY_ACCESS_FLAGS;
        vk_barrier.dstAccessMask = VK_ACCESS_TRANSFER_READ_BIT;
        vk_barrier.srcQueueFamilyIndex = (VK_QUEUE_FAMILY_IGNORED) as u32;
        vk_barrier.dstQueueFamilyIndex = (VK_QUEUE_FAMILY_IGNORED) as u32;
        vk_barrier.buffer = (*src_bo).vk_buffer;
        vk_barrier.offset = (*src_bo).b.buffer_offset.wrapping_add((*src_bo_addr).addr as size_t) as VkDeviceSize;
        vk_barrier.size = (*sub_resource).size as VkDeviceSize;

        src_offset = src_offset.wrapping_add((*src_bo_addr).addr as size_t);

        bo_stage_flags = vk_pipeline_stage_mask_from_buffer_usage((*src_bo).usage);
        if vk_barrier.srcAccessMask != 0 {
            ((*vk_info).vk_ops.vkCmdPipelineBarrier.unwrap_unchecked())(vk_command_buffer, bo_stage_flags,
                    VK_PIPELINE_STAGE_TRANSFER_BIT, 0, 0, core::ptr::null(), 1, &mut vk_barrier, 0, core::ptr::null());
        }
    }

    vk_range.aspectMask = vk_aspect;
    vk_range.baseMipLevel = dst_level;
    vk_range.levelCount = 1;
    vk_range.baseArrayLayer = dst_sub_resource_idx.wrapping_div((*dst_texture_vk).t.level_count);
    vk_range.layerCount = 1;

    wined3d_context_vk_image_barrier(context_vk, vk_command_buffer,
            VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT,
            vk_access_mask_from_bind_flags((*dst_texture_vk).t.resource.bind_flags),
            VK_ACCESS_TRANSFER_WRITE_BIT,
            (*dst_texture_vk).layout, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            (*dst_texture_vk).image.vk_image, &mut vk_range);

    region.bufferOffset = (*src_bo).b.buffer_offset.wrapping_add(src_offset as _) as VkDeviceSize;
    region.bufferRowLength = (src_row_pitch.wrapping_div((*plane_format).block_byte_count))
        .wrapping_mul((*plane_format).block_width);
    if src_row_pitch != 0 {
        region.bufferImageHeight = (src_slice_pitch.wrapping_div(src_row_pitch))
            .wrapping_mul((*plane_format).block_height);
    } else {
        region.bufferImageHeight = 1;
    }
    region.imageSubresource.aspectMask = vk_range.aspectMask;
    region.imageSubresource.mipLevel = vk_range.baseMipLevel;
    region.imageSubresource.baseArrayLayer = vk_range.baseArrayLayer;
    region.imageSubresource.layerCount = vk_range.layerCount;
    region.imageOffset.x = dst_x as int32_t;
    region.imageOffset.y = dst_y as int32_t;
    region.imageOffset.z = dst_z as int32_t;
    region.imageExtent.width = src_width;
    region.imageExtent.height = src_height;
    region.imageExtent.depth = src_depth;

    ((*vk_info).vk_ops.vkCmdCopyBufferToImage.unwrap_unchecked())(vk_command_buffer, (*src_bo).vk_buffer,
            (*dst_texture_vk).image.vk_image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &mut region);

    wined3d_context_vk_image_barrier(context_vk, vk_command_buffer,
            VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
            VK_ACCESS_TRANSFER_WRITE_BIT,
            vk_access_mask_from_bind_flags((*dst_texture_vk).t.resource.bind_flags),
            VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, (*dst_texture_vk).layout,
            (*dst_texture_vk).image.vk_image, &mut vk_range);
    wined3d_context_vk_reference_texture(context_vk, dst_texture_vk);
    wined3d_context_vk_reference_bo(context_vk, src_bo);

    if src_bo == &mut staging_bo {
        wined3d_context_vk_destroy_bo(context_vk, &mut staging_bo);
    } else if vk_barrier.srcAccessMask != 0 {
        ((*vk_info).vk_ops.vkCmdPipelineBarrier.unwrap_unchecked())(vk_command_buffer, VK_PIPELINE_STAGE_TRANSFER_BIT,
                bo_stage_flags, 0, 0, core::ptr::null(), 0, core::ptr::null(), 0, core::ptr::null());
    }
}

pub unsafe extern "C" fn wined3d_texture_vk_upload_data(
    context: *mut wined3d_context,
    src_bo_addr: *const wined3d_const_bo_address,
    src_format: *const wined3d_format,
    src_box: *const wined3d_box,
    mut src_row_pitch: core::ffi::c_uint,
    mut src_slice_pitch: core::ffi::c_uint,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: core::ffi::c_uint,
    dst_location: core::ffi::c_uint,
    mut dst_x: core::ffi::c_uint,
    mut dst_y: core::ffi::c_uint,
    dst_z: core::ffi::c_uint,
) {
    let mut aspect_mask: VkImageAspectFlags;

    if (*src_format).id as core::ffi::c_uint
        != (*(*dst_texture).resource.format).id as core::ffi::c_uint
    {
        return;
    }

    if dst_location != WINED3D_LOCATION_TEXTURE_RGB as core::ffi::c_uint {
        return;
    }

    if wined3d_resource_get_sample_count(&raw mut (*dst_texture).resource)
        > 1 as core::ffi::c_uint
    {
        return;
    }

    aspect_mask = vk_aspect_mask_from_format((*dst_texture).resource.format);
    if wined3d_popcount(aspect_mask as core::ffi::c_uint)
        > 1 as core::ffi::c_uint
    {
        return;
    }

    if ((*src_format).attrs & WINED3D_FORMAT_ATTR_PLANAR as core::ffi::c_uint) != 0 {
        let mut uv_bo_addr: wined3d_const_bo_address = *src_bo_addr;
        let mut uv_box: wined3d_box = *src_box;

        wined3d_texture_vk_upload_plane(
            context,
            VK_IMAGE_ASPECT_PLANE_0_BIT as VkImageAspectFlags,
            src_bo_addr,
            (*src_format).plane_formats[0 as usize],
            src_box,
            src_row_pitch,
            src_slice_pitch,
            dst_texture,
            dst_sub_resource_idx,
            dst_x,
            dst_y,
            dst_z,
        );

        uv_bo_addr = *src_bo_addr;
        uv_bo_addr.addr = uv_bo_addr.addr.offset(src_slice_pitch as isize);
        uv_box = *src_box;
        uv_box.left = (uv_box.left as core::ffi::c_uint).wrapping_div((*src_format).uv_width) as _;
        uv_box.right = (uv_box.right as core::ffi::c_uint).wrapping_div((*src_format).uv_width) as _;
        uv_box.top = (uv_box.top as core::ffi::c_uint).wrapping_div((*src_format).uv_height) as _;
        uv_box.bottom = (uv_box.bottom as core::ffi::c_uint).wrapping_div((*src_format).uv_height) as _;
        dst_x = dst_x.wrapping_div((*src_format).uv_width);
        dst_y = dst_y.wrapping_div((*src_format).uv_height);
        src_row_pitch = src_row_pitch
            .wrapping_mul(2 as core::ffi::c_uint)
            .wrapping_div((*src_format).uv_width);
        src_slice_pitch = src_slice_pitch
            .wrapping_mul(2 as core::ffi::c_uint)
            .wrapping_div((*src_format).uv_width)
            .wrapping_div((*src_format).uv_height);

        wined3d_texture_vk_upload_plane(
            context,
            VK_IMAGE_ASPECT_PLANE_1_BIT as VkImageAspectFlags,
            &raw mut uv_bo_addr,
            (*src_format).plane_formats[1 as usize],
            &raw mut uv_box,
            src_row_pitch,
            src_slice_pitch,
            dst_texture,
            dst_sub_resource_idx,
            dst_x,
            dst_y,
            dst_z,
        );
    } else {
        wined3d_texture_vk_upload_plane(
            context,
            aspect_mask,
            src_bo_addr,
            src_format,
            src_box,
            src_row_pitch,
            src_slice_pitch,
            dst_texture,
            dst_sub_resource_idx,
            dst_x,
            dst_y,
            dst_z,
        );
    }
}

unsafe extern "C" fn wined3d_texture_vk_download_plane(
    context: *mut wined3d_context,
    vk_aspect: VkImageAspectFlags,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: core::ffi::c_uint,
    src_box: *const wined3d_box,
    dst_bo_addr: *const wined3d_bo_address,
    plane_format: *const wined3d_format,
    dst_x: core::ffi::c_uint,
    dst_y: core::ffi::c_uint,
    dst_z: core::ffi::c_uint,
    mut dst_row_pitch: core::ffi::c_uint,
    mut dst_slice_pitch: core::ffi::c_uint,
) {
    let src_texture_vk: *mut wined3d_texture_vk = wined3d_texture_vk(src_texture);
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context);
    let mut src_level: core::ffi::c_uint = 0;
    let mut src_width: core::ffi::c_uint = 0;
    let mut src_height: core::ffi::c_uint = 0;
    let mut src_depth: core::ffi::c_uint = 0;
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut src_row_pitch: core::ffi::c_uint = 0;
    let mut src_slice_pitch: core::ffi::c_uint = 0;
    let mut staging_bo_addr: wined3d_bo_address = core::mem::zeroed();
    let mut bo_stage_flags: VkPipelineStageFlags = 0;
    let mut vk_info: *const wined3d_vk_info = core::ptr::null();
    let mut vk_command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut vk_barrier: VkBufferMemoryBarrier = core::mem::zeroed();
    let mut staging_bo: wined3d_bo_vk = core::mem::zeroed();
    let mut dst_bo: *mut wined3d_bo_vk = core::ptr::null_mut();
    let mut region: VkBufferImageCopy = core::mem::zeroed();
    let mut dst_offset: size_t = 0;
    let mut map_ptr: *mut core::ffi::c_void = core::ptr::null_mut();

    src_level = src_sub_resource_idx % (*src_texture).level_count;
    wined3d_texture_get_pitch(
        src_texture,
        src_level,
        &raw mut src_row_pitch,
        &raw mut src_slice_pitch,
    );
    if (*src_texture).resource.type_ == WINED3D_RTYPE_TEXTURE_1D {
        dst_row_pitch = 0;
        src_row_pitch = dst_row_pitch;
    }
    if (*src_texture).resource.type_ != WINED3D_RTYPE_TEXTURE_3D {
        dst_slice_pitch = 0;
        src_slice_pitch = dst_slice_pitch;
    }

    sub_resource = (*src_texture_vk)
        .t
        .sub_resources
        .add(src_sub_resource_idx as usize);
    vk_info = (*context_vk).vk_info;

    src_width = (*src_box).right.wrapping_sub((*src_box).left);
    src_height = (*src_box).bottom.wrapping_sub((*src_box).top);
    src_depth = (*src_box).back.wrapping_sub((*src_box).front);

    vk_command_buffer = wined3d_context_vk_get_command_buffer(context_vk);
    if vk_command_buffer.is_null() {
        ERR!(b"Failed to get command buffer.\n\0".as_ptr() as PCHAR);
        return;
    }

    wined3d_context_vk_end_current_render_pass(context_vk);

    if (*dst_bo_addr).buffer_object.is_null() {
        if wined3d_context_vk_create_bo(
            context_vk,
            (*sub_resource).size as VkDeviceSize,
            VK_BUFFER_USAGE_TRANSFER_DST_BIT,
            VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT,
            &raw mut staging_bo,
        ) == 0
        {
            ERR!(b"Failed to create staging bo.\n\0".as_ptr() as PCHAR);
            return;
        }

        dst_bo = &raw mut staging_bo;

        region.bufferRowLength = (src_row_pitch as UINT)
            .wrapping_div((*plane_format).block_byte_count)
            .wrapping_mul((*plane_format).block_width) as uint32_t;
        if src_row_pitch != 0 {
            region.bufferImageHeight = (src_slice_pitch as UINT)
                .wrapping_div(src_row_pitch as UINT)
                .wrapping_mul((*plane_format).block_height) as uint32_t;
        } else {
            region.bufferImageHeight = 1;
        }

        if (src_row_pitch as UINT).wrapping_rem((*plane_format).byte_count) != 0 {
            FIXME!(
                b"Row pitch %u is not a multiple of byte count %u.\n\0".as_ptr() as PCHAR,
                src_row_pitch,
                (*plane_format).byte_count,
            );
            return;
        }
        if src_row_pitch != 0 && src_slice_pitch.wrapping_rem(src_row_pitch) != 0 {
            FIXME!(
                b"Slice pitch %u is not a multiple of row pitch %u.\n\0".as_ptr() as PCHAR,
                src_slice_pitch,
                src_row_pitch,
            );
            return;
        }
    } else {
        dst_bo = wined3d_bo_vk((*dst_bo_addr).buffer_object);

        region.bufferRowLength = (dst_row_pitch as UINT)
            .wrapping_div((*plane_format).block_byte_count)
            .wrapping_mul((*plane_format).block_width) as uint32_t;
        if dst_row_pitch != 0 {
            region.bufferImageHeight = (dst_slice_pitch as UINT)
                .wrapping_div(dst_row_pitch as UINT)
                .wrapping_mul((*plane_format).block_height) as uint32_t;
        } else {
            region.bufferImageHeight = 1;
        }

        if (dst_row_pitch as UINT).wrapping_rem((*plane_format).byte_count) != 0 {
            FIXME!(
                b"Row pitch %u is not a multiple of byte count %u.\n\0".as_ptr() as PCHAR,
                dst_row_pitch,
                (*plane_format).byte_count,
            );
            return;
        }
        if dst_row_pitch != 0 && dst_slice_pitch.wrapping_rem(dst_row_pitch) != 0 {
            FIXME!(
                b"Slice pitch %u is not a multiple of row pitch %u.\n\0".as_ptr() as PCHAR,
                dst_slice_pitch,
                dst_row_pitch,
            );
            return;
        }

        vk_barrier.sType = VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER;
        vk_barrier.pNext = core::ptr::null();
        vk_barrier.srcAccessMask = vk_access_mask_from_buffer_usage((*dst_bo).usage);
        vk_barrier.dstAccessMask = VK_ACCESS_TRANSFER_WRITE_BIT;
        vk_barrier.srcQueueFamilyIndex = (VK_QUEUE_FAMILY_IGNORED) as u32;
        vk_barrier.dstQueueFamilyIndex = (VK_QUEUE_FAMILY_IGNORED) as u32;
        vk_barrier.buffer = (*dst_bo).vk_buffer;
        vk_barrier.offset = (*dst_bo)
            .b
            .buffer_offset
            .wrapping_add((*dst_bo_addr).addr as size_t) as VkDeviceSize;
        vk_barrier.size = (*sub_resource).size as VkDeviceSize;

        bo_stage_flags = vk_pipeline_stage_mask_from_buffer_usage((*dst_bo).usage);
        dst_offset = (*dst_bo_addr).addr as size_t;

        ((*vk_info).vk_ops.vkCmdPipelineBarrier.unwrap_unchecked())(
            vk_command_buffer,
            bo_stage_flags,
            VK_PIPELINE_STAGE_TRANSFER_BIT,
            0,
            0,
            core::ptr::null(),
            1,
            &raw mut vk_barrier,
            0,
            core::ptr::null(),
        );
    }

    vk_range.aspectMask = vk_aspect;
    vk_range.baseMipLevel = src_level as uint32_t;
    vk_range.levelCount = 1;
    vk_range.baseArrayLayer =
        src_sub_resource_idx.wrapping_div((*src_texture_vk).t.level_count) as uint32_t;
    vk_range.layerCount = 1;

    wined3d_context_vk_image_barrier(
        context_vk,
        vk_command_buffer,
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        vk_access_mask_from_bind_flags((*src_texture_vk).t.resource.bind_flags as uint32_t),
        VK_ACCESS_TRANSFER_READ_BIT,
        (*src_texture_vk).layout as VkImageLayout,
        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        (*src_texture_vk).image.vk_image,
        &raw mut vk_range,
    );

    region.bufferOffset = (*dst_bo).b.buffer_offset.wrapping_add(dst_offset) as VkDeviceSize;
    region.imageSubresource.aspectMask = vk_range.aspectMask;
    region.imageSubresource.mipLevel = vk_range.baseMipLevel;
    region.imageSubresource.baseArrayLayer = vk_range.baseArrayLayer;
    region.imageSubresource.layerCount = vk_range.layerCount;
    region.imageOffset.x = 0;
    region.imageOffset.y = 0;
    region.imageOffset.z = 0;
    region.imageExtent.width = src_width as uint32_t;
    region.imageExtent.height = src_height as uint32_t;
    region.imageExtent.depth = src_depth as uint32_t;

    ((*vk_info).vk_ops.vkCmdCopyImageToBuffer.unwrap_unchecked())(
        vk_command_buffer,
        (*src_texture_vk).image.vk_image,
        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        (*dst_bo).vk_buffer,
        1,
        &raw mut region,
    );

    wined3d_context_vk_image_barrier(
        context_vk,
        vk_command_buffer,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_ACCESS_TRANSFER_READ_BIT,
        vk_access_mask_from_bind_flags((*src_texture_vk).t.resource.bind_flags as uint32_t),
        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
        (*src_texture_vk).layout as VkImageLayout,
        (*src_texture_vk).image.vk_image,
        &raw mut vk_range,
    );

    wined3d_context_vk_reference_texture(context_vk, src_texture_vk);
    wined3d_context_vk_reference_bo(context_vk, dst_bo);

    if dst_bo == &raw mut staging_bo {
        wined3d_context_vk_submit_command_buffer(
            context_vk,
            0,
            core::ptr::null(),
            core::ptr::null(),
            0,
            core::ptr::null(),
        );
        wined3d_context_vk_wait_command_buffer(context_vk, (*src_texture_vk).image.command_buffer_id);

        staging_bo_addr.buffer_object = &raw mut staging_bo.b;
        staging_bo_addr.addr = core::ptr::null_mut();
        map_ptr = wined3d_context_map_bo_address(
            context,
            &raw mut staging_bo_addr,
            (*sub_resource).size as size_t,
            WINED3D_MAP_READ,
        );
        if map_ptr.is_null() {
            ERR!(b"Failed to map staging bo.\n\0".as_ptr() as PCHAR);
            wined3d_context_vk_destroy_bo(context_vk, &raw mut staging_bo);
            return;
        }

        wined3d_format_copy_data(
            plane_format,
            (map_ptr).cast_const().cast(),
            src_row_pitch,
            src_slice_pitch,
            (*dst_bo_addr).addr,
            dst_row_pitch,
            dst_slice_pitch,
            (*src_box).right.wrapping_sub((*src_box).left),
            (*src_box).bottom.wrapping_sub((*src_box).top),
            (*src_box).back.wrapping_sub((*src_box).front),
        );

        wined3d_context_unmap_bo_address(
            context,
            &raw mut staging_bo_addr,
            0,
            core::ptr::null(),
        );
        wined3d_context_vk_destroy_bo(context_vk, &raw mut staging_bo);
    } else {
        vk_barrier.dstAccessMask = vk_barrier.srcAccessMask;
        vk_barrier.srcAccessMask = VK_ACCESS_TRANSFER_WRITE_BIT;

        if (*dst_bo).host_synced {
            vk_barrier.dstAccessMask |= VK_ACCESS_HOST_READ_BIT;
            bo_stage_flags |= VK_PIPELINE_STAGE_HOST_BIT;
        }

        ((*vk_info).vk_ops.vkCmdPipelineBarrier.unwrap_unchecked())(
            vk_command_buffer,
            VK_PIPELINE_STAGE_TRANSFER_BIT,
            bo_stage_flags,
            0,
            0,
            core::ptr::null(),
            1,
            &raw mut vk_barrier,
            0,
            core::ptr::null(),
        );
        wined3d_context_vk_submit_command_buffer(
            context_vk,
            0,
            core::ptr::null(),
            core::ptr::null(),
            0,
            core::ptr::null(),
        );
    }
}

pub unsafe extern "C" fn wined3d_texture_vk_download_data(
    context: *mut wined3d_context,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: core::ffi::c_uint,
    src_location: core::ffi::c_uint,
    src_box: *const wined3d_box,
    dst_bo_addr: *const wined3d_bo_address,
    dst_format: *const wined3d_format,
    mut dst_x: core::ffi::c_uint,
    mut dst_y: core::ffi::c_uint,
    mut dst_z: core::ffi::c_uint,
    mut dst_row_pitch: core::ffi::c_uint,
    mut dst_slice_pitch: core::ffi::c_uint,
) {
    let mut src_level: core::ffi::c_uint;
    let mut src_width: core::ffi::c_uint;
    let mut src_height: core::ffi::c_uint;
    let mut src_depth: core::ffi::c_uint;
    let mut aspect_mask: VkImageAspectFlags;

    if src_location != WINED3D_LOCATION_TEXTURE_RGB {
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

    if (*dst_format).id != (*(*src_texture).resource.format).id {
        return;
    }

    if dst_x != 0 || dst_y != 0 || dst_z != 0 {
        return;
    }

    if wined3d_resource_get_sample_count(core::ptr::addr_of_mut!((*src_texture).resource)) > 1 {
        return;
    }

    aspect_mask = vk_aspect_mask_from_format((*src_texture).resource.format);
    if wined3d_popcount(aspect_mask as core::ffi::c_uint) > 1 {
        return;
    }

    if (*dst_format).attrs & WINED3D_FORMAT_ATTR_PLANAR != 0 {
        let mut uv_bo_addr: wined3d_bo_address = *dst_bo_addr;
        let mut uv_box: wined3d_box = *src_box;

        wined3d_texture_vk_download_plane(
            context,
            VK_IMAGE_ASPECT_PLANE_0_BIT,
            src_texture,
            src_sub_resource_idx,
            src_box,
            dst_bo_addr,
            (*dst_format).plane_formats[0 as usize],
            dst_x,
            dst_y,
            dst_z,
            dst_row_pitch,
            dst_slice_pitch,
        );

        uv_bo_addr = *dst_bo_addr;
        uv_bo_addr.addr = uv_bo_addr.addr.offset(dst_slice_pitch as isize);
        uv_box = *src_box;
        uv_box.left /= (*dst_format).uv_width;
        uv_box.right /= (*dst_format).uv_width;
        uv_box.top /= (*dst_format).uv_height;
        uv_box.bottom /= (*dst_format).uv_height;
        dst_x /= (*dst_format).uv_width;
        dst_y /= (*dst_format).uv_height;
        dst_row_pitch = dst_row_pitch.wrapping_mul(2) / (*dst_format).uv_width;
        dst_slice_pitch = dst_slice_pitch.wrapping_mul(2)
            / (*dst_format).uv_width
            / (*dst_format).uv_height;

        wined3d_texture_vk_download_plane(
            context,
            VK_IMAGE_ASPECT_PLANE_1_BIT,
            src_texture,
            src_sub_resource_idx,
            core::ptr::addr_of_mut!(uv_box),
            core::ptr::addr_of_mut!(uv_bo_addr),
            (*dst_format).plane_formats[1 as usize],
            dst_x,
            dst_y,
            dst_z,
            dst_row_pitch,
            dst_slice_pitch,
        );
    } else {
        wined3d_texture_vk_download_plane(
            context,
            aspect_mask,
            src_texture,
            src_sub_resource_idx,
            src_box,
            dst_bo_addr,
            dst_format,
            dst_x,
            dst_y,
            dst_z,
            dst_row_pitch,
            dst_slice_pitch,
        );
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_vk_prepare_texture(texture_vk: *mut wined3d_texture_vk, context_vk: *mut wined3d_context_vk) -> BOOL {
    let mut format_vk: *const wined3d_format_vk = core::ptr::null();
    let mut resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut vk_command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut vk_usage: VkImageUsageFlags = 0;
    let mut vk_image_type: VkImageType = VK_IMAGE_TYPE_1D;
    let mut desc: VkImageCreateInfo = core::mem::zeroed();
    let mut flags: core::ffi::c_uint = 0;

    if (*texture_vk).t.flags & WINED3D_TEXTURE_RGB_ALLOCATED != 0 {
        return (TRUE) as BOOL;
    }

    vk_command_buffer = wined3d_context_vk_get_command_buffer(context_vk);
    if vk_command_buffer.is_null() {
        ERR!(b"Failed to get command buffer.\n\0".as_ptr() as *const core::ffi::c_char);
        return (FALSE) as BOOL;
    }

    resource = core::ptr::addr_of_mut!((*texture_vk).t.resource);
    format_vk = wined3d_format_vk((*resource).format);

    if wined3d_format_is_typeless(core::ptr::addr_of!((*format_vk).f)) != 0
        || !(*texture_vk).t.swapchain.is_null()
        || ((*texture_vk).t.resource.bind_flags & WINED3D_BIND_UNORDERED_ACCESS) != 0
        || ((*format_vk).f.attrs & WINED3D_FORMAT_ATTR_PLANAR) != 0
    {
        flags |= VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT;
    }

    match (*resource).type_ as core::ffi::c_uint {
        WINED3D_RTYPE_TEXTURE_1D => {
            vk_image_type = VK_IMAGE_TYPE_1D;
        }
        WINED3D_RTYPE_TEXTURE_2D => {
            vk_image_type = VK_IMAGE_TYPE_2D;
            if (*texture_vk).t.layer_count >= 6
                && (*resource).width == (*resource).height
            {
                flags |= VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT;
            }
        }
        WINED3D_RTYPE_TEXTURE_3D => {
            vk_image_type = VK_IMAGE_TYPE_3D;
            if (*resource).bind_flags & (WINED3D_BIND_RENDER_TARGET | WINED3D_BIND_UNORDERED_ACCESS) != 0 {
                flags |= VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT;
            }
        }
        _ => {
            ERR!(
                b"Invalid resource type %s.\n\0".as_ptr() as *const core::ffi::c_char,
                debug_d3dresourcetype((*resource).type_),
            );
            vk_image_type = VK_IMAGE_TYPE_2D;
        }
    }

    vk_usage = VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT;
    if (*resource).bind_flags & WINED3D_BIND_SHADER_RESOURCE != 0 {
        vk_usage |= VK_IMAGE_USAGE_SAMPLED_BIT;
    }
    if (*resource).bind_flags & WINED3D_BIND_RENDER_TARGET != 0 {
        vk_usage |= VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
    }
    if (*resource).bind_flags & WINED3D_BIND_DEPTH_STENCIL != 0 {
        vk_usage |= VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT;
    }
    if (*resource).bind_flags & WINED3D_BIND_UNORDERED_ACCESS != 0 {
        vk_usage |= VK_IMAGE_USAGE_STORAGE_BIT;
    }

    if (*resource).bind_flags & WINED3D_BIND_UNORDERED_ACCESS != 0 {
        (*texture_vk).layout = VK_IMAGE_LAYOUT_GENERAL;
    } else if (*resource).bind_flags & WINED3D_BIND_RENDER_TARGET != 0 {
        (*texture_vk).layout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
    } else if (*resource).bind_flags & WINED3D_BIND_DEPTH_STENCIL != 0 {
        (*texture_vk).layout = VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
    } else if (*resource).bind_flags & WINED3D_BIND_SHADER_RESOURCE != 0 {
        (*texture_vk).layout = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    } else if (*resource).bind_flags & WINED3D_BIND_DECODER_OUTPUT != 0 {
        (*texture_vk).layout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
    } else {
        FIXME!(
            b"unexpected bind flags %s, using VK_IMAGE_LAYOUT_GENERAL\n\0".as_ptr()
                as *const core::ffi::c_char,
            wined3d_debug_bind_flags((*resource).bind_flags as uint32_t),
        );
        (*texture_vk).layout = VK_IMAGE_LAYOUT_GENERAL;
    }

    wined3d_init_vk_image_info(
        core::ptr::addr_of_mut!(desc),
        vk_image_type,
        vk_usage,
        (*format_vk).vk_format,
        (*resource).width as core::ffi::c_uint,
        (*resource).height as core::ffi::c_uint,
        (*resource).depth as core::ffi::c_uint,
    );
    desc.flags = flags as VkImageCreateFlags;
    desc.samples = max!(
        1,
        wined3d_resource_get_sample_count(resource),
    ) as VkSampleCountFlagBits;
    desc.mipLevels = (*texture_vk).t.level_count as uint32_t;
    desc.arrayLayers = (*texture_vk).t.layer_count as uint32_t;
    if wined3d_context_vk_create_image(
        context_vk,
        core::ptr::addr_of_mut!(desc),
        core::ptr::addr_of_mut!((*texture_vk).image),
    ) == false
    {
        return (FALSE) as BOOL;
    }

    (*texture_vk).image_generation = (*texture_vk).image_generation.wrapping_add(1);

    (*texture_vk).bind_mask = (*resource).bind_flags as uint32_t;

    vk_range.aspectMask = vk_aspect_mask_from_format(core::ptr::addr_of!((*format_vk).f));
    vk_range.baseMipLevel = 0;
    vk_range.levelCount = (VK_REMAINING_MIP_LEVELS) as u32;
    vk_range.baseArrayLayer = 0;
    vk_range.layerCount = (VK_REMAINING_ARRAY_LAYERS) as u32;

    wined3d_context_vk_reference_texture(context_vk, texture_vk);
    wined3d_context_vk_image_barrier(
        context_vk,
        vk_command_buffer,
        VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
        VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
        0,
        0,
        VK_IMAGE_LAYOUT_UNDEFINED,
        (*texture_vk).layout,
        (*texture_vk).image.vk_image,
        core::ptr::addr_of_mut!(vk_range),
    );

    (*texture_vk).t.flags |= WINED3D_TEXTURE_RGB_ALLOCATED;

    TRACE!(
        b"Created image 0x%s, memory 0x%s for texture %p.\n\0".as_ptr()
            as *const core::ffi::c_char,
        wine_dbgstr_longlong((*texture_vk).image.vk_image as ULONGLONG),
        wine_dbgstr_longlong((*texture_vk).image.vk_memory as ULONGLONG),
        texture_vk,
    );

    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_vk_make_generic(
    texture_vk: *mut wined3d_texture_vk,
    context_vk: *mut wined3d_context_vk,
) {
    let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();

    if (*texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
        return;
    }

    vk_range.aspectMask = vk_aspect_mask_from_format((*texture_vk).t.resource.format);
    vk_range.baseMipLevel = 0;
    vk_range.levelCount = (VK_REMAINING_MIP_LEVELS) as u32;
    vk_range.baseArrayLayer = 0;
    vk_range.layerCount = (VK_REMAINING_ARRAY_LAYERS) as u32;

    wined3d_context_vk_image_barrier(
        context_vk,
        wined3d_context_vk_get_command_buffer(context_vk),
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
        0,
        0,
        (*texture_vk).layout,
        VK_IMAGE_LAYOUT_GENERAL,
        (*texture_vk).image.vk_image,
        &mut vk_range,
    );

    (*texture_vk).layout = VK_IMAGE_LAYOUT_GENERAL;
    (*texture_vk).default_image_info.imageLayout = VK_IMAGE_LAYOUT_GENERAL;
}

unsafe extern "C" fn vk_blitter_clear_rendertargets(
    context_vk: *mut wined3d_context_vk,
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
    let mut i: ::core::ffi::c_uint = 0;
    let mut attachment_count: ::core::ffi::c_uint = 0;
    let mut immediate_rt_count: ::core::ffi::c_uint = 0;
    let mut delay_count: ::core::ffi::c_uint = 0;
    let mut clear_values: [VkClearValue; (WINED3D_MAX_RENDER_TARGETS + 1) as _] =
        core::mem::zeroed();
    let mut views: [VkImageView; (WINED3D_MAX_RENDER_TARGETS + 1) as _] =
        core::mem::zeroed();
    let mut rtv_vk: *mut wined3d_rendertarget_view_vk = core::ptr::null_mut();
    let mut view: *mut wined3d_rendertarget_view = core::ptr::null_mut();
    let mut vk_info: *const wined3d_vk_info = core::ptr::null();
    let mut immediate_fb: wined3d_fb_state = core::mem::zeroed();
    let mut device_vk: *mut wined3d_device_vk = core::ptr::null_mut();
    let mut vk_command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut begin_desc: VkRenderPassBeginInfo = core::mem::zeroed();
    let mut fb_desc: VkFramebufferCreateInfo = core::mem::zeroed();
    let mut vk_framebuffer: VkFramebuffer = 0;
    let mut vk_render_pass: VkRenderPass = 0;
    let mut depth_stencil: bool = false;
    let mut layer_count: ::core::ffi::c_uint = 1;
    let mut c: *mut VkClearColorValue = core::ptr::null_mut();
    let mut vr: VkResult = core::mem::zeroed();
    let mut r: RECT = core::mem::zeroed();
    let mut framebuffer_rect: RECT = *draw_rect;

    device_vk = wined3d_device_vk((*context_vk).c.device);
    vk_info = (*context_vk).vk_info;

    if (flags & WINED3DCLEAR_TARGET) == 0 {
        rt_count = 0;
    }

    while i < rt_count {
        let mut texture: *mut wined3d_texture = core::ptr::null_mut();
        let mut view_dependent: bool;

        'body: {
            view = (*fb).render_targets[i as usize];
            if view.is_null() {
                break 'body;
            }
            texture = texture_from_resource((*view).resource);

            /* Don't delay typeless clears because the data written into the resource depends on the
             * view format. Except all-zero clears, those should result in zeros in either case. The
             * same applies to swapchain backbuffers as they may have views with an RGB/sRGB mismatch.
             *
             * We could store the clear format along with the clear value, but then we'd have to
             * create a matching RTV at draw time, which would need its own render pass, thus mooting
             * the point of the delayed clear. (Unless we are lucky enough that the application
             * draws with the same RTV as it clears.) */
            view_dependent = wined3d_format_is_typeless((*texture).resource.format) != 0
                || !(*texture).swapchain.is_null();

            if wined3d_rendertarget_view_is_full_clear(view, draw_rect, clear_rects) != false
                && (!view_dependent
                    || ((*colour).r == 0.0
                        && (*colour).g == 0.0
                        && (*colour).b == 0.0
                        && (*colour).a == 0.0))
            {
                wined3d_rendertarget_view_validate_location(view, WINED3D_LOCATION_CLEARED);
                wined3d_rendertarget_view_invalidate_location(view, !WINED3D_LOCATION_CLEARED);
                (*(*texture).sub_resources.offset((*view).sub_resource_idx as isize))
                    .clear_value
                    .colour = *colour;
                delay_count = delay_count.wrapping_add(1);
                break 'body;
            } else {
                wined3d_rendertarget_view_load_location(
                    view,
                    core::ptr::addr_of_mut!((*context_vk).c),
                    ((*(*view).resource).draw_binding) as uint32_t,
                );
            }
            wined3d_rendertarget_view_validate_location(view, ((*(*view).resource).draw_binding) as uint32_t);
            wined3d_rendertarget_view_invalidate_location(view, (!(*(*view).resource).draw_binding) as _);

            immediate_fb.render_targets[immediate_rt_count as usize] = view;
            immediate_rt_count = immediate_rt_count.wrapping_add(1);
            rtv_vk = wined3d_rendertarget_view_vk(view);
            views[attachment_count as usize] =
                wined3d_rendertarget_view_vk_get_image_view(rtv_vk, context_vk);
            wined3d_rendertarget_view_vk_barrier(rtv_vk, context_vk, WINED3D_BIND_RENDER_TARGET);

            c = core::ptr::addr_of_mut!(clear_values[attachment_count as usize].color);
            wined3d_format_colour_to_vk((*view).format, colour, c);

            if (*view).layer_count > layer_count {
                layer_count = (*view).layer_count;
            }
            framebuffer_rect.right = min!(framebuffer_rect.right, (*view).width as LONG);
            framebuffer_rect.bottom = min!(framebuffer_rect.bottom, (*view).height as LONG);

            attachment_count = attachment_count.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }

    if attachment_count == 0 {
        flags &= !WINED3DCLEAR_TARGET;
    }

    if (flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL)) != 0 && {
        view = (*fb).depth_stencil;
        !view.is_null()
    } {
        let mut rt_sample_count: ::core::ffi::c_uint = 0;
        let mut ds_sample_count: ::core::ffi::c_uint;
        let mut full_flags: DWORD = 0;

        /* Vulkan can clear only depth or stencil, but at the moment we can't put the depth and
         * stencil parts in separate locations. It isn't easy to do either, as such a half-cleared
         * texture would need to be handled not just as a DS target but also when used as a shader
         * resource or accessed on sysmem. */
        if (*(*view).format).depth_size != 0 {
            full_flags = WINED3DCLEAR_ZBUFFER;
        }
        if (*(*view).format).stencil_size != 0 {
            full_flags |= WINED3DCLEAR_STENCIL;
        }

        if rt_count != 0 && !(*fb).render_targets[0 as usize].is_null() {
            rt_sample_count = max!(
                1,
                wined3d_resource_get_sample_count(
                    (*(*fb).render_targets[0 as usize]).resource,
                ),
            );
        }
        ds_sample_count = max!(1, wined3d_resource_get_sample_count((*view).resource));

        if rt_sample_count != 0 && rt_sample_count != ds_sample_count {
            WARN!(
                "Colour buffers have %u samples, depth stencil has %u samples, disabling ds buffer.\n",
                rt_sample_count,
                ds_sample_count,
            );
            flags &= !(WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL);
        } else if wined3d_rendertarget_view_is_full_clear(view, draw_rect, clear_rects) == false
            || (flags & full_flags) != full_flags
            || (wined3d_format_is_typeless((*(*view).resource).format) != 0
                && (depth != 0.0 || stencil != 0))
        {
            wined3d_rendertarget_view_load_location(
                view,
                core::ptr::addr_of_mut!((*context_vk).c),
                ((*(*view).resource).draw_binding) as uint32_t,
            );
            wined3d_rendertarget_view_validate_location(view, ((*(*view).resource).draw_binding) as uint32_t);
            wined3d_rendertarget_view_invalidate_location(view, (!(*(*view).resource).draw_binding) as _);

            immediate_fb.depth_stencil = view;
            rtv_vk = wined3d_rendertarget_view_vk(view);
            views[attachment_count as usize] =
                wined3d_rendertarget_view_vk_get_image_view(rtv_vk, context_vk);
            wined3d_rendertarget_view_vk_barrier(rtv_vk, context_vk, WINED3D_BIND_DEPTH_STENCIL);

            clear_values[attachment_count as usize].depthStencil.depth = depth;
            clear_values[attachment_count as usize].depthStencil.stencil = stencil;

            if (*view).layer_count > layer_count {
                layer_count = (*view).layer_count;
            }
            framebuffer_rect.right = min!(framebuffer_rect.right, (*view).width as LONG);
            framebuffer_rect.bottom = min!(framebuffer_rect.bottom, (*view).height as LONG);

            depth_stencil = true;
            attachment_count = attachment_count.wrapping_add(1);
        } else {
            let texture_0: *mut wined3d_texture = texture_from_resource((*view).resource);
            (*(*texture_0).sub_resources.offset((*view).sub_resource_idx as isize))
                .clear_value
                .__bindgen_anon_1
                .depth = depth;
            (*(*texture_0).sub_resources.offset((*view).sub_resource_idx as isize))
                .clear_value
                .__bindgen_anon_1
                .stencil = stencil;
            wined3d_rendertarget_view_validate_location(view, WINED3D_LOCATION_CLEARED);
            wined3d_rendertarget_view_invalidate_location(view, !WINED3D_LOCATION_CLEARED);
            flags &= !(WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL);
            delay_count = delay_count.wrapping_add(1);
        }
    }

    if attachment_count == 0 {
        TRACE!("The clear has been delayed until draw time.\n");
        return;
    }

    if delay_count != 0 {
        WINE_TRACE_!(__wine_dbch_d3d_perf,
            "Partial clear: %u immediate, %u delayed.\n",
            attachment_count,
            delay_count,
        );
    }

    vk_render_pass = wined3d_context_vk_get_render_pass(
        context_vk,
        core::ptr::addr_of_mut!(immediate_fb),
        immediate_rt_count,
        (flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL)) != 0,
        flags,
    );
    if vk_render_pass == 0 {
        ERR!("Failed to get render pass.\n");
        return;
    }

    vk_command_buffer = wined3d_context_vk_get_command_buffer(context_vk);
    if vk_command_buffer.is_null() {
        ERR!("Failed to get command buffer.\n");
        return;
    }

    fb_desc.sType = VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO;
    fb_desc.pNext = core::ptr::null();
    fb_desc.flags = 0;
    fb_desc.renderPass = vk_render_pass;
    fb_desc.attachmentCount = attachment_count as uint32_t;
    fb_desc.pAttachments = views.as_mut_ptr();
    fb_desc.width = framebuffer_rect.right as uint32_t;
    fb_desc.height = framebuffer_rect.bottom as uint32_t;
    fb_desc.layers = layer_count as uint32_t;
    vr = ((*vk_info).vk_ops.vkCreateFramebuffer.unwrap_unchecked())(
        (*device_vk).vk_device,
        core::ptr::addr_of_mut!(fb_desc),
        core::ptr::null(),
        core::ptr::addr_of_mut!(vk_framebuffer),
    );
    if (vr as ::core::ffi::c_int) < 0 {
        ERR!("Failed to create Vulkan framebuffer, vr %s.\n", wined3d_debug_vkresult(vr));
        return;
    }

    begin_desc.sType = VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO;
    begin_desc.pNext = core::ptr::null();
    begin_desc.renderPass = vk_render_pass;
    begin_desc.framebuffer = vk_framebuffer;
    begin_desc.clearValueCount = attachment_count as uint32_t;
    begin_desc.pClearValues = clear_values.as_mut_ptr();

    wined3d_context_vk_end_current_render_pass(context_vk);

    i = 0;
    while i < rect_count {
        'body: {
            r.left = max!((*clear_rects.offset(i as isize)).left, (*draw_rect).left);
            r.top = max!((*clear_rects.offset(i as isize)).top, (*draw_rect).top);
            r.right = min!((*clear_rects.offset(i as isize)).right, framebuffer_rect.right);
            r.bottom = min!((*clear_rects.offset(i as isize)).bottom, framebuffer_rect.bottom);

            if r.left >= r.right || r.top >= r.bottom {
                break 'body;
            }

            begin_desc.renderArea.offset.x = r.left as int32_t;
            begin_desc.renderArea.offset.y = r.top as int32_t;
            begin_desc.renderArea.extent.width = (r.right - r.left) as uint32_t;
            begin_desc.renderArea.extent.height = (r.bottom - r.top) as uint32_t;
            ((*vk_info).vk_ops.vkCmdBeginRenderPass.unwrap_unchecked())(
                vk_command_buffer,
                core::ptr::addr_of_mut!(begin_desc),
                VK_SUBPASS_CONTENTS_INLINE,
            );
            ((*vk_info).vk_ops.vkCmdEndRenderPass.unwrap_unchecked())(vk_command_buffer);
        }
        i = i.wrapping_add(1);
    }

    wined3d_context_vk_destroy_vk_framebuffer(
        context_vk,
        vk_framebuffer,
        (*context_vk).current_command_buffer.id,
    );

    i = 0;
    while i < immediate_rt_count {
        wined3d_context_vk_reference_rendertarget_view(
            context_vk,
            wined3d_rendertarget_view_vk(immediate_fb.render_targets[i as usize]),
        );
        i = i.wrapping_add(1);
    }

    if depth_stencil {
        wined3d_context_vk_reference_rendertarget_view(
            context_vk,
            wined3d_rendertarget_view_vk(immediate_fb.depth_stencil),
        );
    }
}

pub unsafe extern "C" fn vk_blitter_clear(
    blitter: *mut wined3d_blitter,
    device: *mut wined3d_device,
    mut rt_count: ::core::ffi::c_uint,
    fb: *const wined3d_fb_state,
    mut rect_count: ::core::ffi::c_uint,
    mut clear_rects: *const RECT,
    draw_rect: *const RECT,
    mut flags: uint32_t,
    colour: *const wined3d_color,
    depth: ::core::ffi::c_float,
    stencil: ::core::ffi::c_uint,
) {
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk(device);
    let mut view: *mut wined3d_rendertarget_view = core::ptr::null_mut();
    let mut previous: *mut wined3d_rendertarget_view = core::ptr::null_mut();
    let mut context_vk: *mut wined3d_context_vk = core::ptr::null_mut();
    let mut have_identical_size: bool = true;
    let mut tmp_fb: wined3d_fb_state = core::mem::zeroed();
    let mut next_rt_count: ::core::ffi::c_uint = 0;
    let mut next: *mut wined3d_blitter;
    let mut next_flags: uint32_t = 0;
    let mut i: ::core::ffi::c_uint;

    if rect_count == 0 {
        rect_count = 1;
        clear_rects = draw_rect;
    }

    if (flags & WINED3DCLEAR_TARGET) != 0 {
        i = 0;
        while i < rt_count {
            view = (*fb).render_targets[i as usize];
            if view.is_null() {
                i = i.wrapping_add(1);
                continue;
            }
            if wined3d_rendertarget_view_use_cpu_clear(view) != false {
                next_flags |= WINED3DCLEAR_TARGET;
                flags &= !WINED3DCLEAR_TARGET;
                next_rt_count = rt_count;
                rt_count = 0;
                break;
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
        && wined3d_rendertarget_view_use_cpu_clear(view) != false
    {
        next_flags |= flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL);
        flags &= !(WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL);
    }

    if flags != 0 {
        context_vk = wined3d_context_vk(context_acquire(
            core::ptr::addr_of_mut!((*device_vk).d),
            core::ptr::null_mut(),
            0,
        ));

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
            vk_blitter_clear_rendertargets(
                context_vk,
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
                if view.is_null() {
                    i = i.wrapping_add(1);
                    continue;
                }
                tmp_fb.render_targets[0 as usize] = view;
                tmp_fb.depth_stencil = core::ptr::null_mut();
                vk_blitter_clear_rendertargets(
                    context_vk,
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
                i = i.wrapping_add(1);
            }
            if (flags & (WINED3DCLEAR_ZBUFFER | WINED3DCLEAR_STENCIL)) != 0 {
                tmp_fb.render_targets[0 as usize] = core::ptr::null_mut();
                tmp_fb.depth_stencil = (*fb).depth_stencil;
                vk_blitter_clear_rendertargets(
                    context_vk,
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

        context_release(core::ptr::addr_of_mut!((*context_vk).c));
    }

    if next_flags == 0 {
        return;
    }

    next = (*blitter).next;
    if next.is_null() {
        ERR!("No blitter to handle clear.\n");
        return;
    }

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
        next_flags,
        colour,
        depth,
        stencil,
    );
}

unsafe extern "C" fn vk_blitter_conversion_supported(
    op: wined3d_blit_op,
    src_format: *const wined3d_format,
    dst_format: *const wined3d_format,
    resolve_format: *const wined3d_format,
) -> bool {
    if op == WINED3D_BLIT_OP_RAW_BLIT {
        return true;
    }

    if ((wined3d_format_is_typeless(src_format)) != 0) || ((wined3d_format_is_typeless(dst_format)) != 0) {
        return true;
    }

    if !resolve_format.is_null() {
        return true;
    }

    if ((*src_format).attrs | (*dst_format).attrs) & WINED3D_FORMAT_ATTR_INTEGER == 0 {
        return true;
    }

    if ((*src_format).attrs & WINED3D_FORMAT_ATTR_UNSIGNED) == ((*dst_format).attrs & WINED3D_FORMAT_ATTR_UNSIGNED) {
        return true;
    }

    false
}

unsafe extern "C" fn vk_blitter_blit_supported(
    op: wined3d_blit_op,
    context: *const wined3d_context,
    src_resource: *const wined3d_resource,
    src_rect: *const RECT,
    dst_resource: *const wined3d_resource,
    dst_rect: *const RECT,
    resolve_format: *const wined3d_format,
) -> bool {
    let src_format: *const wined3d_format = (*src_resource).format;
    let dst_format: *const wined3d_format = (*dst_resource).format;

    if (*dst_resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0 {
        WINE_TRACE!("Destination resource does not have GPU access.\n");
        return false;
    }

    if (*src_resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0 {
        WINE_TRACE!("Source resource does not have GPU access.\n");
        return false;
    }

    if (*dst_format).id != (*src_format).id {
        if is_identity_fixup((*dst_format).color_fixup) == 0 {
            WINE_TRACE!("Destination fixups are not supported.\n");
            return false;
        }

        if is_identity_fixup((*src_format).color_fixup) == 0 {
            WINE_TRACE!("Source fixups are not supported.\n");
            return false;
        }

        if (*wined3d_format_vk(src_format)).vk_format
            != (*wined3d_format_vk(dst_format)).vk_format
            && !vk_blitter_conversion_supported(op, src_format, dst_format, resolve_format)
        {
            WINE_TRACE!("Format conversion not supported.\n");
            return false;
        }

        if ((*src_format).attrs | (*dst_format).attrs) & WINED3D_FORMAT_ATTR_PLANAR != 0 {
            WINE_TRACE!("Planar format conversion is not supported.\n");
            return false;
        }
    }

    if wined3d_resource_get_sample_count(dst_resource) > 1 {
        WINE_TRACE!("Multi-sample destination resource not supported.\n");
        return false;
    }

    if op == WINED3D_BLIT_OP_RAW_BLIT {
        return true;
    }

    if op != WINED3D_BLIT_OP_COLOR_BLIT {
        WINE_TRACE!("Unsupported blit operation %#x.\n", op as ::core::ffi::c_uint);
        return false;
    }

    return true;
}

unsafe extern "C" fn use_raw_blit(op: wined3d_blit_op, src_format: VkFormat, dst_format: VkFormat, src_rect: *const RECT, dst_rect: *const RECT) -> bool {
    if op as ::core::ffi::c_uint == WINED3D_BLIT_OP_RAW_BLIT as ::core::ffi::c_uint {
        return true;
    }

    src_format as ::core::ffi::c_uint == dst_format as ::core::ffi::c_uint
        && (*src_rect).right - (*src_rect).left == (*dst_rect).right - (*dst_rect).left
        && (*src_rect).bottom - (*src_rect).top == (*dst_rect).bottom - (*dst_rect).top
}

pub unsafe extern "C" fn vk_blitter_blit(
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
    let mut src_format_vk = wined3d_format_vk((*src_texture).resource.format);
    let mut dst_format_vk = wined3d_format_vk((*dst_texture).resource.format);
    let mut src_texture_vk = wined3d_texture_vk(src_texture);
    let mut dst_texture_vk = wined3d_texture_vk(dst_texture);
    let mut context_vk = wined3d_context_vk(context);
    let mut vk_info = (*context_vk).vk_info;
    let mut vk_src_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut vk_dst_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut src_layout: VkImageLayout = core::mem::zeroed();
    let mut dst_layout: VkImageLayout = core::mem::zeroed();
    let mut vk_command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut next: *mut wined3d_blitter = core::ptr::null_mut();
    let mut src_sample_count: core::ffi::c_uint = 0;
    let mut resolve = false;

    'next: {
        if !vk_blitter_blit_supported(
            op,
            context,
            core::ptr::addr_of!((*src_texture).resource),
            src_rect,
            core::ptr::addr_of!((*dst_texture).resource),
            dst_rect,
            resolve_format,
        ) {
            break 'next;
        }

        'barrier_next: {
            src_sample_count = wined3d_resource_get_sample_count(core::ptr::addr_of_mut!((*src_texture_vk).t.resource));
            if src_sample_count > 1 {
                resolve = true;
            }

            vk_src_range.aspectMask = vk_aspect_mask_from_format((*src_texture_vk).t.resource.format);
            vk_src_range.baseMipLevel = src_sub_resource_idx % (*src_texture).level_count;
            vk_src_range.levelCount = 1;
            vk_src_range.baseArrayLayer = src_sub_resource_idx / (*src_texture).level_count;
            vk_src_range.layerCount = 1;

            vk_dst_range.aspectMask = vk_aspect_mask_from_format((*dst_texture_vk).t.resource.format);
            vk_dst_range.baseMipLevel = dst_sub_resource_idx % (*dst_texture).level_count;
            vk_dst_range.levelCount = 1;
            vk_dst_range.baseArrayLayer = dst_sub_resource_idx / (*dst_texture).level_count;
            vk_dst_range.layerCount = 1;

            if wined3d_texture_load_location(src_texture, src_sub_resource_idx, context, WINED3D_LOCATION_TEXTURE_RGB) == 0 {
                ERR!(b"Failed to load the source sub-resource.\n\0".as_ptr() as PCHAR);
            }

            if wined3d_texture_is_full_rect(dst_texture, vk_dst_range.baseMipLevel, dst_rect) {
                if wined3d_texture_prepare_location(dst_texture, dst_sub_resource_idx, context, WINED3D_LOCATION_TEXTURE_RGB) == 0 {
                    ERR!(b"Failed to prepare the destination sub-resource.\n\0".as_ptr() as PCHAR);
                    break 'next;
                }
            } else {
                if wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, WINED3D_LOCATION_TEXTURE_RGB) == 0 {
                    ERR!(b"Failed to load the destination sub-resource.\n\0".as_ptr() as PCHAR);
                    break 'next;
                }
            }

            vk_command_buffer = wined3d_context_vk_get_command_buffer(context_vk);
            if vk_command_buffer.is_null() {
                ERR!(b"Failed to get command buffer.\n\0".as_ptr() as PCHAR);
                break 'next;
            }

            if (*src_texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
                src_layout = VK_IMAGE_LAYOUT_GENERAL;
            } else {
                src_layout = VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;
            }

            if (*dst_texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
                dst_layout = VK_IMAGE_LAYOUT_GENERAL;
            } else {
                dst_layout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
            }

            wined3d_context_vk_image_barrier(
                context_vk,
                vk_command_buffer,
                VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                vk_access_mask_from_bind_flags((*src_texture_vk).t.resource.bind_flags as uint32_t),
                VK_ACCESS_TRANSFER_READ_BIT,
                (*src_texture_vk).layout,
                src_layout,
                (*src_texture_vk).image.vk_image,
                core::ptr::addr_of_mut!(vk_src_range),
            );
            wined3d_context_vk_image_barrier(
                context_vk,
                vk_command_buffer,
                VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                vk_access_mask_from_bind_flags((*dst_texture_vk).t.resource.bind_flags as uint32_t),
                VK_ACCESS_TRANSFER_WRITE_BIT,
                (*dst_texture_vk).layout,
                dst_layout,
                (*dst_texture_vk).image.vk_image,
                core::ptr::addr_of_mut!(vk_dst_range),
            );

            if resolve {
                let mut src_format_vk = wined3d_format_vk((*src_texture).resource.format);
                let mut dst_format_vk = wined3d_format_vk((*dst_texture).resource.format);
                let usage: core::ffi::c_uint = VK_IMAGE_USAGE_TRANSFER_SRC_BIT
                    | VK_IMAGE_USAGE_TRANSFER_DST_BIT
                    | VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
                let mut resolve_src_layout: VkImageLayout = core::mem::zeroed();
                let mut resolve_dst_layout: VkImageLayout = core::mem::zeroed();
                let mut src_vk_image: VkImage = core::mem::zeroed();
                let mut dst_vk_image: VkImage = core::mem::zeroed();
                let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();
                let mut resolve_region: VkImageResolve = core::mem::zeroed();
                let mut vk_image_type: VkImageType = core::mem::zeroed();
                let mut copy_region: VkImageCopy = core::mem::zeroed();
                let mut vk_format: VkFormat = core::mem::zeroed();
                let mut raw = false;

                if !resolve_format.is_null() {
                    vk_format = (*wined3d_format_vk(resolve_format)).vk_format;
                } else if ((wined3d_format_is_typeless((*src_texture).resource.format)) == 0) {
                    vk_format = (*src_format_vk).vk_format;
                } else {
                    vk_format = (*dst_format_vk).vk_format;
                }

                match (*src_texture).resource.type_ {
                    WINED3D_RTYPE_TEXTURE_1D => {
                        vk_image_type = VK_IMAGE_TYPE_1D;
                    }
                    WINED3D_RTYPE_TEXTURE_2D => {
                        vk_image_type = VK_IMAGE_TYPE_2D;
                    }
                    WINED3D_RTYPE_TEXTURE_3D => {
                        vk_image_type = VK_IMAGE_TYPE_3D;
                    }
                    _ => {
                        ERR!(
                            b"Unexpected resource type: %s\n\0".as_ptr() as PCHAR,
                            debug_d3dresourcetype((*src_texture).resource.type_),
                        );
                        break 'barrier_next;
                    }
                }

                vk_range.baseMipLevel = 0;
                vk_range.levelCount = 1;
                vk_range.baseArrayLayer = 0;
                vk_range.layerCount = 1;

                resolve_region.srcSubresource.aspectMask = vk_src_range.aspectMask;
                resolve_region.dstSubresource.aspectMask = vk_dst_range.aspectMask;
                resolve_region.extent.width = ((*src_rect).right - (*src_rect).left) as uint32_t;
                resolve_region.extent.height = ((*src_rect).bottom - (*src_rect).top) as uint32_t;
                resolve_region.extent.depth = 1;

                /* In case of typeless resolve the texture type may not match the resolve type.
                 * To handle that, allocate intermediate texture(s) to resolve from/to.
                 * A possible performance improvement would be to resolve using a shader instead. */
                if (*src_format_vk).vk_format != vk_format {
                    let mut src_image: wined3d_image_vk = core::mem::zeroed();
                    let mut image_desc: VkImageCreateInfo = core::mem::zeroed();

                    wined3d_init_vk_image_info(
                        core::ptr::addr_of_mut!(image_desc),
                        vk_image_type,
                        usage,
                        vk_format,
                        resolve_region.extent.width,
                        resolve_region.extent.height,
                        1,
                    );
                    image_desc.samples = src_sample_count as VkSampleCountFlagBits;
                    if !wined3d_context_vk_create_image(context_vk, core::ptr::addr_of_mut!(image_desc), core::ptr::addr_of_mut!(src_image)) {
                        break 'barrier_next;
                    }

                    wined3d_context_vk_reference_image(context_vk, core::ptr::addr_of_mut!(src_image));
                    src_vk_image = src_image.vk_image;
                    wined3d_context_vk_destroy_image(context_vk, core::ptr::addr_of_mut!(src_image));

                    vk_range.aspectMask = vk_src_range.aspectMask;

                    wined3d_context_vk_image_barrier(
                        context_vk,
                        vk_command_buffer,
                        VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
                        VK_PIPELINE_STAGE_TRANSFER_BIT,
                        0,
                        VK_ACCESS_TRANSFER_WRITE_BIT,
                        VK_IMAGE_LAYOUT_UNDEFINED,
                        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                        src_vk_image,
                        core::ptr::addr_of_mut!(vk_range),
                    );

                    copy_region.srcSubresource.aspectMask = vk_src_range.aspectMask;
                    copy_region.srcSubresource.mipLevel = vk_src_range.baseMipLevel;
                    copy_region.srcSubresource.baseArrayLayer = vk_src_range.baseArrayLayer;
                    copy_region.srcSubresource.layerCount = 1;
                    copy_region.srcOffset.x = (*src_rect).left as int32_t;
                    copy_region.srcOffset.y = (*src_rect).top as int32_t;
                    copy_region.srcOffset.z = 0;
                    copy_region.dstSubresource.aspectMask = vk_src_range.aspectMask;
                    copy_region.dstSubresource.mipLevel = 0;
                    copy_region.dstSubresource.baseArrayLayer = 0;
                    copy_region.dstSubresource.layerCount = 1;
                    copy_region.dstOffset.x = 0;
                    copy_region.dstOffset.y = 0;
                    copy_region.dstOffset.z = 0;
                    copy_region.extent.width = resolve_region.extent.width;
                    copy_region.extent.height = resolve_region.extent.height;
                    copy_region.extent.depth = 1;

                    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
                        vk_command_buffer,
                        (*src_texture_vk).image.vk_image,
                        src_layout,
                        src_vk_image,
                        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                        1,
                        core::ptr::addr_of_mut!(copy_region),
                    );

                    wined3d_context_vk_image_barrier(
                        context_vk,
                        vk_command_buffer,
                        VK_PIPELINE_STAGE_TRANSFER_BIT,
                        VK_PIPELINE_STAGE_TRANSFER_BIT,
                        VK_ACCESS_TRANSFER_WRITE_BIT,
                        VK_ACCESS_TRANSFER_READ_BIT,
                        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                        src_vk_image,
                        core::ptr::addr_of_mut!(vk_range),
                    );
                    resolve_src_layout = VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;

                    resolve_region.srcSubresource.mipLevel = 0;
                    resolve_region.srcSubresource.baseArrayLayer = 0;
                    resolve_region.srcSubresource.layerCount = 1;
                    resolve_region.srcOffset.x = 0;
                    resolve_region.srcOffset.y = 0;
                    resolve_region.srcOffset.z = 0;
                } else {
                    src_vk_image = (*src_texture_vk).image.vk_image;
                    resolve_src_layout = src_layout;

                    resolve_region.srcSubresource.mipLevel = vk_src_range.baseMipLevel;
                    resolve_region.srcSubresource.baseArrayLayer = vk_src_range.baseArrayLayer;
                    resolve_region.srcSubresource.layerCount = 1;
                    resolve_region.srcOffset.x = (*src_rect).left as int32_t;
                    resolve_region.srcOffset.y = (*src_rect).top as int32_t;
                    resolve_region.srcOffset.z = 0;
                }

                raw = use_raw_blit(op, vk_format, (*dst_format_vk).vk_format, src_rect, dst_rect);

                if (*dst_format_vk).vk_format != vk_format || !raw {
                    let mut dst_image: wined3d_image_vk = core::mem::zeroed();
                    let mut image_desc: VkImageCreateInfo = core::mem::zeroed();

                    wined3d_init_vk_image_info(
                        core::ptr::addr_of_mut!(image_desc),
                        vk_image_type,
                        usage,
                        vk_format,
                        resolve_region.extent.width,
                        resolve_region.extent.height,
                        1,
                    );
                    if !wined3d_context_vk_create_image(context_vk, core::ptr::addr_of_mut!(image_desc), core::ptr::addr_of_mut!(dst_image)) {
                        break 'barrier_next;
                    }

                    wined3d_context_vk_reference_image(context_vk, core::ptr::addr_of_mut!(dst_image));
                    dst_vk_image = dst_image.vk_image;
                    wined3d_context_vk_destroy_image(context_vk, core::ptr::addr_of_mut!(dst_image));

                    vk_range.aspectMask = vk_dst_range.aspectMask;
                    wined3d_context_vk_image_barrier(
                        context_vk,
                        vk_command_buffer,
                        VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
                        VK_PIPELINE_STAGE_TRANSFER_BIT,
                        0,
                        VK_ACCESS_TRANSFER_WRITE_BIT,
                        VK_IMAGE_LAYOUT_UNDEFINED,
                        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                        dst_vk_image,
                        core::ptr::addr_of_mut!(vk_range),
                    );
                    resolve_dst_layout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;

                    resolve_region.dstSubresource.mipLevel = 0;
                    resolve_region.dstSubresource.baseArrayLayer = 0;
                    resolve_region.dstSubresource.layerCount = 1;
                    resolve_region.dstOffset.x = 0;
                    resolve_region.dstOffset.y = 0;
                    resolve_region.dstOffset.z = 0;
                } else {
                    dst_vk_image = (*dst_texture_vk).image.vk_image;
                    resolve_dst_layout = dst_layout;

                    resolve_region.dstSubresource.mipLevel = vk_dst_range.baseMipLevel;
                    resolve_region.dstSubresource.baseArrayLayer = vk_dst_range.baseArrayLayer;
                    resolve_region.dstSubresource.layerCount = 1;
                    resolve_region.dstOffset.x = (*dst_rect).left as int32_t;
                    resolve_region.dstOffset.y = (*dst_rect).top as int32_t;
                    resolve_region.dstOffset.z = 0;
                }

                ((*vk_info).vk_ops.vkCmdResolveImage.unwrap_unchecked())(
                    vk_command_buffer,
                    src_vk_image,
                    resolve_src_layout,
                    dst_vk_image,
                    resolve_dst_layout,
                    1,
                    core::ptr::addr_of_mut!(resolve_region),
                );

                if dst_vk_image != (*dst_texture_vk).image.vk_image {
                    wined3d_context_vk_image_barrier(
                        context_vk,
                        vk_command_buffer,
                        VK_PIPELINE_STAGE_TRANSFER_BIT,
                        VK_PIPELINE_STAGE_TRANSFER_BIT,
                        VK_ACCESS_TRANSFER_WRITE_BIT,
                        VK_ACCESS_TRANSFER_READ_BIT,
                        resolve_dst_layout,
                        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                        dst_vk_image,
                        core::ptr::addr_of_mut!(vk_range),
                    );

                    if raw {
                        copy_region.srcSubresource.aspectMask = vk_dst_range.aspectMask;
                        copy_region.srcSubresource.mipLevel = 0;
                        copy_region.srcSubresource.baseArrayLayer = 0;
                        copy_region.srcSubresource.layerCount = 1;
                        copy_region.srcOffset.x = 0;
                        copy_region.srcOffset.y = 0;
                        copy_region.srcOffset.z = 0;
                        copy_region.dstSubresource.aspectMask = vk_dst_range.aspectMask;
                        copy_region.dstSubresource.mipLevel = vk_dst_range.baseMipLevel;
                        copy_region.dstSubresource.baseArrayLayer = vk_dst_range.baseArrayLayer;
                        copy_region.dstSubresource.layerCount = 1;
                        copy_region.dstOffset.x = (*dst_rect).left as int32_t;
                        copy_region.dstOffset.y = (*dst_rect).top as int32_t;
                        copy_region.dstOffset.z = 0;
                        copy_region.extent.width = resolve_region.extent.width;
                        copy_region.extent.height = resolve_region.extent.height;
                        copy_region.extent.depth = 1;

                        ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
                            vk_command_buffer,
                            dst_vk_image,
                            VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                            (*dst_texture_vk).image.vk_image,
                            dst_layout,
                            1,
                            core::ptr::addr_of_mut!(copy_region),
                        );
                    } else {
                        let mut blit_region: VkImageBlit = core::mem::zeroed();

                        blit_region.srcSubresource.aspectMask = vk_dst_range.aspectMask;
                        blit_region.srcSubresource.mipLevel = 0;
                        blit_region.srcSubresource.baseArrayLayer = 0;
                        blit_region.srcSubresource.layerCount = 1;
                        blit_region.srcOffsets[0 as usize].x = 0;
                        blit_region.srcOffsets[0 as usize].y = 0;
                        blit_region.srcOffsets[0 as usize].z = 0;
                        blit_region.srcOffsets[1 as usize].x = resolve_region.extent.width as int32_t;
                        blit_region.srcOffsets[1 as usize].y = resolve_region.extent.height as int32_t;
                        blit_region.srcOffsets[1 as usize].z = 1;
                        blit_region.dstSubresource.aspectMask = vk_dst_range.aspectMask;
                        blit_region.dstSubresource.mipLevel = vk_dst_range.baseMipLevel;
                        blit_region.dstSubresource.baseArrayLayer = vk_dst_range.baseArrayLayer;
                        blit_region.dstSubresource.layerCount = 1;
                        blit_region.dstOffsets[0 as usize].x = (*dst_rect).left as int32_t;
                        blit_region.dstOffsets[0 as usize].y = (*dst_rect).top as int32_t;
                        blit_region.dstOffsets[0 as usize].z = 0;
                        blit_region.dstOffsets[1 as usize].x = (*dst_rect).right as int32_t;
                        blit_region.dstOffsets[1 as usize].y = (*dst_rect).bottom as int32_t;
                        blit_region.dstOffsets[1 as usize].z = 1;

                        ((*vk_info).vk_ops.vkCmdBlitImage.unwrap_unchecked())(
                            vk_command_buffer,
                            dst_vk_image,
                            VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                            (*dst_texture_vk).image.vk_image,
                            dst_layout,
                            1,
                            core::ptr::addr_of_mut!(blit_region),
                            vk_filter_from_wined3d(filter),
                        );
                    }
                }
            } else if use_raw_blit(op, (*src_format_vk).vk_format, (*dst_format_vk).vk_format, src_rect, dst_rect) {
                let mut src_format: *const wined3d_format = (*src_texture_vk).t.resource.format;
                let mut region: VkImageCopy = core::mem::zeroed();

                region.srcSubresource.aspectMask = vk_src_range.aspectMask;
                region.srcSubresource.mipLevel = vk_src_range.baseMipLevel;
                region.srcSubresource.baseArrayLayer = vk_src_range.baseArrayLayer;
                region.srcSubresource.layerCount = vk_src_range.layerCount;
                region.srcOffset.x = (*src_rect).left as int32_t;
                region.srcOffset.y = (*src_rect).top as int32_t;
                region.srcOffset.z = 0;
                region.dstSubresource.aspectMask = vk_dst_range.aspectMask;
                region.dstSubresource.mipLevel = vk_dst_range.baseMipLevel;
                region.dstSubresource.baseArrayLayer = vk_dst_range.baseArrayLayer;
                region.dstSubresource.layerCount = vk_dst_range.layerCount;
                region.dstOffset.x = (*dst_rect).left as int32_t;
                region.dstOffset.y = (*dst_rect).top as int32_t;
                region.dstOffset.z = 0;
                region.extent.width = ((*src_rect).right - (*src_rect).left) as uint32_t;
                region.extent.height = ((*src_rect).bottom - (*src_rect).top) as uint32_t;
                region.extent.depth = 1;

                if (*src_format).attrs & (WINED3D_FORMAT_ATTR_PLANAR) != 0 {
                    region.srcSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_0_BIT;
                    region.dstSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_0_BIT;
                    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
                        vk_command_buffer,
                        (*src_texture_vk).image.vk_image,
                        src_layout,
                        (*dst_texture_vk).image.vk_image,
                        dst_layout,
                        1,
                        core::ptr::addr_of_mut!(region),
                    );
                    region.srcSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_1_BIT;
                    region.dstSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_1_BIT;
                    region.srcOffset.x = ((region.srcOffset.x as core::ffi::c_uint) / (*src_format).uv_width) as int32_t;
                    region.srcOffset.y = ((region.srcOffset.y as core::ffi::c_uint) / (*src_format).uv_height) as int32_t;
                    region.dstOffset.x = ((region.dstOffset.x as core::ffi::c_uint) / (*src_format).uv_width) as int32_t;
                    region.dstOffset.y = ((region.dstOffset.y as core::ffi::c_uint) / (*src_format).uv_height) as int32_t;
                    region.extent.width = (region.extent.width / (*src_format).uv_width) as uint32_t;
                    region.extent.height = (region.extent.height / (*src_format).uv_height) as uint32_t;
                    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
                        vk_command_buffer,
                        (*src_texture_vk).image.vk_image,
                        src_layout,
                        (*dst_texture_vk).image.vk_image,
                        dst_layout,
                        1,
                        core::ptr::addr_of_mut!(region),
                    );
                } else {
                    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
                        vk_command_buffer,
                        (*src_texture_vk).image.vk_image,
                        src_layout,
                        (*dst_texture_vk).image.vk_image,
                        dst_layout,
                        1,
                        core::ptr::addr_of_mut!(region),
                    );
                }
            } else {
                let mut region: VkImageBlit = core::mem::zeroed();

                region.srcSubresource.aspectMask = vk_src_range.aspectMask;
                region.srcSubresource.mipLevel = vk_src_range.baseMipLevel;
                region.srcSubresource.baseArrayLayer = vk_src_range.baseArrayLayer;
                region.srcSubresource.layerCount = vk_src_range.layerCount;
                region.srcOffsets[0 as usize].x = (*src_rect).left as int32_t;
                region.srcOffsets[0 as usize].y = (*src_rect).top as int32_t;
                region.srcOffsets[0 as usize].z = 0;
                region.srcOffsets[1 as usize].x = (*src_rect).right as int32_t;
                region.srcOffsets[1 as usize].y = (*src_rect).bottom as int32_t;
                region.srcOffsets[1 as usize].z = 1;
                region.dstSubresource.aspectMask = vk_dst_range.aspectMask;
                region.dstSubresource.mipLevel = vk_dst_range.baseMipLevel;
                region.dstSubresource.baseArrayLayer = vk_dst_range.baseArrayLayer;
                region.dstSubresource.layerCount = vk_dst_range.layerCount;
                region.dstOffsets[0 as usize].x = (*dst_rect).left as int32_t;
                region.dstOffsets[0 as usize].y = (*dst_rect).top as int32_t;
                region.dstOffsets[0 as usize].z = 0;
                region.dstOffsets[1 as usize].x = (*dst_rect).right as int32_t;
                region.dstOffsets[1 as usize].y = (*dst_rect).bottom as int32_t;
                region.dstOffsets[1 as usize].z = 1;

                ((*vk_info).vk_ops.vkCmdBlitImage.unwrap_unchecked())(
                    vk_command_buffer,
                    (*src_texture_vk).image.vk_image,
                    src_layout,
                    (*dst_texture_vk).image.vk_image,
                    dst_layout,
                    1,
                    core::ptr::addr_of_mut!(region),
                    vk_filter_from_wined3d(filter),
                );
            }

            wined3d_context_vk_image_barrier(
                context_vk,
                vk_command_buffer,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
                VK_ACCESS_TRANSFER_WRITE_BIT,
                vk_access_mask_from_bind_flags((*dst_texture_vk).t.resource.bind_flags as uint32_t),
                dst_layout,
                (*dst_texture_vk).layout,
                (*dst_texture_vk).image.vk_image,
                core::ptr::addr_of_mut!(vk_dst_range),
            );
            wined3d_context_vk_image_barrier(
                context_vk,
                vk_command_buffer,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
                VK_ACCESS_TRANSFER_READ_BIT,
                vk_access_mask_from_bind_flags((*src_texture_vk).t.resource.bind_flags as uint32_t),
                src_layout,
                (*src_texture_vk).layout,
                (*src_texture_vk).image.vk_image,
                core::ptr::addr_of_mut!(vk_src_range),
            );

            wined3d_texture_validate_location(dst_texture, dst_sub_resource_idx, WINED3D_LOCATION_TEXTURE_RGB);
            wined3d_texture_invalidate_location(dst_texture, dst_sub_resource_idx, !(WINED3D_LOCATION_TEXTURE_RGB) as DWORD);
            if wined3d_texture_load_location(dst_texture, dst_sub_resource_idx, context, dst_location) == 0 {
                ERR!(
                    b"Failed to load the destination sub-resource into %s.\n\0".as_ptr() as PCHAR,
                    wined3d_debug_location(dst_location),
                );
            }

            wined3d_context_vk_reference_texture(context_vk, src_texture_vk);
            wined3d_context_vk_reference_texture(context_vk, dst_texture_vk);

            return dst_location | WINED3D_LOCATION_TEXTURE_RGB;
        }

        wined3d_context_vk_image_barrier(
            context_vk,
            vk_command_buffer,
            VK_PIPELINE_STAGE_TRANSFER_BIT,
            VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
            VK_ACCESS_TRANSFER_WRITE_BIT,
            vk_access_mask_from_bind_flags((*dst_texture_vk).t.resource.bind_flags as uint32_t),
            dst_layout,
            (*dst_texture_vk).layout,
            (*dst_texture_vk).image.vk_image,
            core::ptr::addr_of_mut!(vk_dst_range),
        );
        wined3d_context_vk_image_barrier(
            context_vk,
            vk_command_buffer,
            VK_PIPELINE_STAGE_TRANSFER_BIT,
            VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
            VK_ACCESS_TRANSFER_READ_BIT,
            vk_access_mask_from_bind_flags((*src_texture_vk).t.resource.bind_flags as uint32_t),
            src_layout,
            (*src_texture_vk).layout,
            (*src_texture_vk).image.vk_image,
            core::ptr::addr_of_mut!(vk_src_range),
        );
    }

    next = (*blitter).next;
    if next.is_null() {
        ERR!(b"No blitter to handle blit op %#x.\n\0".as_ptr() as PCHAR, op as core::ffi::c_uint);
        return dst_location;
    }

    (*(*next).ops).blitter_blit.unwrap_unchecked()(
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
    )
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_vk_swizzle_from_color_fixup(mut mapping: *mut VkComponentMapping, mut fixup: color_fixup_desc) {
    static swizzle_source: [VkComponentSwizzle; 6] = [
        VK_COMPONENT_SWIZZLE_ZERO, // CHANNEL_SOURCE_ZERO
        VK_COMPONENT_SWIZZLE_ONE, // CHANNEL_SOURCE_ONE
        VK_COMPONENT_SWIZZLE_R, // CHANNEL_SOURCE_X
        VK_COMPONENT_SWIZZLE_G, // CHANNEL_SOURCE_Y
        VK_COMPONENT_SWIZZLE_B, // CHANNEL_SOURCE_Z
        VK_COMPONENT_SWIZZLE_A, // CHANNEL_SOURCE_W
    ];
    (*mapping).r = swizzle_source[fixup.x_source() as usize];
    (*mapping).g = swizzle_source[fixup.y_source() as usize];
    (*mapping).b = swizzle_source[fixup.z_source() as usize];
    (*mapping).a = swizzle_source[fixup.w_source() as usize];
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_vk_get_default_image_info(texture_vk: *mut wined3d_texture_vk, context_vk: *mut wined3d_context_vk) -> *const VkDescriptorImageInfo {
    let mut format_vk: *const wined3d_format_vk = core::ptr::null();
    let mut vk_info: *const wined3d_vk_info = core::ptr::null();
    let mut device_vk: *mut wined3d_device_vk = core::ptr::null_mut();
    let mut create_info: VkImageViewCreateInfo = core::mem::zeroed();
    let mut fixup: color_fixup_desc = core::mem::zeroed();
    let mut flags: uint32_t = 0;
    let mut vr: VkResult;

    if (*texture_vk).default_image_info.imageView != 0 {
        return core::ptr::addr_of!((*texture_vk).default_image_info);
    }

    format_vk = wined3d_format_vk((*texture_vk).t.resource.format);
    device_vk = wined3d_device_vk((*texture_vk).t.resource.device);
    vk_info = (*context_vk).vk_info;

    if (*texture_vk).t.layer_count > 1 {
        flags |= WINED3D_VIEW_TEXTURE_ARRAY;
    }

    wined3d_texture_vk_prepare_texture(texture_vk, context_vk);
    create_info.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
    create_info.pNext = core::ptr::null();
    create_info.flags = 0;
    create_info.image = (*texture_vk).image.vk_image;
    create_info.viewType = vk_image_view_type_from_wined3d((*texture_vk).t.resource.type_, flags);
    create_info.format = (*format_vk).vk_format;
    fixup = (*format_vk).f.color_fixup;
    if is_identity_fixup(fixup) != 0
        || can_use_texture_swizzle((*context_vk).c.d3d_info, core::ptr::addr_of!((*format_vk).f)) == 0
    {
        create_info.components.r = VK_COMPONENT_SWIZZLE_IDENTITY;
        create_info.components.g = VK_COMPONENT_SWIZZLE_IDENTITY;
        create_info.components.b = VK_COMPONENT_SWIZZLE_IDENTITY;
        create_info.components.a = VK_COMPONENT_SWIZZLE_IDENTITY;
    } else {
        wined3d_vk_swizzle_from_color_fixup(core::ptr::addr_of_mut!(create_info.components), fixup);
    }
    create_info.subresourceRange.aspectMask =
        vk_aspect_mask_from_format(core::ptr::addr_of!((*format_vk).f));
    create_info.subresourceRange.baseMipLevel = 0;
    create_info.subresourceRange.levelCount = (*texture_vk).t.level_count;
    create_info.subresourceRange.baseArrayLayer = 0;
    create_info.subresourceRange.layerCount = (*texture_vk).t.layer_count;

    vr = ((*vk_info).vk_ops.vkCreateImageView.unwrap_unchecked())(
        (*device_vk).vk_device,
        core::ptr::addr_of_mut!(create_info),
        core::ptr::null(),
        core::ptr::addr_of_mut!((*texture_vk).default_image_info.imageView),
    );
    if (vr as i32) < 0 {
        ERR!(
            "Failed to create Vulkan image view, vr %s.\n",
            wined3d_debug_vkresult(vr)
        );
        return core::ptr::null();
    }

    TRACE!(
        "Created image view 0x%s.\n",
        wine_dbgstr_longlong((*texture_vk).default_image_info.imageView as ULONGLONG)
    );

    (*texture_vk).default_image_info.sampler = (VK_NULL_HANDLE as _);

    if (*texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
        (*texture_vk).default_image_info.imageLayout = VK_IMAGE_LAYOUT_GENERAL;
    } else {
        (*texture_vk).default_image_info.imageLayout = VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
    }

    return core::ptr::addr_of!((*texture_vk).default_image_info);
}

unsafe extern "C" fn wined3d_texture_vk_clear(
    texture_vk: *mut wined3d_texture_vk,
    sub_resource_idx: ::core::ffi::c_uint,
    context: *mut wined3d_context,
) -> bool {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture_vk).t.sub_resources.add(sub_resource_idx as usize);
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context);
    let format: *const wined3d_format = (*texture_vk).t.resource.format;
    let vk_info: *const wined3d_vk_info = (*context_vk).vk_info;
    let mut depth_value: VkClearDepthStencilValue = core::mem::zeroed();
    let mut vk_command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut colour_value: VkClearColorValue = core::mem::zeroed();
    let mut aspect_mask: VkImageAspectFlags = 0;
    let mut vk_image: VkImage = core::mem::zeroed();

    if (*texture_vk).t.resource.format_attrs & WINED3D_FORMAT_ATTR_COMPRESSED != 0 {
        let mut addr: wined3d_bo_address = core::mem::zeroed();
        let c: *mut wined3d_color = &raw mut (*sub_resource).clear_value.colour;

        if (*c).r != 0.0 || (*c).g != 0.0 || (*c).b != 0.0 || (*c).a != 0.0 {
            FIXME!(
                "Compressed resource %p is cleared to a non-zero color.\n",
                &raw mut (*texture_vk).t
            );
        }

        if wined3d_texture_prepare_location(
            &raw mut (*texture_vk).t,
            sub_resource_idx,
            context,
            WINED3D_LOCATION_SYSMEM,
        ) == 0
        {
            return false;
        }
        wined3d_texture_get_bo_address(
            &raw mut (*texture_vk).t,
            sub_resource_idx,
            &raw mut addr,
            WINED3D_LOCATION_SYSMEM,
        );
        memset(
            addr.addr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (*sub_resource).size as usize,
        );
        wined3d_texture_validate_location(
            &raw mut (*texture_vk).t,
            sub_resource_idx,
            WINED3D_LOCATION_SYSMEM,
        );
        return true;
    }

    vk_image = (*texture_vk).image.vk_image;

    vk_command_buffer = wined3d_context_vk_get_command_buffer(context_vk);
    if vk_command_buffer.is_null() {
        ERR!("Failed to get command buffer.\n");
        return false;
    }

    aspect_mask = vk_aspect_mask_from_format(format);

    vk_range.aspectMask = aspect_mask;
    vk_range.baseMipLevel = sub_resource_idx % (*texture_vk).t.level_count;
    vk_range.levelCount = 1;
    vk_range.baseArrayLayer = sub_resource_idx / (*texture_vk).t.level_count;
    vk_range.layerCount = 1;

    wined3d_context_vk_end_current_render_pass(context_vk);

    wined3d_context_vk_image_barrier(
        context_vk,
        vk_command_buffer,
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        vk_access_mask_from_bind_flags((*texture_vk).t.resource.bind_flags),
        VK_ACCESS_TRANSFER_WRITE_BIT,
        (*texture_vk).layout,
        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        vk_image,
        &raw mut vk_range,
    );

    if (*format).depth_size != 0 || (*format).stencil_size != 0 {
        depth_value.depth = (*sub_resource).clear_value.__bindgen_anon_1.depth;
        depth_value.stencil = (*sub_resource).clear_value.__bindgen_anon_1.stencil;
        ((*vk_info).vk_ops.vkCmdClearDepthStencilImage.unwrap_unchecked())(
            vk_command_buffer,
            vk_image,
            VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            &raw mut depth_value,
            1,
            &raw mut vk_range,
        );
    } else {
        wined3d_format_colour_to_vk(
            format,
            &raw mut (*sub_resource).clear_value.colour,
            &raw mut colour_value,
        );
        ((*vk_info).vk_ops.vkCmdClearColorImage.unwrap_unchecked())(
            vk_command_buffer,
            vk_image,
            VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            &raw mut colour_value,
            1,
            &raw mut vk_range,
        );
    }

    wined3d_context_vk_image_barrier(
        context_vk,
        vk_command_buffer,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_ACCESS_TRANSFER_WRITE_BIT,
        vk_access_mask_from_bind_flags((*texture_vk).t.resource.bind_flags),
        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
        (*texture_vk).layout,
        vk_image,
        &raw mut vk_range,
    );
    wined3d_context_vk_reference_texture(context_vk, texture_vk);

    wined3d_texture_validate_location(
        &raw mut (*texture_vk).t,
        sub_resource_idx,
        WINED3D_LOCATION_TEXTURE_RGB,
    );
    return true;
}

unsafe extern "C" fn wined3d_texture_vk_load_texture(
    texture_vk: *mut wined3d_texture_vk,
    sub_resource_idx: ::core::ffi::c_uint,
    context: *mut wined3d_context,
) -> BOOL {
    let mut sub_resource: *mut wined3d_texture_sub_resource;
    let mut level: ::core::ffi::c_uint;
    let mut row_pitch: ::core::ffi::c_uint = core::mem::zeroed();
    let mut slice_pitch: ::core::ffi::c_uint = core::mem::zeroed();
    let mut data: wined3d_bo_address = core::mem::zeroed();
    let mut src_box: wined3d_box = core::mem::zeroed();

    sub_resource = (*texture_vk).t.sub_resources.add(sub_resource_idx as usize);

    if (*sub_resource).locations & WINED3D_LOCATION_CLEARED != 0 {
        if wined3d_texture_vk_clear(texture_vk, sub_resource_idx, context) == false {
            return (FALSE) as BOOL;
        }

        if (*sub_resource).locations & WINED3D_LOCATION_TEXTURE_RGB != 0 {
            return (TRUE) as BOOL;
        }
    }

    if !((*sub_resource).locations & wined3d_texture_sysmem_locations != 0) {
        ERR!(
            "Unimplemented load from %s.\n",
            wined3d_debug_location((*sub_resource).locations)
        );
        return (FALSE) as BOOL;
    }

    level = sub_resource_idx % (*texture_vk).t.level_count;
    wined3d_texture_get_memory(
        core::ptr::addr_of_mut!((*texture_vk).t),
        sub_resource_idx,
        context,
        core::ptr::addr_of_mut!(data),
    );
    wined3d_texture_get_level_box(
        core::ptr::addr_of_mut!((*texture_vk).t),
        level,
        core::ptr::addr_of_mut!(src_box),
    );
    wined3d_texture_get_pitch(
        core::ptr::addr_of_mut!((*texture_vk).t),
        level,
        core::ptr::addr_of_mut!(row_pitch),
        core::ptr::addr_of_mut!(slice_pitch),
    );
    wined3d_texture_vk_upload_data(
        context,
        wined3d_const_bo_address(core::ptr::addr_of_mut!(data)),
        (*texture_vk).t.resource.format,
        core::ptr::addr_of_mut!(src_box),
        row_pitch,
        slice_pitch,
        core::ptr::addr_of_mut!((*texture_vk).t),
        sub_resource_idx,
        WINED3D_LOCATION_TEXTURE_RGB,
        0,
        0,
        0,
    );

    return (TRUE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_vk_load_sysmem(texture_vk: *mut wined3d_texture_vk, sub_resource_idx: u32, context: *mut wined3d_context, location: u32) -> BOOL {
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut level: u32;
    let mut row_pitch: u32 = core::mem::zeroed();
    let mut slice_pitch: u32 = core::mem::zeroed();
    let mut data: wined3d_bo_address = core::mem::zeroed();
    let mut src_box: wined3d_box = core::mem::zeroed();

    sub_resource = (*texture_vk).t.sub_resources.add(sub_resource_idx as usize);
    if ((*sub_resource).locations & WINED3D_LOCATION_TEXTURE_RGB) == 0 {
        ERR!("Unimplemented load from %s.\n", wined3d_debug_location((*sub_resource).locations));
        return (FALSE) as BOOL;
    }

    level = sub_resource_idx % (*texture_vk).t.level_count;
    wined3d_texture_get_bo_address(core::ptr::addr_of_mut!((*texture_vk).t), sub_resource_idx, core::ptr::addr_of_mut!(data), location);
    wined3d_texture_get_level_box(core::ptr::addr_of_mut!((*texture_vk).t), level, core::ptr::addr_of_mut!(src_box));
    wined3d_texture_get_pitch(core::ptr::addr_of_mut!((*texture_vk).t), level, core::ptr::addr_of_mut!(row_pitch), core::ptr::addr_of_mut!(slice_pitch));
    wined3d_texture_vk_download_data(context, core::ptr::addr_of_mut!((*texture_vk).t), sub_resource_idx, WINED3D_LOCATION_TEXTURE_RGB,
            core::ptr::addr_of_mut!(src_box), core::ptr::addr_of_mut!(data), (*texture_vk).t.resource.format, 0, 0, 0, row_pitch, slice_pitch);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_vk_prepare_buffer_object(
    mut texture_vk: *mut wined3d_texture_vk,
    mut sub_resource_idx: ::core::ffi::c_uint,
    mut context_vk: *mut wined3d_context_vk,
) -> BOOL {
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut bo: *mut wined3d_bo_vk = core::ptr::null_mut();

    sub_resource = core::ptr::addr_of_mut!((*texture_vk).t.sub_resources)
        .cast::<wined3d_texture_sub_resource>()
        .add(sub_resource_idx as usize);
    if !(*sub_resource).bo.is_null() {
        return (TRUE) as BOOL;
    }

    bo = malloc(core::mem::size_of::<wined3d_bo_vk>() as size_t) as *mut wined3d_bo_vk;
    if bo.is_null() {
        return (FALSE) as BOOL;
    }

    if wined3d_context_vk_create_bo(
        context_vk,
        (*sub_resource).size as VkDeviceSize,
        (VK_BUFFER_USAGE_TRANSFER_DST_BIT | VK_BUFFER_USAGE_TRANSFER_SRC_BIT) as VkBufferUsageFlags,
        VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT as VkMemoryPropertyFlags,
        bo,
    ) == 0
    {
        free(bo as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    /* Texture buffer objects receive a barrier to HOST_READ in wined3d_texture_vk_download_data(),
     * so they don't need it when they are mapped for reading. */
    (*bo).host_synced = true;
    (*sub_resource).bo = core::ptr::addr_of_mut!((*bo).b);

    TRACE!(
        "Created buffer object %p for texture %p, sub-resource %u.\n",
        bo,
        texture_vk,
        sub_resource_idx
    );

    return (TRUE) as BOOL;
}

pub unsafe extern "C" fn wined3d_texture_vk_prepare_location(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    context: *mut wined3d_context,
    location: ::core::ffi::c_uint,
) -> BOOL {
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
        WINED3D_LOCATION_TEXTURE_RGB => {
            return wined3d_texture_vk_prepare_texture(
                wined3d_texture_vk(texture),
                wined3d_context_vk(context),
            );
        }
        WINED3D_LOCATION_BUFFER => {
            return wined3d_texture_vk_prepare_buffer_object(
                wined3d_texture_vk(texture),
                sub_resource_idx,
                wined3d_context_vk(context),
            );
        }
        _ => {
            FIXME!(
                "Unhandled location %s.\n",
                wined3d_debug_location(location)
            );
            return (FALSE) as BOOL;
        }
    }
}

pub unsafe extern "C" fn wined3d_texture_vk_load_location(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    context: *mut wined3d_context,
    location: uint32_t,
) -> BOOL {
    if wined3d_texture_vk_prepare_location(texture, sub_resource_idx, context, location) == 0 {
        return (FALSE) as BOOL;
    }

    match location {
        WINED3D_LOCATION_TEXTURE_RGB => {
            return wined3d_texture_vk_load_texture(
                wined3d_texture_vk(texture),
                sub_resource_idx,
                context,
            );
        }
        WINED3D_LOCATION_SYSMEM | WINED3D_LOCATION_BUFFER => {
            return wined3d_texture_vk_load_sysmem(
                wined3d_texture_vk(texture),
                sub_resource_idx,
                context,
                location,
            );
        }
        _ => {
            FIXME!(
                "Unimplemented location %s.\n",
                wined3d_debug_location(location)
            );
            return (FALSE) as BOOL;
        }
    }
}

pub unsafe extern "C" fn wined3d_texture_vk_unload_location(
    mut texture: *mut wined3d_texture,
    mut context: *mut wined3d_context,
    mut location: ::core::ffi::c_uint,
) {
    let mut texture_vk: *mut wined3d_texture_vk = wined3d_texture_vk(texture);
    let mut context_vk: *mut wined3d_context_vk = wined3d_context_vk(context);
    let mut i: ::core::ffi::c_uint = 0;
    let mut sub_count: ::core::ffi::c_uint = 0;
    match location {
        WINED3D_LOCATION_TEXTURE_RGB => {
            if (*texture_vk).default_image_info.imageView != 0 {
                wined3d_context_vk_destroy_vk_image_view(
                    context_vk,
                    (*texture_vk).default_image_info.imageView,
                    (*texture_vk).image.command_buffer_id,
                );
                (*texture_vk).default_image_info.imageView = VK_NULL_HANDLE as VkImageView;
            }
            if (*texture_vk).image.vk_image != 0 {
                wined3d_context_vk_destroy_image(context_vk, &raw mut (*texture_vk).image);
            }
        }
        WINED3D_LOCATION_BUFFER => {
            sub_count = ((*texture).level_count as UINT).wrapping_mul((*texture).layer_count)
                as ::core::ffi::c_uint;
            i = 0 as ::core::ffi::c_uint;
            while i < sub_count {
                let mut sub_resource: *mut wined3d_texture_sub_resource =
                    (*texture).sub_resources.offset(i as isize)
                        as *mut wined3d_texture_sub_resource;
                if !(*sub_resource).bo.is_null() {
                    let mut bo_vk: *mut wined3d_bo_vk = wined3d_bo_vk((*sub_resource).bo);
                    wined3d_context_vk_destroy_bo(context_vk, bo_vk);
                    free(bo_vk as *mut ::core::ffi::c_void);
                    (*sub_resource).bo = ::core::ptr::null_mut::<wined3d_bo>();
                }
                i = i.wrapping_add(1);
            }
        }
        WINED3D_LOCATION_TEXTURE_SRGB | WINED3D_LOCATION_RB_MULTISAMPLE | WINED3D_LOCATION_RB_RESOLVED => {}
        _ => {
            ERR!(
                "Unhandled location %s.\n",
                wined3d_debug_location(location as uint32_t)
            );
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_vk_init(texture_vk: *mut wined3d_texture_vk, device: *mut wined3d_device, desc: *const wined3d_resource_desc, layer_count: ::core::ffi::c_uint, level_count: ::core::ffi::c_uint, flags: uint32_t, parent: *mut ::core::ffi::c_void, parent_ops: *const wined3d_parent_ops) -> HRESULT {
    return wined3d_texture_init(
        core::ptr::addr_of_mut!((*texture_vk).t),
        desc,
        layer_count,
        level_count,
        flags,
        device,
        parent,
        parent_ops,
        texture_vk.add(1 as usize) as *mut core::ffi::c_void,
        core::ptr::addr_of!(wined3d_texture_vk_ops),
    );
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_layout_from_bind_mask(texture_vk: *const wined3d_texture_vk, bind_mask: uint32_t) -> VkImageLayout {
    assert!(wined3d_popcount(bind_mask) == 1);

    /* We want to avoid switching between LAYOUT_GENERAL and other layouts. In Radeon GPUs (and presumably
     * others), this will trigger decompressing and recompressing the texture. We also hardcode the layout
     * into views when they are created. */
    if (*texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
        return VK_IMAGE_LAYOUT_GENERAL;
    }

    match bind_mask {
        WINED3D_BIND_RENDER_TARGET => {
            return VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL;
        }
        WINED3D_BIND_DEPTH_STENCIL => {
            return VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
        }
        WINED3D_BIND_SHADER_RESOURCE => {
            return VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL;
        }
        _ => {
            ERR!("Unexpected bind mask %s.\n", wined3d_debug_bind_flags(bind_mask));
            return VK_IMAGE_LAYOUT_GENERAL;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_vk_barrier(
    texture_vk: *mut wined3d_texture_vk,
    context_vk: *mut wined3d_context_vk,
    bind_mask: u32,
) {
    let mut new_layout: VkImageLayout = VK_IMAGE_LAYOUT_UNDEFINED;
    let mut src_bind_mask: u32 = 0;

    new_layout = wined3d_layout_from_bind_mask(texture_vk, bind_mask);

    /* A layout transition is potentially a read-write operation, so even if we
     * prepare the texture to e.g. read only shader resource mode, we have to wait
     * for past operations to finish. */
    if bind_mask & !WINED3D_READ_ONLY_BIND_MASK != 0 || new_layout as u32 != (*texture_vk).layout as u32
    {
        src_bind_mask = (*texture_vk).bind_mask & WINED3D_READ_ONLY_BIND_MASK;
        if src_bind_mask == 0 {
            src_bind_mask = (*texture_vk).bind_mask;
        }

        (*texture_vk).bind_mask = bind_mask;
    } else if (*texture_vk).bind_mask & bind_mask != bind_mask {
        src_bind_mask = (*texture_vk).bind_mask & !WINED3D_READ_ONLY_BIND_MASK;
        (*texture_vk).bind_mask |= bind_mask;
    }

    if src_bind_mask != 0 {
        let mut vk_range: VkImageSubresourceRange = VkImageSubresourceRange {
            aspectMask: 0,
            baseMipLevel: 0,
            levelCount: 0,
            baseArrayLayer: 0,
            layerCount: 0,
        };

        vk_range.aspectMask = vk_aspect_mask_from_format((*texture_vk).t.resource.format);
        vk_range.baseMipLevel = 0;
        vk_range.levelCount = (VK_REMAINING_MIP_LEVELS) as u32;
        vk_range.baseArrayLayer = 0;
        vk_range.layerCount = (VK_REMAINING_ARRAY_LAYERS) as u32;

        wined3d_context_vk_image_barrier(
            context_vk,
            wined3d_context_vk_get_command_buffer(context_vk),
            vk_pipeline_stage_mask_from_bind_flags(src_bind_mask),
            vk_pipeline_stage_mask_from_bind_flags(bind_mask),
            vk_access_mask_from_bind_flags(src_bind_mask),
            vk_access_mask_from_bind_flags(bind_mask),
            (*texture_vk).layout as VkImageLayout,
            new_layout as VkImageLayout,
            (*texture_vk).image.vk_image,
            core::ptr::addr_of_mut!(vk_range),
        );

        (*texture_vk).layout = new_layout;
    }
}

pub unsafe extern "C" fn vk_blitter_destroy(blitter: *mut wined3d_blitter, context: *mut wined3d_context) {
    let mut next: *mut wined3d_blitter;

    next = (*blitter).next;
    if !next.is_null() {
        ((*(*next).ops).blitter_destroy.unwrap_unchecked())(next, context);
    }

    free(blitter as *mut core::ffi::c_void);
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_vk_blitter_create(next: *mut *mut wined3d_blitter) {
    let mut blitter: *mut wined3d_blitter = core::ptr::null_mut();

    blitter = malloc(core::mem::size_of::<wined3d_blitter>()) as *mut wined3d_blitter;
    if blitter.is_null() {
        return;
    }

    WINE_TRACE!("Created blitter %p.\n", blitter);

    (*blitter).ops = core::ptr::addr_of!(vk_blitter_ops) as *const wined3d_blitter_ops;
    (*blitter).next = *next;
    *next = blitter;
}

static mut vk_blitter_ops: wined3d_blitter_ops = unsafe {
    wined3d_blitter_ops {
        blitter_destroy: Some(
            vk_blitter_destroy
                as unsafe extern "C" fn(*mut wined3d_blitter, *mut wined3d_context) -> (),
        ),
        blitter_clear: Some(
            vk_blitter_clear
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
            vk_blitter_blit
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

static mut wined3d_texture_vk_ops: wined3d_texture_ops = unsafe {
    wined3d_texture_ops {
        texture_prepare_location: Some(
            wined3d_texture_vk_prepare_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut wined3d_context,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
        texture_load_location: Some(
            wined3d_texture_vk_load_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut wined3d_context,
                    uint32_t,
                ) -> BOOL,
        ),
        texture_unload_location: Some(
            wined3d_texture_vk_unload_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    *mut wined3d_context,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        texture_upload_data: Some(
            wined3d_texture_vk_upload_data
                as unsafe extern "C" fn(
                    *mut wined3d_context,
                    *const wined3d_const_bo_address,
                    *const wined3d_format,
                    *const wined3d_box,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        texture_download_data: Some(
            wined3d_texture_vk_download_data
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
