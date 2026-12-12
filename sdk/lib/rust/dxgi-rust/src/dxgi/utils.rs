use crate::dxgi::output::unsafe_impl_from_IDXGIOutput;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dxgi): debug channel name for this file.

// WINE_DXGI_TO_STR: #undef'd here, so no definition is emitted.

// Values below are assumed from Wine's wined3d.h; the WINED3D_SWAPCHAIN_* constants were not in the preamble.

pub const DXGI_WINED3D_SWAPCHAIN_FLAGS: u32 = WINED3D_SWAPCHAIN_USE_CLOSEST_MATCHING_MODE
    | WINED3D_SWAPCHAIN_RESTORE_WINDOW_RECT
    | WINED3D_SWAPCHAIN_REGISTER_STATE
    | WINED3D_SWAPCHAIN_RESTORE_WINDOW_STATE
    | WINED3D_SWAPCHAIN_REPORT_OCCLUSION;

unsafe extern "C" fn debug_feature_level(
    mut feature_level: D3D_FEATURE_LEVEL,
) -> *const ::core::ffi::c_char {
    match feature_level as ::core::ffi::c_uint {
        D3D_FEATURE_LEVEL_1_0_CORE => {
            return b"D3D_FEATURE_LEVEL_1_0_CORE\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_9_1 => {
            return b"D3D_FEATURE_LEVEL_9_1\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_9_2 => {
            return b"D3D_FEATURE_LEVEL_9_2\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_9_3 => {
            return b"D3D_FEATURE_LEVEL_9_3\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_10_0 => {
            return b"D3D_FEATURE_LEVEL_10_0\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_10_1 => {
            return b"D3D_FEATURE_LEVEL_10_1\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_11_0 => {
            return b"D3D_FEATURE_LEVEL_11_0\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_11_1 => {
            return b"D3D_FEATURE_LEVEL_11_1\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_12_0 => {
            return b"D3D_FEATURE_LEVEL_12_0\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_12_1 => {
            return b"D3D_FEATURE_LEVEL_12_1\0" as *const u8 as *const ::core::ffi::c_char;
        }
        D3D_FEATURE_LEVEL_12_2 => {
            return b"D3D_FEATURE_LEVEL_12_2\0" as *const u8 as *const ::core::ffi::c_char;
        }
        _ => {
            WINE_FIXME!("Unrecognized D3D_FEATURE_LEVEL %#x.\n", feature_level as ::core::ffi::c_uint);
            return b"unrecognized\0" as *const u8 as *const ::core::ffi::c_char;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn debug_dxgi_format(format: DXGI_FORMAT) -> *const ::core::ffi::c_char {
    match format {
        DXGI_FORMAT_UNKNOWN => return b"DXGI_FORMAT_UNKNOWN\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32A32_TYPELESS => return b"DXGI_FORMAT_R32G32B32A32_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32A32_FLOAT => return b"DXGI_FORMAT_R32G32B32A32_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32A32_UINT => return b"DXGI_FORMAT_R32G32B32A32_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32A32_SINT => return b"DXGI_FORMAT_R32G32B32A32_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32_TYPELESS => return b"DXGI_FORMAT_R32G32B32_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32_FLOAT => return b"DXGI_FORMAT_R32G32B32_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32_UINT => return b"DXGI_FORMAT_R32G32B32_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32B32_SINT => return b"DXGI_FORMAT_R32G32B32_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => return b"DXGI_FORMAT_R16G16B16A16_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16B16A16_FLOAT => return b"DXGI_FORMAT_R16G16B16A16_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16B16A16_UNORM => return b"DXGI_FORMAT_R16G16B16A16_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16B16A16_UINT => return b"DXGI_FORMAT_R16G16B16A16_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16B16A16_SNORM => return b"DXGI_FORMAT_R16G16B16A16_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16B16A16_SINT => return b"DXGI_FORMAT_R16G16B16A16_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32_TYPELESS => return b"DXGI_FORMAT_R32G32_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32_FLOAT => return b"DXGI_FORMAT_R32G32_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32_UINT => return b"DXGI_FORMAT_R32G32_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G32_SINT => return b"DXGI_FORMAT_R32G32_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32G8X24_TYPELESS => return b"DXGI_FORMAT_R32G8X24_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_D32_FLOAT_S8X24_UINT => return b"DXGI_FORMAT_D32_FLOAT_S8X24_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS => return b"DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_X32_TYPELESS_G8X24_UINT => return b"DXGI_FORMAT_X32_TYPELESS_G8X24_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => return b"DXGI_FORMAT_R10G10B10A2_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R10G10B10A2_UNORM => return b"DXGI_FORMAT_R10G10B10A2_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R10G10B10A2_UINT => return b"DXGI_FORMAT_R10G10B10A2_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R11G11B10_FLOAT => return b"DXGI_FORMAT_R11G11B10_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => return b"DXGI_FORMAT_R8G8B8A8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8B8A8_UNORM => return b"DXGI_FORMAT_R8G8B8A8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => return b"DXGI_FORMAT_R8G8B8A8_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8B8A8_UINT => return b"DXGI_FORMAT_R8G8B8A8_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8B8A8_SNORM => return b"DXGI_FORMAT_R8G8B8A8_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8B8A8_SINT => return b"DXGI_FORMAT_R8G8B8A8_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16_TYPELESS => return b"DXGI_FORMAT_R16G16_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16_FLOAT => return b"DXGI_FORMAT_R16G16_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16_UNORM => return b"DXGI_FORMAT_R16G16_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16_UINT => return b"DXGI_FORMAT_R16G16_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16_SNORM => return b"DXGI_FORMAT_R16G16_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16G16_SINT => return b"DXGI_FORMAT_R16G16_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32_TYPELESS => return b"DXGI_FORMAT_R32_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_D32_FLOAT => return b"DXGI_FORMAT_D32_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32_FLOAT => return b"DXGI_FORMAT_R32_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32_UINT => return b"DXGI_FORMAT_R32_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R32_SINT => return b"DXGI_FORMAT_R32_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R24G8_TYPELESS => return b"DXGI_FORMAT_R24G8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_D24_UNORM_S8_UINT => return b"DXGI_FORMAT_D24_UNORM_S8_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R24_UNORM_X8_TYPELESS => return b"DXGI_FORMAT_R24_UNORM_X8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_X24_TYPELESS_G8_UINT => return b"DXGI_FORMAT_X24_TYPELESS_G8_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8_TYPELESS => return b"DXGI_FORMAT_R8G8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8_UNORM => return b"DXGI_FORMAT_R8G8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8_UINT => return b"DXGI_FORMAT_R8G8_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8_SNORM => return b"DXGI_FORMAT_R8G8_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8_SINT => return b"DXGI_FORMAT_R8G8_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16_TYPELESS => return b"DXGI_FORMAT_R16_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16_FLOAT => return b"DXGI_FORMAT_R16_FLOAT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_D16_UNORM => return b"DXGI_FORMAT_D16_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16_UNORM => return b"DXGI_FORMAT_R16_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16_UINT => return b"DXGI_FORMAT_R16_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16_SNORM => return b"DXGI_FORMAT_R16_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R16_SINT => return b"DXGI_FORMAT_R16_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8_TYPELESS => return b"DXGI_FORMAT_R8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8_UNORM => return b"DXGI_FORMAT_R8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8_UINT => return b"DXGI_FORMAT_R8_UINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8_SNORM => return b"DXGI_FORMAT_R8_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8_SINT => return b"DXGI_FORMAT_R8_SINT\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_A8_UNORM => return b"DXGI_FORMAT_A8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R1_UNORM => return b"DXGI_FORMAT_R1_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R9G9B9E5_SHAREDEXP => return b"DXGI_FORMAT_R9G9B9E5_SHAREDEXP\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R8G8_B8G8_UNORM => return b"DXGI_FORMAT_R8G8_B8G8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_G8R8_G8B8_UNORM => return b"DXGI_FORMAT_G8R8_G8B8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC1_TYPELESS => return b"DXGI_FORMAT_BC1_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC1_UNORM => return b"DXGI_FORMAT_BC1_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC1_UNORM_SRGB => return b"DXGI_FORMAT_BC1_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC2_TYPELESS => return b"DXGI_FORMAT_BC2_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC2_UNORM => return b"DXGI_FORMAT_BC2_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC2_UNORM_SRGB => return b"DXGI_FORMAT_BC2_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC3_TYPELESS => return b"DXGI_FORMAT_BC3_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC3_UNORM => return b"DXGI_FORMAT_BC3_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC3_UNORM_SRGB => return b"DXGI_FORMAT_BC3_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC4_TYPELESS => return b"DXGI_FORMAT_BC4_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC4_UNORM => return b"DXGI_FORMAT_BC4_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC4_SNORM => return b"DXGI_FORMAT_BC4_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC5_TYPELESS => return b"DXGI_FORMAT_BC5_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC5_UNORM => return b"DXGI_FORMAT_BC5_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC5_SNORM => return b"DXGI_FORMAT_BC5_SNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B5G6R5_UNORM => return b"DXGI_FORMAT_B5G6R5_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B5G5R5A1_UNORM => return b"DXGI_FORMAT_B5G5R5A1_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B8G8R8A8_UNORM => return b"DXGI_FORMAT_B8G8R8A8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B8G8R8X8_UNORM => return b"DXGI_FORMAT_B8G8R8X8_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM => return b"DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => return b"DXGI_FORMAT_B8G8R8A8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => return b"DXGI_FORMAT_B8G8R8A8_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B8G8R8X8_TYPELESS => return b"DXGI_FORMAT_B8G8R8X8_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B8G8R8X8_UNORM_SRGB => return b"DXGI_FORMAT_B8G8R8X8_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC6H_TYPELESS => return b"DXGI_FORMAT_BC6H_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC6H_UF16 => return b"DXGI_FORMAT_BC6H_UF16\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC6H_SF16 => return b"DXGI_FORMAT_BC6H_SF16\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC7_TYPELESS => return b"DXGI_FORMAT_BC7_TYPELESS\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC7_UNORM => return b"DXGI_FORMAT_BC7_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_BC7_UNORM_SRGB => return b"DXGI_FORMAT_BC7_UNORM_SRGB\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_NV12 => return b"DXGI_FORMAT_NV12\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_YUY2 => return b"DXGI_FORMAT_YUY2\0".as_ptr() as *const ::core::ffi::c_char,
        DXGI_FORMAT_B4G4R4A4_UNORM => return b"DXGI_FORMAT_B4G4R4A4_UNORM\0".as_ptr() as *const ::core::ffi::c_char,
        _ => {
            WINE_FIXME!("Unrecognized DXGI_FORMAT %#x.\n", format as ::core::ffi::c_uint);
            return b"unrecognized\0".as_ptr() as *const ::core::ffi::c_char;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_format_from_wined3dformat(format: wined3d_format_id) -> DXGI_FORMAT {
    match format {
        WINED3DFMT_UNKNOWN => return DXGI_FORMAT_UNKNOWN,
        WINED3DFMT_R32G32B32A32_TYPELESS => return DXGI_FORMAT_R32G32B32A32_TYPELESS,
        WINED3DFMT_R32G32B32A32_FLOAT => return DXGI_FORMAT_R32G32B32A32_FLOAT,
        WINED3DFMT_R32G32B32A32_UINT => return DXGI_FORMAT_R32G32B32A32_UINT,
        WINED3DFMT_R32G32B32A32_SINT => return DXGI_FORMAT_R32G32B32A32_SINT,
        WINED3DFMT_R32G32B32_TYPELESS => return DXGI_FORMAT_R32G32B32_TYPELESS,
        WINED3DFMT_R32G32B32_FLOAT => return DXGI_FORMAT_R32G32B32_FLOAT,
        WINED3DFMT_R32G32B32_UINT => return DXGI_FORMAT_R32G32B32_UINT,
        WINED3DFMT_R32G32B32_SINT => return DXGI_FORMAT_R32G32B32_SINT,
        WINED3DFMT_R16G16B16A16_TYPELESS => return DXGI_FORMAT_R16G16B16A16_TYPELESS,
        WINED3DFMT_R16G16B16A16_FLOAT => return DXGI_FORMAT_R16G16B16A16_FLOAT,
        WINED3DFMT_R16G16B16A16_UNORM => return DXGI_FORMAT_R16G16B16A16_UNORM,
        WINED3DFMT_R16G16B16A16_UINT => return DXGI_FORMAT_R16G16B16A16_UINT,
        WINED3DFMT_R16G16B16A16_SNORM => return DXGI_FORMAT_R16G16B16A16_SNORM,
        WINED3DFMT_R16G16B16A16_SINT => return DXGI_FORMAT_R16G16B16A16_SINT,
        WINED3DFMT_R32G32_TYPELESS => return DXGI_FORMAT_R32G32_TYPELESS,
        WINED3DFMT_R32G32_FLOAT => return DXGI_FORMAT_R32G32_FLOAT,
        WINED3DFMT_R32G32_UINT => return DXGI_FORMAT_R32G32_UINT,
        WINED3DFMT_R32G32_SINT => return DXGI_FORMAT_R32G32_SINT,
        WINED3DFMT_R32G8X24_TYPELESS => return DXGI_FORMAT_R32G8X24_TYPELESS,
        WINED3DFMT_D32_FLOAT_S8X24_UINT => return DXGI_FORMAT_D32_FLOAT_S8X24_UINT,
        WINED3DFMT_R32_FLOAT_X8X24_TYPELESS => return DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS,
        WINED3DFMT_X32_TYPELESS_G8X24_UINT => return DXGI_FORMAT_X32_TYPELESS_G8X24_UINT,
        WINED3DFMT_R10G10B10A2_TYPELESS => return DXGI_FORMAT_R10G10B10A2_TYPELESS,
        WINED3DFMT_R10G10B10A2_UNORM => return DXGI_FORMAT_R10G10B10A2_UNORM,
        WINED3DFMT_R10G10B10A2_UINT => return DXGI_FORMAT_R10G10B10A2_UINT,
        WINED3DFMT_R11G11B10_FLOAT => return DXGI_FORMAT_R11G11B10_FLOAT,
        WINED3DFMT_R8G8B8A8_TYPELESS => return DXGI_FORMAT_R8G8B8A8_TYPELESS,
        WINED3DFMT_R8G8B8A8_UNORM => return DXGI_FORMAT_R8G8B8A8_UNORM,
        WINED3DFMT_R8G8B8A8_UNORM_SRGB => return DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
        WINED3DFMT_R8G8B8A8_UINT => return DXGI_FORMAT_R8G8B8A8_UINT,
        WINED3DFMT_R8G8B8A8_SNORM => return DXGI_FORMAT_R8G8B8A8_SNORM,
        WINED3DFMT_R8G8B8A8_SINT => return DXGI_FORMAT_R8G8B8A8_SINT,
        WINED3DFMT_R16G16_TYPELESS => return DXGI_FORMAT_R16G16_TYPELESS,
        WINED3DFMT_R16G16_FLOAT => return DXGI_FORMAT_R16G16_FLOAT,
        WINED3DFMT_R16G16_UNORM => return DXGI_FORMAT_R16G16_UNORM,
        WINED3DFMT_R16G16_UINT => return DXGI_FORMAT_R16G16_UINT,
        WINED3DFMT_R16G16_SNORM => return DXGI_FORMAT_R16G16_SNORM,
        WINED3DFMT_R16G16_SINT => return DXGI_FORMAT_R16G16_SINT,
        WINED3DFMT_R32_TYPELESS => return DXGI_FORMAT_R32_TYPELESS,
        WINED3DFMT_D32_FLOAT => return DXGI_FORMAT_D32_FLOAT,
        WINED3DFMT_R32_FLOAT => return DXGI_FORMAT_R32_FLOAT,
        WINED3DFMT_R32_UINT => return DXGI_FORMAT_R32_UINT,
        WINED3DFMT_R32_SINT => return DXGI_FORMAT_R32_SINT,
        WINED3DFMT_R24G8_TYPELESS => return DXGI_FORMAT_R24G8_TYPELESS,
        WINED3DFMT_D24_UNORM_S8_UINT => return DXGI_FORMAT_D24_UNORM_S8_UINT,
        WINED3DFMT_R24_UNORM_X8_TYPELESS => return DXGI_FORMAT_R24_UNORM_X8_TYPELESS,
        WINED3DFMT_X24_TYPELESS_G8_UINT => return DXGI_FORMAT_X24_TYPELESS_G8_UINT,
        WINED3DFMT_R8G8_TYPELESS => return DXGI_FORMAT_R8G8_TYPELESS,
        WINED3DFMT_R8G8_UNORM => return DXGI_FORMAT_R8G8_UNORM,
        WINED3DFMT_R8G8_UINT => return DXGI_FORMAT_R8G8_UINT,
        WINED3DFMT_R8G8_SNORM => return DXGI_FORMAT_R8G8_SNORM,
        WINED3DFMT_R8G8_SINT => return DXGI_FORMAT_R8G8_SINT,
        WINED3DFMT_R16_TYPELESS => return DXGI_FORMAT_R16_TYPELESS,
        WINED3DFMT_R16_FLOAT => return DXGI_FORMAT_R16_FLOAT,
        WINED3DFMT_D16_UNORM => return DXGI_FORMAT_D16_UNORM,
        WINED3DFMT_R16_UNORM => return DXGI_FORMAT_R16_UNORM,
        WINED3DFMT_R16_UINT => return DXGI_FORMAT_R16_UINT,
        WINED3DFMT_R16_SNORM => return DXGI_FORMAT_R16_SNORM,
        WINED3DFMT_R16_SINT => return DXGI_FORMAT_R16_SINT,
        WINED3DFMT_R8_TYPELESS => return DXGI_FORMAT_R8_TYPELESS,
        WINED3DFMT_R8_UNORM => return DXGI_FORMAT_R8_UNORM,
        WINED3DFMT_R8_UINT => return DXGI_FORMAT_R8_UINT,
        WINED3DFMT_R8_SNORM => return DXGI_FORMAT_R8_SNORM,
        WINED3DFMT_R8_SINT => return DXGI_FORMAT_R8_SINT,
        WINED3DFMT_A8_UNORM => return DXGI_FORMAT_A8_UNORM,
        WINED3DFMT_R1_UNORM => return DXGI_FORMAT_R1_UNORM,
        WINED3DFMT_R9G9B9E5_SHAREDEXP => return DXGI_FORMAT_R9G9B9E5_SHAREDEXP,
        WINED3DFMT_R8G8_B8G8_UNORM => return DXGI_FORMAT_R8G8_B8G8_UNORM,
        WINED3DFMT_G8R8_G8B8_UNORM => return DXGI_FORMAT_G8R8_G8B8_UNORM,
        WINED3DFMT_BC1_TYPELESS => return DXGI_FORMAT_BC1_TYPELESS,
        WINED3DFMT_BC1_UNORM => return DXGI_FORMAT_BC1_UNORM,
        WINED3DFMT_BC1_UNORM_SRGB => return DXGI_FORMAT_BC1_UNORM_SRGB,
        WINED3DFMT_BC2_TYPELESS => return DXGI_FORMAT_BC2_TYPELESS,
        WINED3DFMT_BC2_UNORM => return DXGI_FORMAT_BC2_UNORM,
        WINED3DFMT_BC2_UNORM_SRGB => return DXGI_FORMAT_BC2_UNORM_SRGB,
        WINED3DFMT_BC3_TYPELESS => return DXGI_FORMAT_BC3_TYPELESS,
        WINED3DFMT_BC3_UNORM => return DXGI_FORMAT_BC3_UNORM,
        WINED3DFMT_BC3_UNORM_SRGB => return DXGI_FORMAT_BC3_UNORM_SRGB,
        WINED3DFMT_BC4_TYPELESS => return DXGI_FORMAT_BC4_TYPELESS,
        WINED3DFMT_BC4_UNORM => return DXGI_FORMAT_BC4_UNORM,
        WINED3DFMT_BC4_SNORM => return DXGI_FORMAT_BC4_SNORM,
        WINED3DFMT_BC5_TYPELESS => return DXGI_FORMAT_BC5_TYPELESS,
        WINED3DFMT_BC5_UNORM => return DXGI_FORMAT_BC5_UNORM,
        WINED3DFMT_BC5_SNORM => return DXGI_FORMAT_BC5_SNORM,
        WINED3DFMT_B5G6R5_UNORM => return DXGI_FORMAT_B5G6R5_UNORM,
        WINED3DFMT_B5G5R5A1_UNORM => return DXGI_FORMAT_B5G5R5A1_UNORM,
        WINED3DFMT_B8G8R8A8_UNORM => return DXGI_FORMAT_B8G8R8A8_UNORM,
        WINED3DFMT_B8G8R8X8_UNORM => return DXGI_FORMAT_B8G8R8X8_UNORM,
        WINED3DFMT_R10G10B10_XR_BIAS_A2_UNORM => return DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM,
        WINED3DFMT_B8G8R8A8_TYPELESS => return DXGI_FORMAT_B8G8R8A8_TYPELESS,
        WINED3DFMT_B8G8R8A8_UNORM_SRGB => return DXGI_FORMAT_B8G8R8A8_UNORM_SRGB,
        WINED3DFMT_B8G8R8X8_TYPELESS => return DXGI_FORMAT_B8G8R8X8_TYPELESS,
        WINED3DFMT_B8G8R8X8_UNORM_SRGB => return DXGI_FORMAT_B8G8R8X8_UNORM_SRGB,
        WINED3DFMT_BC6H_TYPELESS => return DXGI_FORMAT_BC6H_TYPELESS,
        WINED3DFMT_BC6H_UF16 => return DXGI_FORMAT_BC6H_UF16,
        WINED3DFMT_BC6H_SF16 => return DXGI_FORMAT_BC6H_SF16,
        WINED3DFMT_BC7_TYPELESS => return DXGI_FORMAT_BC7_TYPELESS,
        WINED3DFMT_BC7_UNORM => return DXGI_FORMAT_BC7_UNORM,
        WINED3DFMT_BC7_UNORM_SRGB => return DXGI_FORMAT_BC7_UNORM_SRGB,
        WINED3DFMT_NV12_PLANAR => return DXGI_FORMAT_NV12,
        WINED3DFMT_YUY2 => return DXGI_FORMAT_YUY2,
        WINED3DFMT_B4G4R4A4_UNORM => return DXGI_FORMAT_B4G4R4A4_UNORM,
        _ => {
            WINE_FIXME!("Unhandled wined3d format %#x.\n", format as ::core::ffi::c_uint);
            return DXGI_FORMAT_UNKNOWN;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3dformat_from_dxgi_format(format: DXGI_FORMAT) -> wined3d_format_id {
    match format as ::core::ffi::c_uint {
        DXGI_FORMAT_UNKNOWN => return WINED3DFMT_UNKNOWN,
        DXGI_FORMAT_R32G32B32A32_TYPELESS => return WINED3DFMT_R32G32B32A32_TYPELESS,
        DXGI_FORMAT_R32G32B32A32_FLOAT => return WINED3DFMT_R32G32B32A32_FLOAT,
        DXGI_FORMAT_R32G32B32A32_UINT => return WINED3DFMT_R32G32B32A32_UINT,
        DXGI_FORMAT_R32G32B32A32_SINT => return WINED3DFMT_R32G32B32A32_SINT,
        DXGI_FORMAT_R32G32B32_TYPELESS => return WINED3DFMT_R32G32B32_TYPELESS,
        DXGI_FORMAT_R32G32B32_FLOAT => return WINED3DFMT_R32G32B32_FLOAT,
        DXGI_FORMAT_R32G32B32_UINT => return WINED3DFMT_R32G32B32_UINT,
        DXGI_FORMAT_R32G32B32_SINT => return WINED3DFMT_R32G32B32_SINT,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => return WINED3DFMT_R16G16B16A16_TYPELESS,
        DXGI_FORMAT_R16G16B16A16_FLOAT => return WINED3DFMT_R16G16B16A16_FLOAT,
        DXGI_FORMAT_R16G16B16A16_UNORM => return WINED3DFMT_R16G16B16A16_UNORM,
        DXGI_FORMAT_R16G16B16A16_UINT => return WINED3DFMT_R16G16B16A16_UINT,
        DXGI_FORMAT_R16G16B16A16_SNORM => return WINED3DFMT_R16G16B16A16_SNORM,
        DXGI_FORMAT_R16G16B16A16_SINT => return WINED3DFMT_R16G16B16A16_SINT,
        DXGI_FORMAT_R32G32_TYPELESS => return WINED3DFMT_R32G32_TYPELESS,
        DXGI_FORMAT_R32G32_FLOAT => return WINED3DFMT_R32G32_FLOAT,
        DXGI_FORMAT_R32G32_UINT => return WINED3DFMT_R32G32_UINT,
        DXGI_FORMAT_R32G32_SINT => return WINED3DFMT_R32G32_SINT,
        DXGI_FORMAT_R32G8X24_TYPELESS => return WINED3DFMT_R32G8X24_TYPELESS,
        DXGI_FORMAT_D32_FLOAT_S8X24_UINT => return WINED3DFMT_D32_FLOAT_S8X24_UINT,
        DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS => return WINED3DFMT_R32_FLOAT_X8X24_TYPELESS,
        DXGI_FORMAT_X32_TYPELESS_G8X24_UINT => return WINED3DFMT_X32_TYPELESS_G8X24_UINT,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => return WINED3DFMT_R10G10B10A2_TYPELESS,
        DXGI_FORMAT_R10G10B10A2_UNORM => return WINED3DFMT_R10G10B10A2_UNORM,
        DXGI_FORMAT_R10G10B10A2_UINT => return WINED3DFMT_R10G10B10A2_UINT,
        DXGI_FORMAT_R11G11B10_FLOAT => return WINED3DFMT_R11G11B10_FLOAT,
        DXGI_FORMAT_R8G8B8A8_TYPELESS => return WINED3DFMT_R8G8B8A8_TYPELESS,
        DXGI_FORMAT_R8G8B8A8_UNORM => return WINED3DFMT_R8G8B8A8_UNORM,
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => return WINED3DFMT_R8G8B8A8_UNORM_SRGB,
        DXGI_FORMAT_R8G8B8A8_UINT => return WINED3DFMT_R8G8B8A8_UINT,
        DXGI_FORMAT_R8G8B8A8_SNORM => return WINED3DFMT_R8G8B8A8_SNORM,
        DXGI_FORMAT_R8G8B8A8_SINT => return WINED3DFMT_R8G8B8A8_SINT,
        DXGI_FORMAT_R16G16_TYPELESS => return WINED3DFMT_R16G16_TYPELESS,
        DXGI_FORMAT_R16G16_FLOAT => return WINED3DFMT_R16G16_FLOAT,
        DXGI_FORMAT_R16G16_UNORM => return WINED3DFMT_R16G16_UNORM,
        DXGI_FORMAT_R16G16_UINT => return WINED3DFMT_R16G16_UINT,
        DXGI_FORMAT_R16G16_SNORM => return WINED3DFMT_R16G16_SNORM,
        DXGI_FORMAT_R16G16_SINT => return WINED3DFMT_R16G16_SINT,
        DXGI_FORMAT_R32_TYPELESS => return WINED3DFMT_R32_TYPELESS,
        DXGI_FORMAT_D32_FLOAT => return WINED3DFMT_D32_FLOAT,
        DXGI_FORMAT_R32_FLOAT => return WINED3DFMT_R32_FLOAT,
        DXGI_FORMAT_R32_UINT => return WINED3DFMT_R32_UINT,
        DXGI_FORMAT_R32_SINT => return WINED3DFMT_R32_SINT,
        DXGI_FORMAT_R24G8_TYPELESS => return WINED3DFMT_R24G8_TYPELESS,
        DXGI_FORMAT_D24_UNORM_S8_UINT => return WINED3DFMT_D24_UNORM_S8_UINT,
        DXGI_FORMAT_R24_UNORM_X8_TYPELESS => return WINED3DFMT_R24_UNORM_X8_TYPELESS,
        DXGI_FORMAT_X24_TYPELESS_G8_UINT => return WINED3DFMT_X24_TYPELESS_G8_UINT,
        DXGI_FORMAT_R8G8_TYPELESS => return WINED3DFMT_R8G8_TYPELESS,
        DXGI_FORMAT_R8G8_UNORM => return WINED3DFMT_R8G8_UNORM,
        DXGI_FORMAT_R8G8_UINT => return WINED3DFMT_R8G8_UINT,
        DXGI_FORMAT_R8G8_SNORM => return WINED3DFMT_R8G8_SNORM,
        DXGI_FORMAT_R8G8_SINT => return WINED3DFMT_R8G8_SINT,
        DXGI_FORMAT_R16_TYPELESS => return WINED3DFMT_R16_TYPELESS,
        DXGI_FORMAT_R16_FLOAT => return WINED3DFMT_R16_FLOAT,
        DXGI_FORMAT_D16_UNORM => return WINED3DFMT_D16_UNORM,
        DXGI_FORMAT_R16_UNORM => return WINED3DFMT_R16_UNORM,
        DXGI_FORMAT_R16_UINT => return WINED3DFMT_R16_UINT,
        DXGI_FORMAT_R16_SNORM => return WINED3DFMT_R16_SNORM,
        DXGI_FORMAT_R16_SINT => return WINED3DFMT_R16_SINT,
        DXGI_FORMAT_R8_TYPELESS => return WINED3DFMT_R8_TYPELESS,
        DXGI_FORMAT_R8_UNORM => return WINED3DFMT_R8_UNORM,
        DXGI_FORMAT_R8_UINT => return WINED3DFMT_R8_UINT,
        DXGI_FORMAT_R8_SNORM => return WINED3DFMT_R8_SNORM,
        DXGI_FORMAT_R8_SINT => return WINED3DFMT_R8_SINT,
        DXGI_FORMAT_A8_UNORM => return WINED3DFMT_A8_UNORM,
        DXGI_FORMAT_R1_UNORM => return WINED3DFMT_R1_UNORM,
        DXGI_FORMAT_R9G9B9E5_SHAREDEXP => return WINED3DFMT_R9G9B9E5_SHAREDEXP,
        DXGI_FORMAT_R8G8_B8G8_UNORM => return WINED3DFMT_R8G8_B8G8_UNORM,
        DXGI_FORMAT_G8R8_G8B8_UNORM => return WINED3DFMT_G8R8_G8B8_UNORM,
        DXGI_FORMAT_BC1_TYPELESS => return WINED3DFMT_BC1_TYPELESS,
        DXGI_FORMAT_BC1_UNORM => return WINED3DFMT_BC1_UNORM,
        DXGI_FORMAT_BC1_UNORM_SRGB => return WINED3DFMT_BC1_UNORM_SRGB,
        DXGI_FORMAT_BC2_TYPELESS => return WINED3DFMT_BC2_TYPELESS,
        DXGI_FORMAT_BC2_UNORM => return WINED3DFMT_BC2_UNORM,
        DXGI_FORMAT_BC2_UNORM_SRGB => return WINED3DFMT_BC2_UNORM_SRGB,
        DXGI_FORMAT_BC3_TYPELESS => return WINED3DFMT_BC3_TYPELESS,
        DXGI_FORMAT_BC3_UNORM => return WINED3DFMT_BC3_UNORM,
        DXGI_FORMAT_BC3_UNORM_SRGB => return WINED3DFMT_BC3_UNORM_SRGB,
        DXGI_FORMAT_BC4_TYPELESS => return WINED3DFMT_BC4_TYPELESS,
        DXGI_FORMAT_BC4_UNORM => return WINED3DFMT_BC4_UNORM,
        DXGI_FORMAT_BC4_SNORM => return WINED3DFMT_BC4_SNORM,
        DXGI_FORMAT_BC5_TYPELESS => return WINED3DFMT_BC5_TYPELESS,
        DXGI_FORMAT_BC5_UNORM => return WINED3DFMT_BC5_UNORM,
        DXGI_FORMAT_BC5_SNORM => return WINED3DFMT_BC5_SNORM,
        DXGI_FORMAT_B5G6R5_UNORM => return WINED3DFMT_B5G6R5_UNORM,
        DXGI_FORMAT_B5G5R5A1_UNORM => return WINED3DFMT_B5G5R5A1_UNORM,
        DXGI_FORMAT_B8G8R8A8_UNORM => return WINED3DFMT_B8G8R8A8_UNORM,
        DXGI_FORMAT_B8G8R8X8_UNORM => return WINED3DFMT_B8G8R8X8_UNORM,
        DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM => return WINED3DFMT_R10G10B10_XR_BIAS_A2_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => return WINED3DFMT_B8G8R8A8_TYPELESS,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => return WINED3DFMT_B8G8R8A8_UNORM_SRGB,
        DXGI_FORMAT_B8G8R8X8_TYPELESS => return WINED3DFMT_B8G8R8X8_TYPELESS,
        DXGI_FORMAT_B8G8R8X8_UNORM_SRGB => return WINED3DFMT_B8G8R8X8_UNORM_SRGB,
        DXGI_FORMAT_BC6H_TYPELESS => return WINED3DFMT_BC6H_TYPELESS,
        DXGI_FORMAT_BC6H_UF16 => return WINED3DFMT_BC6H_UF16,
        DXGI_FORMAT_BC6H_SF16 => return WINED3DFMT_BC6H_SF16,
        DXGI_FORMAT_BC7_TYPELESS => return WINED3DFMT_BC7_TYPELESS,
        DXGI_FORMAT_BC7_UNORM => return WINED3DFMT_BC7_UNORM,
        DXGI_FORMAT_BC7_UNORM_SRGB => return WINED3DFMT_BC7_UNORM_SRGB,
        DXGI_FORMAT_NV12 => return WINED3DFMT_NV12_PLANAR,
        DXGI_FORMAT_YUY2 => return WINED3DFMT_YUY2,
        DXGI_FORMAT_B4G4R4A4_UNORM => return WINED3DFMT_B4G4R4A4_UNORM,
        _ => {
            WINE_FIXME!("Unhandled DXGI_FORMAT %#x.\n", format as ::core::ffi::c_uint);
            return WINED3DFMT_UNKNOWN;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn debug_dxgi_mode(desc: *const DXGI_MODE_DESC) -> *const core::ffi::c_char {
    if desc.is_null() {
        return b"(null)\0".as_ptr() as *const core::ffi::c_char;
    }

    return wine_dbg_sprintf(
        b"resolution %ux%u, refresh rate %u / %u, format %s, scanline ordering %#x, scaling %#x\0".as_ptr() as *const core::ffi::c_char,
        (*desc).Width,
        (*desc).Height,
        (*desc).RefreshRate.Numerator,
        (*desc).RefreshRate.Denominator,
        debug_dxgi_format((*desc).Format),
        (*desc).ScanlineOrdering as core::ffi::c_uint,
        (*desc).Scaling as core::ffi::c_uint,
    );
}
#[no_mangle]
pub unsafe extern "C" fn debug_dxgi_mode1(desc: *const DXGI_MODE_DESC1) -> *const ::core::ffi::c_char {
    if desc.is_null() {
        return b"(null)\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return wine_dbg_sprintf(
        b"resolution %ux%u, refresh rate %u / %u, format %s, scanline ordering %#x, scaling %#x, stereo %#x\0"
            as *const u8 as *const ::core::ffi::c_char,
        (*desc).Width,
        (*desc).Height,
        (*desc).RefreshRate.Numerator,
        (*desc).RefreshRate.Denominator,
        debug_dxgi_format((*desc).Format),
        (*desc).ScanlineOrdering as ::core::ffi::c_uint,
        (*desc).Scaling as ::core::ffi::c_uint,
        (*desc).Stereo,
    );
}
#[no_mangle]
pub unsafe extern "C" fn dump_feature_levels(
    feature_levels: *const D3D_FEATURE_LEVEL,
    level_count: core::ffi::c_uint,
) {
    let mut i: core::ffi::c_uint;

    if feature_levels.is_null() || level_count == 0 {
        return;
    }

    i = 0;
    while i < level_count {
        TRACE!(
            "    [%u] = %s.\n",
            i,
            debug_feature_level(*feature_levels.offset(i as isize))
        );
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn dxgi_rational_to_uint(rational: *const DXGI_RATIONAL) -> u32 {
    if (*rational).Denominator != 0 {
        return (*rational).Numerator / (*rational).Denominator;
    } else {
        return (*rational).Numerator;
    }
}

unsafe extern "C" fn wined3d_scanline_ordering_from_dxgi(scanline_order: DXGI_MODE_SCANLINE_ORDER) -> wined3d_scanline_ordering {
    match scanline_order {
        DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED => {
            return WINED3D_SCANLINE_ORDERING_UNKNOWN;
        }
        DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE => {
            return WINED3D_SCANLINE_ORDERING_PROGRESSIVE;
        }
        _ => {
            FIXME!("Unhandled scanline ordering %#x.\n", scanline_order);
            return WINED3D_SCANLINE_ORDERING_UNKNOWN;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_sample_desc_from_wined3d(
    desc: *mut DXGI_SAMPLE_DESC,
    wined3d_type: wined3d_multisample_type,
    wined3d_quality: ::core::ffi::c_uint,
) {
    (*desc).Count = (if wined3d_type as ::core::ffi::c_uint
        == WINED3D_MULTISAMPLE_NONE as ::core::ffi::c_uint
    {
        1 as ::core::ffi::c_uint
    } else {
        wined3d_type as ::core::ffi::c_uint
    }) as UINT;
    (*desc).Quality = wined3d_quality as UINT;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_sample_desc_from_dxgi(
    wined3d_type: *mut wined3d_multisample_type,
    wined3d_quality: *mut ::core::ffi::c_uint,
    dxgi_desc: *const DXGI_SAMPLE_DESC,
) {
    if (*dxgi_desc).Count > 1 {
        *wined3d_type = (*dxgi_desc).Count as wined3d_multisample_type;
        *wined3d_quality = (*dxgi_desc).Quality as ::core::ffi::c_uint;
    } else {
        *wined3d_type = WINED3D_MULTISAMPLE_NONE as wined3d_multisample_type;
        *wined3d_quality = 0 as ::core::ffi::c_uint;
    }
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_display_mode_from_dxgi(
    wined3d_mode: *mut wined3d_display_mode,
    mode: *const DXGI_MODE_DESC,
) {
    (*wined3d_mode).width = (*mode).Width;
    (*wined3d_mode).height = (*mode).Height;
    (*wined3d_mode).refresh_rate = dxgi_rational_to_uint(core::ptr::addr_of!((*mode).RefreshRate)) as UINT;
    (*wined3d_mode).format_id = wined3dformat_from_dxgi_format((*mode).Format);
    (*wined3d_mode).scanline_ordering = wined3d_scanline_ordering_from_dxgi((*mode).ScanlineOrdering);
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_display_mode_from_dxgi1(
    mut wined3d_mode: *mut wined3d_display_mode,
    mut mode: *const DXGI_MODE_DESC1,
) {
    (*wined3d_mode).width = (*mode).Width;
    (*wined3d_mode).height = (*mode).Height;
    (*wined3d_mode).refresh_rate = dxgi_rational_to_uint(core::ptr::addr_of!((*mode).RefreshRate)) as UINT;
    (*wined3d_mode).format_id = wined3dformat_from_dxgi_format((*mode).Format);
    (*wined3d_mode).scanline_ordering = wined3d_scanline_ordering_from_dxgi((*mode).ScanlineOrdering);
    WINE_FIXME!("Ignoring stereo %#x.\n", (*mode).Stereo);
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_usage_from_wined3d_bind_flags(
    mut wined3d_bind_flags: ::core::ffi::c_uint,
) -> DXGI_USAGE {
    let mut dxgi_usage: DXGI_USAGE = 0 as DXGI_USAGE;

    if (wined3d_bind_flags & WINED3D_BIND_SHADER_RESOURCE as ::core::ffi::c_uint) != 0 {
        dxgi_usage |= DXGI_USAGE_SHADER_INPUT as DXGI_USAGE;
    }
    if (wined3d_bind_flags & WINED3D_BIND_RENDER_TARGET as ::core::ffi::c_uint) != 0 {
        dxgi_usage |= DXGI_USAGE_RENDER_TARGET_OUTPUT as DXGI_USAGE;
    }
    if (wined3d_bind_flags & WINED3D_BIND_UNORDERED_ACCESS as ::core::ffi::c_uint) != 0 {
        dxgi_usage |= DXGI_USAGE_UNORDERED_ACCESS as DXGI_USAGE;
    }

    return dxgi_usage;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_bind_flags_from_dxgi_usage(
    mut dxgi_usage: DXGI_USAGE,
) -> ::core::ffi::c_uint {
    let mut wined3d_bind_flags: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    if dxgi_usage & DXGI_USAGE_SHADER_INPUT as DXGI_USAGE != 0 {
        wined3d_bind_flags |= WINED3D_BIND_SHADER_RESOURCE as ::core::ffi::c_uint;
    }
    if dxgi_usage & DXGI_USAGE_RENDER_TARGET_OUTPUT as DXGI_USAGE != 0 {
        wined3d_bind_flags |= WINED3D_BIND_RENDER_TARGET as ::core::ffi::c_uint;
    }
    if dxgi_usage & DXGI_USAGE_UNORDERED_ACCESS as DXGI_USAGE != 0 {
        wined3d_bind_flags |= WINED3D_BIND_UNORDERED_ACCESS as ::core::ffi::c_uint;
    }

    dxgi_usage &= !(DXGI_USAGE_SHADER_INPUT
        | DXGI_USAGE_RENDER_TARGET_OUTPUT
        | DXGI_USAGE_UNORDERED_ACCESS) as DXGI_USAGE;
    if dxgi_usage != 0 {
        FIXME!("Unhandled DXGI usage %#x.\n", dxgi_usage);
    }
    return wined3d_bind_flags;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_swapchain_flags_from_wined3d(mut wined3d_flags: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut flags: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    wined3d_flags &= !(DXGI_WINED3D_SWAPCHAIN_FLAGS as ::core::ffi::c_uint);
    if (wined3d_flags & (WINED3D_SWAPCHAIN_ALLOW_MODE_SWITCH as ::core::ffi::c_uint)) != 0 {
        wined3d_flags &= !(WINED3D_SWAPCHAIN_ALLOW_MODE_SWITCH as ::core::ffi::c_uint);
        flags |= DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH as ::core::ffi::c_uint;
    }
    if (wined3d_flags & (WINED3D_SWAPCHAIN_GDI_COMPATIBLE as ::core::ffi::c_uint)) != 0 {
        wined3d_flags &= !(WINED3D_SWAPCHAIN_GDI_COMPATIBLE as ::core::ffi::c_uint);
        flags |= DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE as ::core::ffi::c_uint;
    }
    if (wined3d_flags & (WINED3D_SWAPCHAIN_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_uint)) != 0 {
        wined3d_flags &= !(WINED3D_SWAPCHAIN_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_uint);
        flags |= DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_uint;
    }
    if wined3d_flags != 0 {
        WINE_FIXME!("Unhandled flags %#x.\n", wined3d_flags);
    }
    return flags;
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_swapchain_flags_from_dxgi(mut flags: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut wined3d_flags: ::core::ffi::c_uint = DXGI_WINED3D_SWAPCHAIN_FLAGS as ::core::ffi::c_uint;
    if flags & DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH as ::core::ffi::c_uint != 0 {
        flags &= !(DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH as ::core::ffi::c_uint);
        wined3d_flags |= WINED3D_SWAPCHAIN_ALLOW_MODE_SWITCH as ::core::ffi::c_uint;
    }
    if flags & DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE as ::core::ffi::c_uint != 0 {
        flags &= !(DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE as ::core::ffi::c_uint);
        wined3d_flags |= WINED3D_SWAPCHAIN_GDI_COMPATIBLE as ::core::ffi::c_uint;
    }
    if flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_uint != 0 {
        flags &= !(DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_uint);
        wined3d_flags |= WINED3D_SWAPCHAIN_FRAME_LATENCY_WAITABLE_OBJECT as ::core::ffi::c_uint;
    }
    if flags != 0 {
        WINE_FIXME!("Unhandled flags %#x.\n", flags);
    }
    return wined3d_flags;
}
#[no_mangle]
pub unsafe extern "C" fn wined3d_swapchain_desc_from_dxgi(
    wined3d_desc: *mut wined3d_swapchain_desc,
    dxgi_containing_output: *mut IDXGIOutput,
    window: HWND,
    dxgi_desc: *const DXGI_SWAP_CHAIN_DESC1,
    dxgi_fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
) -> HRESULT {
    let dxgi_output = unsafe_impl_from_IDXGIOutput(dxgi_containing_output);
    let mut allow_latency_waitable: bool = false;

    if (*dxgi_desc).Scaling as ::core::ffi::c_uint != DXGI_SCALING_STRETCH {
        FIXME!(
            b"Ignoring scaling %#x.\n\0".as_ptr() as PCHAR,
            (*dxgi_desc).Scaling as ::core::ffi::c_uint,
        );
    }
    if (*dxgi_desc).AlphaMode as ::core::ffi::c_uint != DXGI_ALPHA_MODE_UNSPECIFIED
        && (*dxgi_desc).AlphaMode as ::core::ffi::c_uint != DXGI_ALPHA_MODE_IGNORE
    {
        FIXME!(
            b"Ignoring alpha mode %#x.\n\0".as_ptr() as PCHAR,
            (*dxgi_desc).AlphaMode as ::core::ffi::c_uint,
        );
    }
    if !dxgi_fullscreen_desc.is_null() && (*dxgi_fullscreen_desc).ScanlineOrdering as ::core::ffi::c_uint != 0 {
        FIXME!(
            b"Unhandled scanline ordering %#x.\n\0".as_ptr() as PCHAR,
            (*dxgi_fullscreen_desc).ScanlineOrdering as ::core::ffi::c_uint,
        );
    }
    if !dxgi_fullscreen_desc.is_null() && (*dxgi_fullscreen_desc).Scaling as ::core::ffi::c_uint != 0 {
        FIXME!(
            b"Unhandled mode scaling %#x.\n\0".as_ptr() as PCHAR,
            (*dxgi_fullscreen_desc).Scaling as ::core::ffi::c_uint,
        );
    }

    match (*dxgi_desc).SwapEffect as ::core::ffi::c_uint {
        DXGI_SWAP_EFFECT_DISCARD => {
            (*wined3d_desc).swap_effect = WINED3D_SWAP_EFFECT_DISCARD;
        }
        DXGI_SWAP_EFFECT_SEQUENTIAL => {
            (*wined3d_desc).swap_effect = WINED3D_SWAP_EFFECT_SEQUENTIAL;
        }
        DXGI_SWAP_EFFECT_FLIP_DISCARD => {
            (*wined3d_desc).swap_effect = WINED3D_SWAP_EFFECT_FLIP_DISCARD;
            allow_latency_waitable = true;
        }
        DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL => {
            (*wined3d_desc).swap_effect = WINED3D_SWAP_EFFECT_FLIP_SEQUENTIAL;
            allow_latency_waitable = true;
        }
        _ => {
            WARN!(
                b"Invalid swap effect %#x.\n\0".as_ptr() as PCHAR,
                (*dxgi_desc).SwapEffect as ::core::ffi::c_uint,
            );
            return DXGI_ERROR_INVALID_CALL;
        }
    }

    if !allow_latency_waitable && (*dxgi_desc).Flags & DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT != 0 {
        WARN!(b"Invalid swap effect for frame latency waitable.\n\0".as_ptr() as PCHAR);
        return DXGI_ERROR_INVALID_CALL;
    }

    (*wined3d_desc).output = (*dxgi_output).wined3d_output as *mut wined3d_output;
    (*wined3d_desc).backbuffer_width = (*dxgi_desc).Width as ::core::ffi::c_uint;
    (*wined3d_desc).backbuffer_height = (*dxgi_desc).Height as ::core::ffi::c_uint;
    (*wined3d_desc).backbuffer_format = wined3dformat_from_dxgi_format((*dxgi_desc).Format);
    (*wined3d_desc).backbuffer_count = (*dxgi_desc).BufferCount as ::core::ffi::c_uint;
    (*wined3d_desc).backbuffer_bind_flags = wined3d_bind_flags_from_dxgi_usage((*dxgi_desc).BufferUsage);
    wined3d_sample_desc_from_dxgi(
        &raw mut (*wined3d_desc).multisample_type,
        &raw mut (*wined3d_desc).multisample_quality,
        &raw const (*dxgi_desc).SampleDesc,
    );
    (*wined3d_desc).device_window = window;
    (*wined3d_desc).windowed = if !dxgi_fullscreen_desc.is_null() {
        (*dxgi_fullscreen_desc).Windowed
    } else {
        (TRUE as i32)
    };
    (*wined3d_desc).enable_auto_depth_stencil = (FALSE as i32);
    (*wined3d_desc).auto_depth_stencil_format = 0;
    (*wined3d_desc).flags = wined3d_swapchain_flags_from_dxgi((*dxgi_desc).Flags as ::core::ffi::c_uint) as uint32_t;
    (*wined3d_desc).refresh_rate = if !dxgi_fullscreen_desc.is_null() {
        dxgi_rational_to_uint(&raw const (*dxgi_fullscreen_desc).RefreshRate)
    } else {
        0
    };
    (*wined3d_desc).auto_restore_display_mode = (TRUE as i32);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_get_private_data(
    store: *mut wined3d_private_store,
    guid: REFGUID,
    data_size: *mut UINT,
    data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut stored_data: *const wined3d_private_data = core::ptr::null();
    let mut size_in: DWORD = 0;
    let mut hr: HRESULT = 0;

    if data_size.is_null() {
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    'done: {
        stored_data = wined3d_private_store_get_private_data(store, guid);
        if stored_data.is_null() {
            hr = DXGI_ERROR_NOT_FOUND;
            *data_size = 0 as UINT;
            break 'done;
        }

        size_in = *data_size as DWORD;
        *data_size = (*stored_data).size as UINT;
        if data.is_null() {
            hr = S_OK;
            break 'done;
        }
        if size_in < (*stored_data).size as DWORD {
            hr = DXGI_ERROR_MORE_DATA;
            break 'done;
        }

        if ((*stored_data).flags & WINED3DSPD_IUNKNOWN as DWORD) != 0 {
            IUnknown_AddRef((*stored_data).content.object);
        }
        memcpy(
            data,
            &raw const (*stored_data).content.data as *const BYTE as *const ::core::ffi::c_void,
            (*stored_data).size as size_t,
        );
        hr = S_OK;
    }

    wined3d_mutex_unlock();

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_set_private_data(
    store: *mut wined3d_private_store,
    guid: *const GUID,
    data_size: UINT,
    data: *const ::core::ffi::c_void,
) -> HRESULT {
    let entry: *mut wined3d_private_data;
    let hr: HRESULT;

    if data.is_null() {
        wined3d_mutex_lock();
        entry = wined3d_private_store_get_private_data(store, guid);
        if entry.is_null() {
            wined3d_mutex_unlock();
            return S_FALSE;
        }

        wined3d_private_store_free_private_data(store, entry);
        wined3d_mutex_unlock();

        return S_OK;
    }

    wined3d_mutex_lock();
    hr = wined3d_private_store_set_private_data(store, guid, data, data_size as DWORD, 0);
    wined3d_mutex_unlock();

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_set_private_data_interface(store: *mut wined3d_private_store, guid: REFGUID, mut object: *const IUnknown) -> HRESULT {
    let hr: HRESULT;

    if object.is_null() {
        return dxgi_set_private_data(store, guid, core::mem::size_of::<*const IUnknown>() as UINT, core::ptr::addr_of_mut!(object) as *const core::ffi::c_void);
    }

    wined3d_mutex_lock();
    hr = wined3d_private_store_set_private_data(store, guid, object as *const core::ffi::c_void, core::mem::size_of::<*const IUnknown>() as DWORD, WINED3DSPD_IUNKNOWN);
    wined3d_mutex_unlock();

    return hr;
}
