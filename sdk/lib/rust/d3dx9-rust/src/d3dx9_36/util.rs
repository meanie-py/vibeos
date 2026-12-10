// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::core::D3DXCreateBuffer;
use crate::d3dx9_36::d3dx_helpers::d3dx_save_pixels_to_memory;
use crate::d3dx9_36::d3dx_helpers::get_d3dx_pixel_format_info;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut d3dx9_buffer_wrapper: d3dx_buffer_wrapper = unsafe {
    d3dx_buffer_wrapper {
        d3dx_buffer_create: Some(
            d3dx9_buffer_create
                as unsafe extern "C" fn(::core::ffi::c_uint, *mut d3dx_buffer) -> HRESULT,
        ),
        d3dx_buffer_destroy: Some(
            d3dx9_buffer_destroy as unsafe extern "C" fn(*mut d3dx_buffer) -> (),
        ),
    }
};
#[no_mangle]
pub unsafe extern "C" fn d3dformat_from_d3dx_pixel_format_id(format: d3dx_pixel_format_id) -> D3DFORMAT {
    match format {
        D3DX_PIXEL_FORMAT_B8G8R8_UNORM => return D3DFMT_R8G8B8,
        D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM => return D3DFMT_A8R8G8B8,
        D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM => return D3DFMT_X8R8G8B8,
        D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM => return D3DFMT_A8B8G8R8,
        D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM => return D3DFMT_X8B8G8R8,
        D3DX_PIXEL_FORMAT_B5G6R5_UNORM => return D3DFMT_R5G6B5,
        D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM => return D3DFMT_X1R5G5B5,
        D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM => return D3DFMT_A1R5G5B5,
        D3DX_PIXEL_FORMAT_B2G3R3_UNORM => return D3DFMT_R3G3B2,
        D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM => return D3DFMT_A8R3G3B2,
        D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM => return D3DFMT_A4R4G4B4,
        D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM => return D3DFMT_X4R4G4B4,
        D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM => return D3DFMT_A2R10G10B10,
        D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM => return D3DFMT_A2B10G10R10,
        D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM => return D3DFMT_A16B16G16R16,
        D3DX_PIXEL_FORMAT_R16G16_UNORM => return D3DFMT_G16R16,
        D3DX_PIXEL_FORMAT_A8_UNORM => return D3DFMT_A8,
        D3DX_PIXEL_FORMAT_L8A8_UNORM => return D3DFMT_A8L8,
        D3DX_PIXEL_FORMAT_L4A4_UNORM => return D3DFMT_A4L4,
        D3DX_PIXEL_FORMAT_L8_UNORM => return D3DFMT_L8,
        D3DX_PIXEL_FORMAT_L16_UNORM => return D3DFMT_L16,
        D3DX_PIXEL_FORMAT_DXT1_UNORM => return D3DFMT_DXT1,
        D3DX_PIXEL_FORMAT_DXT2_UNORM => return D3DFMT_DXT2,
        D3DX_PIXEL_FORMAT_DXT3_UNORM => return D3DFMT_DXT3,
        D3DX_PIXEL_FORMAT_DXT4_UNORM => return D3DFMT_DXT4,
        D3DX_PIXEL_FORMAT_DXT5_UNORM => return D3DFMT_DXT5,
        D3DX_PIXEL_FORMAT_R16_FLOAT => return D3DFMT_R16F,
        D3DX_PIXEL_FORMAT_R16G16_FLOAT => return D3DFMT_G16R16F,
        D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT => return D3DFMT_A16B16G16R16F,
        D3DX_PIXEL_FORMAT_R32_FLOAT => return D3DFMT_R32F,
        D3DX_PIXEL_FORMAT_R32G32_FLOAT => return D3DFMT_G32R32F,
        D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT => return D3DFMT_A32B32G32R32F,
        D3DX_PIXEL_FORMAT_P8_UINT => return D3DFMT_P8,
        D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM => return D3DFMT_A8P8,
        D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM => return D3DFMT_Q8W8V8U8,
        D3DX_PIXEL_FORMAT_U8V8_SNORM => return D3DFMT_V8U8,
        D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx => return D3DFMT_CxV8U8,
        D3DX_PIXEL_FORMAT_U16V16_SNORM => return D3DFMT_V16U16,
        D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM => return D3DFMT_X8L8V8U8,
        D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM => return D3DFMT_A2W10V10U10,
        D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM => return D3DFMT_Q16W16V16U16,
        D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM => return D3DFMT_G8R8_G8B8,
        D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM => return D3DFMT_R8G8_B8G8,
        D3DX_PIXEL_FORMAT_UYVY => return D3DFMT_UYVY,
        D3DX_PIXEL_FORMAT_YUY2 => return D3DFMT_YUY2,
        _ => {
            let mut fmt_desc: *const pixel_format_desc = get_d3dx_pixel_format_info(format);
            if is_internal_format(fmt_desc) == 0 && is_dxgi_format(fmt_desc) == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/util.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"d3dformat_from_d3dx_pixel_format_id\0" as *const u8
                            as *const ::core::ffi::c_char,
                        79 as ::core::ffi::c_int,
                        b"Unknown d3dx_pixel_format_id %u.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        format as ::core::ffi::c_uint,
                    );
                }
            }
            return D3DFMT_UNKNOWN;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_pixel_format_id_from_d3dformat(format: D3DFORMAT) -> d3dx_pixel_format_id {
    match format as ::core::ffi::c_uint {
        D3DFMT_R8G8B8 => return D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
        D3DFMT_A8R8G8B8 => return D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
        D3DFMT_X8R8G8B8 => return D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
        D3DFMT_A8B8G8R8 => return D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,
        D3DFMT_X8B8G8R8 => return D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM,
        D3DFMT_R5G6B5 => return D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
        D3DFMT_X1R5G5B5 => return D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,
        D3DFMT_A1R5G5B5 => return D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,
        D3DFMT_R3G3B2 => return D3DX_PIXEL_FORMAT_B2G3R3_UNORM,
        D3DFMT_A8R3G3B2 => return D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM,
        D3DFMT_A4R4G4B4 => return D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,
        D3DFMT_X4R4G4B4 => return D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM,
        D3DFMT_A2R10G10B10 => return D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM,
        D3DFMT_A2B10G10R10 => return D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,
        D3DFMT_A16B16G16R16 => return D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,
        D3DFMT_G16R16 => return D3DX_PIXEL_FORMAT_R16G16_UNORM,
        D3DFMT_A8 => return D3DX_PIXEL_FORMAT_A8_UNORM,
        D3DFMT_A8L8 => return D3DX_PIXEL_FORMAT_L8A8_UNORM,
        D3DFMT_A4L4 => return D3DX_PIXEL_FORMAT_L4A4_UNORM,
        D3DFMT_L8 => return D3DX_PIXEL_FORMAT_L8_UNORM,
        D3DFMT_L16 => return D3DX_PIXEL_FORMAT_L16_UNORM,
        D3DFMT_DXT1 => return D3DX_PIXEL_FORMAT_DXT1_UNORM,
        D3DFMT_DXT2 => return D3DX_PIXEL_FORMAT_DXT2_UNORM,
        D3DFMT_DXT3 => return D3DX_PIXEL_FORMAT_DXT3_UNORM,
        D3DFMT_DXT4 => return D3DX_PIXEL_FORMAT_DXT4_UNORM,
        D3DFMT_DXT5 => return D3DX_PIXEL_FORMAT_DXT5_UNORM,
        D3DFMT_R16F => return D3DX_PIXEL_FORMAT_R16_FLOAT,
        D3DFMT_G16R16F => return D3DX_PIXEL_FORMAT_R16G16_FLOAT,
        D3DFMT_A16B16G16R16F => return D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT,
        D3DFMT_R32F => return D3DX_PIXEL_FORMAT_R32_FLOAT,
        D3DFMT_G32R32F => return D3DX_PIXEL_FORMAT_R32G32_FLOAT,
        D3DFMT_A32B32G32R32F => return D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT,
        D3DFMT_P8 => return D3DX_PIXEL_FORMAT_P8_UINT,
        D3DFMT_A8P8 => return D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM,
        D3DFMT_Q8W8V8U8 => return D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM,
        D3DFMT_V8U8 => return D3DX_PIXEL_FORMAT_U8V8_SNORM,
        D3DFMT_CxV8U8 => return D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx,
        D3DFMT_V16U16 => return D3DX_PIXEL_FORMAT_U16V16_SNORM,
        D3DFMT_X8L8V8U8 => return D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM,
        D3DFMT_A2W10V10U10 => return D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM,
        D3DFMT_Q16W16V16U16 => return D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM,
        D3DFMT_R8G8_B8G8 => return D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM,
        D3DFMT_G8R8_G8B8 => return D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM,
        D3DFMT_UYVY => return D3DX_PIXEL_FORMAT_UYVY,
        D3DFMT_YUY2 => return D3DX_PIXEL_FORMAT_YUY2,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"d3dx_pixel_format_id_from_d3dformat\0" as *const u8
                        as *const ::core::ffi::c_char,
                    135 as ::core::ffi::c_int,
                    b"No d3dx_pixel_format_id for D3DFORMAT %s.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    debugstr_fourcc(format as ::core::ffi::c_uint),
                );
            }
            return D3DX_PIXEL_FORMAT_COUNT;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_resource_type_from_d3dresourcetype(type_0: D3DRESOURCETYPE) -> d3dx_resource_type {
    if (type_0 as ::core::ffi::c_uint) == D3DRTYPE_TEXTURE {
        return D3DX_RESOURCE_TYPE_TEXTURE_2D;
    }
    if (type_0 as ::core::ffi::c_uint) == D3DRTYPE_VOLUMETEXTURE {
        return D3DX_RESOURCE_TYPE_TEXTURE_3D;
    }
    if (type_0 as ::core::ffi::c_uint) == D3DRTYPE_CUBETEXTURE {
        return D3DX_RESOURCE_TYPE_CUBE_TEXTURE;
    }
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/util.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d3dx_resource_type_from_d3dresourcetype\0" as *const u8
                as *const ::core::ffi::c_char,
            148 as ::core::ffi::c_int,
            b"No d3dx_resource_type for D3DRESOURCETYPE %d.\n\0" as *const u8
                as *const ::core::ffi::c_char,
            type_0 as ::core::ffi::c_uint,
        );
    }
    return D3DX_RESOURCE_TYPE_COUNT;
}
unsafe extern "C" fn d3dresourcetype_from_d3dx_resource_type(type_: d3dx_resource_type) -> D3DRESOURCETYPE {
    match type_ {
        D3DX_RESOURCE_TYPE_TEXTURE_2D => return D3DRTYPE_TEXTURE,
        D3DX_RESOURCE_TYPE_TEXTURE_3D => return D3DRTYPE_VOLUMETEXTURE,
        D3DX_RESOURCE_TYPE_CUBE_TEXTURE => return D3DRTYPE_CUBETEXTURE,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"d3dresourcetype_from_d3dx_resource_type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    161 as ::core::ffi::c_int,
                    b"No D3DRESOURCETYPE for d3dx_resource_type %d.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    type_ as ::core::ffi::c_uint,
                );
            }
            return D3DRTYPE_FORCE_DWORD;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_image_file_format_from_d3dximage_fileformat(
    iff: D3DXIMAGE_FILEFORMAT,
) -> d3dx_image_file_format {
    match iff as ::core::ffi::c_uint {
        D3DXIFF_BMP => return D3DX_IMAGE_FILE_FORMAT_BMP,
        D3DXIFF_JPG => return D3DX_IMAGE_FILE_FORMAT_JPG,
        D3DXIFF_TGA => return D3DX_IMAGE_FILE_FORMAT_TGA,
        D3DXIFF_PNG => return D3DX_IMAGE_FILE_FORMAT_PNG,
        D3DXIFF_DDS => return D3DX_IMAGE_FILE_FORMAT_DDS,
        D3DXIFF_PPM => return D3DX_IMAGE_FILE_FORMAT_PPM,
        D3DXIFF_DIB => return D3DX_IMAGE_FILE_FORMAT_DIB,
        D3DXIFF_HDR => return D3DX_IMAGE_FILE_FORMAT_HDR,
        D3DXIFF_PFM => return D3DX_IMAGE_FILE_FORMAT_PFM,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"d3dx_image_file_format_from_d3dximage_fileformat\0" as *const u8
                        as *const ::core::ffi::c_char,
                    180 as ::core::ffi::c_int,
                    b"No d3dx_image_file_format for D3DXIMAGE_FILEFORMAT %d.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    iff as ::core::ffi::c_uint,
                );
            }
            return D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dximage_fileformat_from_d3dx_image_file_format(
    mut iff: d3dx_image_file_format,
) -> D3DXIMAGE_FILEFORMAT {
    match iff as ::core::ffi::c_uint {
        D3DX_IMAGE_FILE_FORMAT_BMP => return D3DXIFF_BMP,
        D3DX_IMAGE_FILE_FORMAT_JPG => return D3DXIFF_JPG,
        D3DX_IMAGE_FILE_FORMAT_TGA => return D3DXIFF_TGA,
        D3DX_IMAGE_FILE_FORMAT_PNG => return D3DXIFF_PNG,
        D3DX_IMAGE_FILE_FORMAT_DDS => return D3DXIFF_DDS,
        D3DX_IMAGE_FILE_FORMAT_PPM => return D3DXIFF_PPM,
        D3DX_IMAGE_FILE_FORMAT_DIB => return D3DXIFF_DIB,
        D3DX_IMAGE_FILE_FORMAT_HDR => return D3DXIFF_HDR,
        D3DX_IMAGE_FILE_FORMAT_PFM => return D3DXIFF_PFM,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"d3dximage_fileformat_from_d3dx_image_file_format\0" as *const u8
                        as *const ::core::ffi::c_char,
                    199 as ::core::ffi::c_int,
                    b"No D3DXIMAGE_FILEFORMAT for d3dx_image_file_format %d.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    iff as ::core::ffi::c_uint,
                );
            }
            return D3DXIFF_FORCE_DWORD;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dximage_info_from_d3dx_image(
    info: *mut D3DXIMAGE_INFO,
    image: *mut d3dx_image,
) -> BOOL {
    let iff: D3DXIMAGE_FILEFORMAT = d3dximage_fileformat_from_d3dx_image_file_format((*image).image_file_format);
    let rtype: D3DRESOURCETYPE = d3dresourcetype_from_d3dx_resource_type((*image).resource_type);

    if rtype == D3DRTYPE_FORCE_DWORD || iff == D3DXIFF_FORCE_DWORD {
        return (FALSE) as BOOL;
    }

    match (*image).format {
        D3DX_PIXEL_FORMAT_P1_UINT | D3DX_PIXEL_FORMAT_P2_UINT | D3DX_PIXEL_FORMAT_P4_UINT => {
            (*info).Format = D3DFMT_P8;
        }
        D3DX_PIXEL_FORMAT_R16G16B16_UNORM => {
            (*info).Format = D3DFMT_A16B16G16R16;
        }
        D3DX_PIXEL_FORMAT_B8G8R8_UNORM => {
            if iff == D3DXIFF_PNG || iff == D3DXIFF_JPG {
                (*info).Format = D3DFMT_X8R8G8B8;
            } else {
                (*info).Format = d3dformat_from_d3dx_pixel_format_id((*image).format);
            }
        }
        _ => {
            let fmt: D3DFORMAT = d3dformat_from_d3dx_pixel_format_id((*image).format);
            if fmt == D3DFMT_UNKNOWN {
                return (FALSE) as BOOL;
            }
            (*info).Format = fmt;
        }
    }
    (*info).ImageFileFormat = iff;
    (*info).Width = (*image).size.width;
    (*info).Height = (*image).size.height;
    (*info).Depth = (*image).size.depth;
    (*info).MipLevels = (*image).mip_levels;
    (*info).ResourceType = rtype;
    return (TRUE) as BOOL;
}
unsafe extern "C" fn d3dx9_buffer_destroy(d3dx_buffer: *mut d3dx_buffer) {
    let buffer_iface: *mut ID3DXBuffer = (*d3dx_buffer).buffer_iface as *mut ID3DXBuffer;
    if !buffer_iface.is_null() {
        ID3DXBuffer_Release(buffer_iface);
    }
    (*d3dx_buffer).buffer_data = core::ptr::null_mut();
    (*d3dx_buffer).buffer_iface = core::ptr::null_mut();
}
unsafe extern "C" fn d3dx9_buffer_create(size: ::core::ffi::c_uint, buffer: *mut d3dx_buffer) -> HRESULT {
    let mut buffer_iface: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = D3DXCreateBuffer(size, core::ptr::addr_of_mut!(buffer_iface));
    if hr < 0 {
        return hr;
    }

    (*buffer).buffer_iface = (buffer_iface).cast();
    (*buffer).buffer_data = ID3DXBuffer_GetBufferPointer(buffer_iface);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx9_save_pixels_to_memory(
    src_pixels: *mut d3dx_pixels,
    src_fmt_desc: *const pixel_format_desc,
    file_format: D3DXIMAGE_FILEFORMAT,
    dst_buffer: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut buffer: d3dx_buffer = core::mem::zeroed();
    let mut hr: HRESULT;

    *dst_buffer = core::ptr::null_mut();
    hr = d3dx_save_pixels_to_memory(
        src_pixels,
        src_fmt_desc,
        d3dx_image_file_format_from_d3dximage_fileformat(file_format),
        core::ptr::addr_of!(d3dx9_buffer_wrapper),
        core::ptr::addr_of_mut!(buffer),
    );
    if hr >= 0 {
        *dst_buffer = buffer.buffer_iface as *mut ID3DXBuffer;
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn map_view_of_file(filename: *const WCHAR, buffer: *mut *mut core::ffi::c_void, length: *mut DWORD) -> HRESULT {
    let mut hfile: HANDLE = core::ptr::null_mut();
    let mut hmapping: HANDLE = core::ptr::null_mut();
    'error: {
        hfile = CreateFileW(filename, GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, 0, 0);
        if hfile == INVALID_HANDLE_VALUE {
            break 'error;
        }

        *length = GetFileSize(hfile, core::ptr::null_mut());
        if *length == INVALID_FILE_SIZE {
            break 'error;
        }

        hmapping = CreateFileMappingW(hfile, core::ptr::null_mut(), PAGE_READONLY, 0, 0, core::ptr::null_mut());
        if hmapping.is_null() {
            break 'error;
        }

        *buffer = MapViewOfFile(hmapping, FILE_MAP_READ, 0, 0, 0);
        if (*buffer).is_null() {
            break 'error;
        }

        CloseHandle(hmapping);
        CloseHandle(hfile);

        return S_OK;
    }

    if !hmapping.is_null() {
        CloseHandle(hmapping);
    }
    if hfile != INVALID_HANDLE_VALUE {
        CloseHandle(hfile);
    }
    HRESULT_FROM_WIN32!(GetLastError())
}
#[no_mangle]
pub unsafe extern "C" fn load_resource_into_memory(module: HMODULE, resinfo: HRSRC, buffer: *mut *mut core::ffi::c_void, length: *mut DWORD) -> HRESULT {
    let mut resource: HGLOBAL;
    *length = SizeofResource(module, resinfo);
    if *length == 0 {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    resource = LoadResource(module, resinfo);
    if resource.is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    *buffer = LockResource(resource);
    if (*buffer).is_null() {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn write_buffer_to_file(dst_filename: *const WCHAR, buffer: *mut ID3DXBuffer) -> HRESULT {
    let mut hr: HRESULT = S_OK;
    let mut buffer_pointer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut buffer_size: DWORD = 0;
    let mut bytes_written: DWORD = 0;
    let file: HANDLE = CreateFileW(
        dst_filename as LPCWSTR,
        GENERIC_WRITE as DWORD,
        0 as DWORD,
        core::ptr::null_mut(),
        CREATE_ALWAYS as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        return HRESULT_FROM_WIN32!(GetLastError());
    }

    buffer_pointer = ID3DXBuffer_GetBufferPointer(buffer);
    buffer_size = ID3DXBuffer_GetBufferSize(buffer);

    if WriteFile(
        file,
        buffer_pointer as LPCVOID,
        buffer_size,
        &raw mut bytes_written,
        core::ptr::null_mut(),
    ) == 0
    {
        hr = HRESULT_FROM_WIN32!(GetLastError());
    }

    CloseHandle(file);
    hr
}
#[no_mangle]
pub unsafe extern "C" fn get_format_info(format: D3DFORMAT) -> *const pixel_format_desc {
    let mut fmt_desc: *const pixel_format_desc =
        get_d3dx_pixel_format_info(d3dx_pixel_format_id_from_d3dformat(format));

    if is_unknown_format(fmt_desc) != 0 {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/util.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"get_format_info\0" as *const u8 as *const ::core::ffi::c_char,
                414 as ::core::ffi::c_int,
                b"Unknown format %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                debugstr_fourcc(format as ::core::ffi::c_uint),
            );
        }
    }
    return fmt_desc;
}
#[no_mangle]
pub unsafe extern "C" fn get_format_info_idx(idx: ::core::ffi::c_int) -> *const pixel_format_desc {
    return if idx < D3DX_PIXEL_FORMAT_COUNT as ::core::ffi::c_int {
        get_d3dx_pixel_format_info(idx as d3dx_pixel_format_id)
    } else {
        ::core::ptr::null::<pixel_format_desc>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn debug_d3dxparameter_class(c: D3DXPARAMETER_CLASS) -> *const core::ffi::c_char {
    match c {
        D3DXPC_SCALAR => return b"D3DXPC_SCALAR\0".as_ptr() as *const core::ffi::c_char,
        D3DXPC_VECTOR => return b"D3DXPC_VECTOR\0".as_ptr() as *const core::ffi::c_char,
        D3DXPC_MATRIX_ROWS => return b"D3DXPC_MATRIX_ROWS\0".as_ptr() as *const core::ffi::c_char,
        D3DXPC_MATRIX_COLUMNS => return b"D3DXPC_MATRIX_COLUMNS\0".as_ptr() as *const core::ffi::c_char,
        D3DXPC_OBJECT => return b"D3DXPC_OBJECT\0".as_ptr() as *const core::ffi::c_char,
        D3DXPC_STRUCT => return b"D3DXPC_STRUCT\0".as_ptr() as *const core::ffi::c_char,
        _ => {
            if (*__wine_dbch___default).flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        .as_ptr() as *const core::ffi::c_char,
                    b"debug_d3dxparameter_class\0".as_ptr() as *const core::ffi::c_char,
                    436 as core::ffi::c_int,
                    b"Unrecognized D3DXPARAMETER_CLASS %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                    c as core::ffi::c_uint,
                );
            }
            return b"unrecognized\0".as_ptr() as *const core::ffi::c_char;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_d3dxparameter_type(t: D3DXPARAMETER_TYPE) -> *const ::core::ffi::c_char {
    match t as ::core::ffi::c_uint {
        D3DXPT_VOID => return concat!(stringify!(D3DXPT_VOID), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_BOOL => return concat!(stringify!(D3DXPT_BOOL), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_INT => return concat!(stringify!(D3DXPT_INT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_FLOAT => return concat!(stringify!(D3DXPT_FLOAT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_STRING => return concat!(stringify!(D3DXPT_STRING), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_TEXTURE => return concat!(stringify!(D3DXPT_TEXTURE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_TEXTURE1D => return concat!(stringify!(D3DXPT_TEXTURE1D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_TEXTURE2D => return concat!(stringify!(D3DXPT_TEXTURE2D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_TEXTURE3D => return concat!(stringify!(D3DXPT_TEXTURE3D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_TEXTURECUBE => return concat!(stringify!(D3DXPT_TEXTURECUBE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_SAMPLER => return concat!(stringify!(D3DXPT_SAMPLER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_SAMPLER1D => return concat!(stringify!(D3DXPT_SAMPLER1D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_SAMPLER2D => return concat!(stringify!(D3DXPT_SAMPLER2D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_SAMPLER3D => return concat!(stringify!(D3DXPT_SAMPLER3D), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_SAMPLERCUBE => return concat!(stringify!(D3DXPT_SAMPLERCUBE), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_PIXELSHADER => return concat!(stringify!(D3DXPT_PIXELSHADER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_VERTEXSHADER => return concat!(stringify!(D3DXPT_VERTEXSHADER), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_PIXELFRAGMENT => return concat!(stringify!(D3DXPT_PIXELFRAGMENT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_VERTEXFRAGMENT => return concat!(stringify!(D3DXPT_VERTEXFRAGMENT), "\0").as_ptr() as *const ::core::ffi::c_char,
        D3DXPT_UNSUPPORTED => return concat!(stringify!(D3DXPT_UNSUPPORTED), "\0").as_ptr() as *const ::core::ffi::c_char,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"debug_d3dxparameter_type\0" as *const u8
                        as *const ::core::ffi::c_char,
                    466 as ::core::ffi::c_int,
                    b"Unrecognized D3DXPARAMETER_TYP %#x.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    t as ::core::ffi::c_uint,
                );
            }
            return b"unrecognized\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_d3dxparameter_registerset(r: D3DXREGISTER_SET) -> *const ::core::ffi::c_char {
    match r {
        D3DXRS_BOOL => return b"D3DXRS_BOOL\0".as_ptr() as *const ::core::ffi::c_char,
        D3DXRS_INT4 => return b"D3DXRS_INT4\0".as_ptr() as *const ::core::ffi::c_char,
        D3DXRS_FLOAT4 => return b"D3DXRS_FLOAT4\0".as_ptr() as *const ::core::ffi::c_char,
        D3DXRS_SAMPLER => return b"D3DXRS_SAMPLER\0".as_ptr() as *const ::core::ffi::c_char,
        _ => {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/util.c\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    b"debug_d3dxparameter_registerset\0".as_ptr() as *const ::core::ffi::c_char,
                    480 as ::core::ffi::c_int,
                    b"Unrecognized D3DXREGISTER_SET %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    r as ::core::ffi::c_uint,
                );
            }
            return b"unrecognized\0".as_ptr() as *const ::core::ffi::c_char;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn D3DXDebugMute(mute: BOOL) -> BOOL {
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetDriverLevel(device: *mut IDirect3DDevice9) -> UINT {
    900
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright (C) 2009 Tony Wasserka
//  *
//  * This library is free software; you can redistribute it and/or
//  * modify it under the terms of the GNU Lesser General Public
//  * License as published by the Free Software Foundation; either
//  * version 2.1 of the License, or (at your option) any later version.
//  *
//  * This library is distributed in the hope that it will be useful,
//  * but WITHOUT ANY WARRANTY; without even the implied warranty of
//  * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
//  * Lesser General Public License for more details.
//  *
//  * You should have received a copy of the GNU Lesser General Public
//  * License along with this library; if not, write to the Free Software
//  * Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA 02110-1301, USA
//  *
//  */
//
//
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// D3DFORMAT d3dformat_from_d3dx_pixel_format_id(enum d3dx_pixel_format_id format)
// {
//     switch (format)
//     {
//         case D3DX_PIXEL_FORMAT_B8G8R8_UNORM:             return D3DFMT_R8G8B8;
//         case D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM:           return D3DFMT_A8R8G8B8;
//         case D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM:           return D3DFMT_X8R8G8B8;
//         case D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM:           return D3DFMT_A8B8G8R8;
//         case D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM:           return D3DFMT_X8B8G8R8;
//         case D3DX_PIXEL_FORMAT_B5G6R5_UNORM:             return D3DFMT_R5G6B5;
//         case D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM:           return D3DFMT_X1R5G5B5;
//         case D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM:           return D3DFMT_A1R5G5B5;
//         case D3DX_PIXEL_FORMAT_B2G3R3_UNORM:             return D3DFMT_R3G3B2;
//         case D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM:           return D3DFMT_A8R3G3B2;
//         case D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM:           return D3DFMT_A4R4G4B4;
//         case D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM:           return D3DFMT_X4R4G4B4;
//         case D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM:        return D3DFMT_A2R10G10B10;
//         case D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM:        return D3DFMT_A2B10G10R10;
//         case D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM:       return D3DFMT_A16B16G16R16;
//         case D3DX_PIXEL_FORMAT_R16G16_UNORM:             return D3DFMT_G16R16;
//         case D3DX_PIXEL_FORMAT_A8_UNORM:                 return D3DFMT_A8;
//         case D3DX_PIXEL_FORMAT_L8A8_UNORM:               return D3DFMT_A8L8;
//         case D3DX_PIXEL_FORMAT_L4A4_UNORM:               return D3DFMT_A4L4;
//         case D3DX_PIXEL_FORMAT_L8_UNORM:                 return D3DFMT_L8;
//         case D3DX_PIXEL_FORMAT_L16_UNORM:                return D3DFMT_L16;
//         case D3DX_PIXEL_FORMAT_DXT1_UNORM:               return D3DFMT_DXT1;
//         case D3DX_PIXEL_FORMAT_DXT2_UNORM:               return D3DFMT_DXT2;
//         case D3DX_PIXEL_FORMAT_DXT3_UNORM:               return D3DFMT_DXT3;
//         case D3DX_PIXEL_FORMAT_DXT4_UNORM:               return D3DFMT_DXT4;
//         case D3DX_PIXEL_FORMAT_DXT5_UNORM:               return D3DFMT_DXT5;
//         case D3DX_PIXEL_FORMAT_R16_FLOAT:                return D3DFMT_R16F;
//         case D3DX_PIXEL_FORMAT_R16G16_FLOAT:             return D3DFMT_G16R16F;
//         case D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT:       return D3DFMT_A16B16G16R16F;
//         case D3DX_PIXEL_FORMAT_R32_FLOAT:                return D3DFMT_R32F;
//         case D3DX_PIXEL_FORMAT_R32G32_FLOAT:             return D3DFMT_G32R32F;
//         case D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT:       return D3DFMT_A32B32G32R32F;
//         case D3DX_PIXEL_FORMAT_P8_UINT:                  return D3DFMT_P8;
//         case D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM:         return D3DFMT_A8P8;
//         case D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM:           return D3DFMT_Q8W8V8U8;
//         case D3DX_PIXEL_FORMAT_U8V8_SNORM:               return D3DFMT_V8U8;
//         case D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx:            return D3DFMT_CxV8U8;
//         case D3DX_PIXEL_FORMAT_U16V16_SNORM:             return D3DFMT_V16U16;
//         case D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM:    return D3DFMT_X8L8V8U8;
//         case D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM: return D3DFMT_A2W10V10U10;
//         case D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM:       return D3DFMT_Q16W16V16U16;
//         case D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM:          return D3DFMT_G8R8_G8B8;
//         case D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM:          return D3DFMT_R8G8_B8G8;
//         case D3DX_PIXEL_FORMAT_UYVY:                     return D3DFMT_UYVY;
//         case D3DX_PIXEL_FORMAT_YUY2:                     return D3DFMT_YUY2;
//         default:
//         {
//             const struct pixel_format_desc *fmt_desc = get_d3dx_pixel_format_info(format);
//
//             if (!is_internal_format(fmt_desc) && !is_dxgi_format(fmt_desc))
//                 FIXME("Unknown d3dx_pixel_format_id %u.\n", format);
//             return D3DFMT_UNKNOWN;
//         }
//     }
// }
//
// enum d3dx_pixel_format_id d3dx_pixel_format_id_from_d3dformat(D3DFORMAT format)
// {
//     switch (format)
//     {
//         case D3DFMT_R8G8B8:        return D3DX_PIXEL_FORMAT_B8G8R8_UNORM;
//         case D3DFMT_A8R8G8B8:      return D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM;
//         case D3DFMT_X8R8G8B8:      return D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM;
//         case D3DFMT_A8B8G8R8:      return D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM;
//         case D3DFMT_X8B8G8R8:      return D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM;
//         case D3DFMT_R5G6B5:        return D3DX_PIXEL_FORMAT_B5G6R5_UNORM;
//         case D3DFMT_X1R5G5B5:      return D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM;
//         case D3DFMT_A1R5G5B5:      return D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM;
//         case D3DFMT_R3G3B2:        return D3DX_PIXEL_FORMAT_B2G3R3_UNORM;
//         case D3DFMT_A8R3G3B2:      return D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM;
//         case D3DFMT_A4R4G4B4:      return D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM;
//         case D3DFMT_X4R4G4B4:      return D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM;
//         case D3DFMT_A2R10G10B10:   return D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM;
//         case D3DFMT_A2B10G10R10:   return D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM;
//         case D3DFMT_A16B16G16R16:  return D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM;
//         case D3DFMT_G16R16:        return D3DX_PIXEL_FORMAT_R16G16_UNORM;
//         case D3DFMT_A8:            return D3DX_PIXEL_FORMAT_A8_UNORM;
//         case D3DFMT_A8L8:          return D3DX_PIXEL_FORMAT_L8A8_UNORM;
//         case D3DFMT_A4L4:          return D3DX_PIXEL_FORMAT_L4A4_UNORM;
//         case D3DFMT_L8:            return D3DX_PIXEL_FORMAT_L8_UNORM;
//         case D3DFMT_L16:           return D3DX_PIXEL_FORMAT_L16_UNORM;
//         case D3DFMT_DXT1:          return D3DX_PIXEL_FORMAT_DXT1_UNORM;
//         case D3DFMT_DXT2:          return D3DX_PIXEL_FORMAT_DXT2_UNORM;
//         case D3DFMT_DXT3:          return D3DX_PIXEL_FORMAT_DXT3_UNORM;
//         case D3DFMT_DXT4:          return D3DX_PIXEL_FORMAT_DXT4_UNORM;
//         case D3DFMT_DXT5:          return D3DX_PIXEL_FORMAT_DXT5_UNORM;
//         case D3DFMT_R16F:          return D3DX_PIXEL_FORMAT_R16_FLOAT;
//         case D3DFMT_G16R16F:       return D3DX_PIXEL_FORMAT_R16G16_FLOAT;
//         case D3DFMT_A16B16G16R16F: return D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT;
//         case D3DFMT_R32F:          return D3DX_PIXEL_FORMAT_R32_FLOAT;
//         case D3DFMT_G32R32F:       return D3DX_PIXEL_FORMAT_R32G32_FLOAT;
//         case D3DFMT_A32B32G32R32F: return D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT;
//         case D3DFMT_P8:            return D3DX_PIXEL_FORMAT_P8_UINT;
//         case D3DFMT_A8P8:          return D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM;
//         case D3DFMT_Q8W8V8U8:      return D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM;
//         case D3DFMT_V8U8:          return D3DX_PIXEL_FORMAT_U8V8_SNORM;
//         case D3DFMT_CxV8U8:        return D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx;
//         case D3DFMT_V16U16:        return D3DX_PIXEL_FORMAT_U16V16_SNORM;
//         case D3DFMT_X8L8V8U8:      return D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM;
//         case D3DFMT_A2W10V10U10:   return D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM;
//         case D3DFMT_Q16W16V16U16:  return D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM;
//         case D3DFMT_R8G8_B8G8:     return D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM;
//         case D3DFMT_G8R8_G8B8:     return D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM;
//         case D3DFMT_UYVY:          return D3DX_PIXEL_FORMAT_UYVY;
//         case D3DFMT_YUY2:          return D3DX_PIXEL_FORMAT_YUY2;
//         default:
//             FIXME("No d3dx_pixel_format_id for D3DFORMAT %s.\n", debugstr_fourcc(format));
//             return D3DX_PIXEL_FORMAT_COUNT;
//     }
// }
//
// enum d3dx_resource_type d3dx_resource_type_from_d3dresourcetype(D3DRESOURCETYPE type)
// {
//     switch (type)
//     {
//         case D3DRTYPE_TEXTURE:       return D3DX_RESOURCE_TYPE_TEXTURE_2D;
//         case D3DRTYPE_VOLUMETEXTURE: return D3DX_RESOURCE_TYPE_TEXTURE_3D;
//         case D3DRTYPE_CUBETEXTURE:   return D3DX_RESOURCE_TYPE_CUBE_TEXTURE;
//         default:
//             FIXME("No d3dx_resource_type for D3DRESOURCETYPE %d.\n", type);
//             return D3DX_RESOURCE_TYPE_COUNT;
//     }
// }
//
// static D3DRESOURCETYPE d3dresourcetype_from_d3dx_resource_type(enum d3dx_resource_type type)
// {
//     switch (type)
//     {
//         case D3DX_RESOURCE_TYPE_TEXTURE_2D:   return D3DRTYPE_TEXTURE;
//         case D3DX_RESOURCE_TYPE_TEXTURE_3D:   return D3DRTYPE_VOLUMETEXTURE;
//         case D3DX_RESOURCE_TYPE_CUBE_TEXTURE: return D3DRTYPE_CUBETEXTURE;
//         default:
//             FIXME("No D3DRESOURCETYPE for d3dx_resource_type %d.\n", type);
//             return D3DRTYPE_FORCE_DWORD;
//     }
// }
//
// enum d3dx_image_file_format d3dx_image_file_format_from_d3dximage_fileformat(D3DXIMAGE_FILEFORMAT iff)
// {
//     switch (iff)
//     {
//         case D3DXIFF_BMP: return D3DX_IMAGE_FILE_FORMAT_BMP;
//         case D3DXIFF_JPG: return D3DX_IMAGE_FILE_FORMAT_JPG;
//         case D3DXIFF_TGA: return D3DX_IMAGE_FILE_FORMAT_TGA;
//         case D3DXIFF_PNG: return D3DX_IMAGE_FILE_FORMAT_PNG;
//         case D3DXIFF_DDS: return D3DX_IMAGE_FILE_FORMAT_DDS;
//         case D3DXIFF_PPM: return D3DX_IMAGE_FILE_FORMAT_PPM;
//         case D3DXIFF_DIB: return D3DX_IMAGE_FILE_FORMAT_DIB;
//         case D3DXIFF_HDR: return D3DX_IMAGE_FILE_FORMAT_HDR;
//         case D3DXIFF_PFM: return D3DX_IMAGE_FILE_FORMAT_PFM;
//         default:
//             FIXME("No d3dx_image_file_format for D3DXIMAGE_FILEFORMAT %d.\n", iff);
//             return D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD;
//     }
// }
//
// D3DXIMAGE_FILEFORMAT d3dximage_fileformat_from_d3dx_image_file_format(enum d3dx_image_file_format iff)
// {
//     switch (iff)
//     {
//         case D3DX_IMAGE_FILE_FORMAT_BMP: return D3DXIFF_BMP;
//         case D3DX_IMAGE_FILE_FORMAT_JPG: return D3DXIFF_JPG;
//         case D3DX_IMAGE_FILE_FORMAT_TGA: return D3DXIFF_TGA;
//         case D3DX_IMAGE_FILE_FORMAT_PNG: return D3DXIFF_PNG;
//         case D3DX_IMAGE_FILE_FORMAT_DDS: return D3DXIFF_DDS;
//         case D3DX_IMAGE_FILE_FORMAT_PPM: return D3DXIFF_PPM;
//         case D3DX_IMAGE_FILE_FORMAT_DIB: return D3DXIFF_DIB;
//         case D3DX_IMAGE_FILE_FORMAT_HDR: return D3DXIFF_HDR;
//         case D3DX_IMAGE_FILE_FORMAT_PFM: return D3DXIFF_PFM;
//         default:
//             FIXME("No D3DXIMAGE_FILEFORMAT for d3dx_image_file_format %d.\n", iff);
//             return D3DXIFF_FORCE_DWORD;
//     }
// }
//
// BOOL d3dximage_info_from_d3dx_image(D3DXIMAGE_INFO *info, struct d3dx_image *image)
// {
//     D3DXIMAGE_FILEFORMAT iff = d3dximage_fileformat_from_d3dx_image_file_format(image->image_file_format);
//     D3DRESOURCETYPE rtype = d3dresourcetype_from_d3dx_resource_type(image->resource_type);
//
//     if (rtype == D3DRTYPE_FORCE_DWORD || iff == D3DXIFF_FORCE_DWORD)
//         return FALSE;
//
//     switch (image->format)
//     {
//         case D3DX_PIXEL_FORMAT_P1_UINT:
//         case D3DX_PIXEL_FORMAT_P2_UINT:
//         case D3DX_PIXEL_FORMAT_P4_UINT:
//             info->Format = D3DFMT_P8;
//             break;
//
//         case D3DX_PIXEL_FORMAT_R16G16B16_UNORM:
//             info->Format = D3DFMT_A16B16G16R16;
//             break;
//
//         case D3DX_PIXEL_FORMAT_B8G8R8_UNORM:
//             if (iff == D3DXIFF_PNG || iff == D3DXIFF_JPG)
//                 info->Format = D3DFMT_X8R8G8B8;
//             else
//                 info->Format = d3dformat_from_d3dx_pixel_format_id(image->format);
//             break;
//
//         default:
//         {
//             D3DFORMAT fmt = d3dformat_from_d3dx_pixel_format_id(image->format);
//
//             if (fmt == D3DFMT_UNKNOWN)
//                 return FALSE;
//             info->Format = fmt;
//             break;
//         }
//     }
//     info->ImageFileFormat = iff;
//     info->Width = image->size.width;
//     info->Height = image->size.height;
//     info->Depth = image->size.depth;
//     info->MipLevels = image->mip_levels;
//     info->ResourceType = rtype;
//     return TRUE;
// }
//
// static void d3dx9_buffer_destroy(struct d3dx_buffer *d3dx_buffer)
// {
//     ID3DXBuffer *buffer_iface = (ID3DXBuffer *)d3dx_buffer->buffer_iface;
//
//     if (buffer_iface)
//         ID3DXBuffer_Release(buffer_iface);
//     d3dx_buffer->buffer_iface = d3dx_buffer->buffer_data = NULL;
// }
//
// static HRESULT d3dx9_buffer_create(unsigned int size, struct d3dx_buffer *buffer)
// {
//     ID3DXBuffer *buffer_iface;
//     HRESULT hr;
//
//     hr = D3DXCreateBuffer(size, &buffer_iface);
//     if (FAILED(hr))
//         return hr;
//
//     buffer->buffer_iface = buffer_iface;
//     buffer->buffer_data = ID3DXBuffer_GetBufferPointer(buffer_iface);
//     return S_OK;
// }
//
// static const struct d3dx_buffer_wrapper d3dx9_buffer_wrapper =
// {
//     d3dx9_buffer_create,
//     d3dx9_buffer_destroy,
// };
//
// HRESULT d3dx9_save_pixels_to_memory(struct d3dx_pixels *src_pixels, const struct pixel_format_desc *src_fmt_desc,
//         D3DXIMAGE_FILEFORMAT file_format, ID3DXBuffer **dst_buffer)
// {
//     struct d3dx_buffer buffer;
//     HRESULT hr;
//
//     *dst_buffer = NULL;
//     hr = d3dx_save_pixels_to_memory(src_pixels, src_fmt_desc,
//             d3dx_image_file_format_from_d3dximage_fileformat(file_format), &d3dx9_buffer_wrapper, &buffer);
//     if (SUCCEEDED(hr))
//         *dst_buffer = (ID3DXBuffer *)buffer.buffer_iface;
//
//     return hr;
// }
//
// /************************************************************
//  * map_view_of_file
//  *
//  * Loads a file into buffer and stores the number of read bytes in length.
//  *
//  * PARAMS
//  *   filename [I] name of the file to be loaded
//  *   buffer   [O] pointer to destination buffer
//  *   length   [O] size of the obtained data
//  *
//  * RETURNS
//  *   Success: D3D_OK
//  *   Failure:
//  *     see error codes for CreateFileW, GetFileSize, CreateFileMapping and MapViewOfFile
//  *
//  * NOTES
//  *   The caller must UnmapViewOfFile when it doesn't need the data anymore
//  *
//  */
// HRESULT map_view_of_file(const WCHAR *filename, void **buffer, DWORD *length)
// {
//     HANDLE hfile, hmapping = NULL;
//
//     hfile = CreateFileW(filename, GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, 0, 0);
//     if(hfile == INVALID_HANDLE_VALUE) goto error;
//
//     *length = GetFileSize(hfile, NULL);
//     if(*length == INVALID_FILE_SIZE) goto error;
//
//     hmapping = CreateFileMappingW(hfile, NULL, PAGE_READONLY, 0, 0, NULL);
//     if(!hmapping) goto error;
//
//     *buffer = MapViewOfFile(hmapping, FILE_MAP_READ, 0, 0, 0);
//     if(*buffer == NULL) goto error;
//
//     CloseHandle(hmapping);
//     CloseHandle(hfile);
//
//     return S_OK;
//
// error:
//     if (hmapping)
//         CloseHandle(hmapping);
//     if (hfile != INVALID_HANDLE_VALUE)
//         CloseHandle(hfile);
//     return HRESULT_FROM_WIN32(GetLastError());
// }
//
// /************************************************************
//  * load_resource_into_memory
//  *
//  * Loads a resource into buffer and stores the number of
//  * read bytes in length.
//  *
//  * PARAMS
//  *   module  [I] handle to the module
//  *   resinfo [I] handle to the resource's information block
//  *   buffer  [O] pointer to destination buffer
//  *   length  [O] size of the obtained data
//  *
//  * RETURNS
//  *   Success: D3D_OK
//  *   Failure:
//  *     See error codes for SizeofResource, LoadResource and LockResource
//  *
//  * NOTES
//  *   The memory doesn't need to be freed by the caller manually
//  *
//  */
// HRESULT load_resource_into_memory(HMODULE module, HRSRC resinfo, void **buffer, DWORD *length)
// {
//     HGLOBAL resource;
//
//     *length = SizeofResource(module, resinfo);
//     if(*length == 0) return HRESULT_FROM_WIN32(GetLastError());
//
//     resource = LoadResource(module, resinfo);
//     if( !resource ) return HRESULT_FROM_WIN32(GetLastError());
//
//     *buffer = LockResource(resource);
//     if(*buffer == NULL) return HRESULT_FROM_WIN32(GetLastError());
//
//     return S_OK;
// }
//
// HRESULT write_buffer_to_file(const WCHAR *dst_filename, ID3DXBuffer *buffer)
// {
//     HRESULT hr = S_OK;
//     void *buffer_pointer;
//     DWORD buffer_size;
//     DWORD bytes_written;
//     HANDLE file = CreateFileW(dst_filename, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
//     if (file == INVALID_HANDLE_VALUE)
//         return HRESULT_FROM_WIN32(GetLastError());
//
//     buffer_pointer = ID3DXBuffer_GetBufferPointer(buffer);
//     buffer_size = ID3DXBuffer_GetBufferSize(buffer);
//
//     if (!WriteFile(file, buffer_pointer, buffer_size, &bytes_written, NULL))
//         hr = HRESULT_FROM_WIN32(GetLastError());
//
//     CloseHandle(file);
//     return hr;
// }
//
// /************************************************************
//  * get_format_info
//  *
//  * Returns information about the specified format.
//  * If the format is unsupported, it's filled with the D3DX_PIXEL_FORMAT_COUNT desc.
//  *
//  * PARAMS
//  *   format [I] format whose description is queried
//  *
//  */
// const struct pixel_format_desc *get_format_info(D3DFORMAT format)
// {
//     const struct pixel_format_desc *fmt_desc = get_d3dx_pixel_format_info(d3dx_pixel_format_id_from_d3dformat(format));
//
//     if (is_unknown_format(fmt_desc))
//         FIXME("Unknown format %s.\n", debugstr_fourcc(format));
//     return fmt_desc;
// }
//
// const struct pixel_format_desc *get_format_info_idx(int idx)
// {
//     return idx < D3DX_PIXEL_FORMAT_COUNT ? get_d3dx_pixel_format_info(idx) : NULL;
// }
//
//
//
// const char *debug_d3dxparameter_class(D3DXPARAMETER_CLASS c)
// {
//     switch (c)
//     {
//         case D3DXPC_SCALAR: return #D3DXPC_SCALAR;
//         case D3DXPC_VECTOR: return #D3DXPC_VECTOR;
//         case D3DXPC_MATRIX_ROWS: return #D3DXPC_MATRIX_ROWS;
//         case D3DXPC_MATRIX_COLUMNS: return #D3DXPC_MATRIX_COLUMNS;
//         case D3DXPC_OBJECT: return #D3DXPC_OBJECT;
//         case D3DXPC_STRUCT: return #D3DXPC_STRUCT;
//         default:
//             FIXME("Unrecognized D3DXPARAMETER_CLASS %#x.\n", c);
//             return "unrecognized";
//     }
// }
//
// const char *debug_d3dxparameter_type(D3DXPARAMETER_TYPE t)
// {
//     switch (t)
//     {
//         case D3DXPT_VOID: return #D3DXPT_VOID;
//         case D3DXPT_BOOL: return #D3DXPT_BOOL;
//         case D3DXPT_INT: return #D3DXPT_INT;
//         case D3DXPT_FLOAT: return #D3DXPT_FLOAT;
//         case D3DXPT_STRING: return #D3DXPT_STRING;
//         case D3DXPT_TEXTURE: return #D3DXPT_TEXTURE;
//         case D3DXPT_TEXTURE1D: return #D3DXPT_TEXTURE1D;
//         case D3DXPT_TEXTURE2D: return #D3DXPT_TEXTURE2D;
//         case D3DXPT_TEXTURE3D: return #D3DXPT_TEXTURE3D;
//         case D3DXPT_TEXTURECUBE: return #D3DXPT_TEXTURECUBE;
//         case D3DXPT_SAMPLER: return #D3DXPT_SAMPLER;
//         case D3DXPT_SAMPLER1D: return #D3DXPT_SAMPLER1D;
//         case D3DXPT_SAMPLER2D: return #D3DXPT_SAMPLER2D;
//         case D3DXPT_SAMPLER3D: return #D3DXPT_SAMPLER3D;
//         case D3DXPT_SAMPLERCUBE: return #D3DXPT_SAMPLERCUBE;
//         case D3DXPT_PIXELSHADER: return #D3DXPT_PIXELSHADER;
//         case D3DXPT_VERTEXSHADER: return #D3DXPT_VERTEXSHADER;
//         case D3DXPT_PIXELFRAGMENT: return #D3DXPT_PIXELFRAGMENT;
//         case D3DXPT_VERTEXFRAGMENT: return #D3DXPT_VERTEXFRAGMENT;
//         case D3DXPT_UNSUPPORTED: return #D3DXPT_UNSUPPORTED;
//         default:
//             FIXME("Unrecognized D3DXPARAMETER_TYP %#x.\n", t);
//             return "unrecognized";
//     }
// }
//
// const char *debug_d3dxparameter_registerset(D3DXREGISTER_SET r)
// {
//     switch (r)
//     {
//         case D3DXRS_BOOL: return #D3DXRS_BOOL;
//         case D3DXRS_INT4: return #D3DXRS_INT4;
//         case D3DXRS_FLOAT4: return #D3DXRS_FLOAT4;
//         case D3DXRS_SAMPLER: return #D3DXRS_SAMPLER;
//         default:
//             FIXME("Unrecognized D3DXREGISTER_SET %#x.\n", r);
//             return "unrecognized";
//     }
// }
//
// #undef WINE_D3DX_TO_STR
//
// /***********************************************************************
//  * D3DXDebugMute
//  * Returns always FALSE for us.
//  */
// BOOL WINAPI D3DXDebugMute(BOOL mute)
// {
//     return FALSE;
// }
//
// /***********************************************************************
//  * D3DXGetDriverLevel.
//  * Returns always 900 (DX 9) for us
//  */
// UINT WINAPI D3DXGetDriverLevel(struct IDirect3DDevice9 *device)
// {
//     return 900;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
