use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut formats: [pixel_format_desc; 59] = [
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 3 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 3 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            24 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            24 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            6 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            11 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,
        bits: [
            1 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            15 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B2G3R3_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            3 as ::core::ffi::c_int as BYTE,
            3 as ::core::ffi::c_int as BYTE,
            2 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            2 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            3 as ::core::ffi::c_int as BYTE,
            3 as ::core::ffi::c_int as BYTE,
            2 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            8 as ::core::ffi::c_int as BYTE,
            5 as ::core::ffi::c_int as BYTE,
            2 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,
        bits: [
            4 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            12 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM,
        bits: [
            2 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            30 as ::core::ffi::c_int as BYTE,
            20 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,
        bits: [
            2 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            30 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            20 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16G16B16_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 6 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 6 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_INTERNAL as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,
        bits: [
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            48 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 8 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R8_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_DXGI as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R8_SNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_SNORM,
        flags: FMT_FLAG_DXGI as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R8G8_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_DXGI as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_DXGI as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16G16_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_A8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_EMPTY,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_L8A8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_LUMA,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_L4A4_UNORM,
        bits: [
            4 as ::core::ffi::c_int as BYTE,
            4 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            4 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_LUMA,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_L8_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_LUMA,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_L16_UNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_LUMA,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_DXT1_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_DXT as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_DXT2_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: (FMT_FLAG_DXT as ::core::ffi::c_int | FMT_FLAG_PM_ALPHA as ::core::ffi::c_int)
            as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_DXT3_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_DXT as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_DXT4_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: (FMT_FLAG_DXT as ::core::ffi::c_int | FMT_FLAG_PM_ALPHA as ::core::ffi::c_int)
            as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_DXT5_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_DXT as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_BC4_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: (FMT_FLAG_DXT as ::core::ffi::c_int | FMT_FLAG_DXGI as ::core::ffi::c_int)
            as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_BC4_SNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_SNORM,
        flags: (FMT_FLAG_DXT as ::core::ffi::c_int | FMT_FLAG_DXGI as ::core::ffi::c_int)
            as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_BC5_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: (FMT_FLAG_DXT as ::core::ffi::c_int | FMT_FLAG_DXGI as ::core::ffi::c_int)
            as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_BC5_SNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 4 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_SNORM,
        flags: (FMT_FLAG_DXT as ::core::ffi::c_int | FMT_FLAG_DXGI as ::core::ffi::c_int)
            as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16_FLOAT,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_FLOAT,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16G16_FLOAT,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_FLOAT,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT,
        bits: [
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            48 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 8 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_FLOAT,
        rgb_type: CTYPE_FLOAT,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R32_FLOAT,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_FLOAT,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R32G32_FLOAT,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 8 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_FLOAT,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R32G32B32_FLOAT,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            64 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 12 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 12 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_FLOAT,
        flags: FMT_FLAG_DXGI as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT,
        bits: [
            32 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            96 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
            64 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 16 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 16 as UINT,
        a_type: CTYPE_FLOAT,
        rgb_type: CTYPE_FLOAT,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_P1_UINT,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 8 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_INDEX,
        rgb_type: CTYPE_INDEX,
        flags: FMT_FLAG_INTERNAL as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_P2_UINT,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 4 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_INDEX,
        rgb_type: CTYPE_INDEX,
        flags: FMT_FLAG_INTERNAL as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_P4_UINT,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 2 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_INDEX,
        rgb_type: CTYPE_INDEX,
        flags: FMT_FLAG_INTERNAL as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_P8_UINT,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 1 as UINT,
        a_type: CTYPE_INDEX,
        rgb_type: CTYPE_INDEX,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_INDEX,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            24 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_SNORM,
        rgb_type: CTYPE_SNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM,
        bits: [
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            48 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            32 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 8 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 8 as UINT,
        a_type: CTYPE_SNORM,
        rgb_type: CTYPE_SNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U8V8_SNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_SNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 2 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 2 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_SHILO,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U16V16_SNORM,
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_SNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM,
        bits: [
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            16 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            8 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_SNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM,
        bits: [
            2 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            30 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            10 as ::core::ffi::c_int as BYTE,
            20 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 4 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_UNORM,
        rgb_type: CTYPE_SNORM,
        flags: 0 as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 2 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_PACKED as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 2 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_PACKED as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_UYVY,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 2 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_PACKED as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_YUY2,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 1 as UINT,
        block_width: 2 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 4 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_UNORM,
        flags: FMT_FLAG_PACKED as ::core::ffi::c_int as uint32_t,
    },
    pixel_format_desc {
        format: D3DX_PIXEL_FORMAT_COUNT,
        bits: unsafe { ::core::mem::zeroed() },
        shift: unsafe { ::core::mem::zeroed() },
        bytes_per_pixel: 0 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 0 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_EMPTY,
        flags: 0 as uint32_t,
    },
];

pub const BCDEC_HEADER_INCLUDED: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bcdec__bitstream_t {
    pub low: u64,
    pub high: u64,
}
pub type bcdec__bitstream_t_ptr = *mut bcdec__bitstream_t;

#[repr(C)]
#[derive(Clone, Copy)]
pub union FP32 {
    pub u: u32,
    pub f: f32,
}

pub static bcdec__bc6h_actual_bits_count: [[i8; 14]; 4] = [
    [10, 7, 11, 11, 11, 9, 8, 8, 8, 6, 10, 11, 12, 16],
    [5, 6, 5, 4, 4, 5, 6, 5, 5, 6, 10, 9, 8, 4],
    [5, 6, 4, 5, 4, 5, 5, 6, 5, 6, 10, 9, 8, 4],
    [5, 6, 4, 4, 5, 5, 5, 5, 6, 6, 10, 9, 8, 4],
];

pub static bcdec__bc6h_partition_sets: [[[u8; 4]; 4]; 32] = [
    [[128, 0, 1, 1], [0, 0, 1, 1], [0, 0, 1, 1], [0, 0, 1, 129]],
    [[128, 0, 0, 1], [0, 0, 0, 1], [0, 0, 0, 1], [0, 0, 0, 129]],
    [[128, 1, 1, 1], [0, 1, 1, 1], [0, 1, 1, 1], [0, 1, 1, 129]],
    [[128, 0, 0, 1], [0, 0, 1, 1], [0, 0, 1, 1], [0, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 1], [0, 0, 0, 1], [0, 0, 1, 129]],
    [[128, 0, 1, 1], [0, 1, 1, 1], [0, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 1], [0, 0, 1, 1], [0, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 1], [0, 0, 1, 1], [0, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 1], [0, 0, 1, 129]],
    [[128, 0, 1, 1], [0, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 1], [0, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 1], [0, 1, 1, 129]],
    [[128, 0, 0, 1], [0, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 129]],
    [[128, 0, 0, 0], [1, 0, 0, 0], [1, 1, 1, 0], [1, 1, 1, 129]],
    [[128, 1, 129, 1], [0, 0, 0, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
    [[128, 0, 0, 0], [0, 0, 0, 0], [129, 0, 0, 0], [1, 1, 1, 0]],
    [[128, 1, 129, 1], [0, 0, 1, 1], [0, 0, 0, 1], [0, 0, 0, 0]],
    [[128, 0, 129, 1], [0, 0, 0, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
    [[128, 0, 0, 0], [1, 0, 0, 0], [129, 1, 0, 0], [1, 1, 1, 0]],
    [[128, 0, 0, 0], [0, 0, 0, 0], [129, 0, 0, 0], [1, 1, 0, 0]],
    [[128, 1, 1, 1], [0, 0, 1, 1], [0, 0, 1, 1], [0, 0, 0, 129]],
    [[128, 0, 129, 1], [0, 0, 0, 1], [0, 0, 0, 1], [0, 0, 0, 0]],
    [[128, 0, 0, 0], [1, 0, 0, 0], [129, 0, 0, 0], [1, 1, 0, 0]],
    [[128, 1, 129, 0], [0, 1, 1, 0], [0, 1, 1, 0], [0, 1, 1, 0]],
    [[128, 0, 129, 1], [0, 1, 1, 0], [0, 1, 1, 0], [1, 1, 0, 0]],
    [[128, 0, 0, 1], [0, 1, 1, 1], [129, 1, 1, 0], [1, 0, 0, 0]],
    [[128, 0, 0, 0], [1, 1, 1, 1], [129, 1, 1, 1], [0, 0, 0, 0]],
    [[128, 1, 129, 1], [0, 0, 0, 1], [1, 0, 0, 0], [1, 1, 1, 0]],
    [[128, 0, 129, 1], [1, 0, 0, 1], [1, 0, 0, 1], [1, 1, 0, 0]],
];

pub static bcdec__bc7_actual_bits_count: [[i8; 8]; 2] = [
    [4, 6, 5, 7, 5, 7, 7, 5],
    [0, 0, 0, 0, 6, 8, 7, 5],
];

pub static bcdec__bc7_partition_sets: [[[[u8; 4]; 4]; 64]; 2] = [
    [
        [[128, 0, 1, 1], [0, 0, 1, 1], [0, 0, 1, 1], [0, 0, 1, 129]],
        [[128, 0, 0, 1], [0, 0, 0, 1], [0, 0, 0, 1], [0, 0, 0, 129]],
        [[128, 1, 1, 1], [0, 1, 1, 1], [0, 1, 1, 1], [0, 1, 1, 129]],
        [[128, 0, 0, 1], [0, 0, 1, 1], [0, 0, 1, 1], [0, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 1], [0, 0, 0, 1], [0, 0, 1, 129]],
        [[128, 0, 1, 1], [0, 1, 1, 1], [0, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 1], [0, 0, 1, 1], [0, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 1], [0, 0, 1, 1], [0, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 1], [0, 0, 1, 129]],
        [[128, 0, 1, 1], [0, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 1], [0, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 1], [0, 1, 1, 129]],
        [[128, 0, 0, 1], [0, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [1, 1, 1, 1], [1, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [1, 1, 1, 129]],
        [[128, 0, 0, 0], [1, 0, 0, 0], [1, 1, 1, 0], [1, 1, 1, 129]],
        [[128, 1, 129, 1], [0, 0, 0, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [129, 0, 0, 0], [1, 1, 1, 0]],
        [[128, 1, 129, 1], [0, 0, 1, 1], [0, 0, 0, 1], [0, 0, 0, 0]],
        [[128, 0, 129, 1], [0, 0, 0, 1], [0, 0, 0, 0], [0, 0, 0, 0]],
        [[128, 0, 0, 0], [1, 0, 0, 0], [129, 1, 0, 0], [1, 1, 1, 0]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [129, 0, 0, 0], [1, 1, 0, 0]],
        [[128, 1, 1, 1], [0, 0, 1, 1], [0, 0, 1, 1], [0, 0, 0, 129]],
        [[128, 0, 129, 1], [0, 0, 0, 1], [0, 0, 0, 1], [0, 0, 0, 0]],
        [[128, 0, 0, 0], [1, 0, 0, 0], [129, 0, 0, 0], [1, 1, 0, 0]],
        [[128, 1, 129, 0], [0, 1, 1, 0], [0, 1, 1, 0], [0, 1, 1, 0]],
        [[128, 0, 129, 1], [0, 1, 1, 0], [0, 1, 1, 0], [1, 1, 0, 0]],
        [[128, 0, 0, 1], [0, 1, 1, 1], [129, 1, 1, 0], [1, 0, 0, 0]],
        [[128, 0, 0, 0], [1, 1, 1, 1], [129, 1, 1, 1], [0, 0, 0, 0]],
        [[128, 1, 129, 1], [0, 0, 0, 1], [1, 0, 0, 0], [1, 1, 1, 0]],
        [[128, 0, 129, 1], [1, 0, 0, 1], [1, 0, 0, 1], [1, 1, 0, 0]],
        [[128, 1, 0, 1], [0, 1, 0, 1], [0, 1, 0, 1], [0, 1, 0, 129]],
        [[128, 0, 0, 0], [1, 1, 1, 1], [0, 0, 0, 0], [1, 1, 1, 129]],
        [[128, 1, 0, 1], [1, 0, 129, 0], [0, 1, 0, 1], [1, 0, 1, 0]],
        [[128, 0, 1, 1], [0, 0, 1, 1], [129, 1, 0, 0], [1, 1, 0, 0]],
        [[128, 0, 129, 1], [1, 1, 0, 0], [0, 0, 1, 1], [1, 1, 0, 0]],
        [[128, 1, 0, 1], [0, 1, 0, 1], [129, 0, 1, 0], [1, 0, 1, 0]],
        [[128, 1, 1, 0], [1, 0, 0, 1], [0, 1, 1, 0], [1, 0, 0, 129]],
        [[128, 1, 0, 1], [1, 0, 1, 0], [1, 0, 1, 0], [0, 1, 0, 129]],
        [[128, 1, 129, 1], [0, 0, 1, 1], [1, 1, 0, 0], [1, 1, 1, 0]],
        [[128, 0, 0, 1], [0, 0, 1, 1], [129, 1, 0, 0], [1, 0, 0, 0]],
        [[128, 0, 129, 1], [0, 0, 1, 0], [0, 1, 0, 0], [1, 1, 0, 0]],
        [[128, 0, 129, 1], [1, 0, 1, 1], [1, 1, 0, 1], [1, 1, 0, 0]],
        [[128, 1, 129, 0], [1, 0, 0, 1], [1, 0, 0, 1], [0, 1, 1, 0]],
        [[128, 0, 1, 1], [1, 1, 0, 0], [1, 1, 0, 0], [0, 0, 1, 129]],
        [[128, 1, 1, 0], [0, 1, 1, 0], [1, 0, 0, 1], [1, 0, 0, 129]],
        [[128, 0, 0, 0], [0, 1, 129, 0], [0, 1, 1, 0], [0, 0, 0, 0]],
        [[128, 1, 0, 0], [1, 1, 129, 0], [0, 1, 0, 0], [0, 0, 0, 0]],
        [[128, 0, 129, 0], [0, 1, 1, 1], [0, 0, 1, 0], [0, 0, 0, 0]],
        [[128, 0, 0, 0], [0, 0, 129, 0], [0, 1, 1, 1], [0, 0, 1, 0]],
        [[128, 0, 0, 0], [0, 1, 0, 0], [129, 1, 1, 0], [0, 1, 0, 0]],
        [[128, 1, 1, 0], [1, 1, 0, 0], [1, 0, 0, 1], [0, 0, 1, 129]],
        [[128, 0, 1, 1], [0, 1, 1, 0], [1, 1, 0, 0], [1, 0, 0, 129]],
        [[128, 1, 129, 0], [0, 0, 1, 1], [1, 0, 0, 1], [1, 1, 0, 0]],
        [[128, 0, 129, 1], [1, 0, 0, 1], [1, 1, 0, 0], [0, 1, 1, 0]],
        [[128, 1, 1, 0], [1, 1, 0, 0], [1, 1, 0, 0], [1, 0, 0, 129]],
        [[128, 1, 1, 0], [0, 0, 1, 1], [0, 0, 1, 1], [1, 0, 0, 129]],
        [[128, 1, 1, 1], [1, 1, 1, 0], [1, 0, 0, 0], [0, 0, 0, 129]],
        [[128, 0, 0, 1], [1, 0, 0, 0], [1, 1, 1, 0], [0, 1, 1, 129]],
        [[128, 0, 0, 0], [1, 1, 1, 1], [0, 0, 1, 1], [0, 0, 1, 129]],
        [[128, 0, 129, 1], [0, 0, 1, 1], [1, 1, 1, 1], [0, 0, 0, 0]],
        [[128, 0, 129, 0], [0, 0, 1, 0], [1, 1, 1, 0], [1, 1, 1, 0]],
        [[128, 1, 0, 0], [0, 1, 0, 0], [0, 1, 1, 1], [0, 1, 1, 129]],
    ],
    [
        [[128, 0, 1, 129], [0, 0, 1, 1], [0, 2, 2, 1], [2, 2, 2, 130]],
        [[128, 0, 0, 129], [0, 0, 1, 1], [130, 2, 1, 1], [2, 2, 2, 1]],
        [[128, 0, 0, 0], [2, 0, 0, 1], [130, 2, 1, 1], [2, 2, 1, 129]],
        [[128, 2, 2, 130], [0, 0, 2, 2], [0, 0, 1, 1], [0, 1, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [129, 1, 2, 2], [1, 1, 2, 130]],
        [[128, 0, 1, 129], [0, 0, 1, 1], [0, 0, 2, 2], [0, 0, 2, 130]],
        [[128, 0, 2, 130], [0, 0, 2, 2], [1, 1, 1, 1], [1, 1, 1, 129]],
        [[128, 0, 1, 1], [0, 0, 1, 1], [130, 2, 1, 1], [2, 2, 1, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [129, 1, 1, 1], [2, 2, 2, 130]],
        [[128, 0, 0, 0], [1, 1, 1, 1], [129, 1, 1, 1], [2, 2, 2, 130]],
        [[128, 0, 0, 0], [1, 1, 129, 1], [2, 2, 2, 2], [2, 2, 2, 130]],
        [[128, 0, 1, 2], [0, 0, 129, 2], [0, 0, 1, 2], [0, 0, 1, 130]],
        [[128, 1, 1, 2], [0, 1, 129, 2], [0, 1, 1, 2], [0, 1, 1, 130]],
        [[128, 1, 2, 2], [0, 129, 2, 2], [0, 1, 2, 2], [0, 1, 2, 130]],
        [[128, 0, 1, 129], [0, 1, 1, 2], [1, 1, 2, 2], [1, 2, 2, 130]],
        [[128, 0, 1, 129], [2, 0, 0, 1], [130, 2, 0, 0], [2, 2, 2, 0]],
        [[128, 0, 0, 129], [0, 0, 1, 1], [0, 1, 1, 2], [1, 1, 2, 130]],
        [[128, 1, 1, 129], [0, 0, 1, 1], [130, 0, 0, 1], [2, 2, 0, 0]],
        [[128, 0, 0, 0], [1, 1, 2, 2], [129, 1, 2, 2], [1, 1, 2, 130]],
        [[128, 0, 2, 130], [0, 0, 2, 2], [0, 0, 2, 2], [1, 1, 1, 129]],
        [[128, 1, 1, 129], [0, 1, 1, 1], [0, 2, 2, 2], [0, 2, 2, 130]],
        [[128, 0, 0, 129], [0, 0, 0, 1], [130, 2, 2, 1], [2, 2, 2, 1]],
        [[128, 0, 0, 0], [0, 0, 129, 1], [0, 1, 2, 2], [0, 1, 2, 130]],
        [[128, 0, 0, 0], [1, 1, 0, 0], [130, 2, 129, 0], [2, 2, 1, 0]],
        [[128, 1, 2, 130], [0, 129, 2, 2], [0, 0, 1, 1], [0, 0, 0, 0]],
        [[128, 0, 1, 2], [0, 0, 1, 2], [129, 1, 2, 2], [2, 2, 2, 130]],
        [[128, 1, 1, 0], [1, 2, 130, 1], [129, 2, 2, 1], [0, 1, 1, 0]],
        [[128, 0, 0, 0], [0, 1, 129, 0], [1, 2, 130, 1], [1, 2, 2, 1]],
        [[128, 0, 2, 2], [1, 1, 0, 2], [129, 1, 0, 2], [0, 0, 2, 130]],
        [[128, 1, 1, 0], [0, 129, 1, 0], [2, 0, 0, 2], [2, 2, 2, 130]],
        [[128, 0, 1, 1], [0, 1, 2, 2], [0, 1, 130, 2], [0, 0, 1, 129]],
        [[128, 0, 0, 0], [2, 0, 0, 0], [130, 2, 1, 1], [2, 2, 2, 129]],
        [[128, 0, 0, 0], [0, 0, 0, 2], [129, 1, 2, 2], [1, 2, 2, 130]],
        [[128, 2, 2, 130], [0, 0, 2, 2], [0, 0, 1, 2], [0, 0, 1, 129]],
        [[128, 0, 1, 129], [0, 0, 1, 2], [0, 0, 2, 2], [0, 2, 2, 130]],
        [[128, 1, 2, 0], [0, 129, 2, 0], [0, 1, 130, 0], [0, 1, 2, 0]],
        [[128, 0, 0, 0], [1, 1, 129, 1], [2, 2, 130, 2], [0, 0, 0, 0]],
        [[128, 1, 2, 0], [1, 2, 0, 1], [130, 0, 129, 2], [0, 1, 2, 0]],
        [[128, 1, 2, 0], [2, 0, 1, 2], [129, 130, 0, 1], [0, 1, 2, 0]],
        [[128, 0, 1, 1], [2, 2, 0, 0], [1, 1, 130, 2], [0, 0, 1, 129]],
        [[128, 0, 1, 1], [1, 1, 130, 2], [2, 2, 0, 0], [0, 0, 1, 129]],
        [[128, 1, 0, 129], [0, 1, 0, 1], [2, 2, 2, 2], [2, 2, 2, 130]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [130, 1, 2, 1], [2, 1, 2, 129]],
        [[128, 0, 2, 2], [1, 129, 2, 2], [0, 0, 2, 2], [1, 1, 2, 130]],
        [[128, 0, 2, 130], [0, 0, 1, 1], [0, 0, 2, 2], [0, 0, 1, 129]],
        [[128, 2, 2, 0], [1, 2, 130, 1], [0, 2, 2, 0], [1, 2, 2, 129]],
        [[128, 1, 0, 1], [2, 2, 130, 2], [2, 2, 2, 2], [0, 1, 0, 129]],
        [[128, 0, 0, 0], [2, 1, 2, 1], [130, 1, 2, 1], [2, 1, 2, 129]],
        [[128, 1, 0, 129], [0, 1, 0, 1], [0, 1, 0, 1], [2, 2, 2, 130]],
        [[128, 2, 2, 130], [0, 1, 1, 1], [0, 2, 2, 2], [0, 1, 1, 129]],
        [[128, 0, 0, 2], [1, 129, 1, 2], [0, 0, 0, 2], [1, 1, 1, 130]],
        [[128, 0, 0, 0], [2, 129, 1, 2], [2, 1, 1, 2], [2, 1, 1, 130]],
        [[128, 2, 2, 2], [0, 129, 1, 1], [0, 1, 1, 1], [0, 2, 2, 130]],
        [[128, 0, 0, 2], [1, 1, 1, 2], [129, 1, 1, 2], [0, 0, 0, 130]],
        [[128, 1, 1, 0], [0, 129, 1, 0], [0, 1, 1, 0], [2, 2, 2, 130]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [2, 1, 129, 2], [2, 1, 1, 130]],
        [[128, 1, 1, 0], [0, 129, 1, 0], [2, 2, 2, 2], [2, 2, 2, 130]],
        [[128, 0, 2, 2], [0, 0, 1, 1], [0, 0, 129, 1], [0, 0, 2, 130]],
        [[128, 0, 2, 2], [1, 1, 2, 2], [129, 1, 2, 2], [0, 0, 2, 130]],
        [[128, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0], [2, 129, 1, 130]],
        [[128, 0, 0, 130], [0, 0, 0, 1], [0, 0, 0, 2], [0, 0, 0, 129]],
        [[128, 2, 2, 2], [1, 2, 2, 2], [0, 2, 2, 2], [129, 2, 2, 130]],
        [[128, 1, 0, 129], [2, 2, 2, 2], [2, 2, 2, 2], [2, 2, 2, 130]],
        [[128, 1, 1, 129], [2, 0, 1, 1], [130, 2, 0, 1], [2, 2, 2, 0]],
    ],
];

pub static bcdec__bc7_aWeight2: [i32; 4] = [0, 21, 43, 64];
pub static bcdec__bc7_aWeight3: [i32; 8] = [0, 9, 18, 27, 37, 46, 55, 64];
pub static bcdec__bc7_aWeight4: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];
pub static bcdec__bc7_sModeHasPBits: u8 = 0b11001011;
pub static bcdec__bc6h_aWeight3: [i32; 8] = [0, 9, 18, 27, 37, 46, 55, 64];
pub static bcdec__bc6h_aWeight4: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];
pub static bcdec__FP32_magic: FP32 = FP32 { u: 113 << 23 };
pub const bcdec__FP32_shifted_exp: u32 = 0x7c00 << 13;

pub unsafe extern "C" fn bcdec__color_block(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: core::ffi::c_int,
    onlyOpaqueMode: core::ffi::c_int,
) {
    let mut c0: u16;
    let mut c1: u16;
    let mut refColors: [u32; 4] = [0; 4];
    let mut dstColors: *mut u8;
    let mut colorIndices: u32;
    let mut i: i32;
    let mut j: i32;
    let mut idx: i32;
    let mut r0: u32;
    let mut g0: u32;
    let mut b0: u32;
    let mut r1: u32;
    let mut g1: u32;
    let mut b1: u32;
    let mut r: u32;
    let mut g: u32;
    let mut b: u32;

    c0 = *(compressedBlock as *const u16).offset(0 as isize);
    c1 = *(compressedBlock as *const u16).offset(1 as isize);

    /* Expand 565 ref colors to 888 */
    r0 = ((((c0 as i32) >> 11) & 0x1F) * 527 + 23 >> 6) as u32;
    g0 = ((((c0 as i32) >> 5) & 0x3F) * 259 + 33 >> 6) as u32;
    b0 = ((((c0 as i32) & 0x1F) * 527 + 23) >> 6) as u32;
    refColors[0] = 0xFF000000 | (b0 << 16) | (g0 << 8) | r0;

    r1 = ((((c1 as i32) >> 11) & 0x1F) * 527 + 23 >> 6) as u32;
    g1 = ((((c1 as i32) >> 5) & 0x3F) * 259 + 33 >> 6) as u32;
    b1 = ((((c1 as i32) & 0x1F) * 527 + 23) >> 6) as u32;
    refColors[1] = 0xFF000000 | (b1 << 16) | (g1 << 8) | r1;

    if (c0 as i32) > (c1 as i32) || onlyOpaqueMode != 0 {
        /* color_2 = 2/3*color_0 + 1/3*color_1
           color_3 = 1/3*color_0 + 2/3*color_1 */
        r = (2 * r0 + r1 + 1) / 3;
        g = (2 * g0 + g1 + 1) / 3;
        b = (2 * b0 + b1 + 1) / 3;
        refColors[2] = 0xFF000000 | (b << 16) | (g << 8) | r;

        r = (r0 + 2 * r1 + 1) / 3;
        g = (g0 + 2 * g1 + 1) / 3;
        b = (b0 + 2 * b1 + 1) / 3;
        refColors[3] = 0xFF000000 | (b << 16) | (g << 8) | r;
    } else {
        /* color_2 = 1/2*color_0 + 1/2*color_1;
           color_3 = 0;                         */
        r = (r0 + r1 + 1) >> 1;
        g = (g0 + g1 + 1) >> 1;
        b = (b0 + b1 + 1) >> 1;
        refColors[2] = 0xFF000000 | (b << 16) | (g << 8) | r;

        refColors[3] = 0x00000000;
    }

    colorIndices = *(compressedBlock as *const u32).offset(1 as isize);

    /* Fill out the decompressed color block */
    dstColors = decompressedBlock as *mut u8;
    i = 0;
    while i < 4 {
        j = 0;
        while j < 4 {
            idx = (colorIndices & 0x03) as i32;
            *(dstColors as *mut u32).offset(j as isize) = refColors[idx as usize];
            colorIndices >>= 2;
            j += 1;
        }

        dstColors = dstColors.offset(destinationPitch as isize);
        i += 1;
    }
}

pub unsafe extern "C" fn bcdec__sharp_alpha_block(compressedBlock: *const core::ffi::c_void, decompressedBlock: *mut core::ffi::c_void, destinationPitch: i32) {
    let mut alpha: *mut u16;
    let mut decompressed: *mut u8;
    let mut i: i32;
    let mut j: i32;

    alpha = compressedBlock as *mut u16;
    decompressed = decompressedBlock as *mut u8;

    i = 0;
    while i < 4 {
        j = 0;
        while j < 4 {
            *decompressed.offset((j * 4) as isize) = (((*alpha.offset(i as isize) as i32) >> (4 * j) & 0x0F) * 17) as u8;
            j += 1;
        }
        decompressed = decompressed.offset(destinationPitch as isize);
        i += 1;
    }
}

pub unsafe extern "C" fn bcdec__smooth_alpha_block(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: core::ffi::c_int,
    pixelSize: core::ffi::c_int,
) {
    let mut decompressed: *mut core::ffi::c_uchar = core::ptr::null_mut();
    let mut alpha: [core::ffi::c_uchar; 8] = [0; 8];
    let mut i: core::ffi::c_int = 0;
    let mut j: core::ffi::c_int = 0;
    let mut block: core::ffi::c_ulonglong = 0;
    let mut indices: core::ffi::c_ulonglong = 0;

    block = *(compressedBlock as *mut core::ffi::c_ulonglong);
    decompressed = decompressedBlock as *mut core::ffi::c_uchar;

    alpha[0 as usize] = (block & 0xFF) as core::ffi::c_uchar;
    alpha[1 as usize] = ((block >> 8) & 0xFF) as core::ffi::c_uchar;

    if alpha[0 as usize] as core::ffi::c_int > alpha[1 as usize] as core::ffi::c_int {
        /* 6 interpolated alpha values. */
        alpha[2 as usize] = ((6 * alpha[0 as usize] as core::ffi::c_int
            + alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 7) as core::ffi::c_uchar;
        alpha[3 as usize] = ((5 * alpha[0 as usize] as core::ffi::c_int
            + 2 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 7) as core::ffi::c_uchar;
        alpha[4 as usize] = ((4 * alpha[0 as usize] as core::ffi::c_int
            + 3 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 7) as core::ffi::c_uchar;
        alpha[5 as usize] = ((3 * alpha[0 as usize] as core::ffi::c_int
            + 4 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 7) as core::ffi::c_uchar;
        alpha[6 as usize] = ((2 * alpha[0 as usize] as core::ffi::c_int
            + 5 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 7) as core::ffi::c_uchar;
        alpha[7 as usize] = ((alpha[0 as usize] as core::ffi::c_int
            + 6 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 7) as core::ffi::c_uchar;
    } else {
        /* 4 interpolated alpha values. */
        alpha[2 as usize] = ((4 * alpha[0 as usize] as core::ffi::c_int
            + alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 5) as core::ffi::c_uchar;
        alpha[3 as usize] = ((3 * alpha[0 as usize] as core::ffi::c_int
            + 2 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 5) as core::ffi::c_uchar;
        alpha[4 as usize] = ((2 * alpha[0 as usize] as core::ffi::c_int
            + 3 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 5) as core::ffi::c_uchar;
        alpha[5 as usize] = ((alpha[0 as usize] as core::ffi::c_int
            + 4 * alpha[1 as usize] as core::ffi::c_int
            + 1)
            / 5) as core::ffi::c_uchar;
        alpha[6 as usize] = 0x00 as core::ffi::c_uchar;
        alpha[7 as usize] = 0xFF as core::ffi::c_uchar;
    }

    indices = block >> 16;
    i = 0;
    while i < 4 {
        j = 0;
        while j < 4 {
            *decompressed.offset((j * pixelSize) as isize) =
                alpha[(indices & 0x07) as usize];
            indices >>= 3;
            j += 1;
        }
        decompressed = decompressed.offset(destinationPitch as isize);
        i += 1;
    }
}
pub unsafe extern "C" fn bcdec_bc1(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: core::ffi::c_int,
) {
    bcdec__color_block(compressedBlock, decompressedBlock, destinationPitch, 0);
}

pub unsafe extern "C" fn bcdec_bc2(compressedBlock: *const core::ffi::c_void, decompressedBlock: *mut core::ffi::c_void, destinationPitch: core::ffi::c_int) {
    bcdec__color_block((compressedBlock as *const u8).add(8) as *const core::ffi::c_void, decompressedBlock, destinationPitch, 1);
    bcdec__sharp_alpha_block(compressedBlock, (decompressedBlock as *mut u8).add(3) as *mut core::ffi::c_void, destinationPitch);
}

pub unsafe extern "C" fn bcdec_bc3(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: core::ffi::c_int,
) {
    bcdec__color_block((compressedBlock as *const core::ffi::c_char).add(8) as *const core::ffi::c_void, decompressedBlock, destinationPitch, 1);
    bcdec__smooth_alpha_block(compressedBlock, (decompressedBlock as *mut core::ffi::c_char).add(3) as *mut core::ffi::c_void, destinationPitch, 4);
}

pub unsafe extern "C" fn bcdec_bc4(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: i32,
) {
    bcdec__smooth_alpha_block(compressedBlock, decompressedBlock, destinationPitch, 1);
}

pub unsafe extern "C" fn bcdec_bc5(
    compressedBlock: *const core::ffi::c_void,
    decompressedBlock: *mut core::ffi::c_void,
    destinationPitch: core::ffi::c_int,
) {
    bcdec__smooth_alpha_block(compressedBlock, decompressedBlock, destinationPitch, 2);
    bcdec__smooth_alpha_block(
        (compressedBlock as *const u8).add(8) as *const core::ffi::c_void,
        decompressedBlock.byte_add(1), // nolint: magic-offset (C: ((char*)decompressedBlock) + 1, the green channel byte)
        destinationPitch,
        2,
    );
}
