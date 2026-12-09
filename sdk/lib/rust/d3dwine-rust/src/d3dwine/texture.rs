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
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut WINED3D_READ_ONLY_BIND_MASK: uint32_t = (WINED3D_BIND_VERTEX_BUFFER
    | WINED3D_BIND_INDEX_BUFFER
    | WINED3D_BIND_CONSTANT_BUFFER
    | WINED3D_BIND_SHADER_RESOURCE
    | WINED3D_BIND_INDIRECT_BUFFER) as uint32_t;

static mut WINED3D_READ_ONLY_ACCESS_FLAGS: VkAccessFlags =
    (VK_ACCESS_INDIRECT_COMMAND_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_INDEX_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_UNIFORM_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_INPUT_ATTACHMENT_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_SHADER_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_COLOR_ATTACHMENT_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_TRANSFER_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_HOST_READ_BIT as ::core::ffi::c_int
        | VK_ACCESS_MEMORY_READ_BIT as ::core::ffi::c_int) as VkAccessFlags;

static mut wined3d_texture_sysmem_locations: uint32_t =
    (WINED3D_LOCATION_SYSMEM | WINED3D_LOCATION_BUFFER) as uint32_t;
static mut texture_resource_ops: wined3d_resource_ops = unsafe {
    wined3d_resource_ops {
        resource_incref: Some(
            texture_resource_incref as unsafe extern "C" fn(*mut wined3d_resource) -> ULONG,
        ),
        resource_decref: Some(
            texture_resource_decref as unsafe extern "C" fn(*mut wined3d_resource) -> ULONG,
        ),
        resource_preload: Some(
            texture_resource_preload as unsafe extern "C" fn(*mut wined3d_resource) -> (),
        ),
        resource_unload: Some(
            texture_resource_unload as unsafe extern "C" fn(*mut wined3d_resource) -> (),
        ),
        resource_get_sub_resource_count: Some(
            texture_resource_get_sub_resource_count
                as unsafe extern "C" fn(*mut wined3d_resource) -> ::core::ffi::c_uint,
        ),
        resource_sub_resource_get_desc: Some(
            texture_resource_sub_resource_get_desc
                as unsafe extern "C" fn(
                    *mut wined3d_resource,
                    ::core::ffi::c_uint,
                    *mut wined3d_sub_resource_desc,
                ) -> HRESULT,
        ),
        resource_sub_resource_get_map_pitch: Some(
            texture_resource_sub_resource_get_map_pitch
                as unsafe extern "C" fn(
                    *mut wined3d_resource,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_uint,
                    *mut ::core::ffi::c_uint,
                ) -> (),
        ),
        resource_sub_resource_map: Some(
            texture_resource_sub_resource_map
                as unsafe extern "C" fn(
                    *mut wined3d_resource,
                    ::core::ffi::c_uint,
                    *mut *mut ::core::ffi::c_void,
                    *const wined3d_box,
                    uint32_t,
                ) -> HRESULT,
        ),
        resource_sub_resource_unmap: Some(
            texture_resource_sub_resource_unmap
                as unsafe extern "C" fn(*mut wined3d_resource, ::core::ffi::c_uint) -> HRESULT,
        ),
    }
};

