use crate::d3dwine::context_vk::vk_compare_op_from_wined3d;
use crate::d3dwine::cs::wined3d_cs_init_object;
use crate::d3dwine::ffp_gl::wined3d_gl_compare_func;
use crate::prelude::*;
use core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_58 {
    pub wined3d_colour: wined3d_color,
    pub vk_colour: VkBorderColor,
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_incref(mut sampler: *mut wined3d_sampler) -> ULONG {
    let mut refcount: ::core::ffi::c_uint = InterlockedIncrement(
        core::ptr::addr_of_mut!((*sampler).refcount) as *mut ::core::ffi::c_long,
    ) as ::core::ffi::c_uint;
    WINE_TRACE!("%p increasing refcount to %u.\n", sampler, refcount);
    return refcount as ULONG;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_decref(sampler: *mut wined3d_sampler) -> ULONG {
    let refcount: ::core::ffi::c_uint =
        wined3d_atomic_decrement_mutex_lock(core::ptr::addr_of_mut!((*sampler).refcount) as *mut LONG)
            as ::core::ffi::c_uint;

    if refcount == 0 {
        (*(*sampler).parent_ops)
            .wined3d_object_destroyed
            .unwrap_unchecked()((*sampler).parent);
        (*(*(*(*sampler).device).adapter).adapter_ops)
            .adapter_destroy_sampler
            .unwrap_unchecked()(sampler);
        wined3d_mutex_unlock();
    }

    return refcount as ULONG;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_get_parent(
    sampler: *const wined3d_sampler,
) -> *mut core::ffi::c_void {
    // TRACE("sampler %p.\n", sampler);
    (*sampler).parent
}

unsafe extern "C" fn wined3d_sampler_init(
    sampler: *mut wined3d_sampler,
    device: *mut wined3d_device,
    desc: *const wined3d_sampler_desc,
    parent: *mut core::ffi::c_void,
    parent_ops: *const wined3d_parent_ops,
) {
    (*sampler).refcount = 1 as LONG;
    (*sampler).device = device;
    (*sampler).parent = parent;
    (*sampler).parent_ops = parent_ops;
    (*sampler).desc = *desc;
}

unsafe extern "C" fn wined3d_sampler_gl_cs_init(object: *mut core::ffi::c_void) {
    let sampler_gl = object as *mut wined3d_sampler_gl;
    let mut desc: *const wined3d_sampler_desc;
    let mut gl_info: *const wined3d_gl_info;
    let mut context: *mut wined3d_context;
    let mut reduction_mode: GLenum;
    let mut name: GLuint = 0;

    context = context_acquire((*sampler_gl).s.device, core::ptr::null_mut(), 0);
    gl_info = (*wined3d_context_gl(context)).gl_info;

    desc = &raw const (*sampler_gl).s.desc;
    ((*gl_info).gl_ops.ext.p_glGenSamplers.unwrap_unchecked())(1, &raw mut name);
    ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_WRAP_S,
            (*gl_info).wrap_lookup[((*desc).address_u as u32).wrapping_sub(WINED3D_TADDRESS_WRAP as u32) as usize]);
    ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_WRAP_T,
            (*gl_info).wrap_lookup[((*desc).address_v as u32).wrapping_sub(WINED3D_TADDRESS_WRAP as u32) as usize]);
    ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_WRAP_R,
            (*gl_info).wrap_lookup[((*desc).address_w as u32).wrapping_sub(WINED3D_TADDRESS_WRAP as u32) as usize]);
    ((*gl_info).gl_ops.ext.p_glSamplerParameterfv.unwrap_unchecked())(name, GL_TEXTURE_BORDER_COLOR, &raw const (*desc).border_color[0 as usize]);
    ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_MAG_FILTER,
            wined3d_gl_mag_filter((*desc).mag_filter) as GLint);
    ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_MIN_FILTER,
            wined3d_gl_min_mip_filter((*desc).min_filter, (*desc).mip_filter) as GLint);
    ((*gl_info).gl_ops.ext.p_glSamplerParameterf.unwrap_unchecked())(name, GL_TEXTURE_LOD_BIAS, (*desc).lod_bias as GLfloat);
    ((*gl_info).gl_ops.ext.p_glSamplerParameterf.unwrap_unchecked())(name, GL_TEXTURE_MIN_LOD, (*desc).min_lod as GLfloat);
    ((*gl_info).gl_ops.ext.p_glSamplerParameterf.unwrap_unchecked())(name, GL_TEXTURE_MAX_LOD, (*desc).max_lod as GLfloat);
    if (*gl_info).supported[ARB_TEXTURE_FILTER_ANISOTROPIC as usize] != 0 {
        ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_MAX_ANISOTROPY, (*desc).max_anisotropy as GLint);
    }
    if (*desc).reduction_mode as u32 == WINED3D_FILTER_REDUCTION_COMPARISON as u32 {
        ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_COMPARE_MODE, (GL_COMPARE_R_TO_TEXTURE as GLenum) as i32);
    }
    reduction_mode = wined3d_gl_filter_reduction_mode((*desc).reduction_mode);
    if (*gl_info).supported[ARB_TEXTURE_FILTER_MINMAX as usize] != 0 {
        ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_REDUCTION_MODE_ARB, reduction_mode as GLint);
    } else if reduction_mode != GL_WEIGHTED_AVERAGE_ARB as GLenum {
        WARN!("Sampler min/max reduction filtering is not supported.\n");
    }
    ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_COMPARE_FUNC,
            wined3d_gl_compare_func((*desc).comparison_func) as GLint);
    if ((*(*context).d3d_info).wined3d_creation_flags & WINED3D_SRGB_READ_WRITE_CONTROL as u32) != 0
        && (*gl_info).supported[EXT_TEXTURE_SRGB_DECODE as usize] != 0
        && (*desc).srgb_decode == 0
    {
        ((*gl_info).gl_ops.ext.p_glSamplerParameteri.unwrap_unchecked())(name, GL_TEXTURE_SRGB_DECODE_EXT, (GL_SKIP_DECODE_EXT as GLenum) as i32);
    }
    checkGLcall!(gl_info, "sampler creation");

    (*sampler_gl).name = name;

    context_release(context);
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_gl_init(mut sampler_gl: *mut wined3d_sampler_gl, mut device: *mut wined3d_device, mut desc: *const wined3d_sampler_desc, mut parent: *mut ::core::ffi::c_void, mut parent_ops: *const wined3d_parent_ops) {
    WINE_TRACE!("sampler_gl %p, device %p, desc %p, parent %p, parent_ops %p.\n", sampler_gl, device, desc, parent, parent_ops);
    wined3d_sampler_init(&raw mut (*sampler_gl).s, device, desc, parent, parent_ops);
    if (*wined3d_adapter_gl((*device).adapter)).gl_info.supported
        [ARB_SAMPLER_OBJECTS as usize]
        != 0
    {
        wined3d_cs_init_object(
            (*device).cs as *mut wined3d_cs,
            Some(
                wined3d_sampler_gl_cs_init as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
            ),
            sampler_gl as *mut ::core::ffi::c_void,
        );
    }
}

