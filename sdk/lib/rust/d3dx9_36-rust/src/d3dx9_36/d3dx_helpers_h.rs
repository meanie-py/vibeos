use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const DDS_PALETTE_SIZE: usize = core::mem::size_of::<PALETTEENTRY>() * 256;



pub const DDS_CAPS2_CUBEMAP_ALL_FACES: u32 = DDS_CAPS2_CUBEMAP_POSITIVEX
    | DDS_CAPS2_CUBEMAP_NEGATIVEX
    | DDS_CAPS2_CUBEMAP_POSITIVEY
    | DDS_CAPS2_CUBEMAP_NEGATIVEY
    | DDS_CAPS2_CUBEMAP_POSITIVEZ
    | DDS_CAPS2_CUBEMAP_NEGATIVEZ;





pub const D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx: d3dx_pixel_format_id = 50;

pub const D3DX_PIXEL_FORMAT_R16G16B16A16_SNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM;
pub const D3DX_PIXEL_FORMAT_R16G16_SNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_U16V16_SNORM;
pub const D3DX_PIXEL_FORMAT_R8G8B8A8_SNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM;
pub const D3DX_PIXEL_FORMAT_R8G8_SNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_U8V8_SNORM;
pub const D3DX_PIXEL_FORMAT_BC1_UNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_DXT1_UNORM;
pub const D3DX_PIXEL_FORMAT_BC2_UNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_DXT3_UNORM;
pub const D3DX_PIXEL_FORMAT_BC3_UNORM: d3dx_pixel_format_id = D3DX_PIXEL_FORMAT_DXT5_UNORM;




pub unsafe extern "C" fn set_d3dx_color(
    color: *mut d3dx_color,
    value: *const vec4,
    rgb_range: range,
    a_range: range,
) {
    (*color).value = *value;
    (*color).rgb_range = rgb_range;
    (*color).a_range = a_range;
}

pub unsafe extern "C" fn set_volume_struct(volume: *mut volume, width: uint32_t, height: uint32_t, depth: uint32_t) {
    (*volume).width = width as UINT;
    (*volume).height = height as UINT;
    (*volume).depth = depth as UINT;
}

pub unsafe extern "C" fn set_d3dx_pixels(
    pixels: *mut d3dx_pixels,
    data: *const core::ffi::c_void,
    row_pitch: uint32_t,
    slice_pitch: uint32_t,
    palette: *const PALETTEENTRY,
    width: uint32_t,
    height: uint32_t,
    depth: uint32_t,
    unaligned_rect: *const RECT,
) {
    (*pixels).data = data;
    (*pixels).row_pitch = row_pitch;
    (*pixels).slice_pitch = slice_pitch;
    (*pixels).palette = palette;
    set_volume_struct(core::ptr::addr_of_mut!((*pixels).size), width, height, depth);
    (*pixels).unaligned_rect = *unaligned_rect;
}

pub unsafe extern "C" fn is_unknown_format(format: *const pixel_format_desc) -> BOOL {
    return ((*format).format as u32 == D3DX_PIXEL_FORMAT_COUNT) as BOOL;
}

pub unsafe extern "C" fn is_index_format(format: *const pixel_format_desc) -> BOOL {
    return ((*format).a_type == CTYPE_INDEX || (*format).rgb_type == CTYPE_INDEX) as BOOL;
}

pub unsafe extern "C" fn is_compressed_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).flags & FMT_FLAG_DXT as uint32_t) != 0) as BOOL;
}

pub unsafe extern "C" fn is_packed_format(format: *const pixel_format_desc) -> BOOL {
    return ((*format).flags & FMT_FLAG_PACKED != 0) as BOOL;
}

pub unsafe extern "C" fn is_signed_hilo_format(format: *const pixel_format_desc) -> BOOL {
    return ((*format).rgb_type as u32 == CTYPE_SHILO as u32) as i32;
}

pub unsafe extern "C" fn format_types_match(
    src: *const pixel_format_desc,
    dst: *const pixel_format_desc,
) -> BOOL {
    if ((*src).a_type as u32 != 0 && (*dst).a_type as u32 != 0)
        && ((*src).a_type as u32 != (*dst).a_type as u32)
    {
        return (FALSE) as BOOL;
    }

    if ((*src).rgb_type as u32 != 0 && (*dst).rgb_type as u32 != 0)
        && ((*src).rgb_type as u32 != (*dst).rgb_type as u32)
    {
        return (FALSE) as BOOL;
    }

    if (*src).flags != (*dst).flags {
        return (FALSE) as BOOL;
    }

    ((*src).rgb_type as u32 == (*dst).rgb_type as u32
        || (*src).a_type as u32 == (*dst).a_type as u32) as BOOL
}

pub unsafe extern "C" fn is_internal_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).flags & FMT_FLAG_INTERNAL != 0) as ::core::ffi::c_int);
}

pub unsafe extern "C" fn is_dxgi_format(format: *const pixel_format_desc) -> BOOL {
    return (((*format).flags & FMT_FLAG_DXGI) != 0) as BOOL;
}

pub unsafe extern "C" fn is_conversion_from_supported(format: *const pixel_format_desc) -> BOOL {
    return (is_packed_format(format) == 0 && is_unknown_format(format) == 0) as BOOL;
}

pub unsafe extern "C" fn is_conversion_to_supported(format: *const pixel_format_desc) -> BOOL {
    return (!(is_index_format(format) != 0)
        && !(is_packed_format(format) != 0)
        && !(is_signed_hilo_format(format) != 0)
        && !(is_unknown_format(format) != 0)) as BOOL;
}

pub unsafe extern "C" fn is_pow2(num: UINT) -> BOOL {
    return ((num & num.wrapping_sub(1)) == 0) as BOOL;
}