static mut wined3d_texture_no3d_ops: wined3d_texture_ops = unsafe {
    wined3d_texture_ops {
        texture_prepare_location: Some(
            wined3d_texture_no3d_prepare_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut wined3d_context,
                    ::core::ffi::c_uint,
                ) -> BOOL,
        ),
        texture_load_location: Some(
            wined3d_texture_no3d_load_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    ::core::ffi::c_uint,
                    *mut wined3d_context,
                    uint32_t,
                ) -> BOOL,
        ),
        texture_unload_location: Some(
            wined3d_texture_no3d_unload_location
                as unsafe extern "C" fn(
                    *mut wined3d_texture,
                    *mut wined3d_context,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
        texture_upload_data: Some(
            wined3d_texture_no3d_upload_data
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
            wined3d_texture_no3d_download_data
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
// WINE_DEFAULT_DEBUG_CHANNEL(d3d);
// WINE_DECLARE_DEBUG_CHANNEL(d3d_perf);
// WINE_DECLARE_DEBUG_CHANNEL(winediag);

pub const WINED3D_TEXTURE_DYNAMIC_MAP_THRESHOLD: u32 = 50;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct wined3d_texture_idx {
    pub texture: *mut wined3d_texture,
    pub sub_resource_idx: u32,
}
pub type Pwined3d_texture_idx = *mut wined3d_texture_idx;
pub type Pwined3d_rect_f = *mut wined3d_rect_f;
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_validate_sub_resource_idx(texture: *const wined3d_texture, sub_resource_idx: ::core::ffi::c_uint) -> bool {
    if sub_resource_idx < ((*texture).level_count as UINT).wrapping_mul((*texture).layer_count) {
        return true;
    }

    WARN!("Invalid sub-resource index %u.\n", sub_resource_idx);
    return false;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_can_use_pbo(
    texture: *const wined3d_texture,
    d3d_info: *const wined3d_d3d_info,
) -> BOOL {
    if (*d3d_info).pbo() == 0
        || (*(*texture).resource.format).conv_byte_count != 0
        || (*texture).resource.pin_sysmem() as ::core::ffi::c_int != 0
    {
        return (FALSE) as BOOL;
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_use_pbo(texture: *const wined3d_texture, d3d_info: *const wined3d_d3d_info) -> BOOL {
    if wined3d_texture_can_use_pbo(texture, d3d_info) == 0 {
        return (FALSE) as BOOL;
    }

    /* Use a PBO for dynamic textures and read-only staging textures. */
    return ((((*texture).resource.access & WINED3D_RESOURCE_ACCESS_CPU) == 0)
        && ((*texture).resource.usage & WINED3DUSAGE_DYNAMIC) != 0
        || (*texture).resource.access == (WINED3D_RESOURCE_ACCESS_CPU | WINED3D_RESOURCE_ACCESS_MAP_R)) as BOOL;
}



#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_translate_drawable_coords(texture: *const wined3d_texture, window: HWND, rect: *mut RECT) {
    let mut desc: *const wined3d_swapchain_desc = core::ptr::null();
    let mut drawable_height: u32;
    let mut offset: POINT = POINT {
        x: 0,
        y: 0,
    };

    if (*texture).swapchain.is_null() {
        return;
    }
    desc = core::ptr::addr_of!((*(*texture).swapchain).state.desc);

    if texture == (*(*texture).swapchain).front_buffer as *const wined3d_texture {
        ScreenToClient(window, core::ptr::addr_of_mut!(offset));
        OffsetRect(rect, offset.x, offset.y);
    }

    if (*desc).windowed == 0 {
        drawable_height = (*desc).backbuffer_height;
    } else {
        let mut client_rect: RECT = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        GetClientRect(window, core::ptr::addr_of_mut!(client_rect));
        drawable_height = (client_rect.bottom - client_rect.top) as u32;
    }

    (*rect).top = drawable_height.wrapping_sub((*rect).top as u32) as LONG;
    (*rect).bottom = drawable_height.wrapping_sub((*rect).bottom as u32) as LONG;
}


unsafe extern "C" fn wined3d_resource_access_from_location(mut location: uint32_t) -> uint32_t {
    match location {
        WINED3D_LOCATION_DISCARDED => return 0,
        WINED3D_LOCATION_SYSMEM => return WINED3D_RESOURCE_ACCESS_CPU,
        WINED3D_LOCATION_BUFFER
        | WINED3D_LOCATION_DRAWABLE
        | WINED3D_LOCATION_TEXTURE_RGB
        | WINED3D_LOCATION_TEXTURE_SRGB
        | WINED3D_LOCATION_RB_MULTISAMPLE
        | WINED3D_LOCATION_RB_RESOLVED => return WINED3D_RESOURCE_ACCESS_GPU,
        _ => {
            FIXME!("Unhandled location %#x.\n", location);
            return 0;
        }
    }
}










unsafe extern "C" fn wined3d_texture_evict_sysmem(texture: *mut wined3d_texture) {
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut sub_count: core::ffi::c_uint = 0;

    if ((*texture).flags & (WINED3D_TEXTURE_CONVERTED as uint32_t)) != 0
        || (*texture).resource.pin_sysmem() as core::ffi::c_int != 0
        || (*texture).download_count > (WINED3D_TEXTURE_DYNAMIC_MAP_THRESHOLD as core::ffi::c_uint)
    {
        return;
    }

    sub_count = ((*texture).level_count as UINT).wrapping_mul((*texture).layer_count)
        as core::ffi::c_uint;
    i = 0 as core::ffi::c_uint;
    while i < sub_count {
        sub_resource = (*texture).sub_resources.offset(i as isize) as *mut wined3d_texture_sub_resource;
        if (*sub_resource).locations == (WINED3D_LOCATION_SYSMEM as DWORD) {
            ERR!(
                "WINED3D_LOCATION_SYSMEM is the only location for sub-resource %u of texture %p.\n",
                i,
                texture
            );
        }
        (*sub_resource).locations &= !(WINED3D_LOCATION_SYSMEM as DWORD);
        i = i.wrapping_add(1);
    }
    wined3d_resource_free_sysmem(core::ptr::addr_of_mut!((*texture).resource));
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_validate_location(mut texture: *mut wined3d_texture, mut sub_resource_idx: ::core::ffi::c_uint, mut location: uint32_t) {
    let mut sub_resource: *mut wined3d_texture_sub_resource =
        ::core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut previous_locations: DWORD = 0;
    TRACE!(
        "texture %p, sub_resource_idx %u, location %s.\n",
        texture,
        sub_resource_idx,
        wined3d_debug_location(location)
    );
    sub_resource = (*texture).sub_resources.offset(sub_resource_idx as isize)
        as *mut wined3d_texture_sub_resource;
    previous_locations = (*sub_resource).locations;
    (*sub_resource).locations |= location as ::core::ffi::c_uint;
    if previous_locations == WINED3D_LOCATION_SYSMEM as DWORD
        && location != WINED3D_LOCATION_SYSMEM as uint32_t
        && {
            (*texture).sysmem_count = (*texture).sysmem_count.wrapping_sub(1);
            (*texture).sysmem_count == 0
        }
    {
        wined3d_texture_evict_sysmem(texture);
    }
    TRACE!(
        "New locations flags are %s.\n",
        wined3d_debug_location((*sub_resource).locations as uint32_t)
    );
}

pub unsafe extern "C" fn wined3d_texture_set_dirty(mut texture: *mut wined3d_texture) {
    (*texture).flags &= !(WINED3D_TEXTURE_RGB_VALID | WINED3D_TEXTURE_SRGB_VALID) as u32;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_invalidate_location(texture: *mut wined3d_texture, sub_resource_idx: ::core::ffi::c_uint, location: uint32_t) {
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut previous_locations: DWORD = 0;

    if location & ((WINED3D_LOCATION_TEXTURE_RGB as u32) | (WINED3D_LOCATION_TEXTURE_SRGB as u32)) != 0 {
        wined3d_texture_set_dirty(texture);
    }

    sub_resource = (*texture).sub_resources.offset(sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;
    previous_locations = (*sub_resource).locations;
    (*sub_resource).locations &= !location;
    if previous_locations != (WINED3D_LOCATION_SYSMEM as DWORD)
        && (*sub_resource).locations == (WINED3D_LOCATION_SYSMEM as DWORD)
    {
        (*texture).sysmem_count = (*texture).sysmem_count.wrapping_add(1);
    }

    if (*sub_resource).locations == 0 {
        ERR!(
            "Sub-resource %u of texture %p does not have any up to date location.\n",
            sub_resource_idx,
            texture
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_bo_address(texture: *const wined3d_texture, sub_resource_idx: ::core::ffi::c_uint, data: *mut wined3d_bo_address, location: uint32_t) {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture).sub_resources.offset(sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;

    if location == WINED3D_LOCATION_BUFFER {
        (*data).addr = core::ptr::null_mut();
        (*data).buffer_object = (*sub_resource).bo;
    } else {
        assert!(location == WINED3D_LOCATION_SYSMEM);
        if !(*sub_resource).user_memory.is_null() {
            (*data).addr = ((*sub_resource).user_memory as *mut core::ffi::c_void).cast();
        } else {
            (*data).addr = ((*texture).resource.heap_memory as *mut core::ffi::c_void).cast();
            (*data).addr = (*data).addr.offset((*sub_resource).offset as isize);
        }
        (*data).buffer_object = core::ptr::null_mut();
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_clear_dirty_regions(mut texture: *mut wined3d_texture) {
    let mut i: u32 = 0;
    TRACE!("texture %p\n", texture);
    if (*texture).dirty_regions.is_null() {
        return;
    }
    i = 0;
    while i < (*texture).layer_count {
        (*(*texture).dirty_regions.offset(i as isize)).box_count = 0;
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_load_location(texture: *mut wined3d_texture, sub_resource_idx: ::core::ffi::c_uint, context: *mut wined3d_context, location: uint32_t) -> BOOL {
    let mut current: DWORD = (*(*texture).sub_resources.offset(sub_resource_idx as isize)).locations;
    let mut ret: BOOL = 0;

    TRACE!(
        "texture %p, sub_resource_idx %u, context %p, location %s.\n",
        texture,
        sub_resource_idx,
        context,
        wined3d_debug_location(location)
    );
    TRACE!(
        "Current resource location %s.\n",
        wined3d_debug_location(current as uint32_t)
    );

    if current & location != 0 {
        TRACE!(
            "Location %s is already up to date.\n",
            wined3d_debug_location(location)
        );
        return (TRUE) as BOOL;
    }

    if WARN_ON!(__wine_dbch_d3d) != 0 {
        let mut required_access: uint32_t = wined3d_resource_access_from_location(location);
        if (*texture).resource.access as uint32_t & required_access != required_access {
            WARN!(
                "Operation requires %#x access, but texture only has %#x.\n",
                required_access,
                (*texture).resource.access
            );
        }
    }

    if current & WINED3D_LOCATION_DISCARDED != 0 {
        if wined3d_texture_prepare_location(texture, sub_resource_idx, context, location) == 0 {
            return (FALSE) as BOOL;
        }
        wined3d_texture_validate_location(texture, sub_resource_idx, location);
        wined3d_texture_invalidate_location(texture, sub_resource_idx, WINED3D_LOCATION_DISCARDED);
        return (TRUE) as BOOL;
    }

    if current == 0 {
        ERR!(
            "Sub-resource %u of texture %p does not have any up to date location.\n",
            sub_resource_idx,
            texture
        );
        wined3d_texture_validate_location(texture, sub_resource_idx, WINED3D_LOCATION_DISCARDED);
        return wined3d_texture_load_location(texture, sub_resource_idx, context, location);
    }

    if location & wined3d_texture_sysmem_locations != 0
        && current & (wined3d_texture_sysmem_locations | WINED3D_LOCATION_CLEARED) != 0
    {
        let mut source: wined3d_bo_address = wined3d_bo_address {
            buffer_object: core::ptr::null_mut::<wined3d_bo>(),
            addr: core::ptr::null_mut::<BYTE>(),
        };
        let mut destination: wined3d_bo_address = wined3d_bo_address {
            buffer_object: core::ptr::null_mut::<wined3d_bo>(),
            addr: core::ptr::null_mut::<BYTE>(),
        };
        let mut range: wined3d_range = wined3d_range { offset: 0, size: 0 };

        if wined3d_texture_prepare_location(texture, sub_resource_idx, context, location) == 0 {
            return (FALSE) as BOOL;
        }
        wined3d_texture_get_bo_address(
            texture,
            sub_resource_idx,
            core::ptr::addr_of_mut!(destination),
            location,
        );
        range.offset = 0;
        range.size = (*(*texture).sub_resources.offset(sub_resource_idx as isize)).size;

        if current & WINED3D_LOCATION_CLEARED != 0 {
            let mut level_idx: ::core::ffi::c_uint =
                sub_resource_idx.wrapping_rem((*texture).level_count);
            let mut map: wined3d_map_desc = wined3d_map_desc {
                row_pitch: 0,
                slice_pitch: 0,
                data: core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            let mut box_0: wined3d_box = wined3d_box {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
                front: 0,
                back: 0,
            };
            let mut c: wined3d_color = wined3d_color {
                r: 0.,
                g: 0.,
                b: 0.,
                a: 0.,
            };

            if (*(*texture).resource.format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize]
                & WINED3D_FORMAT_CAP_DEPTH_STENCIL
                != 0
            {
                c.r = (*(*texture).sub_resources.offset(sub_resource_idx as isize))
                    .clear_value
                    .__bindgen_anon_1.depth;
                c.g = (*(*texture).sub_resources.offset(sub_resource_idx as isize))
                    .clear_value
                    .__bindgen_anon_1.stencil as ::core::ffi::c_float;
                c.a = 0.0f32;
                c.b = c.a;
            } else {
                c = (*(*texture).sub_resources.offset(sub_resource_idx as isize))
                    .clear_value
                    .colour;
            }

            wined3d_texture_get_pitch(
                texture,
                level_idx,
                core::ptr::addr_of_mut!(map.row_pitch),
                core::ptr::addr_of_mut!(map.slice_pitch),
            );
            if !destination.buffer_object.is_null() {
                map.data = wined3d_context_map_bo_address(
                    context,
                    core::ptr::addr_of_mut!(destination),
                    range.size as size_t,
                    WINED3D_MAP_WRITE | WINED3D_MAP_DISCARD,
                );
            } else {
                map.data = destination.addr as *mut ::core::ffi::c_void;
            }

            wined3d_texture_get_level_box(texture, level_idx, core::ptr::addr_of_mut!(box_0));
            wined3d_resource_memory_colour_fill(
                core::ptr::addr_of_mut!((*texture).resource),
                core::ptr::addr_of_mut!(map),
                core::ptr::addr_of_mut!(c),
                core::ptr::addr_of_mut!(box_0),
                true,
            );

            if !destination.buffer_object.is_null() {
                wined3d_context_unmap_bo_address(
                    context,
                    core::ptr::addr_of_mut!(destination),
                    1,
                    core::ptr::addr_of_mut!(range),
                );
            }
        } else {
            wined3d_texture_get_bo_address(
                texture,
                sub_resource_idx,
                core::ptr::addr_of_mut!(source),
                current & wined3d_texture_sysmem_locations,
            );
            wined3d_context_copy_bo_address(
                context,
                core::ptr::addr_of_mut!(destination),
                core::ptr::addr_of_mut!(source),
                1,
                core::ptr::addr_of_mut!(range),
                WINED3D_MAP_WRITE | WINED3D_MAP_DISCARD,
            );
        }
        ret = (TRUE as i32);
    } else {
        ret = (*(*texture).texture_ops)
            .texture_load_location
            .unwrap_unchecked()(
            texture,
            sub_resource_idx,
            context,
            location,
        );
    }

    if ret != 0 {
        wined3d_texture_validate_location(texture, sub_resource_idx, location);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_memory(
    texture: *mut wined3d_texture,
    sub_resource_idx: core::ffi::c_uint,
    context: *mut wined3d_context,
    data: *mut wined3d_bo_address,
) {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture).sub_resources.offset(sub_resource_idx as isize);
    let mut locations: DWORD = (*sub_resource).locations;

    if locations & (WINED3D_LOCATION_DISCARDED | WINED3D_LOCATION_CLEARED) as DWORD != 0 {
        locations = (if wined3d_texture_use_pbo(texture, (*context).d3d_info) != 0 {
            WINED3D_LOCATION_BUFFER as DWORD
        } else {
            WINED3D_LOCATION_SYSMEM as DWORD
        });
        if wined3d_texture_load_location(texture, sub_resource_idx, context, locations as uint32_t) == 0 {
            (*data).buffer_object = core::ptr::null_mut();
            (*data).addr = core::ptr::null_mut();
            return;
        }
    }
    if locations & WINED3D_LOCATION_BUFFER as DWORD != 0 {
        wined3d_texture_get_bo_address(texture, sub_resource_idx, data, WINED3D_LOCATION_BUFFER as uint32_t);
        return;
    }

    if locations & WINED3D_LOCATION_SYSMEM as DWORD != 0 {
        wined3d_texture_get_bo_address(texture, sub_resource_idx, data, WINED3D_LOCATION_SYSMEM as uint32_t);
        return;
    }

    ERR!("Unexpected locations %s.\n", wined3d_debug_location(locations as uint32_t));
    (*data).addr = core::ptr::null_mut();
    (*data).buffer_object = core::ptr::null_mut();
}



unsafe extern "C" fn wined3d_texture_unload_location(texture: *mut wined3d_texture, context: *mut wined3d_context, location: u32) {
    ((*(*texture).texture_ops).texture_unload_location.unwrap_unchecked())(texture, context, location);
}

unsafe extern "C" fn wined3d_texture_update_map_binding(texture: *mut wined3d_texture) {
    let sub_count: ::core::ffi::c_uint = (*texture)
        .level_count
        .wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);
    let device: *mut wined3d_device = (*texture).resource.device;
    let map_binding: DWORD = (*texture).update_map_binding;
    let mut context: *mut wined3d_context;
    let mut i: ::core::ffi::c_uint;

    context = context_acquire(device, core::ptr::null_mut::<wined3d_texture>(), 0);

    i = 0;
    while i < sub_count {
        if (*(*texture).sub_resources.add(i as usize)).locations == (*texture).resource.map_binding as DWORD
            && wined3d_texture_load_location(texture, i, context, map_binding as uint32_t) == 0
        {
            ERR!("Failed to load location %s.\n", wined3d_debug_location(map_binding as uint32_t));
        }
        i = i.wrapping_add(1);
    }

    if (*texture).resource.map_binding as ::core::ffi::c_int == (WINED3D_LOCATION_BUFFER as i32) {
        wined3d_texture_unload_location(texture, context, WINED3D_LOCATION_BUFFER as ::core::ffi::c_uint);
    }

    context_release(context);

    (*texture).resource.map_binding = map_binding as WORD;
    (*texture).update_map_binding = 0;
}








unsafe extern "C" fn wined3d_texture_dirty_region_add(
    mut texture: *mut wined3d_texture,
    mut layer: ::core::ffi::c_uint,
    mut box_0: *const wined3d_box,
) {
    let mut regions: *mut wined3d_dirty_regions = ::core::ptr::null_mut::<wined3d_dirty_regions>();
    let mut count: ::core::ffi::c_uint = 0;
    if (*texture).dirty_regions.is_null() {
        return;
    }
    regions = (*texture).dirty_regions.offset(layer as isize) as *mut wined3d_dirty_regions
        as *mut wined3d_dirty_regions;
    count = (*regions).box_count.wrapping_add(1 as ::core::ffi::c_uint);
    if count >= WINED3D_MAX_DIRTY_REGION_COUNT as ::core::ffi::c_uint
        || box_0.is_null()
        || (*box_0).left == 0
            && (*box_0).top == 0
            && (*box_0).front == 0
            && (*box_0).right == (*texture).resource.width
            && (*box_0).bottom == (*texture).resource.height
            && (*box_0).back == (*texture).resource.depth
    {
        (*regions).box_count = WINED3D_MAX_DIRTY_REGION_COUNT as ::core::ffi::c_uint;
        return;
    }
    if wined3d_array_reserve(
        &raw mut (*regions).boxes as *mut *mut ::core::ffi::c_void,
        &raw mut (*regions).boxes_size,
        count as SIZE_T,
        ::core::mem::size_of::<wined3d_box>() as SIZE_T,
    ) == 0
    {
        ERR!("Failed to grow boxes array, marking entire texture dirty.\n");
        (*regions).box_count = WINED3D_MAX_DIRTY_REGION_COUNT as ::core::ffi::c_uint;
        return;
    }
    let fresh15 = (*regions).box_count;
    (*regions).box_count = (*regions).box_count.wrapping_add(1);
    *(*regions).boxes.offset(fresh15 as isize) = *box_0;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_sub_resources_destroyed(texture: *mut wined3d_texture) {
    let mut sub_count: ::core::ffi::c_uint = (*texture)
        .level_count
        .wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);
    let mut sub_resource: *mut wined3d_texture_sub_resource =
        core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < sub_count {
        sub_resource = (*texture).sub_resources.offset(i as isize)
            as *mut wined3d_texture_sub_resource
            as *mut wined3d_texture_sub_resource;
        if !(*sub_resource).parent.is_null() {
            WINE_TRACE!("sub-resource %u.\n", i);
            (*(*sub_resource).parent_ops)
                .wined3d_object_destroyed
                .unwrap_unchecked()((*sub_resource).parent);
            (*sub_resource).parent = core::ptr::null_mut();
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn wined3d_texture_create_dc(mut object: *mut ::core::ffi::c_void) {
    let idx: *const wined3d_texture_idx = object as *const wined3d_texture_idx;
    let mut context: *mut wined3d_context = ::core::ptr::null_mut::<wined3d_context>();
    let mut sub_resource_idx: ::core::ffi::c_uint = 0;
    let mut level: ::core::ffi::c_uint = 0;
    let mut format: *const wined3d_format = ::core::ptr::null::<wined3d_format>();
    let mut row_pitch: ::core::ffi::c_uint = 0;
    let mut slice_pitch: ::core::ffi::c_uint = 0;
    let mut texture: *mut wined3d_texture = ::core::ptr::null_mut::<wined3d_texture>();
    let mut dc_info: *mut wined3d_dc_info = ::core::ptr::null_mut::<wined3d_dc_info>();
    let mut data: wined3d_bo_address = wined3d_bo_address {
        buffer_object: ::core::ptr::null_mut::<wined3d_bo>(),
        addr: ::core::ptr::null_mut::<BYTE>(),
    };
    let mut desc: D3DKMT_CREATEDCFROMMEMORY = core::mem::zeroed();
    let mut device: *mut wined3d_device = ::core::ptr::null_mut::<wined3d_device>();
    let mut status: NTSTATUS = 0;

    texture = (*idx).texture;
    sub_resource_idx = (*idx).sub_resource_idx;
    level = sub_resource_idx.wrapping_rem((*texture).level_count);
    device = (*texture).resource.device;

    format = (*texture).resource.format;
    if (*format).ddi_format as u64 == 0 {
        WARN!("Cannot create a DC for format %s.\n", debug_d3dformat((*format).id));
        return;
    }

    if (*texture).dc_info.is_null() {
        let sub_count: ::core::ffi::c_uint = (*texture)
            .level_count
            .wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);

        (*texture).dc_info = calloc(
            (sub_count as size_t) as _,
            (core::mem::size_of::<wined3d_dc_info>() as size_t) as _,
        ) as *mut wined3d_texture_wined3d_dc_info;
        if (*texture).dc_info.is_null() {
            ERR!("Failed to allocate DC info.\n");
            return;
        }
    }

    if ((*(*texture).sub_resources.add(sub_resource_idx as usize)).locations
        & (*texture).resource.map_binding as DWORD)
        == 0
    {
        context = context_acquire(
            device,
            ::core::ptr::null_mut::<wined3d_texture>(),
            0,
        );
        wined3d_texture_load_location(
            texture,
            sub_resource_idx,
            context,
            (*texture).resource.map_binding as uint32_t,
        );
    }

    if !(*texture).dirty_regions.is_null() {
        wined3d_texture_dirty_region_add(
            texture,
            sub_resource_idx.wrapping_div((*texture).level_count),
            ::core::ptr::null::<wined3d_box>(),
        );
    }

    wined3d_texture_invalidate_location(
        texture,
        sub_resource_idx,
        !((*texture).resource.map_binding as ::core::ffi::c_int) as uint32_t,
    );
    wined3d_texture_get_pitch(
        texture,
        level,
        core::ptr::addr_of_mut!(row_pitch),
        core::ptr::addr_of_mut!(slice_pitch),
    );
    wined3d_texture_get_bo_address(
        texture,
        sub_resource_idx,
        core::ptr::addr_of_mut!(data),
        (*texture).resource.map_binding as uint32_t,
    );
    if !data.buffer_object.is_null() {
        if context.is_null() {
            context = context_acquire(
                device,
                ::core::ptr::null_mut::<wined3d_texture>(),
                0,
            );
        }
        desc.pMemory = wined3d_context_map_bo_address(
            context,
            core::ptr::addr_of_mut!(data),
            (*(*texture).sub_resources.add(sub_resource_idx as usize)).size as size_t,
            WINED3D_MAP_READ | WINED3D_MAP_WRITE,
        );
    } else {
        desc.pMemory = data.addr as *mut ::core::ffi::c_void;
    }

    if !context.is_null() {
        context_release(context);
    }

    desc.Format = (*format).ddi_format;
    desc.Width = wined3d_texture_get_level_width(texture, level) as UINT;
    desc.Height = wined3d_texture_get_level_height(texture, level) as UINT;
    desc.Pitch = row_pitch as UINT;
    desc.hDeviceDc = CreateCompatibleDC(::core::ptr::null_mut::<HDC__>());
    desc.pColorTable = ::core::ptr::null_mut::<PALETTEENTRY>();

    status = D3DKMTCreateDCFromMemory(core::ptr::addr_of_mut!(desc)) as NTSTATUS;
    DeleteDC(desc.hDeviceDc);
    if status != 0 {
        WARN!("Failed to create DC, status %#lx.\n", status);
        return;
    }

    dc_info = (*texture).dc_info.add(sub_resource_idx as usize) as *mut wined3d_dc_info;
    (*dc_info).dc = desc.hDc;
    (*dc_info).bitmap = desc.hBitmap as HBITMAP;

    TRACE!(
        "Created DC %p, bitmap %p for texture %p, %u.\n",
        (*dc_info).dc,
        (*dc_info).bitmap,
        texture,
        sub_resource_idx
    );
}

unsafe extern "C" fn wined3d_texture_destroy_dc(object: *mut core::ffi::c_void) {
    let idx: *const wined3d_texture_idx = object as *const wined3d_texture_idx;
    let mut destroy_desc: D3DKMT_DESTROYDCFROMMEMORY = D3DKMT_DESTROYDCFROMMEMORY {
        hDc: core::ptr::null_mut(),
        hBitmap: core::ptr::null_mut(),
    };
    let mut context: *mut wined3d_context = core::ptr::null_mut();
    let mut texture: *mut wined3d_texture = core::ptr::null_mut();
    let mut dc_info: *mut wined3d_dc_info = core::ptr::null_mut();
    let mut data: wined3d_bo_address = wined3d_bo_address {
        buffer_object: core::ptr::null_mut(),
        addr: core::ptr::null_mut(),
    };
    let mut sub_resource_idx: core::ffi::c_uint = 0;
    let mut device: *mut wined3d_device = core::ptr::null_mut();
    let mut range: wined3d_range = wined3d_range { offset: 0, size: 0 };
    let mut status: NTSTATUS;

    texture = (*idx).texture;
    sub_resource_idx = (*idx).sub_resource_idx;
    device = (*texture).resource.device;
    dc_info = (*texture).dc_info.offset(sub_resource_idx as isize) as *mut wined3d_dc_info;

    if (*dc_info).dc.is_null() {
        ERR!("Sub-resource {%p, %u} has no DC.\n", texture, sub_resource_idx);
        return;
    }

    destroy_desc.hDc = (*dc_info).dc;
    destroy_desc.hBitmap = (*dc_info).bitmap as HANDLE;
    status = D3DKMTDestroyDCFromMemory(&raw mut destroy_desc) as NTSTATUS;
    if status != 0 {
        ERR!("Failed to destroy dc, status %#lx.\n", status);
    }
    (*dc_info).dc = core::ptr::null_mut();
    (*dc_info).bitmap = core::ptr::null_mut();

    wined3d_texture_get_bo_address(
        texture,
        sub_resource_idx,
        &raw mut data,
        (*texture).resource.map_binding as uint32_t,
    );
    if !data.buffer_object.is_null() {
        context = context_acquire(device, core::ptr::null_mut(), 0);
        range.offset = 0;
        range.size = (*(*texture).sub_resources.offset(sub_resource_idx as isize)).size;
        wined3d_context_unmap_bo_address(context, &raw mut data, 1, &raw mut range);
        context_release(context);
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_set_swapchain(
    texture: *mut wined3d_texture,
    swapchain: *mut wined3d_swapchain,
) {
    (*texture).swapchain = swapchain;
    wined3d_resource_update_draw_binding(core::ptr::addr_of_mut!((*texture).resource));
}




#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_incref(mut texture: *mut wined3d_texture) -> ULONG {
    let mut refcount: ::core::ffi::c_uint = 0;
    // TRACE(...) debug-channel calls from the anchor are elided: the debug channel
    // globals and ros_dbg_log are not part of this crate's import set.
    refcount = InterlockedIncrement(
        &raw mut (*texture).resource.ref_ as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ::core::ffi::c_uint;
    // TRACE(...) debug-channel call elided (see above).
    return refcount as ULONG;
}

unsafe extern "C" fn wined3d_texture_destroy_object(mut object: *mut ::core::ffi::c_void) {
    let mut texture: *mut wined3d_texture = object as *mut wined3d_texture;
    let mut resource: *mut wined3d_resource = ::core::ptr::null_mut::<wined3d_resource>();
    let mut dc_info: *mut wined3d_dc_info = ::core::ptr::null_mut::<wined3d_dc_info>();
    let mut sub_count: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("texture %p.\n", texture);
    resource = &raw mut (*texture).resource;
    sub_count = ((*texture).level_count as UINT).wrapping_mul((*texture).layer_count)
        as ::core::ffi::c_uint;
    dc_info = (*texture).dc_info as *mut wined3d_dc_info;
    if !dc_info.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < sub_count {
            if !(*dc_info.offset(i as isize)).dc.is_null() {
                let mut texture_idx: wined3d_texture_idx = wined3d_texture_idx {
                    texture: texture,
                    sub_resource_idx: i,
                };
                wined3d_texture_destroy_dc(&raw mut texture_idx as *mut ::core::ffi::c_void);
            }
            i = i.wrapping_add(1);
        }
        free(dc_info as *mut ::core::ffi::c_void);
    }
    if !(*texture).overlay_info.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < sub_count {
            let mut info: *mut wined3d_overlay_info =
                (*texture).overlay_info.offset(i as isize) as *mut wined3d_overlay_info;
            let mut overlay: *mut wined3d_overlay_info =
                ::core::ptr::null_mut::<wined3d_overlay_info>();
            let mut cur: *mut wined3d_overlay_info =
                ::core::ptr::null_mut::<wined3d_overlay_info>();
            list_remove(&raw mut (*info).entry);
            overlay = ((*info).overlays.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(wined3d_overlay_info, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut wined3d_overlay_info;
            cur = ((*overlay).entry.next as *mut ::core::ffi::c_char).offset(
                -(core::mem::offset_of!(wined3d_overlay_info, entry)
                    as ::core::ffi::c_ulonglong as isize),
            ) as *mut wined3d_overlay_info;
            while &raw mut (*overlay).entry != &raw mut (*info).overlays {
                list_remove(&raw mut (*overlay).entry);
                overlay = cur;
                cur = ((*overlay).entry.next as *mut ::core::ffi::c_char).offset(
                    -(core::mem::offset_of!(wined3d_overlay_info, entry)
                        as ::core::ffi::c_ulonglong as isize),
                ) as *mut wined3d_overlay_info;
            }
            i = i.wrapping_add(1);
        }
        free((*texture).overlay_info as *mut ::core::ffi::c_void);
    }
    if !(*texture).dirty_regions.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while i < (*texture).layer_count {
            free(
                (*(*texture).dirty_regions.offset(i as isize)).boxes as *mut ::core::ffi::c_void,
            );
            i = i.wrapping_add(1);
        }
        free((*texture).dirty_regions as *mut ::core::ffi::c_void);
    }
    if (*resource).access & WINED3D_RESOURCE_ACCESS_CPU != 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < sub_count {
            wined3d_texture_validate_location(texture, i, WINED3D_LOCATION_DISCARDED as uint32_t);
            wined3d_texture_invalidate_location(texture, i, !(WINED3D_LOCATION_DISCARDED) as uint32_t);
            i = i.wrapping_add(1);
        }
    }
    (*(*resource).resource_ops)
        .resource_unload
        .unwrap_unchecked()(resource);
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_cleanup(texture: *mut wined3d_texture) {
    wined3d_cs_destroy_object(
        (*(*texture).resource.device).cs as *mut wined3d_cs,
        Some(wined3d_texture_destroy_object as unsafe extern "C" fn(*mut core::ffi::c_void)),
        texture as *mut core::ffi::c_void,
    );
    resource_cleanup(core::ptr::addr_of_mut!((*texture).resource));
}

unsafe extern "C" fn wined3d_texture_cleanup_sync(texture: *mut wined3d_texture) {
    wined3d_texture_sub_resources_destroyed(texture);
    wined3d_texture_cleanup(texture);
    wined3d_resource_wait_idle(core::ptr::addr_of_mut!((*texture).resource));
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_decref(texture: *mut wined3d_texture) -> ULONG {
    let mut i: u32;
    let mut sub_resource_count: u32;
    let mut refcount: u32;

    refcount = InterlockedDecrement(core::ptr::addr_of_mut!((*texture).resource.ref_)) as u32;

    if refcount == 0 {
        let in_cs_thread: bool =
            GetCurrentThreadId() == (*(*(*texture).resource.device).cs).thread_id;

        if !(*texture).identity_srv.is_null() {
            assert!(!in_cs_thread);
            wined3d_shader_resource_view_destroy((*texture).identity_srv);
        }

        /* This is called from the CS thread to destroy temporary textures. */
        if !in_cs_thread {
            wined3d_mutex_lock();
        }
        /* Wait for the texture to become idle if it's using user memory,
         * since the application is allowed to free that memory once the
         * texture is destroyed. Note that this implies that
         * the destroy handler can't access that memory either. */
        sub_resource_count = ((*texture).layer_count as u32).wrapping_mul((*texture).level_count);
        i = 0;
        while i < sub_resource_count {
            if !(*(*texture).sub_resources.offset(i as isize))
                .user_memory
                .is_null()
            {
                wined3d_resource_wait_idle(core::ptr::addr_of_mut!((*texture).resource));
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
        ((*(*(*(*texture).resource.device).adapter).adapter_ops).adapter_destroy_texture)
            .unwrap_unchecked()(texture);
        if !in_cs_thread {
            wined3d_mutex_unlock();
        }
    }

    return refcount as ULONG;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_resource(texture: *mut wined3d_texture) -> *mut wined3d_resource {
    // TRACE in the anchor is a debug-channel log; the C source here has no such statement.
    core::ptr::addr_of_mut!((*texture).resource)
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_load(texture: *mut wined3d_texture, context: *mut wined3d_context, mut srgb: BOOL) {
    let mut sub_count: UINT = ((*texture).level_count as UINT).wrapping_mul((*texture).layer_count);
    let mut flag: DWORD = 0;
    let mut i: UINT = 0;

    if needs_separate_srgb_gl_texture(context, texture) == 0 {
        srgb = (FALSE as i32);
    }

    if srgb != 0 {
        flag = WINED3D_TEXTURE_SRGB_VALID;
    } else {
        flag = WINED3D_TEXTURE_RGB_VALID;
    }

    if (*texture).flags & flag as uint32_t != 0 {
        return;
    }

    /* Reload the surfaces if the texture is marked dirty. */
    i = 0;
    while i < sub_count {
        if wined3d_texture_load_location(
            texture,
            i,
            context,
            if srgb != 0 {
                WINED3D_LOCATION_TEXTURE_SRGB
            } else {
                WINED3D_LOCATION_TEXTURE_RGB
            },
        ) == 0
        {
            ERR!("Failed to load location (srgb %#x).\n", srgb);
        }
        i = i.wrapping_add(1);
    }
    (*texture).flags |= flag as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_parent(
    texture: *const wined3d_texture,
) -> *mut core::ffi::c_void {
    TRACE!("texture %p.\n", texture);
    return (*texture).resource.parent;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_pitch(
    texture: *const wined3d_texture,
    level: ::core::ffi::c_uint,
    row_pitch: *mut ::core::ffi::c_uint,
    slice_pitch: *mut ::core::ffi::c_uint,
) {
    let resource: *const wined3d_resource = core::ptr::addr_of!((*texture).resource);
    let width: ::core::ffi::c_uint = wined3d_texture_get_level_width(texture, level);
    let height: ::core::ffi::c_uint = wined3d_texture_get_level_height(texture, level);

    if (*texture).row_pitch != 0 {
        *row_pitch = (*texture).row_pitch;
        *slice_pitch = (*texture).slice_pitch;
        return;
    }

    wined3d_format_calculate_pitch(
        (*resource).format,
        (*(*resource).device).surface_alignment as ::core::ffi::c_uint,
        width,
        height,
        row_pitch,
        slice_pitch,
    );
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_lod(texture: *const wined3d_texture) -> u32 {
    // TRACE("texture %p, returning %u.\n", texture, texture->lod);
    (*texture).lod
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_set_lod(texture: *mut wined3d_texture, lod: u32) -> u32 {
    let mut lod: u32 = lod;
    let old: u32 = (*texture).lod;
    let resource: *mut wined3d_resource = core::ptr::addr_of_mut!((*texture).resource);
    if ((*resource).usage & WINED3DUSAGE_MANAGED) == 0 {
        return 0;
    }
    if lod >= (*texture).level_count {
        lod = (*texture).level_count.wrapping_sub(1);
    }
    (*texture).lod = lod;
    return old;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_level_count(
    texture: *const wined3d_texture,
) -> UINT {
    // TRACE("texture %p, returning %u.\n", texture, texture->level_count);
    (*texture).level_count
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_set_color_key(
    texture: *mut wined3d_texture,
    flags: uint32_t,
    color_key: *const wined3d_color_key,
) -> HRESULT {
    let device: *mut wined3d_device = (*texture).resource.device;
    let all_flags: DWORD = WINED3D_CKEY_DST_BLT | WINED3D_CKEY_DST_OVERLAY
        | WINED3D_CKEY_SRC_BLT | WINED3D_CKEY_SRC_OVERLAY;

    if flags & !all_flags != 0 {
        WARN!("Invalid flags passed, returning WINED3DERR_INVALIDCALL.\n");
        return WINED3DERR_INVALIDCALL;
    }

    if !color_key.is_null() {
        if (flags & WINED3D_CKEY_SRC_BLT) != 0 {
            (*texture).src_blt_color_key = *color_key;
        }
        (*texture).color_key_flags |= flags;
    } else {
        (*texture).color_key_flags &= !flags;
    }

    wined3d_cs_emit_set_color_key(
        (*device).cs as *mut wined3d_cs,
        texture,
        flags as WORD,
        color_key,
    );

    return WINED3D_OK;
}


#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_update_desc(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    mem: *mut ::core::ffi::c_void,
    mut pitch: ::core::ffi::c_uint,
) -> HRESULT {
    let mut current_row_pitch: ::core::ffi::c_uint = 0;
    let mut current_slice_pitch: ::core::ffi::c_uint = 0;
    let mut width: ::core::ffi::c_uint = 0;
    let mut height: ::core::ffi::c_uint = 0;
    let mut sub_resource: *mut wined3d_texture_sub_resource =
        ::core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut level: ::core::ffi::c_uint = 0;
    let mut sub_resource_count: ::core::ffi::c_uint = 0;
    let mut format: *const wined3d_format = ::core::ptr::null::<wined3d_format>();
    let mut device: *mut wined3d_device = ::core::ptr::null_mut::<wined3d_device>();
    let mut slice_pitch: ::core::ffi::c_uint = 0;
    let mut update_memory_only: bool = false;
    let mut create_dib: bool = false;

    device = (*texture).resource.device;
    format = (*texture).resource.format;
    level = sub_resource_idx % (*texture).level_count;
    sub_resource_count = ((*texture).level_count as UINT).wrapping_mul((*texture).layer_count)
        as ::core::ffi::c_uint;

    width = wined3d_texture_get_level_width(texture, level);
    height = wined3d_texture_get_level_height(texture, level);
    if pitch != 0 {
        slice_pitch = height.wrapping_mul(pitch);
    } else {
        wined3d_format_calculate_pitch(
            format,
            1,
            width,
            height,
            core::ptr::addr_of_mut!(pitch),
            core::ptr::addr_of_mut!(slice_pitch),
        );
    }

    wined3d_texture_get_pitch(
        texture,
        level,
        core::ptr::addr_of_mut!(current_row_pitch),
        core::ptr::addr_of_mut!(current_slice_pitch),
    );
    update_memory_only = pitch == current_row_pitch && slice_pitch == current_slice_pitch;

    if sub_resource_count > 1 && !update_memory_only {
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).resource.type_ as ::core::ffi::c_uint != WINED3D_RTYPE_TEXTURE_2D {
        WARN!(
            "Not supported on %s.\n",
            debug_d3dresourcetype((*texture).resource.type_)
        );
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).resource.map_count != 0 {
        WARN!("Texture is mapped.\n");
        return WINED3DERR_INVALIDCALL;
    }

    /* We have no way of supporting a pitch that is not a multiple of the pixel
     * byte width short of uploading the texture row-by-row.
     * Fortunately that's not an issue since D3D9Ex doesn't allow a custom pitch
     * for user-memory textures (it always expects packed data) while DirectDraw
     * requires a 4-byte aligned pitch and doesn't support texture formats
     * larger than 4 bytes per pixel nor any format using 3 bytes per pixel.
     * This check is here to verify that the assumption holds. */
    if (pitch as UINT).wrapping_rem((*format).byte_count) != 0 {
        WARN!("Pitch unsupported, not a multiple of the texture format byte width.\n");
        return WINED3DERR_INVALIDCALL;
    }

    if (*device).d3d_initialized() != 0 {
        wined3d_cs_emit_unload_resource(
            (*device).cs as *mut wined3d_cs,
            core::ptr::addr_of_mut!((*texture).resource),
        );
    }
    wined3d_resource_wait_idle(core::ptr::addr_of_mut!((*texture).resource));

    if !(*texture).dc_info.is_null()
        && !(*(*texture).dc_info.offset(0 as isize))
            .dc
            .is_null()
    {
        let mut texture_idx: wined3d_texture_idx = wined3d_texture_idx {
            texture: texture,
            sub_resource_idx: sub_resource_idx,
        };

        wined3d_cs_destroy_object(
            (*device).cs as *mut wined3d_cs,
            Some(
                wined3d_texture_destroy_dc as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
            core::ptr::addr_of_mut!(texture_idx) as *mut ::core::ffi::c_void,
        );
        wined3d_cs_finish((*device).cs as *mut wined3d_cs, WINED3D_CS_QUEUE_DEFAULT);
        create_dib = true;
    }

    (*(*texture).sub_resources.offset(sub_resource_idx as isize)).user_memory = mem;

    if update_memory_only {
        i = 0;
        while i < sub_resource_count {
            if (*(*texture).sub_resources.offset(i as isize))
                .user_memory
                .is_null()
            {
                break;
            }
            i = i.wrapping_add(1);
        }

        if i == sub_resource_count {
            wined3d_resource_free_sysmem(core::ptr::addr_of_mut!((*texture).resource));
        }
    } else {
        wined3d_resource_free_sysmem(core::ptr::addr_of_mut!((*texture).resource));

        sub_resource = (*texture).sub_resources.offset(sub_resource_idx as isize)
            as *mut wined3d_texture_sub_resource;

        (*texture).row_pitch = pitch;
        (*texture).slice_pitch = slice_pitch;

        if ((*texture).resource.access & WINED3D_RESOURCE_ACCESS_CPU) == 0
            && ((*texture).resource.usage & (WINED3DUSAGE_VIDMEM_ACCOUNTING as uint32_t)) != 0
        {
            adapter_adjust_memory(
                (*device).adapter,
                (*texture).slice_pitch as INT64 - (*texture).resource.size as INT64,
            );
        }
        (*texture).resource.size = (*texture).slice_pitch as UINT;
        (*sub_resource).size = (*texture).slice_pitch;
        (*sub_resource).locations = WINED3D_LOCATION_DISCARDED as DWORD;
    }

    if mem.is_null()
        && wined3d_resource_prepare_sysmem(core::ptr::addr_of_mut!((*texture).resource)) == 0
    {
        ERR!("Failed to allocate resource memory.\n");
    }

    wined3d_texture_validate_location(texture, sub_resource_idx, WINED3D_LOCATION_SYSMEM as uint32_t);
    wined3d_texture_invalidate_location(
        texture,
        sub_resource_idx,
        !(WINED3D_LOCATION_SYSMEM as uint32_t),
    );

    if create_dib {
        let mut texture_idx_0: wined3d_texture_idx = wined3d_texture_idx {
            texture: texture,
            sub_resource_idx: sub_resource_idx,
        };

        wined3d_cs_init_object(
            (*device).cs as *mut wined3d_cs,
            Some(wined3d_texture_create_dc as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
            core::ptr::addr_of_mut!(texture_idx_0) as *mut ::core::ffi::c_void,
        );
        wined3d_cs_finish((*device).cs as *mut wined3d_cs, WINED3D_CS_QUEUE_DEFAULT);
    }

    return WINED3D_OK;
}



unsafe extern "C" fn wined3d_texture_force_reload(texture: *mut wined3d_texture) {
    let sub_count: ::core::ffi::c_uint = (*texture)
        .level_count
        .wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);
    let mut i: ::core::ffi::c_uint = 0;
    (*texture).flags &= !(WINED3D_TEXTURE_RGB_ALLOCATED
        | WINED3D_TEXTURE_SRGB_ALLOCATED
        | WINED3D_TEXTURE_CONVERTED) as uint32_t;
    (*texture).async_.flags &= !WINED3D_TEXTURE_ASYNC_COLOR_KEY as uint32_t;
    i = 0 as ::core::ffi::c_uint;
    while i < sub_count {
        wined3d_texture_invalidate_location(
            texture,
            i,
            (WINED3D_LOCATION_TEXTURE_RGB | WINED3D_LOCATION_TEXTURE_SRGB) as uint32_t,
        );
        i = i.wrapping_add(1);
    }
}



#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_prepare_location(texture: *mut wined3d_texture, sub_resource_idx: ::core::ffi::c_uint, context: *mut wined3d_context, location: uint32_t) -> BOOL {
    return (*(*texture).texture_ops)
        .texture_prepare_location
        .unwrap_unchecked()(
        texture, sub_resource_idx, context, location
    );
}

unsafe extern "C" fn wined3d_texture_get_sub_resource(
    texture: *mut wined3d_texture,
    sub_resource_idx: u32,
) -> *mut wined3d_texture_sub_resource {
    if !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx) {
        return core::ptr::null_mut();
    }
    return (*texture).sub_resources.offset(sub_resource_idx as isize) as *mut wined3d_texture_sub_resource;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_add_dirty_region(
    texture: *mut wined3d_texture,
    layer: UINT,
    dirty_region: *const wined3d_box,
) -> HRESULT {
    if layer >= (*texture).layer_count {
        WARN!("Invalid layer %u specified.\n", layer);
        return WINED3DERR_INVALIDCALL;
    }

    if !dirty_region.is_null()
        && (wined3d_resource_check_box_dimensions(core::ptr::addr_of_mut!((*texture).resource), 0, dirty_region)) < 0
    {
        WARN!("Invalid dirty_region %s specified.\n", debug_box(dirty_region));
        return WINED3DERR_INVALIDCALL;
    }

    wined3d_texture_dirty_region_add(texture, layer, dirty_region);
    wined3d_cs_emit_add_dirty_texture_region((*(*texture).resource.device).cs, texture, layer);

    return WINED3D_OK;
}































#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_from_resource(resource: *mut wined3d_resource) -> *mut wined3d_texture {
    texture_from_resource(resource)
}

unsafe extern "C" fn texture_resource_incref(resource: *mut wined3d_resource) -> ULONG {
    return wined3d_texture_incref(texture_from_resource(resource));
}

unsafe extern "C" fn texture_resource_decref(resource: *mut wined3d_resource) -> ULONG {
    return wined3d_texture_decref(texture_from_resource(resource));
}

unsafe extern "C" fn texture_resource_preload(resource: *mut wined3d_resource) {
    let texture: *mut wined3d_texture = texture_from_resource(resource);
    let mut context: *mut wined3d_context;

    context = context_acquire((*resource).device, core::ptr::null_mut(), 0);
    wined3d_texture_load(texture, context, ((*texture).flags & WINED3D_TEXTURE_IS_SRGB) as BOOL);
    context_release(context);
}

unsafe extern "C" fn texture_resource_unload(resource: *mut wined3d_resource) {
    let mut texture: *mut wined3d_texture = texture_from_resource(resource);
    let mut device: *mut wined3d_device = (*resource).device;
    let mut location: ::core::ffi::c_uint = (*resource).map_binding as ::core::ffi::c_uint;
    let mut context: *mut wined3d_context = core::ptr::null_mut();
    let mut sub_count: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;

    /* D3D is not initialised, so no GPU locations should currently exist.
     * Moreover, we may not be able to acquire a valid context. */
    if (*device).d3d_initialized() == 0 {
        return;
    }

    context = context_acquire(device, core::ptr::null_mut(), 0);

    if location == WINED3D_LOCATION_BUFFER {
        location = WINED3D_LOCATION_SYSMEM;
    }

    sub_count = ((*texture).level_count as ::core::ffi::c_uint)
        .wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);
    i = 0;
    while i < sub_count {
        if ((*resource).access & WINED3D_RESOURCE_ACCESS_CPU) != 0
            && wined3d_texture_load_location(texture, i, context, location) != 0
        {
            wined3d_texture_invalidate_location(texture, i, !location);
        } else {
            if ((*resource).access & WINED3D_RESOURCE_ACCESS_CPU) != 0 {
                ERR!(
                    "Discarding %s %p sub-resource %u with resource access %s.\n",
                    debug_d3dresourcetype((*resource).type_),
                    resource,
                    i,
                    wined3d_debug_resource_access((*resource).access as u32)
                );
            }
            wined3d_texture_validate_location(texture, i, WINED3D_LOCATION_DISCARDED);
            wined3d_texture_invalidate_location(texture, i, !WINED3D_LOCATION_DISCARDED);
        }
        i = i.wrapping_add(1);
    }

    wined3d_texture_unload_location(texture, context, WINED3D_LOCATION_BUFFER);
    wined3d_texture_unload_location(texture, context, WINED3D_LOCATION_TEXTURE_RGB);
    wined3d_texture_unload_location(texture, context, WINED3D_LOCATION_TEXTURE_SRGB);
    wined3d_texture_unload_location(texture, context, WINED3D_LOCATION_RB_MULTISAMPLE);
    wined3d_texture_unload_location(texture, context, WINED3D_LOCATION_RB_RESOLVED);

    context_release(context);

    wined3d_texture_force_reload(texture);

    if (*texture).resource.bind_count != 0
        && ((*texture).resource.bind_flags & WINED3D_BIND_SHADER_RESOURCE) != 0
    {
        device_invalidate_state(device, (STATE_GRAPHICS_SHADER_RESOURCE_BINDING as u32));
    }

    wined3d_texture_set_dirty(texture);

    resource_unload(core::ptr::addr_of_mut!((*texture).resource));
}

unsafe extern "C" fn texture_resource_sub_resource_get_desc(
    resource: *mut wined3d_resource,
    sub_resource_idx: ::core::ffi::c_uint,
    desc: *mut wined3d_sub_resource_desc,
) -> HRESULT {
    let texture: *const wined3d_texture = texture_from_resource(resource);

    return wined3d_texture_get_sub_resource_desc(texture, sub_resource_idx, desc);
}

unsafe extern "C" fn texture_resource_sub_resource_get_map_pitch(
    resource: *mut wined3d_resource,
    sub_resource_idx: u32,
    row_pitch: *mut u32,
    slice_pitch: *mut u32,
) {
    let texture: *const wined3d_texture = texture_from_resource(resource);
    let level: u32 = sub_resource_idx % (*texture).level_count;

    if ((*resource).format_attrs & WINED3D_FORMAT_ATTR_BROKEN_PITCH) != 0 {
        *row_pitch = wined3d_texture_get_level_width(texture, level).wrapping_mul((*(*resource).format).byte_count);
        *slice_pitch = wined3d_texture_get_level_height(texture, level).wrapping_mul(*row_pitch);
    } else {
        wined3d_texture_get_pitch(texture, level, row_pitch, slice_pitch);
    }
}

unsafe extern "C" fn texture_resource_sub_resource_map(
    mut resource: *mut wined3d_resource,
    mut sub_resource_idx: ::core::ffi::c_uint,
    mut map_ptr: *mut *mut ::core::ffi::c_void,
    mut box_0: *const wined3d_box,
    mut flags: uint32_t,
) -> HRESULT {
    let mut sub_resource: *mut wined3d_texture_sub_resource = ::core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut device: *mut wined3d_device = (*resource).device;
    let mut context: *mut wined3d_context = ::core::ptr::null_mut::<wined3d_context>();
    let mut texture: *mut wined3d_texture = ::core::ptr::null_mut::<wined3d_texture>();
    let mut data: wined3d_bo_address = wined3d_bo_address {
        buffer_object: ::core::ptr::null_mut::<wined3d_bo>(),
        addr: ::core::ptr::null_mut::<BYTE>(),
    };
    let mut texture_level: ::core::ffi::c_uint = 0;
    let mut base_memory: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut ret: BOOL = (TRUE as i32);

    TRACE!(
        b"resource %p, sub_resource_idx %u, map_ptr %p, box %s, flags %#x.\n\0" as *const u8 as *const ::core::ffi::c_char,
        resource,
        sub_resource_idx,
        map_ptr,
        debug_box(box_0),
        flags,
    );

    texture = texture_from_resource(resource);
    sub_resource = wined3d_texture_get_sub_resource(texture, sub_resource_idx);

    texture_level = sub_resource_idx % (*texture).level_count;

    if ((*texture).flags & WINED3D_TEXTURE_DC_IN_USE) != 0 {
        WARN!("DC is in use.\n");
        return WINED3DERR_INVALIDCALL;
    }

    if (*sub_resource).map_count != 0 {
        WARN!("Sub-resource is already mapped.\n");
        return WINED3DERR_INVALIDCALL;
    }

    context = context_acquire(device, ::core::ptr::null_mut::<wined3d_texture>(), 0);

    if (flags & WINED3D_MAP_DISCARD) != 0 {
        TRACE!(
            b"WINED3D_MAP_DISCARD flag passed, marking %s as up to date.\n\0" as *const u8 as *const ::core::ffi::c_char,
            wined3d_debug_location((*resource).map_binding as uint32_t),
        );
        ret = wined3d_texture_prepare_location(texture, sub_resource_idx, context, (*resource).map_binding as ::core::ffi::c_uint);
        if ret != 0 {
            wined3d_texture_validate_location(texture, sub_resource_idx, (*resource).map_binding as uint32_t);
        }
    } else {
        if ((*resource).usage & WINED3DUSAGE_DYNAMIC) != 0 {
            WINE_WARN_!(__wine_dbch_d3d_perf,"Mapping a dynamic texture without WINED3D_MAP_DISCARD.\n");
        }
        if texture_level == 0 {
            let mut i: ::core::ffi::c_uint = 0;

            i = 0;
            while i < (*texture).level_count {
                ret = wined3d_texture_load_location(
                    texture,
                    sub_resource_idx.wrapping_add(i),
                    context,
                    (*resource).map_binding as uint32_t,
                );
                if ret == 0 {
                    break;
                }
                i = i.wrapping_add(1);
            }
        } else {
            ret = wined3d_texture_load_location(texture, sub_resource_idx, context, (*resource).map_binding as uint32_t);
        }
    }

    if ret == 0 {
        ERR!("Failed to prepare location.\n");
        context_release(context);
        return E_OUTOFMEMORY;
    }

    /* We only record dirty regions for the top-most level. */
    if !(*texture).dirty_regions.is_null()
        && (flags & WINED3D_MAP_WRITE) != 0
        && (flags & WINED3D_MAP_NO_DIRTY_UPDATE) == 0
        && texture_level == 0
    {
        wined3d_texture_dirty_region_add(texture, sub_resource_idx.wrapping_div((*texture).level_count), box_0);
    }

    if (flags & WINED3D_MAP_WRITE) != 0 {
        if texture_level == 0 {
            let mut i_0: ::core::ffi::c_uint = 0;

            i_0 = 0;
            while i_0 < (*texture).level_count {
                wined3d_texture_invalidate_location(
                    texture,
                    sub_resource_idx.wrapping_add(i_0),
                    !((*resource).map_binding as ::core::ffi::c_int) as uint32_t,
                );
                i_0 = i_0.wrapping_add(1);
            }
        } else {
            wined3d_texture_invalidate_location(
                texture,
                sub_resource_idx,
                !((*resource).map_binding as ::core::ffi::c_int) as uint32_t,
            );
        }
    }

    wined3d_texture_get_bo_address(
        texture,
        sub_resource_idx,
        core::ptr::addr_of_mut!(data),
        (*resource).map_binding as uint32_t,
    );
    base_memory = wined3d_context_map_bo_address(
        context,
        core::ptr::addr_of_mut!(data),
        (*sub_resource).size as usize,
        flags,
    ) as *mut BYTE;
    (*sub_resource).map_flags = flags;

    TRACE!(
        b"Base memory pointer %p.\n\0" as *const u8 as *const ::core::ffi::c_char,
        base_memory,
    );

    context_release(context);

    *map_ptr = resource_offset_map_pointer(resource, sub_resource_idx, base_memory as *mut uint8_t, box_0);

    if !(*texture).swapchain.is_null() && (*(*texture).swapchain).front_buffer == texture {
        let mut r: *mut RECT = core::ptr::addr_of_mut!((*(*texture).swapchain).front_buffer_update);

        SetRect(
            r as LPRECT,
            (*box_0).left as ::core::ffi::c_int,
            (*box_0).top as ::core::ffi::c_int,
            (*box_0).right as ::core::ffi::c_int,
            (*box_0).bottom as ::core::ffi::c_int,
        );

        TRACE!(
            b"Mapped front buffer %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
            wine_dbgstr_rect(r),
        );
    }

    (*resource).map_count += 1;
    (*sub_resource).map_count = (*sub_resource).map_count.wrapping_add(1);

    TRACE!(
        b"Returning memory %p.\n\0" as *const u8 as *const ::core::ffi::c_char,
        *map_ptr,
    );

    return WINED3D_OK;
}

unsafe extern "C" fn texture_resource_sub_resource_unmap(
    mut resource: *mut wined3d_resource,
    mut sub_resource_idx: ::core::ffi::c_uint,
) -> HRESULT {
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut device: *mut wined3d_device = (*resource).device;
    let mut context: *mut wined3d_context = core::ptr::null_mut();
    let mut texture: *mut wined3d_texture = core::ptr::null_mut();
    let mut data: wined3d_bo_address = core::mem::zeroed();
    let mut range: wined3d_range = core::mem::zeroed();

    texture = texture_from_resource(resource);
    sub_resource = wined3d_texture_get_sub_resource(texture, sub_resource_idx);
    if sub_resource.is_null() {
        return E_INVALIDARG;
    }

    if (*sub_resource).map_count == 0 {
        WARN!("Trying to unmap unmapped sub-resource.\n");
        if ((*texture).flags & (WINED3D_TEXTURE_DC_IN_USE as uint32_t)) != 0 {
            return WINED3D_OK;
        }
        return WINEDDERR_NOTLOCKED;
    }

    context = context_acquire(
        device,
        core::ptr::null_mut::<wined3d_texture>(),
        0 as ::core::ffi::c_uint,
    );

    wined3d_texture_get_bo_address(
        texture,
        sub_resource_idx,
        &raw mut data,
        (*texture).resource.map_binding as uint32_t,
    );
    range.offset = 0 as ::core::ffi::c_uint;
    range.size = (*sub_resource).size;
    wined3d_context_unmap_bo_address(
        context,
        &raw mut data,
        (((*sub_resource).map_flags & (WINED3D_MAP_WRITE as uint32_t)) != 0)
            as ::core::ffi::c_int as ::core::ffi::c_uint,
        &raw mut range,
    );

    context_release(context);

    if !(*texture).swapchain.is_null() && (*(*texture).swapchain).front_buffer == texture {
        if ((*sub_resource).locations
            & ((WINED3D_LOCATION_DRAWABLE as DWORD) | (WINED3D_LOCATION_TEXTURE_RGB as DWORD)))
            == 0
        {
            (*(*(*texture).swapchain).swapchain_ops)
                .swapchain_frontbuffer_updated
                .unwrap_unchecked()((*texture).swapchain);
        }
    }

    (*sub_resource).map_count = (*sub_resource).map_count.wrapping_sub(1);
    (*resource).map_count -= 1;
    if (*resource).map_count == 0 && (*texture).update_map_binding != 0 {
        wined3d_texture_update_map_binding(texture);
    }

    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_init(
    texture: *mut wined3d_texture,
    desc: *const wined3d_resource_desc,
    layer_count: core::ffi::c_uint,
    level_count: core::ffi::c_uint,
    flags: uint32_t,
    device: *mut wined3d_device,
    parent: *mut core::ffi::c_void,
    parent_ops: *const wined3d_parent_ops,
    sub_resources: *mut core::ffi::c_void,
    texture_ops: *const wined3d_texture_ops,
) -> HRESULT {
    let d3d_info: *const wined3d_d3d_info = &raw const (*(*device).adapter).d3d_info;
    let device_parent: *mut wined3d_device_parent = (*device).device_parent;
    let mut sub_count: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut j: core::ffi::c_uint = 0;
    let mut size: core::ffi::c_uint = 0;
    let mut offset: core::ffi::c_uint = 0 as core::ffi::c_uint;
    let mut format: *const wined3d_format = core::ptr::null();
    let mut hr: HRESULT = 0;

    if (*desc).width == 0 || (*desc).height == 0 || (*desc).depth == 0 {
        return WINED3DERR_INVALIDCALL;
    }

    if (*desc).resource_type as core::ffi::c_uint == WINED3D_RTYPE_TEXTURE_3D as core::ffi::c_uint
        && layer_count != 1 as core::ffi::c_uint
    {
        ERR!(b"Invalid layer count for volume texture.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    (*texture).sub_resources = sub_resources as *mut wined3d_texture_sub_resource;

    if (WINED3DFMT_UNKNOWN as core::ffi::c_uint) >= (*desc).format as core::ffi::c_uint {
        WARN!(b"Texture cannot be created with a format of WINED3DFMT_UNKNOWN.\n\0".as_ptr() as PCHAR);
        return WINED3DERR_INVALIDCALL;
    }
    format = wined3d_get_format((*device).adapter, (*desc).format, (*desc).bind_flags);

    if ((*desc).usage & WINED3DUSAGE_DYNAMIC as core::ffi::c_uint) != 0
        && ((*desc).usage & (WINED3DUSAGE_MANAGED | WINED3DUSAGE_SCRATCH) as core::ffi::c_uint) != 0
    {
        WARN!(
            b"Attempted to create a dynamic texture with usage %s.\n\0".as_ptr() as PCHAR,
            debug_d3dusage((*desc).usage),
        );
        return WINED3DERR_INVALIDCALL;
    }

    if (((*desc).width & (*desc).width.wrapping_sub(1 as core::ffi::c_uint)) != 0
        || ((*desc).height & (*desc).height.wrapping_sub(1 as core::ffi::c_uint)) != 0
        || ((*desc).depth & (*desc).depth.wrapping_sub(1 as core::ffi::c_uint)) != 0)
        && (*d3d_info).unconditional_npot() == 0
    {
        if level_count != 1 as core::ffi::c_uint
            || layer_count != 1 as core::ffi::c_uint
            || (*desc).resource_type as core::ffi::c_uint == WINED3D_RTYPE_TEXTURE_3D as core::ffi::c_uint
        {
            if ((*desc).usage & WINED3DUSAGE_SCRATCH as core::ffi::c_uint) == 0 {
                WARN!(
                    b"Attempted to create a mipmapped/cube/array/volume NPOT texture without unconditional NPOT support.\n\0"
                        .as_ptr() as PCHAR,
                );
                return WINED3DERR_INVALIDCALL;
            }

            WARN!(
                b"Creating a scratch mipmapped/cube/array NPOT texture despite lack of HW support.\n\0"
                    .as_ptr() as PCHAR,
            );
        }
        (*texture).flags |= WINED3D_TEXTURE_COND_NP2 as uint32_t;
    }

    if ((*desc).width > (*d3d_info).limits.texture_size || (*desc).height > (*d3d_info).limits.texture_size)
        && ((*desc).bind_flags & WINED3D_BIND_SHADER_RESOURCE as core::ffi::c_uint) != 0
    {
        /* One of four options:
         * 1: Scale the texture. (Any texture ops would require the texture to
         *    be scaled which is potentially slow.)
         * 2: Set the texture to the maximum size (bad idea).
         * 3: WARN and return WINED3DERR_NOTAVAILABLE.
         * 4: Create the surface, but allow it to be used only for DirectDraw
         *    Blts. Some apps (e.g. Swat 3) create textures with a height of
         *    16 and a width > 3000 and blt 16x16 letter areas from them to
         *    the render target. */
        if ((*desc).access & WINED3D_RESOURCE_ACCESS_GPU as core::ffi::c_uint) != 0 {
            WARN!(
                b"Dimensions (%ux%u) exceed the maximum texture size.\n\0".as_ptr() as PCHAR,
                (*desc).width,
                (*desc).height,
            );
            return WINED3DERR_NOTAVAILABLE;
        }

        /* We should never use this surface in combination with OpenGL. */
    }

    if ((*format).attrs & WINED3D_FORMAT_ATTR_PLANAR as core::ffi::c_uint) != 0
        && (((*desc).width & 1 as core::ffi::c_uint) != 0
            || ((*desc).height & 1 as core::ffi::c_uint) != 0)
    {
        WARN!(
            b"Attempt to create a planar texture with unaligned size %ux%u.\n\0".as_ptr() as PCHAR,
            (*desc).width,
            (*desc).height,
        );
        return WINED3DERR_INVALIDCALL;
    }

    i = 0 as core::ffi::c_uint;
    while i < layer_count {
        j = 0 as core::ffi::c_uint;
        while j < level_count {
            let idx: core::ffi::c_uint = i.wrapping_mul(level_count).wrapping_add(j);

            size = wined3d_format_calculate_size(
                format,
                (*device).surface_alignment as UINT,
                max!(1 as core::ffi::c_uint, (*desc).width >> j),
                max!(1 as core::ffi::c_uint, (*desc).height >> j),
                max!(1 as core::ffi::c_uint, (*desc).depth >> j),
            ) as core::ffi::c_uint;
            (*(*texture).sub_resources.offset(idx as isize)).offset = offset;
            (*(*texture).sub_resources.offset(idx as isize)).size = size;
            offset = offset.wrapping_add(size);
            j = j.wrapping_add(1);
        }
        offset = offset
            .wrapping_add((RESOURCE_ALIGNMENT - 1) as core::ffi::c_uint)
            & !((RESOURCE_ALIGNMENT - 1) as core::ffi::c_uint);
        i = i.wrapping_add(1);
    }

    if offset == 0 {
        return WINED3DERR_INVALIDCALL;
    }

    /* Ensure the last mip-level is at least large enough to hold a single
     * compressed block. It is questionable how useful these mip-levels are to
     * the application with "broken pitch" formats, but we want to avoid
     * memory corruption when loading textures into WINED3D_LOCATION_SYSMEM. */
    if (*format).attrs & WINED3D_FORMAT_ATTR_BROKEN_PITCH as core::ffi::c_uint != 0 {
        let mut min_size: core::ffi::c_uint;

        min_size = (*(*texture).sub_resources.offset(
            level_count
                .wrapping_mul(layer_count)
                .wrapping_sub(1 as core::ffi::c_uint) as isize,
        ))
        .offset
        .wrapping_add((*format).block_byte_count as core::ffi::c_uint);
        min_size = min_size
            .wrapping_add((RESOURCE_ALIGNMENT - 1) as core::ffi::c_uint)
            & !((RESOURCE_ALIGNMENT - 1) as core::ffi::c_uint);
        if min_size > offset {
            offset = min_size;
        }
    }

    hr = resource_init(
        &raw mut (*texture).resource,
        device,
        (*desc).resource_type,
        format,
        (*desc).multisample_type,
        (*desc).multisample_quality,
        (*desc).usage,
        (*desc).bind_flags,
        (*desc).access,
        (*desc).width,
        (*desc).height,
        (*desc).depth,
        offset,
        parent,
        parent_ops,
        &raw const texture_resource_ops,
    );
    if hr < 0 as HRESULT {
        static mut once: core::ffi::c_uint = 0;

        if ((*desc).format as core::ffi::c_uint == WINED3DFMT_DXT1 as core::ffi::c_uint
            || (*desc).format as core::ffi::c_uint == WINED3DFMT_DXT2 as core::ffi::c_uint
            || (*desc).format as core::ffi::c_uint == WINED3DFMT_DXT3 as core::ffi::c_uint
            || (*desc).format as core::ffi::c_uint == WINED3DFMT_DXT4 as core::ffi::c_uint
            || (*desc).format as core::ffi::c_uint == WINED3DFMT_DXT5 as core::ffi::c_uint)
            && ((*format).caps[WINED3D_GL_RES_TYPE_TEX_2D as usize] & WINED3D_FORMAT_CAP_TEXTURE as core::ffi::c_uint) == 0
            && (*desc).resource_type as core::ffi::c_uint != WINED3D_RTYPE_TEXTURE_3D as core::ffi::c_uint
            && {
                let fresh51 = once;
                once = once.wrapping_add(1);
                fresh51 == 0
            }
        {
            WINE_ERR_!(__wine_dbch_winediag,
                b"The application tried to create a DXTn texture, but the driver does not support them.\n\0"
                    .as_ptr() as PCHAR,
            );
        }

        WARN!(
            b"Failed to initialize resource, returning %#lx\n\0".as_ptr() as PCHAR,
            hr,
        );
        return hr;
    }
    wined3d_resource_update_draw_binding(&raw mut (*texture).resource);

    (*texture).texture_ops = texture_ops;

    (*texture).layer_count = layer_count as UINT;
    (*texture).level_count = level_count;
    (*texture).lod = 0 as core::ffi::c_uint;
    (*texture).flags |= WINED3D_TEXTURE_DOWNLOADABLE as uint32_t;
    if flags & WINED3D_TEXTURE_CREATE_GET_DC_LENIENT as uint32_t != 0 {
        (*texture).flags |= WINED3D_TEXTURE_GET_DC_LENIENT as uint32_t;
        (*texture).resource.set_pin_sysmem((1 as uint32_t) as _);
    }
    if flags & (WINED3D_TEXTURE_CREATE_GET_DC | WINED3D_TEXTURE_CREATE_GET_DC_LENIENT) as uint32_t != 0 {
        (*texture).flags |= WINED3D_TEXTURE_GET_DC as uint32_t;
    }
    if flags & WINED3D_TEXTURE_CREATE_DISCARD as uint32_t != 0 {
        (*texture).flags |= WINED3D_TEXTURE_DISCARD as uint32_t;
    }
    if (*desc).usage & WINED3DUSAGE_GENERATE_MIPMAPS as core::ffi::c_uint != 0 {
        if (*texture).resource.format_caps & WINED3D_FORMAT_CAP_GEN_MIPMAP as core::ffi::c_uint == 0 {
            WARN!(
                b"Format doesn't support mipmaps generation, ignoring WINED3D_TEXTURE_CREATE_GENERATE_MIPMAPS flag.\n\0"
                    .as_ptr() as PCHAR,
            );
            (*texture).resource.usage &= WINED3DUSAGE_GENERATE_MIPMAPS as uint32_t;
        }
    }

    if flags & WINED3D_TEXTURE_CREATE_RECORD_DIRTY_REGIONS as uint32_t != 0 {
        (*texture).dirty_regions = calloc(
            ((*texture).layer_count as size_t) as _,
            (core::mem::size_of::<wined3d_dirty_regions>() as size_t) as _,
        ) as *mut wined3d_dirty_regions;
        if (*texture).dirty_regions.is_null() {
            wined3d_texture_cleanup_sync(texture);
            return E_OUTOFMEMORY;
        }
        if wined3d_resource_prepare_sysmem(&raw mut (*texture).resource) == 0 {
            wined3d_texture_cleanup_sync(texture);
            return E_OUTOFMEMORY;
        }
        i = 0 as core::ffi::c_uint;
        while i < (*texture).layer_count {
            wined3d_texture_dirty_region_add(texture, i, core::ptr::null());
            i = i.wrapping_add(1);
        }
    }

    if wined3d_texture_use_pbo(texture, d3d_info) != 0 {
        (*texture).resource.map_binding = WINED3D_LOCATION_BUFFER as WORD;
    }

    sub_count = level_count.wrapping_mul(layer_count);
    if sub_count.wrapping_div(layer_count) != level_count {
        wined3d_texture_cleanup_sync(texture);
        return E_OUTOFMEMORY;
    }

    if (*desc).usage & WINED3DUSAGE_OVERLAY as core::ffi::c_uint != 0 {
        (*texture).overlay_info = calloc(
            (sub_count as size_t) as _,
            (core::mem::size_of::<wined3d_overlay_info>() as size_t) as _,
        ) as *mut wined3d_overlay_info;
        if (*texture).overlay_info.is_null() {
            wined3d_texture_cleanup_sync(texture);
            return E_OUTOFMEMORY;
        }

        i = 0 as core::ffi::c_uint;
        while i < sub_count {
            list_init(&raw mut (*(*texture).overlay_info.offset(i as isize)).entry);
            list_init(&raw mut (*(*texture).overlay_info.offset(i as isize)).overlays);
            i = i.wrapping_add(1);
        }
    }

    /* Generate all sub-resources. */
    i = 0 as core::ffi::c_uint;
    while i < sub_count {
        let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();

        sub_resource = (*texture).sub_resources.offset(i as isize) as *mut wined3d_texture_sub_resource;
        if flags & WINED3D_TEXTURE_CREATE_RECORD_DIRTY_REGIONS as uint32_t != 0 {
            (*sub_resource).locations = WINED3D_LOCATION_SYSMEM as DWORD;
        } else {
            (*sub_resource).locations = WINED3D_LOCATION_CLEARED as DWORD;
        }

        hr = (*(*device_parent).ops)
            .texture_sub_resource_created
            .unwrap_unchecked()(
            device_parent,
            (*desc).resource_type,
            texture,
            i,
            &raw mut (*sub_resource).parent,
            &raw mut (*sub_resource).parent_ops,
        );
        if hr < 0 as HRESULT {
            WARN!(
                b"Failed to create sub-resource parent, hr %#lx.\n\0".as_ptr() as PCHAR,
                hr,
            );
            (*sub_resource).parent = core::ptr::null_mut();
            wined3d_texture_cleanup_sync(texture);
            return hr;
        }

        if (*desc).usage & WINED3DUSAGE_OWNDC as core::ffi::c_uint != 0 {
            let mut texture_idx: wined3d_texture_idx = wined3d_texture_idx {
                texture,
                sub_resource_idx: i,
            };

            wined3d_cs_init_object(
                (*device).cs as *mut wined3d_cs,
                Some(wined3d_texture_create_dc as unsafe extern "C" fn(*mut core::ffi::c_void)),
                &raw mut texture_idx as *mut core::ffi::c_void,
            );
            wined3d_cs_finish((*device).cs as *mut wined3d_cs, WINED3D_CS_QUEUE_DEFAULT);
            if (*texture).dc_info.is_null() || (*(*texture).dc_info.offset(i as isize)).dc.is_null() {
                wined3d_texture_cleanup_sync(texture);
                return WINED3DERR_INVALIDCALL;
            }
        }

        i = i.wrapping_add(1);
    }

    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_device_context_blt(
    context: *mut wined3d_device_context,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: ::core::ffi::c_uint,
    dst_rect: *const RECT,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: ::core::ffi::c_uint,
    src_rect: *const RECT,
    flags: ::core::ffi::c_uint,
    fx: *const wined3d_blt_fx,
    filter: wined3d_texture_filter_type,
) -> HRESULT {
    let mut src_box: wined3d_box = wined3d_box {
        left: (*src_rect).left as UINT,
        top: (*src_rect).top as UINT,
        right: (*src_rect).right as UINT,
        bottom: (*src_rect).bottom as UINT,
        front: 0,
        back: 1,
    };
    let mut dst_box: wined3d_box = wined3d_box {
        left: (*dst_rect).left as UINT,
        top: (*dst_rect).top as UINT,
        right: (*dst_rect).right as UINT,
        bottom: (*dst_rect).bottom as UINT,
        front: 0,
        back: 1,
    };
    let mut hr: HRESULT;

    TRACE!(
        "context %p, dst_texture %p, dst_sub_resource_idx %u, dst_rect %s, src_texture %p, src_sub_resource_idx %u, src_rect %s, flags %#x, fx %p, filter %s.\n",
        context,
        dst_texture,
        dst_sub_resource_idx,
        wine_dbgstr_rect(dst_rect),
        src_texture,
        src_sub_resource_idx,
        wine_dbgstr_rect(src_rect),
        flags,
        fx,
        debug_d3dtexturefiltertype(filter)
    );

    if !wined3d_texture_validate_sub_resource_idx(dst_texture, dst_sub_resource_idx)
        || (*dst_texture).resource.type_ as ::core::ffi::c_uint
            != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint
    {
        return WINED3DERR_INVALIDCALL;
    }

    if !wined3d_texture_validate_sub_resource_idx(src_texture, src_sub_resource_idx)
        || (*src_texture).resource.type_ as ::core::ffi::c_uint
            != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint
    {
        return WINED3DERR_INVALIDCALL;
    }

    if filter as ::core::ffi::c_uint != WINED3D_TEXF_NONE as ::core::ffi::c_uint
        && filter as ::core::ffi::c_uint != WINED3D_TEXF_POINT as ::core::ffi::c_uint
        && filter as ::core::ffi::c_uint != WINED3D_TEXF_LINEAR as ::core::ffi::c_uint
    {
        return WINED3DERR_INVALIDCALL;
    }

    hr = wined3d_resource_check_box_dimensions(
        core::ptr::addr_of_mut!((*dst_texture).resource),
        dst_sub_resource_idx,
        core::ptr::addr_of_mut!(dst_box),
    );
    if hr < 0 {
        return hr;
    }

    hr = wined3d_resource_check_box_dimensions(
        core::ptr::addr_of_mut!((*src_texture).resource),
        src_sub_resource_idx,
        core::ptr::addr_of_mut!(src_box),
    );
    if hr < 0 {
        return hr;
    }

    if (*(*dst_texture).sub_resources.offset(dst_sub_resource_idx as isize)).map_count != 0
        || (*(*src_texture).sub_resources.offset(src_sub_resource_idx as isize)).map_count != 0
    {
        WARN!("Sub-resource is busy, returning WINEDDERR_SURFACEBUSY.\n");
        return WINEDDERR_SURFACEBUSY;
    }

    if ((*(*src_texture).resource.format).depth_size == 0) as ::core::ffi::c_int
        != ((*(*dst_texture).resource.format).depth_size == 0) as ::core::ffi::c_int
        || ((*(*src_texture).resource.format).stencil_size == 0) as ::core::ffi::c_int
            != ((*(*dst_texture).resource.format).stencil_size == 0) as ::core::ffi::c_int
    {
        WARN!("Rejecting depth/stencil blit between incompatible formats.\n");
        return WINED3DERR_INVALIDCALL;
    }

    if (*dst_texture).resource.device != (*src_texture).resource.device {
        FIXME!("Rejecting cross-device blit.\n");
        return E_NOTIMPL;
    }

    wined3d_device_context_emit_blt_sub_resource(
        context,
        core::ptr::addr_of_mut!((*dst_texture).resource),
        dst_sub_resource_idx,
        core::ptr::addr_of_mut!(dst_box),
        core::ptr::addr_of_mut!((*src_texture).resource),
        src_sub_resource_idx,
        core::ptr::addr_of_mut!(src_box),
        flags,
        fx,
        filter,
    );

    if !(*dst_texture).dirty_regions.is_null() {
        wined3d_texture_add_dirty_region(
            dst_texture,
            dst_sub_resource_idx as UINT,
            core::ptr::addr_of_mut!(dst_box),
        );
    }

    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_overlay_position(
    texture: *const wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    x: *mut LONG,
    y: *mut LONG,
) -> HRESULT {
    let mut overlay: *mut wined3d_overlay_info = core::ptr::null_mut();

    TRACE!(
        "texture %p, sub_resource_idx %u, x %p, y %p.\n",
        texture,
        sub_resource_idx,
        x,
        y
    );

    if (*texture).resource.usage & WINED3DUSAGE_OVERLAY as uint32_t == 0
        || !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx)
    {
        return WINEDDERR_NOTAOVERLAYSURFACE;
    }

    overlay = (*texture).overlay_info.offset(sub_resource_idx as isize) as *mut wined3d_overlay_info
        as *mut wined3d_overlay_info;
    if (*overlay).dst_texture.is_null() {
        TRACE!("Overlay not visible.\n");
        *x = 0 as LONG;
        *y = 0 as LONG;
        return WINEDDERR_OVERLAYNOTVISIBLE;
    }

    *x = (*overlay).dst_rect.left;
    *y = (*overlay).dst_rect.top;

    TRACE!("Returning position %ld, %ld.\n", *x, *y);

    return WINED3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_set_overlay_position(
    texture: *mut wined3d_texture,
    sub_resource_idx: core::ffi::c_uint,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let mut overlay: *mut wined3d_texture_wined3d_overlay_info = core::ptr::null_mut();
    let mut w: LONG;
    let mut h: LONG;

    if ((*texture).resource.usage & WINED3DUSAGE_OVERLAY) == 0
        || !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx)
    {
        return WINEDDERR_NOTAOVERLAYSURFACE;
    }

    overlay = (*texture).overlay_info.offset(sub_resource_idx as isize);
    w = (*overlay).dst_rect.right - (*overlay).dst_rect.left;
    h = (*overlay).dst_rect.bottom - (*overlay).dst_rect.top;
    SetRect(
        core::ptr::addr_of_mut!((*overlay).dst_rect),
        x,
        y,
        x + w,
        y + h,
    );

    return WINED3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_update_overlay(
    mut texture: *mut wined3d_texture,
    mut sub_resource_idx: ::core::ffi::c_uint,
    mut src_rect: *const RECT,
    mut dst_texture: *mut wined3d_texture,
    mut dst_sub_resource_idx: ::core::ffi::c_uint,
    mut dst_rect: *const RECT,
    mut flags: uint32_t,
) -> HRESULT {
    let mut overlay: *mut wined3d_overlay_info = core::ptr::null_mut::<wined3d_overlay_info>();
    let mut level: ::core::ffi::c_uint = 0;
    let mut dst_level: ::core::ffi::c_uint = 0;

    if ((*texture).resource.usage & WINED3DUSAGE_OVERLAY as uint32_t) == 0
        || (*texture).resource.type_ as ::core::ffi::c_uint != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint
        || !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx)
    {
        return WINEDDERR_NOTAOVERLAYSURFACE;
    }

    if dst_texture.is_null()
        || (*dst_texture).resource.type_ as ::core::ffi::c_uint != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint
        || !wined3d_texture_validate_sub_resource_idx(dst_texture, dst_sub_resource_idx)
    {
        return WINED3DERR_INVALIDCALL;
    }

    overlay = (*texture).overlay_info.offset(sub_resource_idx as isize) as *mut wined3d_overlay_info;

    level = sub_resource_idx.wrapping_rem((*texture).level_count);
    if !src_rect.is_null() {
        (*overlay).src_rect = *src_rect;
    } else {
        SetRect(
            core::ptr::addr_of_mut!((*overlay).src_rect),
            0,
            0,
            wined3d_texture_get_level_width(texture, level) as ::core::ffi::c_int,
            wined3d_texture_get_level_height(texture, level) as ::core::ffi::c_int,
        );
    }

    dst_level = dst_sub_resource_idx.wrapping_rem((*dst_texture).level_count);
    if !dst_rect.is_null() {
        (*overlay).dst_rect = *dst_rect;
    } else {
        SetRect(
            core::ptr::addr_of_mut!((*overlay).dst_rect),
            0,
            0,
            wined3d_texture_get_level_width(dst_texture, dst_level) as ::core::ffi::c_int,
            wined3d_texture_get_level_height(dst_texture, dst_level) as ::core::ffi::c_int,
        );
    }

    if !(*overlay).dst_texture.is_null()
        && ((*overlay).dst_texture != dst_texture
            || (*overlay).dst_sub_resource_idx != dst_sub_resource_idx
            || (flags & WINEDDOVER_HIDE as uint32_t) != 0)
    {
        (*overlay).dst_texture = core::ptr::null_mut::<wined3d_texture>();
        list_remove(core::ptr::addr_of_mut!((*overlay).entry));
    }

    if (flags & WINEDDOVER_SHOW as uint32_t) != 0 {
        if (*overlay).dst_texture != dst_texture
            || (*overlay).dst_sub_resource_idx != dst_sub_resource_idx
        {
            (*overlay).dst_texture = dst_texture;
            (*overlay).dst_sub_resource_idx = dst_sub_resource_idx;
            list_add_tail(
                core::ptr::addr_of_mut!(
                    (*(*texture).overlay_info.offset(dst_sub_resource_idx as isize)).overlays
                ),
                core::ptr::addr_of_mut!((*overlay).entry),
            );
        }
    } else if (flags & WINEDDOVER_HIDE as uint32_t) != 0 {
        /* Tests show that the rectangles are erased on hide. */
        SetRectEmpty(core::ptr::addr_of_mut!((*overlay).src_rect));
        SetRectEmpty(core::ptr::addr_of_mut!((*overlay).dst_rect));
        (*overlay).dst_texture = core::ptr::null_mut::<wined3d_texture>();
    }

    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_swapchain(
    texture: *mut wined3d_texture,
) -> *mut wined3d_swapchain {
    (*texture).swapchain
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_sub_resource_parent(
    mut texture: *mut wined3d_texture,
    mut sub_resource_idx: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    WINE_TRACE!("texture %p, sub_resource_idx %u.\n", texture, sub_resource_idx);
    if !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx) {
        return core::ptr::null_mut();
    }
    return (*(*texture).sub_resources.offset(sub_resource_idx as isize)).parent;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_set_sub_resource_parent(
    texture: *mut wined3d_texture,
    sub_resource_idx: core::ffi::c_uint,
    parent: *mut core::ffi::c_void,
    parent_ops: *const wined3d_parent_ops,
) {
    if !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx) {
        return;
    }

    (*(*texture).sub_resources.offset(sub_resource_idx as isize)).parent = parent;
    (*(*texture).sub_resources.offset(sub_resource_idx as isize)).parent_ops = parent_ops;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_sub_resource_desc(
    texture: *const wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    desc: *mut wined3d_sub_resource_desc,
) -> HRESULT {
    let mut resource: *const wined3d_resource = ::core::ptr::null::<wined3d_resource>();
    let mut level_idx: ::core::ffi::c_uint = 0;
    WINE_TRACE!("texture %p, sub_resource_idx %u, desc %p.\n", texture, sub_resource_idx, desc);
    if !wined3d_texture_validate_sub_resource_idx(texture, sub_resource_idx) {
        return WINED3DERR_INVALIDCALL;
    }
    resource = &raw const (*texture).resource;
    (*desc).format = (*(*resource).format).id;
    (*desc).multisample_type = (*resource).multisample_type;
    (*desc).multisample_quality = (*resource).multisample_quality as ::core::ffi::c_uint;
    (*desc).usage = (*resource).usage as ::core::ffi::c_uint;
    (*desc).bind_flags = (*resource).bind_flags;
    (*desc).access = (*resource).access;
    level_idx = sub_resource_idx.wrapping_rem((*texture).level_count);
    (*desc).width = wined3d_texture_get_level_width(texture, level_idx);
    (*desc).height = wined3d_texture_get_level_height(texture, level_idx);
    (*desc).depth = wined3d_texture_get_level_depth(texture, level_idx);
    (*desc).size = (*(*texture).sub_resources.offset(sub_resource_idx as isize)).size;
    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_create(
    mut device: *mut wined3d_device,
    mut desc: *const wined3d_resource_desc,
    mut layer_count: UINT,
    mut level_count: UINT,
    mut flags: uint32_t,
    mut data: *const wined3d_sub_resource_data,
    mut parent: *mut core::ffi::c_void,
    mut parent_ops: *const wined3d_parent_ops,
    mut texture: *mut *mut wined3d_texture,
) -> HRESULT {
    let mut sub_count: UINT = level_count.wrapping_mul(layer_count);
    let mut i: UINT;
    let mut hr: HRESULT;

    if layer_count == 0 {
        WARN!("Invalid layer count.\n");
        return E_INVALIDARG;
    }
    if ((*desc).usage & WINED3DUSAGE_LEGACY_CUBEMAP) != 0 && layer_count != 6 {
        ERR!("Invalid layer count %u for legacy cubemap.\n", layer_count);
        layer_count = 6;
    }

    if level_count == 0 {
        WARN!("Invalid level count.\n");
        return WINED3DERR_INVALIDCALL;
    }

    if (*desc).multisample_type as UINT != WINED3D_MULTISAMPLE_NONE {
        let format: *const wined3d_format =
            wined3d_get_format((*device).adapter, (*desc).format, (*desc).bind_flags);

        if (*desc).multisample_type as UINT == WINED3D_MULTISAMPLE_NON_MASKABLE
            && (*desc).multisample_quality
                >= wined3d_popcount((*format).multisample_types as UINT)
        {
            WARN!(
                "Unsupported quality level %u requested for WINED3D_MULTISAMPLE_NON_MASKABLE.\n",
                (*desc).multisample_quality
            );
            return WINED3DERR_NOTAVAILABLE;
        }
        if (*desc).multisample_type as UINT != WINED3D_MULTISAMPLE_NON_MASKABLE
            && (((*format).multisample_types as UINT
                & (1
                    << ((*desc).multisample_type as UINT).wrapping_sub(1)))
                == 0
                || ((*desc).multisample_quality != 0
                    && (*desc).multisample_quality != WINED3D_STANDARD_MULTISAMPLE_PATTERN))
        {
            WARN!(
                "Unsupported multisample type %u quality %u requested.\n",
                (*desc).multisample_type as UINT,
                (*desc).multisample_quality
            );
            return WINED3DERR_NOTAVAILABLE;
        }
    }

    if !data.is_null() {
        i = 0;
        while i < sub_count {
            if !(*data.offset(i as isize)).data.is_null() {
                i = i.wrapping_add(1);
                continue;
            }

            WARN!(
                "Invalid sub-resource data specified for sub-resource %u.\n",
                i
            );
            return E_INVALIDARG;
        }
    }

    hr = (*(*(*device).adapter).adapter_ops)
        .adapter_create_texture
        .unwrap_unchecked()(
        device,
        desc,
        layer_count,
        level_count,
        flags,
        parent,
        parent_ops,
        texture,
    );
    if hr < 0 {
        return hr;
    }

    /* FIXME: We'd like to avoid ever allocating system memory for the texture
     * in this case. */
    if !data.is_null() {
        let mut box_: wined3d_box = core::mem::zeroed();

        i = 0;
        while i < sub_count {
            wined3d_texture_get_level_box(
                *texture,
                i.wrapping_rem((**texture).level_count),
                core::ptr::addr_of_mut!(box_),
            );
            wined3d_device_context_emit_update_sub_resource(
                core::ptr::addr_of_mut!((*(*device).cs).c),
                core::ptr::addr_of_mut!((**texture).resource),
                i,
                core::ptr::addr_of_mut!(box_),
                (*data.offset(i as isize)).data,
                (*data.offset(i as isize)).row_pitch,
                (*data.offset(i as isize)).slice_pitch,
            );
            i = i.wrapping_add(1);
        }
    }

    return WINED3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_get_dc(
    mut texture: *mut wined3d_texture,
    mut sub_resource_idx: ::core::ffi::c_uint,
    mut dc: *mut HDC,
) -> HRESULT {
    let mut device: *mut wined3d_device = (*texture).resource.device;
    let mut sub_resource: *mut wined3d_texture_sub_resource =
        ::core::ptr::null_mut::<wined3d_texture_sub_resource>();
    let mut dc_info: *mut wined3d_dc_info = ::core::ptr::null_mut::<wined3d_dc_info>();

    if (*texture).flags & (WINED3D_TEXTURE_GET_DC as uint32_t) == 0 {
        WARN!("Texture does not support GetDC\n");
        /* Don't touch the DC */
        return WINED3DERR_INVALIDCALL;
    }

    sub_resource = wined3d_texture_get_sub_resource(texture, sub_resource_idx);
    if sub_resource.is_null() {
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).resource.type_ as ::core::ffi::c_uint
        != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint
    {
        WARN!(
            "Not supported on %s resources.\n",
            debug_d3dresourcetype((*texture).resource.type_)
        );
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).resource.map_count != 0
        && (*texture).flags & (WINED3D_TEXTURE_GET_DC_LENIENT as uint32_t) == 0
    {
        return WINED3DERR_INVALIDCALL;
    }

    dc_info = (*texture).dc_info as *mut wined3d_dc_info;
    if dc_info.is_null() || (*dc_info.offset(sub_resource_idx as isize)).dc.is_null() {
        let mut texture_idx: wined3d_texture_idx = wined3d_texture_idx {
            texture: texture,
            sub_resource_idx: sub_resource_idx,
        };
        wined3d_cs_init_object(
            (*device).cs as *mut wined3d_cs,
            Some(wined3d_texture_create_dc as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()),
            core::ptr::addr_of_mut!(texture_idx) as *mut ::core::ffi::c_void,
        );
        wined3d_cs_finish((*device).cs as *mut wined3d_cs, WINED3D_CS_QUEUE_DEFAULT);
        dc_info = (*texture).dc_info as *mut wined3d_dc_info;
        if dc_info.is_null() || (*dc_info.offset(sub_resource_idx as isize)).dc.is_null() {
            return WINED3DERR_INVALIDCALL;
        }
    }

    if (*texture).flags & (WINED3D_TEXTURE_GET_DC_LENIENT as uint32_t) == 0 {
        (*texture).flags |= WINED3D_TEXTURE_DC_IN_USE as uint32_t;
    }
    (*texture).resource.map_count += 1;
    (*sub_resource).map_count = (*sub_resource).map_count.wrapping_add(1);

    *dc = (*dc_info.offset(sub_resource_idx as isize)).dc;

    return WINED3D_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_release_dc(
    texture: *mut wined3d_texture,
    sub_resource_idx: ::core::ffi::c_uint,
    dc: HDC,
) -> HRESULT {
    let device: *mut wined3d_device = (*texture).resource.device;
    let mut sub_resource: *mut wined3d_texture_sub_resource = core::ptr::null_mut();
    let mut dc_info: *mut wined3d_dc_info = core::ptr::null_mut();

    TRACE!("texture %p, sub_resource_idx %u, dc %p.\n", texture, sub_resource_idx, dc);

    sub_resource = wined3d_texture_get_sub_resource(texture, sub_resource_idx);
    if sub_resource.is_null() {
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).resource.type_ as ::core::ffi::c_uint
        != WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint
    {
        WARN!(
            "Not supported on %s resources.\n",
            debug_d3dresourcetype((*texture).resource.type_)
        );
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).flags & (WINED3D_TEXTURE_GET_DC_LENIENT | WINED3D_TEXTURE_DC_IN_USE) as uint32_t == 0 {
        return WINED3DERR_INVALIDCALL;
    }

    dc_info = (*texture).dc_info as *mut wined3d_dc_info;
    if dc_info.is_null() || (*dc_info.add(sub_resource_idx as usize)).dc != dc {
        WARN!(
            "Application tries to release invalid DC %p, sub-resource DC is %p.\n",
            dc,
            if !dc_info.is_null() {
                (*dc_info.add(sub_resource_idx as usize)).dc
            } else {
                core::ptr::null_mut::<HDC__>()
            }
        );
        return WINED3DERR_INVALIDCALL;
    }

    if (*texture).resource.usage & WINED3DUSAGE_OWNDC as uint32_t == 0 {
        let mut texture_idx: wined3d_texture_idx = wined3d_texture_idx {
            texture: texture,
            sub_resource_idx: sub_resource_idx,
        };
        wined3d_cs_destroy_object(
            (*device).cs as *mut wined3d_cs,
            Some(
                wined3d_texture_destroy_dc as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
            &raw mut texture_idx as *mut ::core::ffi::c_void,
        );
        wined3d_cs_finish(
            (*device).cs as *mut wined3d_cs,
            WINED3D_CS_QUEUE_DEFAULT,
        );
    }

    (*sub_resource).map_count = (*sub_resource).map_count.wrapping_sub(1);
    (*texture).resource.map_count -= 1;
    if (*texture).resource.map_count == 0 && (*texture).update_map_binding != 0 {
        wined3d_texture_update_map_binding(texture);
    }
    if (*texture).flags & WINED3D_TEXTURE_GET_DC_LENIENT as uint32_t == 0 {
        (*texture).flags &= !(WINED3D_TEXTURE_DC_IN_USE as uint32_t);
    }

    return WINED3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_upload_from_texture(mut dst_texture: *mut wined3d_texture, mut dst_sub_resource_idx: ::core::ffi::c_uint, mut dst_x: ::core::ffi::c_uint, mut dst_y: ::core::ffi::c_uint, mut dst_z: ::core::ffi::c_uint, mut src_texture: *mut wined3d_texture, mut src_sub_resource_idx: ::core::ffi::c_uint, mut src_box: *const wined3d_box) {
    let mut src_row_pitch: ::core::ffi::c_uint = 0;
    let mut src_slice_pitch: ::core::ffi::c_uint = 0;
    let mut update_w: ::core::ffi::c_uint = 0;
    let mut update_h: ::core::ffi::c_uint = 0;
    let mut update_d: ::core::ffi::c_uint = 0;
    let mut src_level: ::core::ffi::c_uint = 0;
    let mut dst_level: ::core::ffi::c_uint = 0;
    let mut context: *mut wined3d_context = core::ptr::null_mut::<wined3d_context>();
    let mut data: wined3d_bo_address = wined3d_bo_address {
        buffer_object: core::ptr::null_mut::<wined3d_bo>(),
        addr: core::ptr::null_mut::<BYTE>(),
    };
    WINE_TRACE!("dst_texture %p, dst_sub_resource_idx %u, dst_x %u, dst_y %u, dst_z %u, src_texture %p, src_sub_resource_idx %u, src_box %s.\n", dst_texture, dst_sub_resource_idx, dst_x, dst_y, dst_z, src_texture, src_sub_resource_idx, debug_box(src_box));

    context = context_acquire(
        (*dst_texture).resource.device,
        core::ptr::null_mut::<wined3d_texture>(),
        0,
    );

    /* Only load the sub-resource for partial updates. For newly allocated
     * textures the texture wouldn't be the current location, and we'd upload
     * zeroes just to overwrite them again. */
    update_w = (*src_box).right.wrapping_sub((*src_box).left) as ::core::ffi::c_uint;
    update_h = (*src_box).bottom.wrapping_sub((*src_box).top) as ::core::ffi::c_uint;
    update_d = (*src_box).back.wrapping_sub((*src_box).front) as ::core::ffi::c_uint;
    dst_level = dst_sub_resource_idx % (*dst_texture).level_count;
    if update_w == wined3d_texture_get_level_width(dst_texture, dst_level)
        && update_h == wined3d_texture_get_level_height(dst_texture, dst_level)
        && update_d == wined3d_texture_get_level_depth(dst_texture, dst_level)
    {
        wined3d_texture_prepare_location(
            dst_texture,
            dst_sub_resource_idx,
            context,
            WINED3D_LOCATION_TEXTURE_RGB,
        );
    } else {
        wined3d_texture_load_location(
            dst_texture,
            dst_sub_resource_idx,
            context,
            WINED3D_LOCATION_TEXTURE_RGB,
        );
    }

    src_level = src_sub_resource_idx % (*src_texture).level_count;
    wined3d_texture_get_memory(
        src_texture,
        src_sub_resource_idx,
        context,
        core::ptr::addr_of_mut!(data),
    );
    wined3d_texture_get_pitch(
        src_texture,
        src_level,
        core::ptr::addr_of_mut!(src_row_pitch),
        core::ptr::addr_of_mut!(src_slice_pitch),
    );

    (*(*dst_texture).texture_ops)
        .texture_upload_data
        .unwrap_unchecked()(
        context,
        wined3d_const_bo_address(core::ptr::addr_of_mut!(data)),
        (*src_texture).resource.format,
        src_box,
        src_row_pitch,
        src_slice_pitch,
        dst_texture,
        dst_sub_resource_idx,
        WINED3D_LOCATION_TEXTURE_RGB,
        dst_x,
        dst_y,
        dst_z,
    );

    context_release(context);

    wined3d_texture_validate_location(dst_texture, dst_sub_resource_idx, WINED3D_LOCATION_TEXTURE_RGB);
    wined3d_texture_invalidate_location(
        dst_texture,
        dst_sub_resource_idx,
        !(WINED3D_LOCATION_TEXTURE_RGB as uint32_t),
    );
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_download_from_texture(dst_texture: *mut wined3d_texture, dst_sub_resource_idx: ::core::ffi::c_uint, src_texture: *mut wined3d_texture, src_sub_resource_idx: ::core::ffi::c_uint) {
    let mut src_level: ::core::ffi::c_uint = 0;
    let mut dst_level: ::core::ffi::c_uint = 0;
    let mut dst_row_pitch: ::core::ffi::c_uint = 0;
    let mut dst_slice_pitch: ::core::ffi::c_uint = 0;
    let mut dst_location: ::core::ffi::c_uint = (*dst_texture).resource.map_binding as ::core::ffi::c_uint;
    let mut context: *mut wined3d_context = core::ptr::null_mut::<wined3d_context>();
    let mut data: wined3d_bo_address = wined3d_bo_address {
        buffer_object: core::ptr::null_mut::<wined3d_bo>(),
        addr: core::ptr::null_mut::<BYTE>(),
    };
    let mut src_box: wined3d_box = wined3d_box {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
        front: 0,
        back: 0,
    };
    let mut src_location: ::core::ffi::c_uint = 0;

    context = context_acquire(
        (*src_texture).resource.device,
        core::ptr::null_mut::<wined3d_texture>(),
        0 as ::core::ffi::c_uint,
    );

    wined3d_texture_prepare_location(dst_texture, dst_sub_resource_idx, context, dst_location);
    wined3d_texture_get_bo_address(
        dst_texture,
        dst_sub_resource_idx,
        core::ptr::addr_of_mut!(data),
        dst_location as uint32_t,
    );

    if ((*(*src_texture).sub_resources.offset(src_sub_resource_idx as isize)).locations
        & (WINED3D_LOCATION_TEXTURE_RGB as DWORD))
        != 0
    {
        src_location = WINED3D_LOCATION_TEXTURE_RGB as ::core::ffi::c_uint;
    } else {
        src_location = WINED3D_LOCATION_TEXTURE_SRGB as ::core::ffi::c_uint;
    }
    src_level = src_sub_resource_idx.wrapping_rem((*src_texture).level_count);
    wined3d_texture_get_level_box(src_texture, src_level, core::ptr::addr_of_mut!(src_box));

    dst_level = dst_sub_resource_idx.wrapping_rem((*dst_texture).level_count);
    wined3d_texture_get_pitch(
        dst_texture,
        dst_level,
        core::ptr::addr_of_mut!(dst_row_pitch),
        core::ptr::addr_of_mut!(dst_slice_pitch),
    );

    (*(*src_texture).texture_ops)
        .texture_download_data
        .unwrap_unchecked()(
        context,
        src_texture,
        src_sub_resource_idx,
        src_location,
        core::ptr::addr_of_mut!(src_box),
        core::ptr::addr_of_mut!(data),
        (*dst_texture).resource.format,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
        dst_row_pitch,
        dst_slice_pitch,
    );

    context_release(context);

    wined3d_texture_validate_location(dst_texture, dst_sub_resource_idx, dst_location as uint32_t);
    wined3d_texture_invalidate_location(
        dst_texture,
        dst_sub_resource_idx,
        !(dst_location as uint32_t),
    );
}

unsafe extern "C" fn wined3d_texture_set_bo(
    texture: *mut wined3d_texture,
    sub_resource_idx: u32,
    context: *mut wined3d_context,
    bo: *mut wined3d_bo,
) {
    let sub_resource: *mut wined3d_texture_sub_resource =
        (*texture).sub_resources.add(sub_resource_idx as usize);
    let prev_bo: *mut wined3d_bo = (*sub_resource).bo;

    if !prev_bo.is_null() {
        let mut bo_user: *mut wined3d_bo_user = core::ptr::null_mut();

        bo_user = ((*prev_bo).users.next as *mut u8)
            .offset(-(core::mem::offset_of!(wined3d_bo_user, entry) as isize))
            as *mut wined3d_bo_user;
        while core::ptr::addr_of_mut!((*bo_user).entry)
            != core::ptr::addr_of_mut!((*prev_bo).users)
        {
            (*bo_user).valid = false;
            bo_user = ((*bo_user).entry.next as *mut u8)
                .offset(-(core::mem::offset_of!(wined3d_bo_user, entry) as isize))
                as *mut wined3d_bo_user;
        }
        list_init(core::ptr::addr_of_mut!((*prev_bo).users));

        assert!(
            list_empty(core::ptr::addr_of_mut!((*bo).users)) != 0,
        );

        wined3d_context_destroy_bo(context, prev_bo);
        free((prev_bo).cast());
    }

    (*sub_resource).bo = bo;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_update_sub_resource(
    texture: *mut wined3d_texture,
    sub_resource_idx: u32,
    context: *mut wined3d_context,
    upload_bo: *const upload_bo,
    box_: *const wined3d_box,
    row_pitch: u32,
    slice_pitch: u32,
) {
    let level: u32 = sub_resource_idx.wrapping_rem((*texture).level_count);
    let width: u32 = wined3d_texture_get_level_width(texture, level);
    let height: u32 = wined3d_texture_get_level_height(texture, level);
    let depth: u32 = wined3d_texture_get_level_depth(texture, level);
    let mut src_box: wined3d_box = wined3d_box {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
        front: 0,
        back: 0,
    };
    let mut location: u32 = 0;
    let mut full_box: bool = false;

    if (*upload_bo).flags & UPLOAD_BO_RENAME_ON_UNMAP != 0 {
        wined3d_texture_set_bo(texture, sub_resource_idx, context, (*upload_bo).addr.buffer_object);
        wined3d_texture_validate_location(texture, sub_resource_idx, WINED3D_LOCATION_BUFFER);
        wined3d_texture_invalidate_location(texture, sub_resource_idx, !WINED3D_LOCATION_BUFFER);
        /* Try to free address space if we are not mapping persistently. */
        if !(*(*upload_bo).addr.buffer_object).map_ptr.is_null() {
            wined3d_context_unmap_bo_address(
                context,
                core::ptr::addr_of!((*upload_bo).addr) as *const wined3d_bo_address,
                0,
                core::ptr::null_mut(),
            );
        }
    }

    full_box = (*box_).left == 0
        && (*box_).top == 0
        && (*box_).front == 0
        && (*box_).right as u32 == width
        && (*box_).bottom as u32 == height
        && (*box_).back as u32 == depth;

    if (*texture).resource.access & WINED3D_RESOURCE_ACCESS_GPU != 0 || !full_box {
        location = WINED3D_LOCATION_TEXTURE_RGB;
    } else if !(*upload_bo).addr.buffer_object.is_null() {
        location = WINED3D_LOCATION_BUFFER;
    } else {
        location = WINED3D_LOCATION_SYSMEM;
    }

    /* Only load the sub-resource for partial updates. */
    if !full_box {
        wined3d_texture_prepare_location(texture, sub_resource_idx, context, location);
    } else {
        wined3d_texture_load_location(texture, sub_resource_idx, context, location);
    }

    wined3d_box_set(
        core::ptr::addr_of_mut!(src_box),
        0,
        0,
        ((*box_).right as u32).wrapping_sub((*box_).left as u32),
        ((*box_).bottom as u32).wrapping_sub((*box_).top as u32),
        0,
        ((*box_).back as u32).wrapping_sub((*box_).front as u32),
    );
    if location == WINED3D_LOCATION_TEXTURE_RGB {
        (*(*texture).texture_ops)
            .texture_upload_data
            .unwrap_unchecked()(
            context,
            core::ptr::addr_of!((*upload_bo).addr),
            (*texture).resource.format,
            core::ptr::addr_of_mut!(src_box),
            row_pitch,
            slice_pitch,
            texture,
            sub_resource_idx,
            WINED3D_LOCATION_TEXTURE_RGB,
            (*box_).left as u32,
            (*box_).top as u32,
            (*box_).front as u32,
        );
    } else {
        let mut dst_addr: wined3d_bo_address = wined3d_bo_address {
            buffer_object: core::ptr::null_mut(),
            addr: core::ptr::null_mut(),
        };
        let mut range: wined3d_range = wined3d_range { offset: 0, size: 0 };

        wined3d_texture_get_bo_address(texture, sub_resource_idx, core::ptr::addr_of_mut!(dst_addr), location);
        range.offset = 0;
        range.size = (*(*texture).sub_resources.offset(sub_resource_idx as isize)).size;
        wined3d_context_copy_bo_address(
            context,
            core::ptr::addr_of_mut!(dst_addr),
            core::ptr::addr_of!((*upload_bo).addr) as *const wined3d_bo_address,
            1,
            core::ptr::addr_of_mut!(range),
            WINED3D_MAP_WRITE | WINED3D_MAP_DISCARD,
        );
    }

    wined3d_texture_validate_location(texture, sub_resource_idx, location);
    wined3d_texture_invalidate_location(texture, sub_resource_idx, !location);
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_acquire_identity_srv(texture: *mut wined3d_texture) -> *mut wined3d_shader_resource_view {
    let mut desc: wined3d_view_desc = core::mem::zeroed();
    let mut hr: HRESULT;

    if !(*texture).identity_srv.is_null() {
        return (*texture).identity_srv;
    }

    desc.format_id = (*(*texture).resource.format).id;
    desc.flags = WINED3D_VIEW_FORWARD_REFERENCE;
    if (*texture).resource.usage & WINED3DUSAGE_LEGACY_CUBEMAP != 0 {
        desc.flags |= WINED3D_VIEW_TEXTURE_CUBE;
    }
    desc.u.texture.level_idx = 0;
    desc.u.texture.level_count = (*texture).level_count;
    desc.u.texture.layer_idx = 0;
    desc.u.texture.layer_count = (*texture).layer_count;
    hr = wined3d_shader_resource_view_create(
        &mut desc,
        &mut (*texture).resource,
        core::ptr::null_mut(),
        &wined3d_null_parent_ops,
        &mut (*texture).identity_srv,
    );
    if hr < 0 {
        ERR!(b"Failed to create shader resource view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return core::ptr::null_mut();
    }
    wined3d_shader_resource_view_decref((*texture).identity_srv);

    (*texture).identity_srv
}

unsafe extern "C" fn wined3d_texture_no3d_upload_data(
    context: *mut wined3d_context,
    src_bo_addr: *const wined3d_const_bo_address,
    src_format: *const wined3d_format,
    src_box: *const wined3d_box,
    src_row_pitch: u32,
    src_slice_pitch: u32,
    dst_texture: *mut wined3d_texture,
    dst_sub_resource_idx: u32,
    dst_location: u32,
    dst_x: u32,
    dst_y: u32,
    dst_z: u32,
) {
    // FIXME("Not implemented.\n");
}

unsafe extern "C" fn wined3d_texture_no3d_download_data(
    context: *mut wined3d_context,
    src_texture: *mut wined3d_texture,
    src_sub_resource_idx: u32,
    src_location: u32,
    src_box: *const wined3d_box,
    dst_bo_addr: *const wined3d_bo_address,
    dst_format: *const wined3d_format,
    dst_x: u32,
    dst_y: u32,
    dst_z: u32,
    dst_row_pitch: u32,
    dst_slice_pitch: u32,
) {
    // FIXME("Not implemented.\n");
}

unsafe extern "C" fn wined3d_texture_no3d_prepare_location(
    texture: *mut wined3d_texture,
    sub_resource_idx: u32,
    context: *mut wined3d_context,
    location: u32,
) -> BOOL {
    if location == WINED3D_LOCATION_SYSMEM {
        return if !(*(*texture).sub_resources.add(sub_resource_idx as usize)).user_memory.is_null() {
            (TRUE as i32)
        } else {
            wined3d_resource_prepare_sysmem(core::ptr::addr_of_mut!((*texture).resource))
        };
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_no3d_load_location(texture: *mut wined3d_texture, sub_resource_idx: u32, context: *mut wined3d_context, location: u32) -> BOOL {
    if location == WINED3D_LOCATION_SYSMEM {
        return (TRUE) as BOOL;
    }

    ERR!("Unhandled location %s.\n", wined3d_debug_location(location));

    return (FALSE) as BOOL;
}

unsafe extern "C" fn wined3d_texture_no3d_unload_location(
    texture: *mut wined3d_texture,
    context: *mut wined3d_context,
    location: u32,
) {
    WINE_TRACE!("texture %p, context %p, location %s.\n", texture, context, wined3d_debug_location(location as uint32_t));
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_texture_no3d_init(texture_no3d: *mut wined3d_texture, device: *mut wined3d_device, desc: *const wined3d_resource_desc, layer_count: ::core::ffi::c_uint, level_count: ::core::ffi::c_uint, flags: uint32_t, parent: *mut ::core::ffi::c_void, parent_ops: *const wined3d_parent_ops) -> HRESULT {
    return wined3d_texture_init(texture_no3d, desc, layer_count, level_count,
            flags, device, parent, parent_ops, texture_no3d.add(1) as *mut ::core::ffi::c_void, core::ptr::addr_of!(wined3d_texture_no3d_ops));
}
































































unsafe extern "C" fn texture_resource_get_sub_resource_count(resource: *mut wined3d_resource) -> ::core::ffi::c_uint {
    let texture: *const wined3d_texture = texture_from_resource(resource);

    return (*texture).level_count.wrapping_mul((*texture).layer_count as ::core::ffi::c_uint);
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_rendertarget_view_use_cpu_clear(view: *mut wined3d_rendertarget_view) -> bool {
    let mut resource: *mut wined3d_resource = core::ptr::null_mut::<wined3d_resource>();
    let mut texture: *mut wined3d_texture = core::ptr::null_mut::<wined3d_texture>();
    let mut locations: DWORD = 0;
    resource = (*view).resource;
    if (*resource).type_ as ::core::ffi::c_uint == WINED3D_RTYPE_BUFFER {
        return (*resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0;
    }
    texture = texture_from_resource(resource);
    locations = (*(*texture).sub_resources.offset((*view).sub_resource_idx as isize)).locations;
    if locations & ((*resource).map_binding as DWORD | WINED3D_LOCATION_DISCARDED) != 0 {
        return (*resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0
            || (*texture).resource.pin_sysmem() as ::core::ffi::c_int != 0;
    }
    return (*resource).access & WINED3D_RESOURCE_ACCESS_GPU == 0
        && (*texture).flags & WINED3D_TEXTURE_CONVERTED == 0;
}