#[no_mangle]
pub unsafe extern "C" fn vk_filter_from_wined3d(f: wined3d_texture_filter_type) -> VkFilter {
    match f {
        WINED3D_TEXF_POINT => return VK_FILTER_NEAREST,
        WINED3D_TEXF_LINEAR => return VK_FILTER_LINEAR,
        _ => {
            WINE_ERR!("Invalid filter type %#x.\n", f as ::core::ffi::c_uint);
            return VK_FILTER_NEAREST;
        }
    }
}

unsafe extern "C" fn vk_mipmap_mode_from_wined3d(f: wined3d_texture_filter_type) -> VkSamplerMipmapMode {
    match f as ::core::ffi::c_uint {
        WINED3D_TEXF_NONE | WINED3D_TEXF_POINT => {
            return VK_SAMPLER_MIPMAP_MODE_NEAREST;
        }
        WINED3D_TEXF_LINEAR => {
            return VK_SAMPLER_MIPMAP_MODE_LINEAR;
        }
        _ => {
            ERR!("Invalid filter type %#x.\n", f);
            return VK_SAMPLER_MIPMAP_MODE_NEAREST;
        }
    }
}

unsafe extern "C" fn vk_address_mode_from_wined3d(mut a: wined3d_texture_address) -> VkSamplerAddressMode {
    match a as ::core::ffi::c_uint {
        WINED3D_TADDRESS_WRAP => return VK_SAMPLER_ADDRESS_MODE_REPEAT,
        WINED3D_TADDRESS_MIRROR => return VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT,
        WINED3D_TADDRESS_CLAMP => return VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE,
        WINED3D_TADDRESS_BORDER => return VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER,
        WINED3D_TADDRESS_MIRROR_ONCE => return VK_SAMPLER_ADDRESS_MODE_MIRROR_CLAMP_TO_EDGE,
        _ => {
            ERR!("Invalid address mode %#x.\n", a as ::core::ffi::c_uint);
            return VK_SAMPLER_ADDRESS_MODE_REPEAT;
        }
    }
}

