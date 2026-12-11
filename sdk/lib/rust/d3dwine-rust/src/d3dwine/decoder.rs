use crate::d3dwine::context_vk::wined3d_aux_command_pool_vk_get_buffer;
use crate::d3dwine::context_vk::wined3d_aux_command_pool_vk_retire_buffer;
use crate::d3dwine::buffer::wined3d_buffer_create;
use crate::d3dwine::buffer::wined3d_buffer_load_location;
use crate::d3dwine::buffer::wined3d_buffer_load_sysmem;
use crate::d3dwine::context_vk::wined3d_context_vk_allocate_memory;
use crate::d3dwine::context_vk::wined3d_context_vk_create_image;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_image;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_va_decoder;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_vk_image;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_vk_image_view;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_vk_video_parameters;
use crate::d3dwine::context_vk::wined3d_context_vk_destroy_vk_video_session;
use crate::d3dwine::context_vk::wined3d_context_vk_free_memory;
use crate::d3dwine::context_vk::wined3d_context_vk_image_barrier;
use crate::d3dwine::context_vk::wined3d_context_vk_submit_command_buffer;
use crate::d3dwine::context_vk::wined3d_context_vk_wait_command_buffer;
use crate::d3dwine::cs::wined3d_cs_emit_decode;
use crate::d3dwine::cs::wined3d_cs_init_object;
use crate::d3dwine::view::wined3d_decoder_output_view_decref;
use crate::d3dwine::view::wined3d_decoder_output_view_incref;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut wined3d_null_decoder_ops: wined3d_decoder_ops = unsafe {
    wined3d_decoder_ops {
        get_profiles: Some(
            wined3d_null_decoder_get_profiles
                as unsafe extern "C" fn(
                    *mut wined3d_adapter,
                    *mut ::core::ffi::c_uint,
                    *mut GUID,
                ) -> (),
        ),
        create: None,
        destroy: None,
        decode: None,
    }
};
#[no_mangle]
pub static mut wined3d_decoder_vk_ops: wined3d_decoder_ops = unsafe {
    wined3d_decoder_ops {
        get_profiles: Some(
            wined3d_decoder_vk_get_profiles
                as unsafe extern "C" fn(
                    *mut wined3d_adapter,
                    *mut ::core::ffi::c_uint,
                    *mut GUID,
                ) -> (),
        ),
        create: Some(
            wined3d_decoder_vk_create
                as unsafe extern "C" fn(
                    *mut wined3d_device,
                    *const wined3d_decoder_desc,
                    *mut *mut wined3d_decoder,
                ) -> HRESULT,
        ),
        destroy: Some(
            wined3d_decoder_vk_destroy as unsafe extern "C" fn(*mut wined3d_decoder) -> (),
        ),
        decode: Some(
            wined3d_decoder_vk_decode
                as unsafe extern "C" fn(
                    *mut wined3d_context,
                    *mut wined3d_decoder,
                    *mut wined3d_decoder_output_view,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
    }
};

#[no_mangle]
pub static mut wined3d_decoder_va_vk_ops: wined3d_decoder_ops = unsafe {
    wined3d_decoder_ops {
        get_profiles: Some(
            wined3d_decoder_va_vk_get_profiles
                as unsafe extern "C" fn(
                    *mut wined3d_adapter,
                    *mut ::core::ffi::c_uint,
                    *mut GUID,
                ) -> (),
        ),
        create: Some(
            wined3d_decoder_va_vk_create
                as unsafe extern "C" fn(
                    *mut wined3d_device,
                    *const wined3d_decoder_desc,
                    *mut *mut wined3d_decoder,
                ) -> HRESULT,
        ),
        destroy: Some(
            wined3d_decoder_va_vk_destroy as unsafe extern "C" fn(*mut wined3d_decoder) -> (),
        ),
        decode: Some(
            wined3d_decoder_va_vk_decode
                as unsafe extern "C" fn(
                    *mut wined3d_context,
                    *mut wined3d_decoder,
                    *mut wined3d_decoder_output_view,
                    ::core::ffi::c_uint,
                    ::core::ffi::c_uint,
                ) -> (),
        ),
    }
};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wined3d_decoder {
    pub ref_0: LONG,
    pub device: *mut wined3d_device,
    pub desc: wined3d_decoder_desc,
    pub bitstream: *mut wined3d_buffer,
    pub parameters: *mut wined3d_buffer,
    pub matrix: *mut wined3d_buffer,
    pub slice_control: *mut wined3d_buffer,
    pub output_view: *mut wined3d_decoder_output_view,
    pub feedback_cs: CRITICAL_SECTION,
    pub feedback_number: ::core::ffi::c_uint,
    pub feedback_pic_entry: uint8_t,
    pub feedback_field: bool,
    pub width: ::core::ffi::c_uint,
    pub height: ::core::ffi::c_uint,
}
pub type Pwined3d_decoder = *mut wined3d_decoder;

pub const MAX_VK_DECODE_REFERENCE_SLOTS: usize = 16;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct wined3d_decoder_image_vk {
    pub dxva_index: u8,
    pub used: bool,
    pub output_image: wined3d_image_vk,
    pub dpb_image: wined3d_image_vk,
    pub output_view: VkImageView,
    pub dpb_view: VkImageView,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wined3d_decoder_vk {
    pub d: wined3d_decoder,
    pub vk_session: VkVideoSessionKHR,
    pub command_buffer_id: uint64_t,
    pub session_memory: *mut wined3d_allocator_block,
    pub vk_session_memory: VkDeviceMemory,
    pub distinct_dpb: bool,
    pub layered_dpb: bool,
    pub initialized: bool,
    pub needs_wait_semaphore: bool,
    pub command_buffer: wined3d_aux_command_buffer_vk,
    pub bitstream_alignment: VkDeviceSize,
    pub images: [wined3d_decoder_image_vk; 17],
    pub layered_output_image: wined3d_image_vk,
    pub layered_dpb_image: wined3d_image_vk,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct h264_reference_info {
    pub picture_info: VkVideoPictureResourceInfoKHR,
    pub h264_dpb_slot: VkVideoDecodeH264DpbSlotInfoKHR,
    pub h264_reference: StdVideoDecodeH264ReferenceInfo,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct wined3d_decoder_image_va_vk {
    pub image: VkImage,
    pub command_buffer_id: u64,
    pub valid: bool,
    pub used: bool,
    pub dxva_index: u8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct wined3d_decoder_va_vk {
    pub d: wined3d_decoder,
    pub va_decoder: uint64_t,
    pub images: [wined3d_decoder_image_va_vk; 17],
}

unsafe extern "C" fn wined3d_decoder_cleanup(decoder: *mut wined3d_decoder) {
    wined3d_buffer_decref((*decoder).bitstream);
    wined3d_buffer_decref((*decoder).parameters);
    wined3d_buffer_decref((*decoder).matrix);
    wined3d_buffer_decref((*decoder).slice_control);
    wined3d_lock_cleanup(core::ptr::addr_of_mut!((*decoder).feedback_cs));
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_decref(decoder: *mut wined3d_decoder) -> ULONG {
    let refcount: ULONG = InterlockedDecrement(&raw mut (*decoder).ref_0) as ULONG;

    if refcount == 0 {
        wined3d_mutex_lock();
        ((*(*(*(*decoder).device).adapter).decoder_ops).destroy.unwrap_unchecked())(decoder);
        wined3d_mutex_unlock();
    }

    refcount
}
unsafe extern "C" fn is_supported_codec(adapter: *mut wined3d_adapter, codec: *const GUID) -> bool {
    let mut profiles: [GUID; (WINED3D_DECODER_MAX_PROFILE_COUNT as _)] = core::mem::zeroed();
    let mut count: core::ffi::c_uint = 0;

    ((*(*adapter).decoder_ops).get_profiles.unwrap_unchecked())(
        adapter,
        &mut count,
        profiles.as_mut_ptr(),
    );

    let mut i: core::ffi::c_uint = 0;
    while i < count {
        if IsEqualGUID!(&profiles[i as usize], codec) != false {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}
unsafe extern "C" fn wined3d_decoder_init(
    decoder: *mut wined3d_decoder,
    device: *mut wined3d_device,
    desc: *const wined3d_decoder_desc,
    gpu_bitstream: bool,
) -> HRESULT {
    let mut hr: HRESULT;

    let mut buffer_desc: wined3d_buffer_desc = wined3d_buffer_desc {
        byte_width: 0,
        usage: 0,
        bind_flags: 0,
        access: WINED3D_RESOURCE_ACCESS_CPU | WINED3D_RESOURCE_ACCESS_MAP_R | WINED3D_RESOURCE_ACCESS_MAP_W,
        misc_flags: 0,
        structure_byte_stride: 0,
    };

    (*decoder).ref_0 = 1 as LONG;
    (*decoder).device = device;
    (*decoder).desc = *desc;
    (*decoder).width = (*desc).width;
    (*decoder).height = (*desc).height;
    wined3d_lock_init!(
        core::ptr::addr_of_mut!((*decoder).feedback_cs),
        b"wined3d_decoder.feedback_cs\0".as_ptr() as *const ::core::ffi::c_char,
    );

    buffer_desc.byte_width = core::mem::size_of::<DXVA_PicParams_H264>() as ::core::ffi::c_uint;
    hr = wined3d_buffer_create(
        device,
        core::ptr::addr_of_mut!(buffer_desc),
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(wined3d_null_parent_ops),
        core::ptr::addr_of_mut!((*decoder).parameters),
    );
    if hr < 0 {
        return hr;
    }

    buffer_desc.byte_width = core::mem::size_of::<DXVA_Qmatrix_H264>() as ::core::ffi::c_uint;
    hr = wined3d_buffer_create(
        device,
        core::ptr::addr_of_mut!(buffer_desc),
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(wined3d_null_parent_ops),
        core::ptr::addr_of_mut!((*decoder).matrix),
    );
    if hr < 0 {
        wined3d_buffer_decref((*decoder).parameters);
        return hr;
    }

    /* NVidia gives 64 * sizeof(core::mem::size_of::<DXVA_Slice_H264_Long>()).
     * AMD gives 4096 bytes. Pick the smaller one. */
    buffer_desc.byte_width = 4096 as ::core::ffi::c_uint;
    hr = wined3d_buffer_create(
        device,
        core::ptr::addr_of_mut!(buffer_desc),
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(wined3d_null_parent_ops),
        core::ptr::addr_of_mut!((*decoder).slice_control),
    );
    if hr < 0 {
        wined3d_buffer_decref((*decoder).matrix);
        wined3d_buffer_decref((*decoder).parameters);
        return hr;
    }

    /* NVidia makes this buffer as large as width * height (as if each pixel
     * is at most 1 byte). AMD makes it larger than that.
     * Go with the smaller of the two. */
    buffer_desc.byte_width = (*desc).width.wrapping_mul((*desc).height);
    if gpu_bitstream {
        buffer_desc.bind_flags = WINED3D_BIND_DECODER_SRC;
        buffer_desc.access = WINED3D_RESOURCE_ACCESS_GPU | WINED3D_RESOURCE_ACCESS_MAP_W;
        buffer_desc.usage = WINED3DUSAGE_DYNAMIC as ::core::ffi::c_uint;
    }

    hr = wined3d_buffer_create(
        device,
        core::ptr::addr_of_mut!(buffer_desc),
        core::ptr::null(),
        core::ptr::null_mut(),
        core::ptr::addr_of!(wined3d_null_parent_ops),
        core::ptr::addr_of_mut!((*decoder).bitstream),
    );
    if hr < 0 {
        wined3d_buffer_decref((*decoder).matrix);
        wined3d_buffer_decref((*decoder).parameters);
        wined3d_buffer_decref((*decoder).slice_control);
        return hr;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_create(device: *mut wined3d_device, desc: *const wined3d_decoder_desc, decoder: *mut *mut wined3d_decoder) -> HRESULT {
    if !is_supported_codec((*device).adapter, core::ptr::addr_of!((*desc).codec)) {
        WARN!("Codec %s is not supported; returning E_INVALIDARG.\n", debugstr_guid(core::ptr::addr_of!((*desc).codec)));
        return E_INVALIDARG;
    }

    return ((*(*(*device).adapter).decoder_ops).create.unwrap_unchecked())(device, desc, decoder);
}
unsafe extern "C" fn wined3d_null_decoder_get_profiles(adapter: *mut wined3d_adapter, count: *mut ::core::ffi::c_uint, profiles: *mut GUID) {
    *count = 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn wined3d_decoder_vk(decoder: *mut wined3d_decoder) -> *mut wined3d_decoder_vk {
    (decoder as *mut u8).sub(core::mem::offset_of!(wined3d_decoder_vk, d)) as *mut wined3d_decoder_vk
}
unsafe extern "C" fn fill_vk_profile_info(profile: *mut VkVideoProfileInfoKHR, codec: *const GUID, format: wined3d_format_id) {
    (*profile).sType = VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR;

    if format == WINED3DFMT_NV12_PLANAR {
        (*profile).chromaSubsampling = VK_VIDEO_CHROMA_SUBSAMPLING_420_BIT_KHR;
        (*profile).lumaBitDepth = VK_VIDEO_COMPONENT_BIT_DEPTH_8_BIT_KHR;
        (*profile).chromaBitDepth = VK_VIDEO_COMPONENT_BIT_DEPTH_8_BIT_KHR;
    } else { WINE_FIXME!("Unhandled output format %s.\n", debug_d3dformat(format)); }

    if IsEqualGUID!(codec, &DXVA_ModeH264_VLD_NoFGT) != false {
        static mut h264_profile: VkVideoDecodeH264ProfileInfoKHR = VkVideoDecodeH264ProfileInfoKHR {
            sType: VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PROFILE_INFO_KHR,
            pNext: core::ptr::null::<::core::ffi::c_void>(),
            stdProfileIdc: STD_VIDEO_H264_PROFILE_IDC_HIGH,
            pictureLayout: VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_PROGRESSIVE_KHR,
        };
        (*profile).pNext = &raw const h264_profile as *const ::core::ffi::c_void;
        (*profile).videoCodecOperation = VK_VIDEO_CODEC_OPERATION_DECODE_H264_BIT_KHR;
    } else { WINE_FIXME!("Unhandled codec %s.\n", debugstr_guid(codec as *const _GUID)); }
}
unsafe extern "C" fn wined3d_decoder_vk_is_h264_decode_supported(adapter_vk: *const wined3d_adapter_vk) -> bool {
    let mut h264_caps: VkVideoDecodeH264CapabilitiesKHR = core::mem::zeroed();
    h264_caps.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_CAPABILITIES_KHR;
    let mut decode_caps: VkVideoDecodeCapabilitiesKHR = core::mem::zeroed();
    decode_caps.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_CAPABILITIES_KHR;
    let mut profile: VkVideoProfileInfoKHR = core::mem::zeroed();
    profile.sType = VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR;
    let mut caps: VkVideoCapabilitiesKHR = core::mem::zeroed();
    caps.sType = VK_STRUCTURE_TYPE_VIDEO_CAPABILITIES_KHR;
    let vk_info: *const wined3d_vk_info = core::ptr::addr_of!((*adapter_vk).vk_info);
    let mut vr: VkResult;

    if (*vk_info).supported[WINED3D_VK_KHR_VIDEO_DECODE_H264 as usize] == 0 {
        return false;
    }

    /* Only NV12 is required to be supported. */
    fill_vk_profile_info(
        core::ptr::addr_of_mut!(profile),
        core::ptr::addr_of!(DXVA_ModeH264_VLD_NoFGT),
        WINED3DFMT_NV12_PLANAR,
    );

    caps.pNext = core::ptr::addr_of_mut!(decode_caps) as *mut core::ffi::c_void;
    decode_caps.pNext = core::ptr::addr_of_mut!(h264_caps) as *mut core::ffi::c_void;
    vr = ((*vk_info).vk_ops.vkGetPhysicalDeviceVideoCapabilitiesKHR.unwrap_unchecked())(
        (*adapter_vk).physical_device,
        core::ptr::addr_of_mut!(profile),
        core::ptr::addr_of_mut!(caps),
    );
    if vr != VK_SUCCESS {
        ERR!(
            "Failed to query video capabilities, vr %s.\n",
            wined3d_debug_vkresult(vr),
        );
        return false;
    }

    return true;
}
unsafe extern "C" fn wined3d_decoder_vk_get_profiles(adapter: *mut wined3d_adapter, count: *mut ::core::ffi::c_uint, profiles: *mut GUID) {
    let adapter_vk: *const wined3d_adapter_vk = wined3d_adapter_vk(adapter);
    *count = 0 as ::core::ffi::c_uint;
    if (*adapter_vk).vk_info.supported[WINED3D_VK_KHR_VIDEO_QUEUE as usize] == 0 {
        return;
    }
    if wined3d_decoder_vk_is_h264_decode_supported(adapter_vk) {
        let idx = *count;
        *count = idx.wrapping_add(1);
        *profiles.add(idx as usize) = DXVA_ModeH264_E;
    }
}
unsafe extern "C" fn wined3d_decoder_vk_destroy_images(
    decoder_vk: *mut wined3d_decoder_vk,
    context_vk: *mut wined3d_context_vk,
) {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(&(*decoder_vk).images) as usize {
        let image: *mut wined3d_decoder_image_vk =
            &raw mut (*decoder_vk).images[i as usize];

        if !((*image).output_view == 0) {
            wined3d_context_vk_destroy_image(context_vk, &raw mut (*image).output_image);
            wined3d_context_vk_destroy_vk_image_view(context_vk, (*image).output_view, (*decoder_vk).command_buffer_id);
            (*image).output_view = (VK_NULL_HANDLE as _);
        }
        if (*decoder_vk).distinct_dpb && !((*image).dpb_view == 0) {
            wined3d_context_vk_destroy_image(context_vk, &raw mut (*image).dpb_image);
            wined3d_context_vk_destroy_vk_image_view(context_vk, (*image).dpb_view, (*decoder_vk).command_buffer_id);
            (*image).dpb_view = (VK_NULL_HANDLE as _);
        }
        i = i.wrapping_add(1);
    }

    if (*decoder_vk).layered_dpb {
        wined3d_context_vk_destroy_image(context_vk, &raw mut (*decoder_vk).layered_output_image);
        if (*decoder_vk).distinct_dpb {
            wined3d_context_vk_destroy_image(context_vk, &raw mut (*decoder_vk).layered_dpb_image);
        }
    } else {
        let mut i_0: ::core::ffi::c_uint = 0;
        while (i_0 as usize) < ARRAY_SIZE!(&(*decoder_vk).images) as usize {
            let image_0: *mut wined3d_decoder_image_vk =
                &raw mut (*decoder_vk).images[i_0 as usize];

            if (*image_0).output_image.vk_image != 0 {
                wined3d_context_vk_destroy_image(context_vk, &raw mut (*image_0).output_image);
            }
            if (*decoder_vk).distinct_dpb && (*image_0).dpb_image.vk_image != 0 {
                wined3d_context_vk_destroy_image(context_vk, &raw mut (*image_0).dpb_image);
            }
            i_0 = i_0.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn wined3d_decoder_vk_destroy_object(object: *mut core::ffi::c_void) {
    let decoder_vk: *mut wined3d_decoder_vk = object as *mut wined3d_decoder_vk;
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*decoder_vk).d.device);
    let vk_info: *mut wined3d_vk_info = core::ptr::addr_of_mut!((*device_vk).vk_info);
    let context_vk: *mut wined3d_context_vk;

    context_vk = wined3d_context_vk(context_acquire(
        (*decoder_vk).d.device,
        core::ptr::null_mut(),
        0,
    ));

    if !(*decoder_vk).session_memory.is_null() {
        wined3d_context_vk_free_memory(context_vk, (*decoder_vk).session_memory);
    } else {
        (*vk_info)
            .vk_ops
            .vkFreeMemory
            .unwrap_unchecked()(
            (*device_vk).vk_device,
            (*decoder_vk).vk_session_memory,
            core::ptr::null(),
        );
    }

    wined3d_decoder_vk_destroy_images(decoder_vk, context_vk);
    wined3d_context_vk_destroy_vk_video_session(context_vk, (*decoder_vk).vk_session, (*decoder_vk).command_buffer_id);
    free(decoder_vk as *mut core::ffi::c_void);
}
unsafe extern "C" fn wined3d_decoder_vk_destroy(decoder: *mut wined3d_decoder) {
    let decoder_vk: *mut wined3d_decoder_vk = wined3d_decoder_vk(decoder);
    wined3d_decoder_cleanup(decoder);
    wined3d_cs_destroy_object(
        (*(*decoder).device).cs as *mut wined3d_cs,
        Some(wined3d_decoder_vk_destroy_object as unsafe extern "C" fn(*mut core::ffi::c_void)),
        decoder_vk as *mut core::ffi::c_void,
    );
}
unsafe extern "C" fn wined3d_decoder_vk_create_image(decoder_vk: *mut wined3d_decoder_vk, context_vk: *mut wined3d_context_vk, mut usage: VkImageUsageFlags, layout: VkImageLayout, image: *mut wined3d_image_vk, view: *mut VkImageView) -> bool {
    let output_format: *const wined3d_format = wined3d_get_format((*(*decoder_vk).d.device).adapter, (*decoder_vk).d.desc.output_format, 0);
    let mut profile_list: VkVideoProfileListInfoKHR = VkVideoProfileListInfoKHR { sType: VK_STRUCTURE_TYPE_VIDEO_PROFILE_LIST_INFO_KHR, ..core::mem::zeroed() };
    let mut view_desc: VkImageViewCreateInfo = VkImageViewCreateInfo { sType: VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO, ..core::mem::zeroed() };
    let mut profile: VkVideoProfileInfoKHR = VkVideoProfileInfoKHR { sType: VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR, ..core::mem::zeroed() };
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*decoder_vk).d.device);
    let vk_format: VkFormat = (*wined3d_format_vk(output_format)).vk_format;
    let vk_info: *const wined3d_vk_info = (*context_vk).vk_info;
    let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();
    let mut image_desc: VkImageCreateInfo = core::mem::zeroed();
    let mut vr: VkResult;

    if !(*decoder_vk).distinct_dpb {
        usage |= VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR;
    }

    profile_list.profileCount = 1;
    profile_list.pProfiles = &mut profile;
    fill_vk_profile_info(&mut profile, core::ptr::addr_of!((*decoder_vk).d.desc.codec), (*decoder_vk).d.desc.output_format);

    wined3d_init_vk_image_info(&mut image_desc, VK_IMAGE_TYPE_2D, usage, vk_format,
            (*decoder_vk).d.width, (*decoder_vk).d.height, 1);
    image_desc.arrayLayers = if (*decoder_vk).layered_dpb { ARRAY_SIZE!((*decoder_vk).images) } else { 1 };
    image_desc.pNext = &profile_list as *const _ as *const core::ffi::c_void;
    if !wined3d_context_vk_create_image(context_vk, &mut image_desc, image) {
        ERR!(b"Failed to create output image.\n\0".as_ptr() as PCHAR);
        return false;
    }

    vk_range.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
    vk_range.levelCount = 1;
    vk_range.layerCount = image_desc.arrayLayers;

    wined3d_context_vk_image_barrier(context_vk, (*decoder_vk).command_buffer.vk_command_buffer,
            VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VK_PIPELINE_STAGE_ALL_COMMANDS_BIT, 0, 0,
            VK_IMAGE_LAYOUT_UNDEFINED, layout, (*image).vk_image, &mut vk_range);

    if view.is_null() {
        return false;
    }

    view_desc.image = (*image).vk_image;
    view_desc.viewType = VK_IMAGE_VIEW_TYPE_2D;
    view_desc.format = vk_format;
    view_desc.subresourceRange = vk_range;

    vr = ((*vk_info).vk_ops.vkCreateImageView.unwrap_unchecked())((*device_vk).vk_device, &mut view_desc, core::ptr::null(), view);
    if vr as u64 != 0 {
        ERR!(b"Failed to create image view, vr %s.\n\0".as_ptr() as PCHAR, wined3d_debug_vkresult(vr));
        wined3d_context_vk_destroy_image(context_vk, image);
        return false;
    }

    true
}
unsafe extern "C" fn bind_video_session_memory(decoder_vk: *mut wined3d_decoder_vk) {
    let adapter_vk = wined3d_adapter_vk((*(*decoder_vk).d.device).adapter);
    let device_vk = wined3d_device_vk((*decoder_vk).d.device);
    let vk_info = core::ptr::addr_of_mut!((*device_vk).vk_info);
    let mut requirements: *mut VkVideoSessionMemoryRequirementsKHR = core::ptr::null_mut();
    let mut memory: *mut VkBindVideoSessionMemoryInfoKHR = core::ptr::null_mut();
    let mut context_vk: *mut wined3d_context_vk = core::ptr::null_mut();
    let mut count: uint32_t = 0;
    let mut vr: VkResult;

    context_vk = wined3d_context_vk(context_acquire(
        core::ptr::addr_of_mut!((*device_vk).d),
        core::ptr::null_mut(),
        0,
    ));

    ((*vk_info).vk_ops.vkGetVideoSessionMemoryRequirementsKHR.unwrap_unchecked())(
        (*device_vk).vk_device,
        (*decoder_vk).vk_session,
        core::ptr::addr_of_mut!(count),
        core::ptr::null_mut(),
    );

    requirements = calloc(count as size_t, core::mem::size_of::<VkVideoSessionMemoryRequirementsKHR>() as size_t)
        as *mut VkVideoSessionMemoryRequirementsKHR;
    if requirements.is_null() {
        context_release(core::ptr::addr_of_mut!((*context_vk).c));
        return;
    }

    let mut i: uint32_t = 0;
    while i < count {
        (*requirements.add(i as usize)).sType = VK_STRUCTURE_TYPE_VIDEO_SESSION_MEMORY_REQUIREMENTS_KHR;
        i = i.wrapping_add(1);
    }

    ((*vk_info).vk_ops.vkGetVideoSessionMemoryRequirementsKHR.unwrap_unchecked())(
        (*device_vk).vk_device,
        (*decoder_vk).vk_session,
        core::ptr::addr_of_mut!(count),
        requirements,
    );

    memory = calloc(count as size_t, core::mem::size_of::<VkBindVideoSessionMemoryInfoKHR>() as size_t)
        as *mut VkBindVideoSessionMemoryInfoKHR;
    if memory.is_null() {
        free(requirements as *mut ::core::ffi::c_void);
        context_release(core::ptr::addr_of_mut!((*context_vk).c));
        return;
    }

    let completed: bool = 'out: {
        let mut i: uint32_t = 0;
        while i < count {
            let memory_type_idx: ::core::ffi::c_uint = wined3d_adapter_vk_get_memory_type_index(
                adapter_vk,
                (*requirements.add(i as usize)).memoryRequirements.memoryTypeBits,
                0,
            );
            if memory_type_idx == !(0 as ::core::ffi::c_uint) {
                ERR!(b"Failed to find suitable memory type.\n\0".as_ptr() as PCHAR);
                break 'out false;
            }
            if (*requirements.add(i as usize)).memoryRequirements.alignment > WINED3D_ALLOCATOR_MIN_BLOCK_SIZE as VkDeviceSize {
                ERR!(
                    b"Required alignment is %I64u, but we only support %u.\n\0".as_ptr() as PCHAR,
                    (*requirements.add(i as usize)).memoryRequirements.alignment,
                    WINED3D_ALLOCATOR_MIN_BLOCK_SIZE,
                );
            }
            (*decoder_vk).session_memory = wined3d_context_vk_allocate_memory(
                context_vk,
                memory_type_idx,
                (*requirements.add(i as usize)).memoryRequirements.size,
                core::ptr::addr_of_mut!((*decoder_vk).vk_session_memory),
            );

            (*memory.add(i as usize)).sType = VK_STRUCTURE_TYPE_BIND_VIDEO_SESSION_MEMORY_INFO_KHR;
            (*memory.add(i as usize)).memoryBindIndex = (*requirements.add(i as usize)).memoryBindIndex;
            (*memory.add(i as usize)).memory = (*decoder_vk).vk_session_memory;
            (*memory.add(i as usize)).memoryOffset = (if !(*decoder_vk).session_memory.is_null() {
                (*(*decoder_vk).session_memory).offset
            } else {
                0
            }) as VkDeviceSize;
            (*memory.add(i as usize)).memorySize = (*requirements.add(i as usize)).memoryRequirements.size;

            i = i.wrapping_add(1);
        }
        true
    };

    if completed {
        vr = ((*vk_info).vk_ops.vkBindVideoSessionMemoryKHR.unwrap_unchecked())(
            (*device_vk).vk_device,
            (*decoder_vk).vk_session,
            count,
            memory,
        );
        if vr as ::core::ffi::c_int != VK_SUCCESS {
            ERR!(
                b"Failed to bind memory, vr %s.\n\0".as_ptr() as PCHAR,
                wined3d_debug_vkresult(vr),
            );
        }
    }

    free(requirements as *mut ::core::ffi::c_void);
    free(memory as *mut ::core::ffi::c_void);
    context_release(core::ptr::addr_of_mut!((*context_vk).c));
}
unsafe extern "C" fn wined3d_decoder_vk_create_layered_image(decoder_vk: *mut wined3d_decoder_vk) {
    let mut usage: VkImageUsageFlags = VK_IMAGE_USAGE_VIDEO_DECODE_DST_BIT_KHR | VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*decoder_vk).d.device);
    let context_vk: *mut wined3d_context_vk = core::ptr::addr_of_mut!((*device_vk).context_vk);
    let vk_info: *const wined3d_vk_info = core::ptr::addr_of!((*device_vk).vk_info);
    let output_format: *const wined3d_format_vk = wined3d_format_vk(wined3d_get_format(
        (*device_vk).d.adapter,
        (*decoder_vk).d.desc.output_format,
        0,
    ));

    if !(*decoder_vk).distinct_dpb {
        usage |= VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR;
    }

    if !wined3d_decoder_vk_create_image(
        decoder_vk,
        context_vk,
        usage,
        VK_IMAGE_LAYOUT_VIDEO_DECODE_DST_KHR,
        core::ptr::addr_of_mut!((*decoder_vk).layered_output_image),
        core::ptr::null_mut(),
    ) {
        return;
    }

    if (*decoder_vk).distinct_dpb
        && !wined3d_decoder_vk_create_image(
            decoder_vk,
            context_vk,
            VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR,
            VK_IMAGE_LAYOUT_VIDEO_DECODE_DPB_KHR,
            core::ptr::addr_of_mut!((*decoder_vk).layered_dpb_image),
            core::ptr::null_mut(),
        )
    {
        return;
    }

    let mut i: u32 = 0;
    while (i as usize) < ARRAY_SIZE!((*decoder_vk).images) as usize {
        let mut view_desc: VkImageViewCreateInfo = core::mem::zeroed();
        view_desc.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
        let image: *mut wined3d_decoder_image_vk =
            core::ptr::addr_of_mut!((*decoder_vk).images[i as usize]);
        let mut vr: VkResult;

        view_desc.image = (*decoder_vk).layered_output_image.vk_image;
        view_desc.viewType = VK_IMAGE_VIEW_TYPE_2D;
        view_desc.format = (*output_format).vk_format;
        view_desc.subresourceRange.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
        view_desc.subresourceRange.baseArrayLayer = i;
        view_desc.subresourceRange.layerCount = 1;
        view_desc.subresourceRange.levelCount = 1;
        vr = ((*vk_info).vk_ops.vkCreateImageView.unwrap_unchecked())(
            (*device_vk).vk_device,
            core::ptr::addr_of_mut!(view_desc),
            core::ptr::null(),
            core::ptr::addr_of_mut!((*image).output_view),
        );
        if vr != 0 {
            ERR!(
                b"Failed to create image view, vr %s.\n\0".as_ptr() as PCHAR,
                wined3d_debug_vkresult(vr),
            );
        }

        if (*decoder_vk).distinct_dpb {
            view_desc.image = (*decoder_vk).layered_dpb_image.vk_image;
            vr = ((*vk_info).vk_ops.vkCreateImageView.unwrap_unchecked())(
                (*device_vk).vk_device,
                core::ptr::addr_of_mut!(view_desc),
                core::ptr::null(),
                core::ptr::addr_of_mut!((*image).dpb_view),
            );
            if vr != 0 {
                ERR!(
                    b"Failed to create image view, vr %s.\n\0".as_ptr() as PCHAR,
                    wined3d_debug_vkresult(vr),
                );
            }
        } else {
            (*image).dpb_view = (*image).output_view;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn wined3d_decoder_vk_cs_init(object: *mut core::ffi::c_void) {
    let mut h264_caps: VkVideoDecodeH264CapabilitiesKHR = core::mem::zeroed();
    h264_caps.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_CAPABILITIES_KHR;
    let mut decode_caps: VkVideoDecodeCapabilitiesKHR = core::mem::zeroed();
    decode_caps.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_CAPABILITIES_KHR;
    let mut session_desc: VkVideoSessionCreateInfoKHR = core::mem::zeroed();
    session_desc.sType = VK_STRUCTURE_TYPE_VIDEO_SESSION_CREATE_INFO_KHR;
    let mut profile: VkVideoProfileInfoKHR = core::mem::zeroed();
    profile.sType = VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR;
    let mut caps: VkVideoCapabilitiesKHR = core::mem::zeroed();
    caps.sType = VK_STRUCTURE_TYPE_VIDEO_CAPABILITIES_KHR;
    let decoder_vk: *mut wined3d_decoder_vk = object as *mut wined3d_decoder_vk;
    let adapter_vk: *mut wined3d_adapter_vk = wined3d_adapter_vk((*(*decoder_vk).d.device).adapter);
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*decoder_vk).d.device);
    let vk_info: *const wined3d_vk_info = core::ptr::addr_of!((*device_vk).vk_info);
    let mut output_format: *const wined3d_format_vk;
    let mut vr: VkResult;

    output_format = wined3d_format_vk(wined3d_get_format(
        core::ptr::addr_of_mut!((*adapter_vk).a),
        (*decoder_vk).d.desc.output_format,
        0,
    ));

    session_desc.queueFamilyIndex = (*device_vk).decode_queue.vk_queue_family_index;
    session_desc.pVideoProfile = core::ptr::addr_of_mut!(profile);
    session_desc.pictureFormat = (*output_format).vk_format;
    session_desc.referencePictureFormat = (*output_format).vk_format;

    fill_vk_profile_info(
        core::ptr::addr_of_mut!(profile),
        core::ptr::addr_of_mut!((*decoder_vk).d.desc.codec),
        (*decoder_vk).d.desc.output_format,
    );

    if IsEqualGUID!(
        core::ptr::addr_of!((*decoder_vk).d.desc.codec),
        core::ptr::addr_of!(DXVA_ModeH264_VLD_NoFGT),
    ) != false
    {
        caps.pNext = core::ptr::addr_of_mut!(decode_caps) as *mut core::ffi::c_void;
        decode_caps.pNext = core::ptr::addr_of_mut!(h264_caps) as *mut core::ffi::c_void;

        vr = ((*vk_info).vk_ops.vkGetPhysicalDeviceVideoCapabilitiesKHR.unwrap_unchecked())(
            (*adapter_vk).physical_device,
            core::ptr::addr_of_mut!(profile),
            core::ptr::addr_of_mut!(caps),
        );
        if vr != VK_SUCCESS {
            ERR!(
                b"Device does not support the requested caps, vr %s.\n\0".as_ptr() as PCHAR,
                wined3d_debug_vkresult(vr),
            );
            return;
        }

        session_desc.maxCodedExtent = caps.maxCodedExtent;
        session_desc.maxDpbSlots = caps.maxDpbSlots;
        session_desc.maxActiveReferencePictures = caps.maxActiveReferencePictures;
        session_desc.pStdHeaderVersion = core::ptr::addr_of_mut!(caps.stdHeaderVersion);

        if (decode_caps.flags & VK_VIDEO_DECODE_CAPABILITY_DPB_AND_OUTPUT_DISTINCT_BIT_KHR) != 0 {
            (*decoder_vk).distinct_dpb = true;
        }

        if (caps.flags & VK_VIDEO_CAPABILITY_SEPARATE_REFERENCE_IMAGES_BIT_KHR) == 0 {
            (*decoder_vk).layered_dpb = true;
        }
    } else {
        ERR!(
            b"Unsupported codec %s.\n\0".as_ptr() as PCHAR,
            debugstr_guid(core::ptr::addr_of!((*decoder_vk).d.desc.codec)),
        );
        return;
    }

    vr = ((*vk_info).vk_ops.vkCreateVideoSessionKHR.unwrap_unchecked())(
        (*device_vk).vk_device,
        core::ptr::addr_of_mut!(session_desc),
        core::ptr::null(),
        core::ptr::addr_of_mut!((*decoder_vk).vk_session),
    );
    if vr as u64 != 0 {
        ERR!(
            b"Failed to create video session, vr %s.\n\0".as_ptr() as PCHAR,
            wined3d_debug_vkresult(vr),
        );
        return;
    }

    TRACE!(
        b"Created video session 0x%s.\n\0".as_ptr() as PCHAR,
        wine_dbgstr_longlong((*decoder_vk).vk_session as u64),
    );

    (*decoder_vk).bitstream_alignment = caps.minBitstreamBufferSizeAlignment;

    bind_video_session_memory(decoder_vk);

    if (*decoder_vk).layered_dpb {
        wined3d_decoder_vk_create_layered_image(decoder_vk);
    }
}
unsafe extern "C" fn wined3d_decoder_vk_create(
    device: *mut wined3d_device,
    desc: *const wined3d_decoder_desc,
    decoder: *mut *mut wined3d_decoder,
) -> HRESULT {
    let object: *mut wined3d_decoder_vk = calloc(
        1,
        core::mem::size_of::<wined3d_decoder_vk>(),
    ) as *mut wined3d_decoder_vk;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    let mut hr: HRESULT;
    hr = wined3d_decoder_init(&raw mut (*object).d, device, desc, true);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    wined3d_cs_init_object(
        (*device).cs as *mut wined3d_cs,
        Some(wined3d_decoder_vk_cs_init as unsafe extern "C" fn(*mut core::ffi::c_void)),
        object as *mut core::ffi::c_void,
    );

    *decoder = &raw mut (*object).d;

    WINED3D_OK
}
unsafe extern "C" fn get_decode_command_buffer(
    decoder_vk: *mut wined3d_decoder_vk,
    context_vk: *mut wined3d_context_vk,
    view: *mut wined3d_decoder_output_view,
) -> bool {
    let texture_vk: *const wined3d_texture_vk = wined3d_texture_vk((*view).texture);

    if !wined3d_aux_command_pool_vk_get_buffer(
        context_vk,
        core::ptr::addr_of_mut!((*context_vk).decode_pool),
        core::ptr::addr_of_mut!((*decoder_vk).command_buffer),
    ) {
        return false;
    }

    if (*texture_vk).image.command_buffer_id == (*context_vk).current_command_buffer.id {
        wined3d_context_vk_submit_command_buffer(
            context_vk,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            1,
            core::ptr::addr_of_mut!((*decoder_vk).command_buffer.wait_semaphore),
        );
        (*decoder_vk).needs_wait_semaphore = true;
    } else {
        wined3d_context_vk_submit_command_buffer(
            context_vk,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
        );
        (*decoder_vk).needs_wait_semaphore = false;
    }

    true
}
unsafe extern "C" fn submit_decode_command_buffer(
    decoder_vk: *mut wined3d_decoder_vk,
    context_vk: *mut wined3d_context_vk,
) {
    static STAGE_MASK: VkPipelineStageFlags = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*context_vk).c.device);
    let mut submit_info: VkSubmitInfo = core::mem::zeroed();
    submit_info.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    let vk_info: *const wined3d_vk_info = (*context_vk).vk_info;
    let mut vr: VkResult;

    ((*vk_info).vk_ops.vkEndCommandBuffer.unwrap_unchecked())((*decoder_vk).command_buffer.vk_command_buffer);

    submit_info.commandBufferCount = 1;
    submit_info.pCommandBuffers = &raw mut (*decoder_vk).command_buffer.vk_command_buffer;
    submit_info.signalSemaphoreCount = 1;
    submit_info.pSignalSemaphores = &raw mut (*decoder_vk).command_buffer.signal_semaphore;
    if (*decoder_vk).needs_wait_semaphore {
        submit_info.waitSemaphoreCount = 1;
        submit_info.pWaitSemaphores = &raw mut (*decoder_vk).command_buffer.wait_semaphore;
        submit_info.pWaitDstStageMask = &raw const STAGE_MASK;
    }

    vr = ((*vk_info).vk_ops.vkQueueSubmit.unwrap_unchecked())(
        (*device_vk).decode_queue.vk_queue,
        1,
        &raw mut submit_info,
        (VK_NULL_HANDLE as _),
    );
    if (vr as i32) < 0 {
        ERR!(b"Failed to submit, vr %d.\n\0".as_ptr() as PCHAR, vr as i32);
    }

    wined3d_array_reserve(
        &raw mut (*context_vk).wait_semaphores as *mut *mut core::ffi::c_void,
        &raw mut (*context_vk).wait_semaphores_size,
        (*context_vk).wait_semaphore_count.wrapping_add(1),
        core::mem::size_of::<VkSemaphore>() as SIZE_T,
    );
    *(*context_vk)
        .wait_semaphores
        .offset((*context_vk).wait_semaphore_count as isize) =
        (*decoder_vk).command_buffer.signal_semaphore;
    wined3d_array_reserve(
        &raw mut (*context_vk).wait_stages as *mut *mut core::ffi::c_void,
        &raw mut (*context_vk).wait_stages_size,
        (*context_vk).wait_semaphore_count.wrapping_add(1),
        core::mem::size_of::<VkPipelineStageFlags>() as SIZE_T,
    );
    *(*context_vk)
        .wait_stages
        .offset((*context_vk).wait_semaphore_count as isize) = VK_PIPELINE_STAGE_ALL_COMMANDS_BIT;
    (*context_vk).wait_semaphore_count = (*context_vk).wait_semaphore_count.wrapping_add(1);

    wined3d_aux_command_pool_vk_retire_buffer(
        context_vk,
        &raw mut (*context_vk).decode_pool,
        &raw mut (*decoder_vk).command_buffer,
        (*context_vk).current_command_buffer.id,
    );
}
unsafe extern "C" fn wined3d_decoder_vk_initialize(decoder_vk: *mut wined3d_decoder_vk, vk_info: *const wined3d_vk_info) {
    static mut CONTROL_INFO: VkVideoCodingControlInfoKHR = VkVideoCodingControlInfoKHR {
        sType: VK_STRUCTURE_TYPE_VIDEO_CODING_CONTROL_INFO_KHR,
        pNext: core::ptr::null(),
        flags: VK_VIDEO_CODING_CONTROL_RESET_BIT_KHR,
    };

    ((*vk_info).vk_ops.vkCmdControlVideoCodingKHR.unwrap_unchecked())((*decoder_vk).command_buffer.vk_command_buffer, &CONTROL_INFO);

    (*decoder_vk).initialized = true;
}
unsafe extern "C" fn get_vk_h264_level(mut mb_count: u32) -> StdVideoH264LevelIdc {
    // decoder.c's function-local `static const struct { StdVideoH264LevelIdc level;
    // unsigned int max_mb_count; } levels[]`.
    #[derive(Copy, Clone)]
    struct H264Level {
        level: StdVideoH264LevelIdc,
        max_mb_count: u32,
    }
    static mut levels: [H264Level; 12] = [
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_6_0, max_mb_count: 696320 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_5_1, max_mb_count: 184320 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_5_0, max_mb_count: 110400 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_4_2, max_mb_count: 34816 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_4_0, max_mb_count: 32768 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_3_2, max_mb_count: 20480 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_3_1, max_mb_count: 18000 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_2_2, max_mb_count: 8100 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_2_1, max_mb_count: 4752 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_1_2, max_mb_count: 2376 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_1_1, max_mb_count: 900 },
        H264Level { level: STD_VIDEO_H264_LEVEL_IDC_1_0, max_mb_count: 396 },
    ];

    if mb_count > levels[0 as usize].max_mb_count {
        WINE_ERR!("Macroblock count %u exceeds the limit for any known level!\n", mb_count);
        return STD_VIDEO_H264_LEVEL_IDC_6_2;
    }

    let mut i: u32 = 0;
    while (i as usize) < ARRAY_SIZE!(levels) as usize - (1 as usize) {
        if mb_count > levels[(i + 1) as usize].max_mb_count {
            return levels[i as usize].level;
        }
        i = i.wrapping_add(1);
    }
    return STD_VIDEO_H264_LEVEL_IDC_1_0;
}
unsafe extern "C" fn create_h264_params(decoder_vk: *mut wined3d_decoder_vk, context_vk: *mut wined3d_context_vk) -> VkVideoSessionParametersKHR {
    let mut h264_create_info: VkVideoDecodeH264SessionParametersCreateInfoKHR = core::mem::zeroed();
    h264_create_info.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR;
    let mut h264_add_info: VkVideoDecodeH264SessionParametersAddInfoKHR = core::mem::zeroed();
    h264_add_info.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR;
    let mut create_info: VkVideoSessionParametersCreateInfoKHR = core::mem::zeroed();
    create_info.sType = VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_CREATE_INFO_KHR;
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*decoder_vk).d.device);
    let vk_info: *const wined3d_vk_info = core::ptr::addr_of!((*device_vk).vk_info);
    let h264_params: *const DXVA_PicParams_H264;
    let mut scaling_lists: StdVideoH264ScalingLists = core::mem::zeroed();
    let mut vk_params: VkVideoSessionParametersKHR = core::mem::zeroed();
    let mut sps: StdVideoH264SequenceParameterSet = core::mem::zeroed();
    let mut pps: StdVideoH264PictureParameterSet = core::mem::zeroed();
    let matrices: *const DXVA_Qmatrix_H264;
    let mut vr: VkResult;

    h264_params = wined3d_buffer_load_sysmem((*decoder_vk).d.parameters, core::ptr::addr_of_mut!((*context_vk).c)) as *const DXVA_PicParams_H264;
    matrices = wined3d_buffer_load_sysmem((*decoder_vk).d.matrix, core::ptr::addr_of_mut!((*context_vk).c)) as *const DXVA_Qmatrix_H264;

    create_info.pNext = core::ptr::addr_of_mut!(h264_create_info) as *const core::ffi::c_void;
    create_info.videoSession = (*decoder_vk).vk_session;

    h264_create_info.maxStdPPSCount = 1;
    h264_create_info.maxStdSPSCount = 1;
    h264_create_info.pParametersAddInfo = core::ptr::addr_of_mut!(h264_add_info);

    h264_add_info.stdPPSCount = 1;
    h264_add_info.pStdPPSs = core::ptr::addr_of_mut!(pps);
    h264_add_info.stdSPSCount = 1;
    h264_add_info.pStdSPSs = core::ptr::addr_of_mut!(sps);

    /* DXVA doesn't pass constraint set information.
     * Since we don't know whether the frame conforms to any given constraint
     * set, we must set all constraint set flags to zero. */
    sps.flags.set_constraint_set0_flag(0);
    sps.flags.set_constraint_set1_flag(0);
    sps.flags.set_constraint_set2_flag(0);
    sps.flags.set_constraint_set3_flag(0);
    /* Since we set the profile to High, constraint_set4_flag can be set if
     * frame_mbs_only_flag is 1. */
    sps.flags.set_constraint_set4_flag((*h264_params).__bindgen_anon_1.__bindgen_anon_1.frame_mbs_only_flag() as u32);
    sps.flags.set_constraint_set5_flag(0);
    sps.flags.set_direct_8x8_inference_flag((*h264_params).direct_8x8_inference_flag as u32);
    /* We don't have mb_adaptive_frame_field_flag, but we do have MbaffFrameFlag
     * which is (mb_adaptive_frame_field_flag && !field_pic_flag).
     * If field_pic_flag is 1, we don't know, so we set it to 1, which is the
     * less constrained option. */
    if (*h264_params).__bindgen_anon_1.__bindgen_anon_1.field_pic_flag() == 0 {
        sps.flags.set_mb_adaptive_frame_field_flag((*h264_params).__bindgen_anon_1.__bindgen_anon_1.MbaffFrameFlag() as u32);
    } else {
        sps.flags.set_mb_adaptive_frame_field_flag(1);
    }
    sps.flags.set_frame_mbs_only_flag((*h264_params).__bindgen_anon_1.__bindgen_anon_1.frame_mbs_only_flag() as u32);
    sps.flags.set_delta_pic_order_always_zero_flag((*h264_params).delta_pic_order_always_zero_flag as u32);
    /* separate_colour_plane_flag is only relevant to 4:4:4, and DXVA does not
     * support 4:4:4. */
    sps.flags.set_separate_colour_plane_flag(0);
    /* We don't have this value, so we have to say it's allowed. */
    sps.flags.set_gaps_in_frame_num_value_allowed_flag(1);
    /* The High profile requires this value to be zero. */
    sps.flags.set_qpprime_y_zero_transform_bypass_flag(0);
    /* As far as I can tell, frame cropping is just something DXVA defers to
     * the application. Report zero here. */
    sps.flags.set_frame_cropping_flag(0);
    /* FIXME: What on earth do we put here? */
    sps.flags.set_seq_scaling_matrix_present_flag(0);
    /* We don't have VUI parameters. They are not necessary to construct the
     * actual output image, so reporting 0 here should be okay. */
    sps.flags.set_vui_parameters_present_flag(0);
    /* DXVA does not encode profiles. The specification does however state that
     * all video must conform to the High profile. */
    sps.profile_idc = STD_VIDEO_H264_PROFILE_IDC_HIGH;
    sps.level_idc = get_vk_h264_level(
        (((*h264_params).wFrameWidthInMbsMinus1 as u32 + 1)
            * ((*h264_params).wFrameHeightInMbsMinus1 as u32 + 1)
            * (*h264_params).num_ref_frames as u32),
    );
    sps.chroma_format_idc = (*h264_params).__bindgen_anon_1.__bindgen_anon_1.chroma_format_idc() as StdVideoH264ChromaFormatIdc;
    /* As far as I can tell, the point here is that we can specify multiple
     * SPS / PPS structures in a single frame and then specify which one we
     * actually want to use when calling vkCmdDecodeVideoKHR().
     * This seems pointless when vkCmdDecodeVideoKHR() is only ever called
     * once per frame anyway, and it's not clear that there's any reason to try
     * to batch multiple decode calls per frame, especially when the DXVA API
     * doesn't do this explicitly.
     * Hence it doesn't matter what we set the ID to here as long as it's
     * unique and we use the same ID later. */
    sps.seq_parameter_set_id = 0;
    sps.bit_depth_luma_minus8 = (*h264_params).bit_depth_luma_minus8 as u8;
    sps.bit_depth_chroma_minus8 = (*h264_params).bit_depth_chroma_minus8 as u8;
    sps.log2_max_frame_num_minus4 = (*h264_params).log2_max_frame_num_minus4 as u8;
    sps.pic_order_cnt_type = (*h264_params).pic_order_cnt_type as StdVideoH264PocType;
    /* FIXME: What on earth do we put here?
     * Mesa source code suggests drivers don't care. */
    sps.offset_for_non_ref_pic = 0;
    sps.offset_for_top_to_bottom_field = 0;
    sps.log2_max_pic_order_cnt_lsb_minus4 = (*h264_params).log2_max_pic_order_cnt_lsb_minus4 as u8;
    /* FIXME: What on earth do we put here? */
    sps.num_ref_frames_in_pic_order_cnt_cycle = 0;
    /* This was renamed in the spec. */
    sps.max_num_ref_frames = (*h264_params).num_ref_frames as u8;
    sps.reserved1 = 0;
    sps.pic_width_in_mbs_minus1 = (*h264_params).wFrameWidthInMbsMinus1 as u32;
    if (*h264_params).__bindgen_anon_1.__bindgen_anon_1.frame_mbs_only_flag() != 0 {
        sps.pic_height_in_map_units_minus1 = (*h264_params).wFrameHeightInMbsMinus1 as u32;
    } else {
        sps.pic_height_in_map_units_minus1 = ((((*h264_params).wFrameHeightInMbsMinus1 as u32 + 1) >> 1) - 1) as u32;
    }
    /* No frame cropping; see above. */
    sps.frame_crop_left_offset = 0;
    sps.frame_crop_right_offset = 0;
    sps.frame_crop_top_offset = 0;
    sps.frame_crop_bottom_offset = 0;
    sps.reserved2 = 0;
    /* We're setting num_ref_frames_in_pic_order_cnt_cycle = 0, whether that's
     * correct or not, so this array may as well be NULL. */
    sps.pOffsetForRefFrame = core::ptr::null_mut();
    /* No scaling lists; see above. */
    sps.pScalingLists = core::ptr::null_mut();
    /* No VUI; see above. */
    sps.pSequenceParameterSetVui = core::ptr::null_mut();

    pps.flags.set_transform_8x8_mode_flag((*h264_params).__bindgen_anon_1.__bindgen_anon_1.transform_8x8_mode_flag() as u32);
    pps.flags.set_redundant_pic_cnt_present_flag((*h264_params).redundant_pic_cnt_present_flag as u32);
    pps.flags.set_constrained_intra_pred_flag((*h264_params).__bindgen_anon_1.__bindgen_anon_1.constrained_intra_pred_flag() as u32);
    pps.flags.set_deblocking_filter_control_present_flag((*h264_params).deblocking_filter_control_present_flag as u32);
    pps.flags.set_weighted_pred_flag((*h264_params).__bindgen_anon_1.__bindgen_anon_1.weighted_pred_flag() as u32);
    /* This was renamed in the spec. */
    pps.flags.set_bottom_field_pic_order_in_frame_present_flag((*h264_params).pic_order_present_flag as u32);
    pps.flags.set_entropy_coding_mode_flag((*h264_params).entropy_coding_mode_flag as u32);
    /* FIXME: What on earth do we put here? */
    pps.flags.set_pic_scaling_matrix_present_flag(1);
    /* See sps.seq_parameter_set_id. */
    pps.seq_parameter_set_id = 0;
    pps.pic_parameter_set_id = 0;
    /* This is an odd one. The Vulkan API doesn't seem to have a way to specify
     * num_ref_idx_l*_active_minus1 or num_ref_idx_active_override_flag.
     * GStreamer and ffmpeg both treat these two fields as being identical. */
    pps.num_ref_idx_l0_default_active_minus1 = (*h264_params).num_ref_idx_l0_active_minus1 as u8;
    pps.num_ref_idx_l1_default_active_minus1 = (*h264_params).num_ref_idx_l1_active_minus1 as u8;
    pps.weighted_bipred_idc = (*h264_params).__bindgen_anon_1.__bindgen_anon_1.weighted_bipred_idc() as StdVideoH264WeightedBipredIdc;
    pps.pic_init_qp_minus26 = (*h264_params).pic_init_qp_minus26 as i8;
    pps.pic_init_qs_minus26 = (*h264_params).pic_init_qs_minus26 as i8;
    pps.chroma_qp_index_offset = (*h264_params).chroma_qp_index_offset as i8;
    pps.second_chroma_qp_index_offset = (*h264_params).second_chroma_qp_index_offset as i8;
    /* No scaling lists; see above. */
    pps.pScalingLists = core::ptr::addr_of_mut!(scaling_lists);

    /* We supply all six 4x4 matrices, and the first two 8x8 matrices. */
    scaling_lists.scaling_list_present_mask = wined3d_mask_from_size(8) as u16;
    /* FIXME: Should this be the inverse? The spec is hard to read. */
    scaling_lists.use_default_scaling_matrix_mask = 0;
    memcpy(
        core::ptr::addr_of_mut!(scaling_lists.ScalingList4x4) as *mut core::ffi::c_void,
        core::ptr::addr_of!((*matrices).bScalingLists4x4) as *const core::ffi::c_void,
        core::mem::size_of_val(&(*matrices).bScalingLists4x4),
    );
    memcpy(
        core::ptr::addr_of_mut!(scaling_lists.ScalingList8x8) as *mut core::ffi::c_void,
        core::ptr::addr_of!((*matrices).bScalingLists8x8) as *const core::ffi::c_void,
        core::mem::size_of_val(&(*matrices).bScalingLists8x8),
    );

    vr = ((*vk_info).vk_ops.vkCreateVideoSessionParametersKHR.unwrap_unchecked())(
        (*device_vk).vk_device,
        core::ptr::addr_of_mut!(create_info),
        core::ptr::null(),
        core::ptr::addr_of_mut!(vk_params),
    );
    if vr == VK_SUCCESS {
        return vk_params;
    }
    ERR!(b"Failed to create parameters, vr %d.\n\0".as_ptr() as PCHAR, vr);
    return (VK_NULL_HANDLE) as VkVideoSessionParametersKHR;
}
unsafe extern "C" fn init_h264_reference_info(
    reference_slot: *mut VkVideoReferenceSlotInfoKHR,
    info: *mut h264_reference_info,
    decoder_vk: *mut wined3d_decoder_vk,
    slot_index: core::ffi::c_uint,
) {
    (*reference_slot).sType = VK_STRUCTURE_TYPE_VIDEO_REFERENCE_SLOT_INFO_KHR;
    (*reference_slot).pNext = core::ptr::addr_of_mut!((*info).h264_dpb_slot) as *const core::ffi::c_void;
    (*reference_slot).slotIndex = slot_index as _;
    (*reference_slot).pPictureResource = core::ptr::addr_of_mut!((*info).picture_info);

    (*info).picture_info.sType = VK_STRUCTURE_TYPE_VIDEO_PICTURE_RESOURCE_INFO_KHR;
    (*info).picture_info.codedExtent.width = (*decoder_vk).d.width as _;
    (*info).picture_info.codedExtent.height = (*decoder_vk).d.height as _;
    (*info).picture_info.baseArrayLayer = 0 as _;
    (*info).picture_info.imageViewBinding = (*decoder_vk).images[slot_index as usize].dpb_view;

    (*info).h264_dpb_slot.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_DPB_SLOT_INFO_KHR;
    (*info).h264_dpb_slot.pStdReferenceInfo = core::ptr::addr_of_mut!((*info).h264_reference);
}
unsafe extern "C" fn find_reference_slot(
    decoder_vk: *mut wined3d_decoder_vk,
    dxva_index: uint8_t,
    vulkan_index: *mut ::core::ffi::c_uint,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize) < ARRAY_SIZE!((*decoder_vk).images) as usize {
        if (*decoder_vk).images[i as usize].dpb_view != 0
            && (*decoder_vk).images[i as usize].dxva_index as ::core::ffi::c_int
                == dxva_index as ::core::ffi::c_int
        {
            *vulkan_index = i;
            return true;
        }
        i = i.wrapping_add(1);
    }
    WINE_ERR!("Reference index %u was never written.\n", dxva_index as ::core::ffi::c_int);
    false
}
unsafe extern "C" fn find_unused_slot(decoder_vk: *mut wined3d_decoder_vk, vulkan_index: *mut core::ffi::c_uint) -> bool {
    let mut i: core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!((*decoder_vk).images) as usize {
        if !(*decoder_vk).images[i as usize].used {
            *vulkan_index = i;
            return true;
        }
        i = i.wrapping_add(1);
    }

    false
}
unsafe extern "C" fn wined3d_decoder_vk_prepare_image(
    decoder_vk: *mut wined3d_decoder_vk,
    context_vk: *mut wined3d_context_vk,
    width: core::ffi::c_uint,
    height: core::ffi::c_uint,
    image: *mut wined3d_decoder_image_vk,
) -> bool {
    let mut usage: VkImageUsageFlags = (VK_IMAGE_USAGE_VIDEO_DECODE_DST_BIT_KHR as VkImageUsageFlags)
        | (VK_IMAGE_USAGE_TRANSFER_SRC_BIT as VkImageUsageFlags);

    if width != (*decoder_vk).d.width || height != (*decoder_vk).d.height {
        wined3d_decoder_vk_destroy_images(decoder_vk, context_vk);
        (*decoder_vk).d.width = width;
        (*decoder_vk).d.height = height;
        if (*decoder_vk).layered_dpb {
            wined3d_decoder_vk_create_layered_image(decoder_vk);
        }
    }

    if (*image).output_view != 0 {
        return true;
    }

    if !(*decoder_vk).distinct_dpb {
        usage |= VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR as VkImageUsageFlags;
    }

    if !wined3d_decoder_vk_create_image(
        decoder_vk,
        context_vk,
        usage,
        VK_IMAGE_LAYOUT_VIDEO_DECODE_DST_KHR as VkImageLayout,
        core::ptr::addr_of_mut!((*image).output_image),
        core::ptr::addr_of_mut!((*image).output_view),
    ) {
        return false;
    }

    if (*decoder_vk).distinct_dpb {
        if !wined3d_decoder_vk_create_image(
            decoder_vk,
            context_vk,
            VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR as VkImageUsageFlags,
            VK_IMAGE_LAYOUT_VIDEO_DECODE_DPB_KHR as VkImageLayout,
            core::ptr::addr_of_mut!((*image).dpb_image),
            core::ptr::addr_of_mut!((*image).dpb_view),
        ) {
            return false;
        }
        wined3d_context_vk_reference_image(context_vk, core::ptr::addr_of_mut!((*image).dpb_image));
    } else {
        (*image).dpb_view = (*image).output_view;
    }

    true
}
unsafe extern "C" fn wined3d_decoder_vk_blit_output(decoder_vk: *mut wined3d_decoder_vk, context_vk: *mut wined3d_context_vk, output_view_vk: *mut wined3d_decoder_output_view_vk, slot_index: core::ffi::c_uint) {
    let texture_vk: *mut wined3d_texture_vk = wined3d_texture_vk((*output_view_vk).v.texture);
    let vk_info = (*context_vk).vk_info;
    let command_buffer: VkCommandBuffer = wined3d_context_vk_get_command_buffer(context_vk);
    let mut regions: [VkImageCopy; 2] = core::mem::zeroed();
    let dst_layout: VkImageLayout;
    let src_image: VkImage;

    if (*texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
        dst_layout = VK_IMAGE_LAYOUT_GENERAL;
    } else {
        dst_layout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
    }

    regions[0].srcSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_0_BIT;
    regions[0].srcSubresource.layerCount = 1;
    regions[0].dstSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_0_BIT;
    regions[0].dstSubresource.baseArrayLayer = (*output_view_vk).v.desc.u.texture.layer_idx;
    regions[0].dstSubresource.layerCount = 1;
    regions[0].extent.width = (*decoder_vk).d.width;
    regions[0].extent.height = (*decoder_vk).d.height;
    regions[0].extent.depth = 1;

    if (*decoder_vk).layered_dpb != false {
        src_image = (*decoder_vk).layered_output_image.vk_image;
        regions[0].srcSubresource.baseArrayLayer = slot_index;
    } else {
        src_image = (*decoder_vk).images[slot_index as usize].output_image.vk_image;
        regions[0].srcSubresource.baseArrayLayer = 0;
    }

    regions[1] = regions[0];
    regions[1].srcSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_1_BIT;
    regions[1].dstSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_1_BIT;
    regions[1].extent.width /= 2;
    regions[1].extent.height /= 2;

    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(command_buffer, src_image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
            (*texture_vk).image.vk_image, dst_layout, 2, core::ptr::addr_of_mut!(regions) as *mut VkImageCopy);
    let _ = vk_info;
}
unsafe extern "C" fn wined3d_decoder_vk_decode_h264(
    decoder_vk: *mut wined3d_decoder_vk,
    context_vk: *mut wined3d_context_vk,
    output_view_vk: *mut wined3d_decoder_output_view_vk,
    decode_info: *mut VkVideoDecodeInfoKHR,
    h264_params: *const DXVA_PicParams_H264,
    slice_control: *const core::ffi::c_void,
    slice_control_size: core::ffi::c_uint,
) {
    let mut vk_h264_picture: VkVideoDecodeH264PictureInfoKHR = VkVideoDecodeH264PictureInfoKHR {
        sType: VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PICTURE_INFO_KHR,
        ..core::mem::zeroed()
    };
    let mut setup_reference_slot: VkVideoReferenceSlotInfoKHR = VkVideoReferenceSlotInfoKHR {
        sType: VK_STRUCTURE_TYPE_VIDEO_REFERENCE_SLOT_INFO_KHR,
        ..core::mem::zeroed()
    };
    let mut begin_info: VkVideoBeginCodingInfoKHR = VkVideoBeginCodingInfoKHR {
        sType: VK_STRUCTURE_TYPE_VIDEO_BEGIN_CODING_INFO_KHR,
        ..core::mem::zeroed()
    };
    let mut end_info: VkVideoEndCodingInfoKHR = VkVideoEndCodingInfoKHR {
        sType: VK_STRUCTURE_TYPE_VIDEO_END_CODING_INFO_KHR,
        ..core::mem::zeroed()
    };
    let mut reference_slots: [VkVideoReferenceSlotInfoKHR; MAX_VK_DECODE_REFERENCE_SLOTS + 1] =
        core::mem::zeroed();
    let mut references: [h264_reference_info; MAX_VK_DECODE_REFERENCE_SLOTS] = core::mem::zeroed();
    let vk_info: *const wined3d_vk_info = (*context_vk).vk_info;
    let mut setup_reference: h264_reference_info = core::mem::zeroed();
    let mut h264_reference: *mut StdVideoDecodeH264ReferenceInfo = core::ptr::null_mut();
    let mut h264_picture: StdVideoDecodeH264PictureInfo = core::mem::zeroed();
    let mut image: *mut wined3d_decoder_image_vk = core::ptr::null_mut();
    let mut vk_params: VkVideoSessionParametersKHR = 0;
    let mut slot_count: core::ffi::c_uint = 0;
    let mut slot_index: core::ffi::c_uint = 0;
    let mut slice_offsets: *mut u32 = core::ptr::null_mut();
    let mut slice_count: usize = 0;

    if (*decoder_vk).d.desc.long_slice_info {
        let slices = slice_control as *const DXVA_Slice_H264_Long;

        slice_count = (slice_control_size as usize) / core::mem::size_of::<DXVA_Slice_H264_Long>();
        slice_offsets = malloc(slice_count * core::mem::size_of::<u32>()) as *mut u32;
        if slice_offsets.is_null() {
            return;
        }

        let mut i: usize = 0 as usize;
        while i < slice_count {
            *slice_offsets.add(i) = (*slices.add(i)).BSNALunitDataLocation as u32;
            i += 1;
        }
    } else {
        let slices = slice_control as *const DXVA_Slice_H264_Short;

        slice_count = (slice_control_size as usize) / core::mem::size_of::<DXVA_Slice_H264_Short>();
        slice_offsets = malloc(slice_count * core::mem::size_of::<u32>()) as *mut u32;
        if slice_offsets.is_null() {
            return;
        }

        let mut i: usize = 0 as usize;
        while i < slice_count {
            *slice_offsets.add(i) = (*slices.add(i)).BSNALunitDataLocation as u32;
            i += 1;
        }
    }

    vk_params = create_h264_params(decoder_vk, context_vk);
    if vk_params == 0 {
        free(slice_offsets as *mut core::ffi::c_void);
        return;
    }

    /* We cannot use the DXVA index or the frame number as an reference slot
     * index. Vulkan requires that reference slot indices be less than the
     * total number of reference images, and drivers impose a maximum of 16
     * reference images for H.264. However, the DXVA index and frame number may
     * both exceed 16.
     *
     * Fortunately, DXVA specifies that references must be provided if they will
     * be used for decoding this or any subsequent frame. That is, if an frame
     * is not listed in the DXVA references, we can use it as the slot index for
     * this output image.
     *
     * Therefore we mark all images as "unused" at the beginning of this
     * function, then mark images as "used" when enumerating references.
     * Afterward we pick the first unused slot, which will be used for this
     * image. */
    for i in (0 as core::ffi::c_uint)..(ARRAY_SIZE!((*decoder_vk).images) as core::ffi::c_uint) {
        (*decoder_vk).images[i as usize].used = false;
    }

    begin_info.videoSession = (*decoder_vk).vk_session;
    begin_info.videoSessionParameters = vk_params;

    TRACE!(
        b"Decoding frame %02x/%02x, RefPicFlag %#x, reference frames\0".as_ptr() as PCHAR,
        (*h264_params).CurrPic.__bindgen_anon_1.bPicEntry as core::ffi::c_int,
        (*h264_params).frame_num as core::ffi::c_int,
        (*h264_params).__bindgen_anon_1.__bindgen_anon_1.RefPicFlag() as core::ffi::c_int,
    );

    'out: {
        for i in (0 as core::ffi::c_uint)..(ARRAY_SIZE!((*h264_params).RefFrameList) as core::ffi::c_uint) {
            let field_flags: core::ffi::c_uint = (((*h264_params).UsedForReferenceFlags as core::ffi::c_uint)
                >> (2 * i))
                & 3;

            if (*h264_params).RefFrameList[i as usize].__bindgen_anon_1.bPicEntry == 0xff {
                continue;
            }

            TRACE!(
                b" %02x/%02x\0".as_ptr() as PCHAR,
                (*h264_params).RefFrameList[i as usize].__bindgen_anon_1.bPicEntry as core::ffi::c_int,
                (*h264_params).FrameNumList[i as usize] as core::ffi::c_int,
            );

            /* NVidia's DXVA implementation apparently expects each frame to appear
             * in its own references list. Vulkan does not expect or need this. */
            if (*h264_params).RefFrameList[i as usize].__bindgen_anon_1.__bindgen_anon_1.Index7Bits()
                == (*h264_params).CurrPic.__bindgen_anon_1.__bindgen_anon_1.Index7Bits()
            {
                continue;
            }

            if !find_reference_slot(
                decoder_vk,
                (*h264_params).RefFrameList[i as usize].__bindgen_anon_1.__bindgen_anon_1.Index7Bits() as uint8_t,
                &raw mut slot_index,
            ) {
                break 'out;
            }
            image = &raw mut (*decoder_vk).images[slot_index as usize];

            (*image).used = true;

            if (*decoder_vk).layered_dpb {
                if (*decoder_vk).distinct_dpb {
                    wined3d_context_vk_reference_image(context_vk, &raw mut (*decoder_vk).layered_dpb_image);
                } else {
                    wined3d_context_vk_reference_image(context_vk, &raw mut (*decoder_vk).layered_output_image);
                }
            } else {
                if (*decoder_vk).distinct_dpb {
                    wined3d_context_vk_reference_image(context_vk, &raw mut (*image).dpb_image);
                } else {
                    wined3d_context_vk_reference_image(context_vk, &raw mut (*image).output_image);
                }
            }

            init_h264_reference_info(
                &raw mut reference_slots[slot_count as usize],
                &raw mut references[slot_count as usize],
                decoder_vk,
                slot_index,
            );

            h264_reference = &raw mut references[slot_count as usize].h264_reference;

            /* If it's a frame reference, DXVA sets both flags, but Vulkan
             * is supposed to set neither flag. */
            (*h264_reference).flags.set_top_field_flag((field_flags == 1) as u32);
            (*h264_reference).flags.set_bottom_field_flag((field_flags == 2) as u32);
            (*h264_reference)
                .flags
                .set_used_for_long_term_reference(
                    (*h264_params).RefFrameList[i as usize].__bindgen_anon_1.__bindgen_anon_1.AssociatedFlag() as u32,
                );
            (*h264_reference).flags.set_is_non_existing(
                (((*h264_params).NonExistingFrameFlags as core::ffi::c_uint
                    & (1 << i))
                    != 0) as u32,
            );
            /* Vulkan is underspecified here; FrameNum is only defined for
             * short-term references. Microsoft's DXVA H.264 specification actually
             * says this is FrameNum *or* LongTermFrameIdx.
             * GStreamer and ffmpeg seem to broadly agree that the Vulkan field is
             * overloaded in the same way.
             * [GStreamer however puts PicNum / LongTermPicNum here instead.] */
            (*h264_reference).FrameNum = (*h264_params).FrameNumList[i as usize] as u16;
            (*h264_reference).PicOrderCnt[0 as usize] =
                (*h264_params).FieldOrderCntList[i as usize][0 as usize] as i32;
            (*h264_reference).PicOrderCnt[1 as usize] =
                (*h264_params).FieldOrderCntList[i as usize][1 as usize] as i32;

            slot_count += 1;
        }

        /* Current decoding reference slot. */

        if !find_unused_slot(decoder_vk, &raw mut slot_index) {
            ERR!(b"No unused reference slot.\n\0".as_ptr() as PCHAR);
            break 'out;
        }
        image = &raw mut (*decoder_vk).images[slot_index as usize];

        (*image).dxva_index = (*h264_params).CurrPic.__bindgen_anon_1.__bindgen_anon_1.Index7Bits() as uint8_t;

        wined3d_decoder_vk_prepare_image(
            decoder_vk,
            context_vk,
            (((*h264_params).wFrameWidthInMbsMinus1 as core::ffi::c_uint + 1)
                * 16),
            (((*h264_params).wFrameHeightInMbsMinus1 as core::ffi::c_uint + 1)
                * 16),
            image,
        );

        if (*decoder_vk).layered_dpb {
            wined3d_context_vk_reference_image(context_vk, &raw mut (*decoder_vk).layered_output_image);
        } else {
            wined3d_context_vk_reference_image(context_vk, &raw mut (*image).output_image);
        }

        init_h264_reference_info(&raw mut setup_reference_slot, &raw mut setup_reference, decoder_vk, slot_index);

        h264_reference = &raw mut setup_reference.h264_reference;
        /* FIXME: What on earth do we put here? For some reason DXVA supplies these
         * flags for reference frames, but not for the current frame.
         * Mesa source code suggests that drivers don't care about anything in
         * pSetupReferenceSlot other than the slot index and image view,
         * and in fact don't even need any of VkVideoBeginCodingInfoKHR at all
         * for decoding, so just fill these as zero for now... */
        (*h264_reference).flags.set_top_field_flag(0 as u32);
        (*h264_reference).flags.set_bottom_field_flag(0 as u32);
        (*h264_reference).flags.set_used_for_long_term_reference(0 as u32);
        (*h264_reference).flags.set_is_non_existing(0 as u32);
        /* See above s.v. FrameNum.
         * Yes, this information is duplicated. */
        (*h264_reference).FrameNum = (*h264_params).frame_num as u16;
        (*h264_reference).PicOrderCnt[0 as usize] =
            (*h264_params).CurrFieldOrderCnt[0 as usize] as i32;
        (*h264_reference).PicOrderCnt[1 as usize] =
            (*h264_params).CurrFieldOrderCnt[1 as usize] as i32;

        /* We have to duplicate this information into the reference slot array
         * for vkCmdBeginVideoCodingKHR, but marked as in inactive reference. */
        reference_slots[slot_count as usize] = setup_reference_slot;
        reference_slots[slot_count as usize].slotIndex = -(1 as i32);

        begin_info.referenceSlotCount = (slot_count + 1) as u32;
        begin_info.pReferenceSlots = reference_slots.as_mut_ptr();

        vk_h264_picture.pStdPictureInfo = &raw mut h264_picture;
        vk_h264_picture.sliceCount = slice_count as u32;
        vk_h264_picture.pSliceOffsets = slice_offsets;

        (*decode_info).pNext = &raw mut vk_h264_picture as *const core::ffi::c_void;
        (*decode_info).pSetupReferenceSlot = &raw mut setup_reference_slot;
        (*decode_info).pReferenceSlots = reference_slots.as_mut_ptr();
        (*decode_info).referenceSlotCount = slot_count as u32;
        (*decode_info).dstPictureResource.imageViewBinding = (*image).output_view;
        (*decode_info).dstPictureResource.codedExtent.width = (*decoder_vk).d.width as u32;
        (*decode_info).dstPictureResource.codedExtent.height = (*decoder_vk).d.height as u32;

        h264_picture.flags.set_field_pic_flag(
            (*h264_params).__bindgen_anon_1.__bindgen_anon_1.field_pic_flag() as u32,
        );
        /* ffmpeg treats these two as identical. */
        h264_picture.flags.set_is_intra((*h264_params).__bindgen_anon_1.__bindgen_anon_1.IntraPicFlag() as u32);
        /* FIXME: What on earth do we put here?
         * Mesa source code suggests drivers don't care. */
        h264_picture.flags.set_IdrPicFlag(0 as u32);
        h264_picture.flags.set_bottom_field_flag(
            (*h264_params).CurrPic.__bindgen_anon_1.__bindgen_anon_1.AssociatedFlag() as u32,
        );
        /* This is not documented very well, but GStreamer and ffmpeg seem to agree
         * that this is what this means. */
        h264_picture.flags.set_is_reference((*h264_params).__bindgen_anon_1.__bindgen_anon_1.RefPicFlag() as u32);
        /* FIXME: What on earth do we put here?
         * Mesa source code suggests drivers don't care. */
        h264_picture.flags.set_complementary_field_pair(0 as u32);
        /* See above s.v. seq_parameter_set_id. */
        h264_picture.seq_parameter_set_id = 0 as u8;
        h264_picture.pic_parameter_set_id = 0 as u8;
        h264_picture.reserved1 = 0 as u8;
        h264_picture.reserved2 = 0 as u8;
        h264_picture.frame_num = (*h264_params).frame_num as u16;
        /* See above s.v. IdrPicFlag. */
        h264_picture.idr_pic_id = 0 as u16;
        h264_picture.PicOrderCnt[0 as usize] =
            (*h264_params).CurrFieldOrderCnt[0 as usize] as i32;
        h264_picture.PicOrderCnt[1 as usize] =
            (*h264_params).CurrFieldOrderCnt[1 as usize] as i32;

        ((*vk_info).vk_ops.vkCmdBeginVideoCodingKHR.unwrap_unchecked())(
            (*decoder_vk).command_buffer.vk_command_buffer,
            &raw mut begin_info,
        );
        if !(*decoder_vk).initialized {
            wined3d_decoder_vk_initialize(decoder_vk, vk_info);
        }
        ((*vk_info).vk_ops.vkCmdDecodeVideoKHR.unwrap_unchecked())(
            (*decoder_vk).command_buffer.vk_command_buffer,
            decode_info,
        );
        ((*vk_info).vk_ops.vkCmdEndVideoCodingKHR.unwrap_unchecked())(
            (*decoder_vk).command_buffer.vk_command_buffer,
            &raw mut end_info,
        );

        submit_decode_command_buffer(decoder_vk, context_vk);

        wined3d_decoder_vk_blit_output(decoder_vk, context_vk, output_view_vk, slot_index);

        EnterCriticalSection(&raw mut (*decoder_vk).d.feedback_cs);
        (*decoder_vk).d.feedback_number = (*h264_params).StatusReportFeedbackNumber as core::ffi::c_uint;
        (*decoder_vk).d.feedback_pic_entry = (*h264_params).CurrPic.__bindgen_anon_1.bPicEntry as u8;
        (*decoder_vk).d.feedback_field = (*h264_params).__bindgen_anon_1.__bindgen_anon_1.field_pic_flag() != 0;
        LeaveCriticalSection(&raw mut (*decoder_vk).d.feedback_cs);
    }

    wined3d_context_vk_destroy_vk_video_parameters(context_vk, vk_params, (*context_vk).current_command_buffer.id);
    free(slice_offsets as *mut core::ffi::c_void);
}
unsafe extern "C" fn wined3d_decoder_vk_decode(
    context: *mut wined3d_context,
    decoder: *mut wined3d_decoder,
    output_view: *mut wined3d_decoder_output_view,
    bitstream_size: core::ffi::c_uint,
    slice_control_size: core::ffi::c_uint,
) {
    let output_view_vk: *mut wined3d_decoder_output_view_vk =
        wined3d_decoder_output_view_vk(output_view);
    let mut decode_info: VkVideoDecodeInfoKHR = core::mem::zeroed();
    decode_info.sType = VK_STRUCTURE_TYPE_VIDEO_DECODE_INFO_KHR;
    let sub_resource_idx: core::ffi::c_uint = (*output_view_vk).v.desc.u.texture.layer_idx;
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context);
    let decoder_vk: *mut wined3d_decoder_vk = wined3d_decoder_vk(decoder);
    let texture: *mut wined3d_texture = (*output_view_vk).v.texture;
    let parameters: *const core::ffi::c_void;
    let slice_control: *const core::ffi::c_void;
    let bitstream_bo: *mut wined3d_bo_vk;

    wined3d_buffer_load_location(
        (*decoder_vk).d.bitstream,
        core::ptr::addr_of_mut!((*context_vk).c),
        WINED3D_LOCATION_BUFFER as uint32_t,
    );
    bitstream_bo = wined3d_bo_vk((*(*decoder_vk).d.bitstream).buffer_object);

    parameters = wined3d_buffer_load_sysmem(
        (*decoder_vk).d.parameters,
        core::ptr::addr_of_mut!((*context_vk).c),
    );
    slice_control = wined3d_buffer_load_sysmem(
        (*decoder_vk).d.slice_control,
        core::ptr::addr_of_mut!((*context_vk).c),
    );

    wined3d_texture_prepare_location(
        texture,
        sub_resource_idx,
        core::ptr::addr_of_mut!((*context_vk).c),
        WINED3D_LOCATION_TEXTURE_RGB as uint32_t,
    );
    wined3d_texture_validate_location(
        texture,
        sub_resource_idx,
        WINED3D_LOCATION_TEXTURE_RGB as uint32_t,
    );
    wined3d_texture_invalidate_location(
        texture,
        sub_resource_idx,
        (!(WINED3D_LOCATION_TEXTURE_RGB as uint32_t)),
    );

    if !get_decode_command_buffer(decoder_vk, context_vk, output_view) {
        return;
    }

    decode_info.srcBuffer = (*bitstream_bo).vk_buffer;
    decode_info.srcBufferOffset = (*bitstream_bo).b.buffer_offset as VkDeviceSize;
    decode_info.srcBufferRange = align(
        bitstream_size as size_t,
        (*decoder_vk).bitstream_alignment as size_t,
    ) as VkDeviceSize;
    decode_info.dstPictureResource.sType = VK_STRUCTURE_TYPE_VIDEO_PICTURE_RESOURCE_INFO_KHR;
    decode_info.dstPictureResource.baseArrayLayer = 0 as uint32_t;

    wined3d_decoder_vk_decode_h264(
        decoder_vk,
        context_vk,
        output_view_vk,
        core::ptr::addr_of_mut!(decode_info),
        parameters as *const DXVA_PicParams_H264,
        slice_control,
        slice_control_size,
    );

    wined3d_context_vk_reference_bo(context_vk, bitstream_bo);
    wined3d_context_vk_reference_texture(context_vk, wined3d_texture_vk(texture));
    (*decoder_vk).command_buffer_id = (*context_vk).current_command_buffer.id;
}
unsafe extern "C" fn wined3d_decoder_va_vk(decoder: *mut wined3d_decoder) -> *mut wined3d_decoder_va_vk {
    (decoder as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(wined3d_decoder_va_vk, d) as ULONG_PTR)
        as *mut wined3d_decoder_va_vk
}
unsafe extern "C" fn wined3d_decoder_va_vk_get_profiles(
    adapter: *mut wined3d_adapter,
    count: *mut ::core::ffi::c_uint,
    profiles: *mut GUID,
) {
    let mut params: va_get_profiles_vk_params = core::mem::zeroed();
    let mut status: NTSTATUS;

    *count = 0;

    status = __wine_init_unix_call!();
    if status != 0 {
        WARN!(
            b"Failed to load Unix library, status %#lx.\n\0".as_ptr() as PCHAR,
            status,
        );
        return;
    }

    params.physical_device = (*wined3d_adapter_vk(adapter)).physical_device as UINT64;
    params.count = count as UINT64;
    params.profiles = profiles as UINT64;
    WINE_UNIX_CALL!(unix_va_get_profiles_vk, &mut params);
}
unsafe extern "C" fn wined3d_decoder_va_vk_create_va_decoder(decoder_va: *mut wined3d_decoder_va_vk, context_vk: *mut wined3d_context_vk) {
    let adapter_vk: *mut wined3d_adapter_vk = wined3d_adapter_vk((*(*decoder_va).d.device).adapter);
    let device_vk: *mut wined3d_device_vk = wined3d_device_vk((*decoder_va).d.device);
    let mut params: va_decoder_create_vk_params = core::mem::zeroed();
    let mut hr: HRESULT;

    params.desc = (*decoder_va).d.desc;
    params.physical_device = (*adapter_vk).physical_device as uintptr_t as UINT64;
    params.device = (*device_vk).vk_device as uintptr_t as UINT64;
    params.width = (*decoder_va).d.width;
    params.height = (*decoder_va).d.height;

    hr = WINE_UNIX_CALL!(unix_va_decoder_create_vk, &raw mut params as *mut core::ffi::c_void) as HRESULT;
    if hr < 0 {
        ERR!(b"Failed to initialize decoder, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return;
    }

    (*decoder_va).va_decoder = params.decoder as uint64_t;

    let mut i: core::ffi::c_uint = 0;
    while i < VA_DECODER_SURFACE_COUNT {
        let image: *mut wined3d_decoder_image_va_vk =
            (&raw mut (*decoder_va).images as *mut wined3d_decoder_image_va_vk).add(i as usize);
        let mut vk_range: VkImageSubresourceRange = core::mem::zeroed();

        (*image).image = params.surfaces[i as usize].image as VkImage;

        vk_range.aspectMask = VK_IMAGE_ASPECT_COLOR_BIT;
        vk_range.levelCount = 1;
        vk_range.layerCount = 1;
        wined3d_context_vk_image_barrier(
            context_vk,
            wined3d_context_vk_get_command_buffer(context_vk),
            VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
            VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
            0,
            0,
            VK_IMAGE_LAYOUT_UNDEFINED,
            VK_IMAGE_LAYOUT_GENERAL,
            (*image).image,
            &raw mut vk_range,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn wined3d_decoder_va_vk_cs_init(object: *mut core::ffi::c_void) {
    let decoder_va: *mut wined3d_decoder_va_vk = object as *mut wined3d_decoder_va_vk;
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context_acquire((*decoder_va).d.device, core::ptr::null_mut(), 0));
    wined3d_decoder_va_vk_create_va_decoder(decoder_va, context_vk);
    context_release(core::ptr::addr_of_mut!((*context_vk).c));
}
unsafe extern "C" fn wined3d_decoder_va_vk_create(
    device: *mut wined3d_device,
    desc: *const wined3d_decoder_desc,
    decoder: *mut *mut wined3d_decoder,
) -> HRESULT {
    let mut object: *mut wined3d_decoder_va_vk = core::ptr::null_mut();
    let mut status: NTSTATUS;
    let mut hr: HRESULT;

    status = __wine_init_unix_call!();
    if status != 0 {
        WARN!("Failed to load Unix library, status %#lx.\n", status);
        return E_FAIL;
    }

    object = calloc(1, core::mem::size_of::<wined3d_decoder_va_vk>())
        as *mut wined3d_decoder_va_vk;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    hr = wined3d_decoder_init(
        core::ptr::addr_of_mut!((*object).d),
        device,
        desc,
        false,
    );
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    wined3d_cs_init_object(
        (*device).cs as *mut wined3d_cs,
        Some(wined3d_decoder_va_vk_cs_init as unsafe extern "C" fn(*mut core::ffi::c_void)),
        object as *mut core::ffi::c_void,
    );

    *decoder = core::ptr::addr_of_mut!((*object).d);

    WINED3D_OK
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_va_vk_destroy_va_decoder(device_vk: *mut wined3d_device_vk, handle: uint64_t) {
    let mut params: va_decoder_destroy_vk_params = va_decoder_destroy_vk_params {
        device: 0,
        decoder: 0,
    };
    params.device = (*device_vk).vk_device as uintptr_t as UINT64;
    params.decoder = handle as UINT64;
    WINE_UNIX_CALL!(unix_va_decoder_destroy_vk, &mut params as *mut _ as *mut core::ffi::c_void);
}
unsafe extern "C" fn wined3d_decoder_va_vk_cleanup(
    decoder_va: *mut wined3d_decoder_va_vk,
    context_vk: *mut wined3d_context_vk,
) {
    let mut command_buffer_id: uint64_t = 0;

    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!((*decoder_va).images) as usize {
        let image: *mut wined3d_decoder_image_va_vk = core::ptr::addr_of_mut!((*decoder_va).images[i as usize]);

        wined3d_context_vk_destroy_vk_image(context_vk, (*image).image, (*image).command_buffer_id);
        command_buffer_id = max!(command_buffer_id, (*image).command_buffer_id);
        i = i.wrapping_add(1);
    }

    wined3d_context_vk_destroy_va_decoder(context_vk, (*decoder_va).va_decoder, command_buffer_id);
}
unsafe extern "C" fn wined3d_decoder_va_vk_destroy_object(object: *mut core::ffi::c_void) {
    let decoder_va: *mut wined3d_decoder_va_vk = object as *mut wined3d_decoder_va_vk;
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context_acquire(
        (*decoder_va).d.device,
        core::ptr::null_mut(),
        0,
    ));
    wined3d_decoder_va_vk_cleanup(decoder_va, context_vk);
    context_release(core::ptr::addr_of_mut!((*context_vk).c));
    free(decoder_va as *mut core::ffi::c_void);
}
unsafe extern "C" fn wined3d_decoder_va_vk_destroy(decoder: *mut wined3d_decoder) {
    let decoder_va: *mut wined3d_decoder_va_vk = wined3d_decoder_va_vk(decoder);

    wined3d_decoder_cleanup(core::ptr::addr_of_mut!((*decoder_va).d));
    wined3d_cs_destroy_object(
        (*(*decoder).device).cs as *mut wined3d_cs,
        Some(wined3d_decoder_va_vk_destroy_object as unsafe extern "C" fn(*mut core::ffi::c_void)),
        decoder_va as *mut core::ffi::c_void,
    );
}
unsafe extern "C" fn decoder_va_vk_find_reference_slot(
    decoder_va: *mut wined3d_decoder_va_vk,
    dxva_index: u8,
    slot: *mut ::core::ffi::c_uint,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < VA_DECODER_SURFACE_COUNT as ::core::ffi::c_uint {
        if (*decoder_va).images[i as usize].valid as ::core::ffi::c_int != 0
            && (*decoder_va).images[i as usize].dxva_index as ::core::ffi::c_int
                == dxva_index as ::core::ffi::c_int
        {
            *slot = i;
            return true;
        }
        i = i.wrapping_add(1);
    }
    WINE_ERR!("Reference index %u was never written.\n", dxva_index as ::core::ffi::c_int);
    false
}
unsafe extern "C" fn decoder_va_vk_find_available_output_slot(
    decoder_va: *mut wined3d_decoder_va_vk,
    context_vk: *mut wined3d_context_vk,
) -> core::ffi::c_uint {
    let mut earliest_command_buffer_id: uint64_t = UINT64_MAX;
    let mut earliest_slot: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    while i < VA_DECODER_SURFACE_COUNT {
        let image = core::ptr::addr_of_mut!((*decoder_va).images[i as usize]);
        if (*image).used != false {
            i = i.wrapping_add(1);
            continue;
        }
        if (*image).valid == false
            || (*context_vk).completed_command_buffer_id >= (*image).command_buffer_id
        {
            return i;
        }
        if (*image).command_buffer_id < earliest_command_buffer_id {
            earliest_command_buffer_id = (*image).command_buffer_id;
            earliest_slot = i;
        }
        i = i.wrapping_add(1);
    }

    if earliest_command_buffer_id == (*context_vk).current_command_buffer.id {
        wined3d_context_vk_submit_command_buffer(
            context_vk,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
        );
    }
    wined3d_context_vk_wait_command_buffer(context_vk, earliest_command_buffer_id);
    earliest_slot
}
unsafe extern "C" fn blit_va_image(
    decoder_va: *mut wined3d_decoder_va_vk,
    context_vk: *mut wined3d_context_vk,
    output_idx: core::ffi::c_uint,
    output_view_vk: *mut wined3d_decoder_output_view_vk,
) {
    let texture_vk: *mut wined3d_texture_vk = wined3d_texture_vk((*output_view_vk).v.texture);
    let sub_resource_idx: core::ffi::c_uint = (*output_view_vk).v.desc.u.texture.layer_idx;
    let vk_info: *const wined3d_vk_info = (*context_vk).vk_info;
    let mut command_buffer: VkCommandBuffer = core::ptr::null_mut();
    let mut range: VkImageSubresourceRange = core::mem::zeroed();
    let mut dst_layout: VkImageLayout;
    let mut region: VkImageCopy = core::mem::zeroed();

    command_buffer = wined3d_context_vk_get_command_buffer(context_vk);

    if (*texture_vk).layout == VK_IMAGE_LAYOUT_GENERAL {
        dst_layout = VK_IMAGE_LAYOUT_GENERAL;
    } else {
        dst_layout = VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL;
    }

    range.aspectMask = vk_aspect_mask_from_format((*texture_vk).t.resource.format);
    range.baseMipLevel = sub_resource_idx % (*texture_vk).t.level_count;
    range.levelCount = 1;
    range.baseArrayLayer = sub_resource_idx / (*texture_vk).t.level_count;
    range.layerCount = 1;

    wined3d_context_vk_image_barrier(
        context_vk,
        command_buffer,
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        vk_access_mask_from_bind_flags((*texture_vk).t.resource.bind_flags),
        VK_ACCESS_TRANSFER_WRITE_BIT,
        (*texture_vk).layout,
        dst_layout,
        (*texture_vk).image.vk_image,
        &mut range,
    );

    region.srcSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_0_BIT;
    region.srcSubresource.baseArrayLayer = 0;
    region.srcSubresource.layerCount = 1;
    region.dstSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_0_BIT;
    region.dstSubresource.baseArrayLayer = sub_resource_idx;
    region.dstSubresource.layerCount = 1;
    region.extent.width = (*decoder_va).d.width;
    region.extent.height = (*decoder_va).d.height;
    region.extent.depth = 1;

    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
        command_buffer,
        (*decoder_va).images[output_idx as usize].image,
        VK_IMAGE_LAYOUT_GENERAL,
        (*texture_vk).image.vk_image,
        dst_layout,
        1,
        &mut region,
    );
    region.srcSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_1_BIT;
    region.dstSubresource.aspectMask = VK_IMAGE_ASPECT_PLANE_1_BIT;
    region.extent.width /= 2;
    region.extent.height /= 2;
    ((*vk_info).vk_ops.vkCmdCopyImage.unwrap_unchecked())(
        command_buffer,
        (*decoder_va).images[output_idx as usize].image,
        VK_IMAGE_LAYOUT_GENERAL,
        (*texture_vk).image.vk_image,
        dst_layout,
        1,
        &mut region,
    );

    wined3d_context_vk_image_barrier(
        context_vk,
        command_buffer,
        VK_PIPELINE_STAGE_TRANSFER_BIT,
        VK_PIPELINE_STAGE_ALL_COMMANDS_BIT,
        VK_ACCESS_TRANSFER_WRITE_BIT,
        vk_access_mask_from_bind_flags((*texture_vk).t.resource.bind_flags),
        dst_layout,
        (*texture_vk).layout,
        (*texture_vk).image.vk_image,
        &mut range,
    );

    (*decoder_va).images[output_idx as usize].command_buffer_id = (*context_vk).current_command_buffer.id;
    let _ = vk_info;
}
unsafe extern "C" fn wined3d_decoder_va_vk_decode(
    context: *mut wined3d_context,
    decoder: *mut wined3d_decoder,
    output_view: *mut wined3d_decoder_output_view,
    bitstream_size: core::ffi::c_uint,
    slice_control_size: core::ffi::c_uint,
) {
    let output_view_vk: *mut wined3d_decoder_output_view_vk = wined3d_decoder_output_view_vk(output_view);
    let h264_params: *const DXVA_PicParams_H264 =
        wined3d_buffer_load_sysmem((*decoder).parameters, context) as *const DXVA_PicParams_H264;
    let decoder_va: *mut wined3d_decoder_va_vk = wined3d_decoder_va_vk(decoder);
    let sub_resource_idx: core::ffi::c_uint = (*output_view_vk).v.desc.u.texture.layer_idx;
    let context_vk: *mut wined3d_context_vk = wined3d_context_vk(context);
    let texture: *mut wined3d_texture = (*output_view).texture;
    let mut params: va_decoder_decode_params = core::mem::zeroed();
    let mut output_idx: core::ffi::c_uint;
    let mut width: core::ffi::c_uint;
    let mut height: core::ffi::c_uint;
    let mut slot_index: core::ffi::c_uint = 0;

    wined3d_texture_prepare_location(
        texture,
        sub_resource_idx,
        &mut (*context_vk).c,
        WINED3D_LOCATION_TEXTURE_RGB,
    );
    wined3d_texture_validate_location(texture, sub_resource_idx, WINED3D_LOCATION_TEXTURE_RGB);
    wined3d_texture_invalidate_location(texture, sub_resource_idx, !WINED3D_LOCATION_TEXTURE_RGB);

    let mut i: core::ffi::c_uint = 0;
    while i < VA_DECODER_SURFACE_COUNT {
        (*decoder_va).images[i as usize].used = false;
        i += 1;
    }

    let mut i: core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!((*h264_params).RefFrameList) as usize {
        if (*h264_params).RefFrameList[i as usize].__bindgen_anon_1.bPicEntry
            == 0xff
        {
            i += 1;
            continue;
        }

        /* NVidia's DXVA implementation apparently expects each frame to appear
         * in its own references list. VA does not expect or need this. */
        if (*h264_params).RefFrameList[i as usize]
            .__bindgen_anon_1
            .__bindgen_anon_1
            .Index7Bits()
            == (*h264_params)
                .CurrPic
                .__bindgen_anon_1
                .__bindgen_anon_1
                .Index7Bits()
        {
            i += 1;
            continue;
        }

        if !decoder_va_vk_find_reference_slot(
            decoder_va,
            (*h264_params).RefFrameList[i as usize]
                .__bindgen_anon_1
                .__bindgen_anon_1
                .Index7Bits() as u8,
            &mut slot_index,
        ) {
            return;
        }

        (*decoder_va).images[slot_index as usize].used = true;
        i += 1;
    }

    output_idx = decoder_va_vk_find_available_output_slot(decoder_va, context_vk);
    (*decoder_va).images[output_idx as usize].valid = true;
    (*decoder_va).images[output_idx as usize].dxva_index = (*h264_params)
        .CurrPic
        .__bindgen_anon_1
        .__bindgen_anon_1
        .Index7Bits() as u8;

    width = (((*h264_params).wFrameWidthInMbsMinus1 as core::ffi::c_uint + 1)
        * 16) as core::ffi::c_uint;
    height = (((*h264_params).wFrameHeightInMbsMinus1 as core::ffi::c_uint + 1)
        * 16) as core::ffi::c_uint;
    if width != (*decoder_va).d.width || height != (*decoder_va).d.height {
        wined3d_decoder_va_vk_cleanup(decoder_va, context_vk);
        (*decoder_va).d.width = width;
        (*decoder_va).d.height = height;
        wined3d_decoder_va_vk_create_va_decoder(decoder_va, context_vk);
    }

    params.decoder = (*decoder_va).va_decoder;
    params.bitstream = wined3d_buffer_load_sysmem((*decoder_va).d.bitstream, context) as uintptr_t as UINT64;
    params.parameters = wined3d_buffer_load_sysmem((*decoder_va).d.parameters, context) as uintptr_t as UINT64;
    params.matrix = wined3d_buffer_load_sysmem((*decoder_va).d.matrix, context) as uintptr_t as UINT64;
    params.slice_control =
        wined3d_buffer_load_sysmem((*decoder_va).d.slice_control, context) as uintptr_t as UINT64;
    params.bitstream_size = bitstream_size as UINT32;
    params.slice_control_size = slice_control_size as UINT32;
    params.output_idx = output_idx as UINT32;
    WINE_UNIX_CALL!(unix_va_decoder_decode, &mut params);

    blit_va_image(decoder_va, context_vk, output_idx, output_view_vk);

    EnterCriticalSection(&mut (*decoder_va).d.feedback_cs);
    (*decoder_va).d.feedback_number = (*h264_params).StatusReportFeedbackNumber as core::ffi::c_uint;
    (*decoder_va).d.feedback_pic_entry = (*h264_params).CurrPic.__bindgen_anon_1.bPicEntry as u8;
    (*decoder_va).d.feedback_field = (*h264_params)
        .__bindgen_anon_1
        .__bindgen_anon_1
        .field_pic_flag()
        != 0;
    LeaveCriticalSection(&mut (*decoder_va).d.feedback_cs);

    wined3d_context_vk_reference_texture(context_vk, wined3d_texture_vk(texture));
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_get_buffer(
    decoder: *mut wined3d_decoder,
    type_: wined3d_decoder_buffer_type,
) -> *mut wined3d_resource {
    match type_ {
        WINED3D_DECODER_BUFFER_BITSTREAM => return core::ptr::addr_of_mut!((*(*decoder).bitstream).resource),
        WINED3D_DECODER_BUFFER_INVERSE_QUANTIZATION_MATRIX => return core::ptr::addr_of_mut!((*(*decoder).matrix).resource),
        WINED3D_DECODER_BUFFER_PICTURE_PARAMETERS => return core::ptr::addr_of_mut!((*(*decoder).parameters).resource),
        WINED3D_DECODER_BUFFER_SLICE_CONTROL => return core::ptr::addr_of_mut!((*(*decoder).slice_control).resource),
        _ => {}
    }

    core::ptr::null_mut()
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_begin_frame(
    decoder: *mut wined3d_decoder,
    view: *mut wined3d_decoder_output_view,
) -> HRESULT {
    if !(*decoder).output_view.is_null() {
        ERR!(b"Already in frame.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    wined3d_decoder_output_view_incref(view);
    (*decoder).output_view = view;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_end_frame(decoder: *mut wined3d_decoder) -> HRESULT {
    if (*decoder).output_view.is_null() {
        ERR!(b"Not in frame.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    wined3d_decoder_output_view_decref((*decoder).output_view);
    (*decoder).output_view = core::ptr::null_mut();

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_decode(
    decoder: *mut wined3d_decoder,
    bitstream_size: ::core::ffi::c_uint,
    slice_control_size: ::core::ffi::c_uint,
) -> HRESULT {
    if (*decoder).output_view.is_null() {
        ERR!(b"Not in frame.\n\0".as_ptr() as PCHAR);
        return E_INVALIDARG;
    }

    wined3d_cs_emit_decode(
        (decoder).cast(),
        (*decoder).output_view,
        bitstream_size,
        slice_control_size,
    );
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_decoder_extension(
    decoder: *mut wined3d_decoder,
    function: ::core::ffi::c_uint,
    input: *const ::core::ffi::c_void,
    input_size: ::core::ffi::c_uint,
    output: *mut ::core::ffi::c_void,
    output_size: ::core::ffi::c_uint,
) -> HRESULT {
    if function == DXVA_STATUS_REPORTING_FUNCTION {
        let status: *mut DXVA_Status_H264 = output as *mut DXVA_Status_H264;
        let mut feedback_number: ::core::ffi::c_uint = 0;
        let mut feedback_pic_entry: uint8_t = 0;
        let mut feedback_field: bool = false;

        if (output_size as usize) < ::core::mem::size_of::<DXVA_Status_H264>() {
            WARN!("Invalid size %u.\n", output_size);
            return E_FAIL;
        }

        EnterCriticalSection(core::ptr::addr_of_mut!((*decoder).feedback_cs));
        feedback_number = (*decoder).feedback_number;
        feedback_pic_entry = (*decoder).feedback_pic_entry;
        feedback_field = (*decoder).feedback_field;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*decoder).feedback_cs));

        if feedback_number == 0 {
            return E_FAIL;
        }

        (*status).StatusReportFeedbackNumber = feedback_number as UINT;
        (*status).CurrPic.__bindgen_anon_1.bPicEntry = feedback_pic_entry as UCHAR;
        (*status).field_pic_flag = feedback_field as UCHAR;
        (*status).bDXVA_Func = DXVA_PICTURE_DECODING_FUNCTION as UCHAR;
        (*status).bBufType = (!(0)) as UCHAR;
        (*status).bStatus = 0 as UCHAR;
        (*status).bReserved8Bits = 0 as UCHAR;
        (*status).wNumMbsAffected = 0xffff as USHORT;
        return S_OK;
    } else {
        FIXME!("Unhandled function %#x.\n", function);
        return E_NOTIMPL;
    }
}