unsafe extern "C" fn vk_border_colour_from_wined3d(colour: *const wined3d_color) -> VkBorderColor {
    let mut i: ::core::ffi::c_uint = 0;
    static mut colours: [C2RustUnnamed_58; 3] = [
        C2RustUnnamed_58 {
            wined3d_colour: wined3d_color {
                r: 0.0f32,
                g: 0.0f32,
                b: 0.0f32,
                a: 0.0f32,
            },
            vk_colour: VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK,
        },
        C2RustUnnamed_58 {
            wined3d_colour: wined3d_color {
                r: 0.0f32,
                g: 0.0f32,
                b: 0.0f32,
                a: 1.0f32,
            },
            vk_colour: VK_BORDER_COLOR_FLOAT_OPAQUE_BLACK,
        },
        C2RustUnnamed_58 {
            wined3d_colour: wined3d_color {
                r: 1.0f32,
                g: 1.0f32,
                b: 1.0f32,
                a: 1.0f32,
            },
            vk_colour: VK_BORDER_COLOR_FLOAT_OPAQUE_WHITE,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!(colours) as usize {
        if memcmp(
            core::ptr::addr_of!(colours[i as usize]) as *const ::core::ffi::c_void,
            colour as *const ::core::ffi::c_void,
            ::core::mem::size_of::<wined3d_color>() as size_t,
        ) == 0
        {
            return colours[i as usize].vk_colour;
        }
        i = i.wrapping_add(1);
    }

    return VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK;
}

unsafe extern "C" fn wined3d_sampler_vk_cs_init(object: *mut ::core::ffi::c_void) {
    let mut reduction_desc: VkSamplerReductionModeCreateInfo = core::mem::zeroed();
    let sampler_vk: *mut wined3d_sampler_vk = object as *mut wined3d_sampler_vk;
    let mut desc: *const wined3d_sampler_desc = core::ptr::null();
    let mut d3d_info: *const wined3d_d3d_info = core::ptr::null();
    let mut sampler_desc: VkSamplerCreateInfo = core::mem::zeroed();
    let mut vk_info: *const wined3d_vk_info = core::ptr::null();
    let mut context_vk: *mut wined3d_context_vk = core::ptr::null_mut();
    let mut device_vk: *mut wined3d_device_vk = core::ptr::null_mut();
    let mut vk_sampler: VkSampler = core::mem::zeroed();
    let mut vr: VkResult = core::mem::zeroed();

    context_vk = wined3d_context_vk(context_acquire(
        (*sampler_vk).s.device,
        core::ptr::null_mut(),
        0,
    ));
    device_vk = wined3d_device_vk((*context_vk).c.device);
    d3d_info = (*context_vk).c.d3d_info;
    vk_info = (*context_vk).vk_info;

    desc = core::ptr::addr_of!((*sampler_vk).s.desc);
    sampler_desc.sType = VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO;
    sampler_desc.pNext = core::ptr::null();
    sampler_desc.flags = 0;
    sampler_desc.magFilter = vk_filter_from_wined3d((*desc).mag_filter);
    sampler_desc.minFilter = vk_filter_from_wined3d((*desc).min_filter);
    sampler_desc.mipmapMode = vk_mipmap_mode_from_wined3d((*desc).mip_filter);
    sampler_desc.addressModeU = vk_address_mode_from_wined3d((*desc).address_u);
    sampler_desc.addressModeV = vk_address_mode_from_wined3d((*desc).address_v);
    sampler_desc.addressModeW = vk_address_mode_from_wined3d((*desc).address_w);
    sampler_desc.mipLodBias = (*desc).lod_bias;
    sampler_desc.anisotropyEnable =
        ((*desc).max_anisotropy != 1) as ::core::ffi::c_int as VkBool32;
    sampler_desc.maxAnisotropy = (*desc).max_anisotropy as ::core::ffi::c_float;
    sampler_desc.compareEnable = ((*desc).reduction_mode as ::core::ffi::c_uint
        == WINED3D_FILTER_REDUCTION_COMPARISON as ::core::ffi::c_uint) as ::core::ffi::c_int as VkBool32;
    sampler_desc.compareOp = vk_compare_op_from_wined3d((*desc).comparison_func);
    sampler_desc.minLod = (*desc).min_lod;
    sampler_desc.maxLod = (*desc).max_lod;
    sampler_desc.borderColor = VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK;
    sampler_desc.unnormalizedCoordinates = VK_FALSE as VkBool32;

    if (*desc).address_u as ::core::ffi::c_uint == WINED3D_TADDRESS_BORDER as ::core::ffi::c_uint
        || (*desc).address_v as ::core::ffi::c_uint == WINED3D_TADDRESS_BORDER as ::core::ffi::c_uint
        || (*desc).address_w as ::core::ffi::c_uint == WINED3D_TADDRESS_BORDER as ::core::ffi::c_uint
    {
        sampler_desc.borderColor = vk_border_colour_from_wined3d(
            core::ptr::addr_of!((*desc).border_color) as *const wined3d_color,
        );
    }
    if (*desc).mip_base_level != 0 {
        WINE_FIXME!("Unhandled mip_base_level %u.\n", (*desc).mip_base_level);
    }
    if ((*d3d_info).wined3d_creation_flags & WINED3D_SRGB_READ_WRITE_CONTROL) != 0 && (*desc).srgb_decode == 0 {
        WINE_FIXME!("Unhandled srgb_decode %#x.\n", (*desc).srgb_decode);
    }

    reduction_desc.reductionMode = vk_reduction_mode_from_wined3d((*desc).reduction_mode);
    if reduction_desc.reductionMode as ::core::ffi::c_uint
        != VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE as ::core::ffi::c_uint
    {
        if (*vk_info).supported[WINED3D_VK_EXT_SAMPLER_FILTER_MINMAX as usize] != 0 {
            reduction_desc.sType = VK_STRUCTURE_TYPE_SAMPLER_REDUCTION_MODE_CREATE_INFO;
            reduction_desc.pNext = sampler_desc.pNext;
            sampler_desc.pNext = &mut reduction_desc as *mut _ as *const ::core::ffi::c_void;
        } else { WINE_FIXME!("Sampler min/max reduction filtering is not supported.\n"); }
    }

    vr = ((*vk_info).vk_ops.vkCreateSampler.unwrap_unchecked())(
        (*device_vk).vk_device,
        &mut sampler_desc,
        core::ptr::null(),
        &mut vk_sampler,
    );
    context_release(&mut (*context_vk).c);
    if (vr as ::core::ffi::c_int) < 0 {
        WINE_ERR!("Failed to create Vulkan sampler, vr %s.\n", wined3d_debug_vkresult(vr));
        return;
    }
    WINE_TRACE!("Created sampler 0x%s.\n", wine_dbgstr_longlong(vk_sampler as ULONGLONG));

    (*sampler_vk).vk_image_info.sampler = vk_sampler;
    (*sampler_vk).vk_image_info.imageView = (VK_NULL_HANDLE as _);
    (*sampler_vk).vk_image_info.imageLayout = VK_IMAGE_LAYOUT_UNDEFINED;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_vk_init(sampler_vk: *mut wined3d_sampler_vk, device: *mut wined3d_device, desc: *const wined3d_sampler_desc, parent: *mut ::core::ffi::c_void, parent_ops: *const wined3d_parent_ops) {
    TRACE!(
        "sampler_vk %p, device %p, desc %p, parent %p, parent_ops %p.\n",
        sampler_vk,
        device,
        desc,
        parent,
        parent_ops
    );

    wined3d_sampler_init(
        core::ptr::addr_of_mut!((*sampler_vk).s),
        device,
        desc,
        parent,
        parent_ops,
    );
    wined3d_cs_init_object(
        (*device).cs as *mut wined3d_cs,
        Some(wined3d_sampler_vk_cs_init as unsafe extern "C" fn(*mut core::ffi::c_void) -> ()),
        sampler_vk as *mut core::ffi::c_void,
    );
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_create(
    device: *mut wined3d_device,
    desc: *const wined3d_sampler_desc,
    parent: *mut core::ffi::c_void,
    parent_ops: *const wined3d_parent_ops,
    sampler: *mut *mut wined3d_sampler,
) -> HRESULT {
    TRACE!(
        "device %p, desc %p, parent %p, parent_ops %p, sampler %p.\n",
        device,
        desc,
        parent,
        parent_ops,
        sampler
    );

    if ((*desc).address_u as u32) < (WINED3D_TADDRESS_WRAP as u32)
        || ((*desc).address_u as u32) > (WINED3D_TADDRESS_MIRROR_ONCE as u32)
        || ((*desc).address_v as u32) < (WINED3D_TADDRESS_WRAP as u32)
        || ((*desc).address_v as u32) > (WINED3D_TADDRESS_MIRROR_ONCE as u32)
        || ((*desc).address_w as u32) < (WINED3D_TADDRESS_WRAP as u32)
        || ((*desc).address_w as u32) > (WINED3D_TADDRESS_MIRROR_ONCE as u32)
    {
        return WINED3DERR_INVALIDCALL;
    }

    if ((*desc).mag_filter as u32) < (WINED3D_TEXF_POINT as u32)
        || ((*desc).mag_filter as u32) > (WINED3D_TEXF_LINEAR as u32)
        || ((*desc).min_filter as u32) < (WINED3D_TEXF_POINT as u32)
        || ((*desc).min_filter as u32) > (WINED3D_TEXF_LINEAR as u32)
        || ((*desc).mip_filter as u32) > (WINED3D_TEXF_LINEAR as u32)
    {
        return WINED3DERR_INVALIDCALL;
    }

    return ((*(*(*device).adapter).adapter_ops)
        .adapter_create_sampler
        .unwrap_unchecked())(device, desc, parent, parent_ops, sampler);
}

unsafe extern "C" fn texture_gl_apply_base_level(
    mut texture_gl: *mut wined3d_texture_gl,
    mut desc: *const wined3d_sampler_desc,
    mut gl_info: *const wined3d_gl_info,
) {
    let mut gl_tex: *mut gl_texture = ::core::ptr::null_mut::<gl_texture>();
    gl_tex = wined3d_texture_gl_get_gl_texture(
        texture_gl,
        ((*texture_gl).t.flags & WINED3D_TEXTURE_IS_SRGB) != 0,
    );
    if (*desc).mip_base_level != (*gl_tex).sampler_desc.mip_base_level {
        (*gl_info)
            .gl_ops
            .gl
            .p_glTexParameteri
            .unwrap_unchecked()(
            (*texture_gl).target,
            GL_TEXTURE_BASE_LEVEL as GLenum,
            (*desc).mip_base_level as GLint,
        );
        (*gl_tex).sampler_desc.mip_base_level = (*desc).mip_base_level;
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_sampler_gl_bind(sampler_gl: *mut wined3d_sampler_gl, unit: ::core::ffi::c_uint, texture_gl: *mut wined3d_texture_gl, context_gl: *const wined3d_context_gl) {
    let gl_info: *const wined3d_gl_info = (*context_gl).gl_info;

    if (*gl_info).supported[ARB_SAMPLER_OBJECTS as usize] != 0 {
        ((*gl_info).gl_ops.ext.p_glBindSampler.unwrap_unchecked())(unit as GLuint, (*sampler_gl).name);
        checkGLcall!(gl_info, b"bind sampler\0".as_ptr() as *const core::ffi::c_char);
    } else if !texture_gl.is_null() {
        wined3d_texture_gl_apply_sampler_desc(texture_gl, core::ptr::addr_of_mut!((*sampler_gl).s.desc), context_gl);
    } else {
        ERR!("Could not apply sampler state.\n");
    }

    if !texture_gl.is_null() {
        texture_gl_apply_base_level(texture_gl, core::ptr::addr_of_mut!((*sampler_gl).s.desc), gl_info);
    }
}

unsafe extern "C" fn vk_reduction_mode_from_wined3d(mode: wined3d_filter_reduction_mode) -> VkSamplerReductionMode {
    match mode {
        WINED3D_FILTER_REDUCTION_WEIGHTED_AVERAGE | WINED3D_FILTER_REDUCTION_COMPARISON => return VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE,
        WINED3D_FILTER_REDUCTION_MINIMUM => return VK_SAMPLER_REDUCTION_MODE_MIN,
        WINED3D_FILTER_REDUCTION_MAXIMUM => return VK_SAMPLER_REDUCTION_MODE_MAX,
        _ => {
            WINE_FIXME!("Unhandled reduction mode %#x.\n", mode as core::ffi::c_uint);
            return VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE;
        }
    }
}
