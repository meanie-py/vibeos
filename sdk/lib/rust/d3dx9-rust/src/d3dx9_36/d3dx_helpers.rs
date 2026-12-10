// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub wic_guid: *const GUID,
    pub d3dx_pixel_format: d3dx_pixel_format_id,
}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub dds_pixel_format: dds_pixel_format,
    pub d3dx_pixel_format: d3dx_pixel_format_id,
}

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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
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
        bits: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        shift: [
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
            0 as ::core::ffi::c_int as BYTE,
        ],
        bytes_per_pixel: 0 as UINT,
        block_width: 1 as UINT,
        block_height: 1 as UINT,
        block_byte_count: 0 as UINT,
        a_type: CTYPE_EMPTY,
        rgb_type: CTYPE_EMPTY,
        flags: 0 as uint32_t,
    },
];

static mut wic_pixel_formats: [C2RustUnnamed_15; 12] = unsafe {
    [
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat8bppIndexed,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_P8_UINT,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat1bppIndexed,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_P1_UINT,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat2bppIndexed,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_P2_UINT,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat4bppIndexed,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_P4_UINT,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat8bppGray,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_L8_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat16bppBGR555,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat16bppBGR565,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat24bppBGR,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat32bppBGR,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat32bppBGRA,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat48bppRGB,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16G16B16_UNORM,
        },
        C2RustUnnamed_15 {
            wic_guid: &raw const GUID_WICPixelFormat64bppRGBA,
            d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,
        },
    ]
};

static mut dds_pixel_formats: [C2RustUnnamed_3; 51] = [
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'U' as i32 as BYTE as DWORD
                | ('Y' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('V' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('Y' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_UYVY,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'Y' as i32 as BYTE as DWORD
                | ('U' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('Y' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('2' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_YUY2,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'R' as i32 as BYTE as DWORD
                | ('G' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('B' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('G' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'G' as i32 as BYTE as DWORD
                | ('R' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('G' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('B' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'D' as i32 as BYTE as DWORD
                | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('1' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_DXT1_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'D' as i32 as BYTE as DWORD
                | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('2' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_DXT2_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'D' as i32 as BYTE as DWORD
                | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('3' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_DXT3_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'D' as i32 as BYTE as DWORD
                | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('4' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_DXT4_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'D' as i32 as BYTE as DWORD
                | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('5' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_DXT5_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'B' as i32 as BYTE as DWORD
                | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('4' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('U' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_BC4_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'B' as i32 as BYTE as DWORD
                | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('4' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('S' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_BC4_SNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'A' as i32 as BYTE as DWORD
                | ('T' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('I' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('2' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_BC5_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'B' as i32 as BYTE as DWORD
                | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('5' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('U' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_BC5_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 'B' as i32 as BYTE as DWORD
                | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                | ('5' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                | ('S' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_BC5_SNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x24 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x6e as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x6f as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16_FLOAT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x70 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16G16_FLOAT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x71 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x72 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R32_FLOAT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x73 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R32G32_FLOAT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x74 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_FOURCC as DWORD,
            fourcc: 0x75 as DWORD,
            bpp: 0,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 8 as DWORD,
            rmask: 0xe0 as DWORD,
            gmask: 0x1c as DWORD,
            bmask: 0x3 as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B2G3R3_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xf800 as DWORD,
            gmask: 0x7e0 as DWORD,
            bmask: 0x1f as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0x7c00 as DWORD,
            gmask: 0x3e0 as DWORD,
            bmask: 0x1f as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xf00 as DWORD,
            gmask: 0xf0 as DWORD,
            bmask: 0xf as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 24 as DWORD,
            rmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xffff as DWORD,
            gmask: 0xffff0000 as DWORD,
            bmask: 0 as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R16G16_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_RGB as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xe0 as DWORD,
            gmask: 0x1c as DWORD,
            bmask: 0x3 as DWORD,
            amask: 0xff00 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0x7c00 as DWORD,
            gmask: 0x3e0 as DWORD,
            bmask: 0x1f as DWORD,
            amask: 0x8000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xf00 as DWORD,
            gmask: 0xf0 as DWORD,
            bmask: 0xf as DWORD,
            amask: 0xf000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff as DWORD,
            amask: 0xff000000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            amask: 0xff000000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0x3ff00000 as ::core::ffi::c_int as DWORD,
            gmask: 0xffc00 as ::core::ffi::c_int as DWORD,
            bmask: 0x3ff as DWORD,
            amask: 0xc0000000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_RGB | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0x3ff as DWORD,
            gmask: 0xffc00 as ::core::ffi::c_int as DWORD,
            bmask: 0x3ff00000 as ::core::ffi::c_int as DWORD,
            amask: 0xc0000000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_INDEXED as DWORD,
            fourcc: 0 as DWORD,
            bpp: 8 as DWORD,
            rmask: 0,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_P8_UINT,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_INDEXED | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0 as DWORD,
            gmask: 0 as DWORD,
            bmask: 0 as DWORD,
            amask: 0xff00 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_LUMINANCE as DWORD,
            fourcc: 0 as DWORD,
            bpp: 8 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_L8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_LUMINANCE as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xffff as DWORD,
            gmask: 0,
            bmask: 0,
            amask: 0,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_L16_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_LUMINANCE | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 8 as DWORD,
            rmask: 0xf as DWORD,
            gmask: 0 as DWORD,
            bmask: 0 as DWORD,
            amask: 0xf0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_L4A4_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_LUMINANCE | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0 as DWORD,
            bmask: 0 as DWORD,
            amask: 0xff00 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_L8A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_LUMINANCE | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 8 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0 as DWORD,
            bmask: 0 as DWORD,
            amask: 0xff00 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_L8A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_ALPHA_ONLY as DWORD,
            fourcc: 0 as DWORD,
            bpp: 8 as DWORD,
            rmask: 0 as DWORD,
            gmask: 0 as DWORD,
            bmask: 0 as DWORD,
            amask: 0xff as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_A8_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_BUMPDUDV as DWORD,
            fourcc: 0 as DWORD,
            bpp: 16 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0 as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U8V8_SNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_BUMPDUDV as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xffff as DWORD,
            gmask: 0xffff0000 as DWORD,
            bmask: 0 as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U16V16_SNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_BUMPDUDV as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            amask: 0xff000000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: (DDS_PF_BUMPDUDV | DDS_PF_ALPHA) as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0x3ff00000 as ::core::ffi::c_int as DWORD,
            gmask: 0xffc00 as ::core::ffi::c_int as DWORD,
            bmask: 0x3ff as DWORD,
            amask: 0xc0000000 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM,
    },
    C2RustUnnamed_3 {
        dds_pixel_format: dds_pixel_format {
            size: 32 as DWORD,
            flags: DDS_PF_BUMPLUMINANCE as DWORD,
            fourcc: 0 as DWORD,
            bpp: 32 as DWORD,
            rmask: 0xff as DWORD,
            gmask: 0xff00 as DWORD,
            bmask: 0xff0000 as ::core::ffi::c_int as DWORD,
            amask: 0 as DWORD,
        },
        d3dx_pixel_format: D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM,
    },
];

static mut tga_save_pixel_formats: [d3dx_pixel_format_id; 2] = [
    D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
    D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
];

static mut png_save_pixel_formats: [d3dx_pixel_format_id; 3] = [
    D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
    D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
    D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,
];

static mut jpg_save_pixel_formats: [d3dx_pixel_format_id; 1] = [D3DX_PIXEL_FORMAT_B8G8R8_UNORM];

static mut bmp_save_pixel_formats: [d3dx_pixel_format_id; 6] = [
    D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,
    D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
    D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
    D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
    D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
    D3DX_PIXEL_FORMAT_P8_UINT,
];

static mut unimplemented_bmp_save_pixel_formats: [d3dx_pixel_format_id; 18] = [
    D3DX_PIXEL_FORMAT_A8_UNORM,
    D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM,
    D3DX_PIXEL_FORMAT_L8A8_UNORM,
    D3DX_PIXEL_FORMAT_L16_UNORM,
    D3DX_PIXEL_FORMAT_B2G3R3_UNORM,
    D3DX_PIXEL_FORMAT_R16_FLOAT,
    D3DX_PIXEL_FORMAT_R16G16_FLOAT,
    D3DX_PIXEL_FORMAT_R16G16_UNORM,
    D3DX_PIXEL_FORMAT_R32_FLOAT,
    D3DX_PIXEL_FORMAT_R32G32_FLOAT,
    D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM,
    D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,
    D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM,
    D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,
    D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM,
    D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,
    D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM,
    D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,
];

static mut bmp_file_signature: [uint8_t; 2] = ['B' as i32 as uint8_t, 'M' as i32 as uint8_t];

static mut jpg_file_signature: [uint8_t; 2] = [
    0xff as ::core::ffi::c_int as uint8_t,
    0xd8 as ::core::ffi::c_int as uint8_t,
];

static mut png_file_signature: [uint8_t; 8] = [
    0x89 as ::core::ffi::c_int as uint8_t,
    'P' as i32 as uint8_t,
    'N' as i32 as uint8_t,
    'G' as i32 as uint8_t,
    0xd as ::core::ffi::c_int as uint8_t,
    0xa as ::core::ffi::c_int as uint8_t,
    0x1a as ::core::ffi::c_int as uint8_t,
    0xa as ::core::ffi::c_int as uint8_t,
];

static mut dds_file_signature: [uint8_t; 4] = [
    'D' as i32 as uint8_t,
    'D' as i32 as uint8_t,
    'S' as i32 as uint8_t,
    ' ' as i32 as uint8_t,
];

static mut ppm_plain_file_signature: [uint8_t; 2] = ['P' as i32 as uint8_t, '3' as i32 as uint8_t];

static mut ppm_raw_file_signature: [uint8_t; 2] = ['P' as i32 as uint8_t, '6' as i32 as uint8_t];

static mut hdr_file_signature: [uint8_t; 11] = [
    '#' as i32 as uint8_t,
    '?' as i32 as uint8_t,
    'R' as i32 as uint8_t,
    'A' as i32 as uint8_t,
    'D' as i32 as uint8_t,
    'I' as i32 as uint8_t,
    'A' as i32 as uint8_t,
    'N' as i32 as uint8_t,
    'C' as i32 as uint8_t,
    'E' as i32 as uint8_t,
    '\n' as i32 as uint8_t,
];

static mut pfm_color_file_signature: [uint8_t; 2] = ['P' as i32 as uint8_t, 'F' as i32 as uint8_t];

static mut pfm_gray_file_signature: [uint8_t; 2] = ['P' as i32 as uint8_t, 'f' as i32 as uint8_t];

static mut tiff_le_file_signature: [uint8_t; 4] = [
    'I' as i32 as uint8_t,
    'I' as i32 as uint8_t,
    0x2a as ::core::ffi::c_int as uint8_t,
    0 as ::core::ffi::c_int as uint8_t,
];

static mut tiff_be_file_signature: [uint8_t; 4] = [
    'M' as i32 as uint8_t,
    'M' as i32 as uint8_t,
    0 as ::core::ffi::c_int as uint8_t,
    0x2a as ::core::ffi::c_int as uint8_t,
];

static mut gif_87a_file_signature: [uint8_t; 6] = [
    'G' as i32 as uint8_t,
    'I' as i32 as uint8_t,
    'F' as i32 as uint8_t,
    '8' as i32 as uint8_t,
    '7' as i32 as uint8_t,
    'a' as i32 as uint8_t,
];

static mut gif_89a_file_signature: [uint8_t; 6] = [
    'G' as i32 as uint8_t,
    'I' as i32 as uint8_t,
    'F' as i32 as uint8_t,
    '8' as i32 as uint8_t,
    '9' as i32 as uint8_t,
    'a' as i32 as uint8_t,
];

static mut wmp_v0_file_signature: [uint8_t; 4] = [
    'I' as i32 as uint8_t,
    'I' as i32 as uint8_t,
    0xbc as ::core::ffi::c_int as uint8_t,
    0 as ::core::ffi::c_int as uint8_t,
];

static mut wmp_v1_file_signature: [uint8_t; 4] = [
    'I' as i32 as uint8_t,
    'I' as i32 as uint8_t,
    0xbc as ::core::ffi::c_int as uint8_t,
    0x1 as ::core::ffi::c_int as uint8_t,
];

static mut file_format_signatures: [d3dx_file_format_signature; 15] = unsafe {
    [
        d3dx_file_format_signature {
            file_signature: &raw const bmp_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 2]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_BMP,
        },
        d3dx_file_format_signature {
            file_signature: &raw const jpg_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 2]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_JPG,
        },
        d3dx_file_format_signature {
            file_signature: &raw const png_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 8]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_PNG,
        },
        d3dx_file_format_signature {
            file_signature: &raw const dds_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 4]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_DDS,
        },
        d3dx_file_format_signature {
            file_signature: &raw const ppm_plain_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 2]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_PPM,
        },
        d3dx_file_format_signature {
            file_signature: &raw const ppm_raw_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 2]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_PPM,
        },
        d3dx_file_format_signature {
            file_signature: &raw const hdr_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 11]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_HDR,
        },
        d3dx_file_format_signature {
            file_signature: &raw const pfm_color_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 2]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_PFM,
        },
        d3dx_file_format_signature {
            file_signature: &raw const pfm_gray_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 2]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_PFM,
        },
        d3dx_file_format_signature {
            file_signature: &raw const tiff_le_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 4]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_TIFF,
        },
        d3dx_file_format_signature {
            file_signature: &raw const tiff_be_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 4]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_TIFF,
        },
        d3dx_file_format_signature {
            file_signature: &raw const gif_87a_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 6]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_GIF,
        },
        d3dx_file_format_signature {
            file_signature: &raw const gif_89a_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 6]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_GIF,
        },
        d3dx_file_format_signature {
            file_signature: &raw const wmp_v0_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 4]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_WMP,
        },
        d3dx_file_format_signature {
            file_signature: &raw const wmp_v1_file_signature as *const uint8_t,
            file_signature_len: ::core::mem::size_of::<[uint8_t; 4]>() as uint32_t,
            image_file_format: D3DX_IMAGE_FILE_FORMAT_WMP,
        },
    ]
};

pub const D3DERR_INVALIDCALL: HRESULT = 0x8876086c_u32 as HRESULT;

pub const D3DXERR_INVALIDDATA: HRESULT = 0x88760b59_u32 as HRESULT;

pub const D3D_OK: HRESULT = 0;

pub const D3DX_FILTER_NONE: u32 = 0x00000001;

pub const D3DX_FILTER_POINT: u32 = 0x00000002;

pub const D3DX_FILTER_LINEAR: u32 = 0x00000003;

pub const D3DX_FILTER_TRIANGLE: u32 = 0x00000004;

pub const D3DX_FILTER_BOX: u32 = 0x00000005;

pub const D3DX_FILTER_MIRROR_U: u32 = 0x00010000;

pub const D3DX_FILTER_MIRROR_V: u32 = 0x00020000;

pub const D3DX_FILTER_MIRROR_W: u32 = 0x00040000;

pub const D3DX_FILTER_MIRROR: u32 = 0x00070000;

pub const D3DX_FILTER_DITHER: u32 = 0x00080000;

pub const D3DX_FILTER_DITHER_DIFFUSION: u32 = 0x00100000;

pub const D3DX_FILTER_SRGB_IN: u32 = 0x00200000;

pub const D3DX_FILTER_SRGB_OUT: u32 = 0x00400000;

pub const D3DX_FILTER_SRGB: u32 = 0x00600000;

pub const D3DX_FILTER_PMA_IN: u32 = 0x00800000;

pub const D3DX_FILTER_PMA_OUT: u32 = 0x01000000;

pub const D3DX_FILTER_PMA: u32 = 0x01800000;

pub const D3DX_FILTER_INVALID_BITS: u32 = 0xff80fff8;

#[repr(C)]
pub struct wic_pixel_format_entry {
    pub wic_guid: *const GUID,
    pub d3dx_pixel_format: d3dx_pixel_format_id,
}

unsafe impl Sync for wic_pixel_format_entry {}

pub const TGA_IMAGETYPE_COLORMAPPED: u8 = 1;

pub const TGA_IMAGETYPE_TRUECOLOR: u8 = 2;

pub const TGA_IMAGETYPE_GRAYSCALE: u8 = 3;

pub const TGA_IMAGETYPE_MASK: u8 = 0x07;

pub const TGA_IMAGETYPE_RLE: u8 = 8;

pub const TGA_IMAGE_RIGHTTOLEFT: u8 = 0x10;

pub const TGA_IMAGE_TOPTOBOTTOM: u8 = 0x20;

#[repr(C, packed)]
pub struct tga_header {
    pub id_length: u8,
    pub color_map_type: u8,
    pub image_type: u8,
    pub color_map_firstentry: u16,
    pub color_map_length: u16,
    pub color_map_entrysize: u8,
    pub xorigin: u16,
    pub yorigin: u16,
    pub width: u16,
    pub height: u16,
    pub depth: u8,
    pub image_descriptor: u8,
}

#[repr(C)]
pub struct dds_pixel_format_entry {
    pub dds_pixel_format: dds_pixel_format,
    pub d3dx_pixel_format: d3dx_pixel_format_id,
}

pub const DDS_RESOURCE_MISC_TEXTURECUBE: u32 = 0x04;

pub const DDS_RESOURCE_DIMENSION_TEXTURE1D: u32 = 2;

pub const DDS_RESOURCE_DIMENSION_TEXTURE2D: u32 = 3;

pub const DDS_RESOURCE_DIMENSION_TEXTURE3D: u32 = 4;

#[repr(C)]
pub struct dds_header_dxt10 {
    pub dxgi_format: u32,
    pub resource_dimension: u32,
    pub misc_flags: u32,
    pub array_size: u32,
    pub misc_flags2: u32,
}

#[repr(C)]
pub struct d3dx_file_format_signature {
    pub file_signature: *const u8,
    pub file_signature_len: u32,
    pub image_file_format: d3dx_image_file_format,
}

#[repr(C)]
pub struct argb_conversion_info {
    pub srcformat: *const pixel_format_desc,
    pub destformat: *const pixel_format_desc,
    pub srcshift: [u32; 4],
    pub destshift: [u32; 4],
    pub srcmask: [u32; 4],
    pub destmask: [u32; 4],
    pub process_channel: [i32; 4],
    pub channelmask: u32,
}

#[repr(C)]
pub struct d3dx_color_key {
    pub color_key_min: [u8; 4],
    pub color_key_max: [u8; 4],
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_validate_filter(filter: uint32_t) -> HRESULT {
    if (filter & (D3DX_FILTER_INVALID_BITS as uint32_t)) != 0
        || (filter & (0x7 as uint32_t)) == 0
        || (filter & (0x7 as uint32_t)) > (D3DX_FILTER_BOX as uint32_t)
    {
        return D3DERR_INVALIDCALL as HRESULT;
    }

    D3D_OK as HRESULT
}
unsafe extern "C" fn d3dx_conv_flags_from_filter(filter: uint32_t) -> uint32_t {
    let mut conv_flags: uint32_t = 0 as uint32_t;

    if (filter & D3DX_FILTER_PMA as uint32_t) != 0
        && (filter & D3DX_FILTER_PMA as uint32_t) != D3DX_FILTER_PMA as uint32_t
    {
        conv_flags |= if (filter & D3DX_FILTER_PMA_IN as uint32_t) != 0 {
            CONV_FLAG_PM_ALPHA_IN as uint32_t
        } else {
            CONV_FLAG_PM_ALPHA_OUT as uint32_t
        };
    }
    if (filter & D3DX_FILTER_SRGB as uint32_t) != 0
        && (filter & D3DX_FILTER_SRGB as uint32_t) != D3DX_FILTER_SRGB as uint32_t
    {
        conv_flags |= if (filter & D3DX_FILTER_SRGB_IN as uint32_t) != 0 {
            CONV_FLAG_SRGB_IN as uint32_t
        } else {
            CONV_FLAG_SRGB_OUT as uint32_t
        };
    }

    return conv_flags;
}
#[no_mangle]
pub unsafe extern "C" fn get_d3dx_pixel_format_info(format: d3dx_pixel_format_id) -> *const pixel_format_desc {
    let idx = min(format as u32, D3DX_PIXEL_FORMAT_COUNT as u32) as usize;
    core::ptr::addr_of!(formats[idx])
}
unsafe extern "C" fn d3dx_pixel_format_id_from_wic_pixel_format(guid: *const GUID) -> d3dx_pixel_format_id {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;

    while (i as usize) < ARRAY_SIZE!(wic_pixel_formats) as usize {
        if IsEqualGUID!(wic_pixel_formats[i as usize].wic_guid, guid) != false {
            return wic_pixel_formats[i as usize].d3dx_pixel_format;
        }
        i = i.wrapping_add(1);
    }

    return D3DX_PIXEL_FORMAT_COUNT as d3dx_pixel_format_id;
}
unsafe extern "C" fn wic_guid_from_d3dx_pixel_format_id(d3dx_pixel_format: d3dx_pixel_format_id) -> *const GUID {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize) < (ARRAY_SIZE!(wic_pixel_formats) as usize) {
        if wic_pixel_formats[i as usize].d3dx_pixel_format as ::core::ffi::c_uint
            == d3dx_pixel_format as ::core::ffi::c_uint
        {
            return wic_pixel_formats[i as usize].wic_guid;
        }
        i = i.wrapping_add(1);
    }
    core::ptr::null()
}
unsafe extern "C" fn dds_pixel_format_compare(pf_a: *const dds_pixel_format, pf_b: *const dds_pixel_format, check_rmask: BOOL, check_gmask: BOOL, check_bmask: BOOL, check_amask: BOOL) -> BOOL {
    ((*pf_a).bpp == (*pf_b).bpp
        && !((check_rmask != 0 && (*pf_a).rmask != (*pf_b).rmask)
            || (check_gmask != 0 && (*pf_a).gmask != (*pf_b).gmask)
            || (check_bmask != 0 && (*pf_a).bmask != (*pf_b).bmask)
            || (check_amask != 0 && (*pf_a).amask != (*pf_b).amask))) as BOOL
}
unsafe extern "C" fn d3dx_pixel_format_id_from_dds_pixel_format(pixel_format: *const dds_pixel_format) -> d3dx_pixel_format_id {
    let mut flags: DWORD = (*pixel_format).flags;
    let mut i: uint32_t;

    if flags & DDS_PF_FOURCC != 0 {
        flags = DDS_PF_FOURCC;
    }
    i = 0;
    while (i as usize) < (ARRAY_SIZE!(dds_pixel_formats) as usize) {
        let dds_pf: *const dds_pixel_format = core::ptr::addr_of!(dds_pixel_formats[i as usize].dds_pixel_format);

        if flags == (*dds_pf).flags {
            match flags & !(DDS_PF_ALPHA) {
                DDS_PF_ALPHA_ONLY => {
                    if dds_pixel_format_compare(pixel_format, dds_pf, (FALSE) as BOOL, (FALSE) as BOOL, (FALSE) as BOOL, (TRUE) as BOOL) != 0 {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                DDS_PF_FOURCC => {
                    if (*pixel_format).fourcc == (*dds_pf).fourcc {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                DDS_PF_INDEXED => {
                    if dds_pixel_format_compare(pixel_format, dds_pf, (FALSE) as BOOL, (FALSE) as BOOL, (FALSE) as BOOL, ((*pixel_format).flags & DDS_PF_ALPHA as DWORD) as BOOL) as BOOL != 0 {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                DDS_PF_RGB => {
                    if dds_pixel_format_compare(pixel_format, dds_pf, (TRUE) as BOOL, (TRUE) as BOOL, (TRUE) as BOOL, ((*pixel_format).flags & DDS_PF_ALPHA as DWORD) as BOOL) as BOOL != 0 {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                DDS_PF_LUMINANCE => {
                    if dds_pixel_format_compare(pixel_format, dds_pf, (TRUE) as BOOL, (FALSE) as BOOL, (FALSE) as BOOL, ((*pixel_format).flags & DDS_PF_ALPHA as DWORD) as BOOL) as BOOL != 0 {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                DDS_PF_BUMPLUMINANCE => {
                    if dds_pixel_format_compare(pixel_format, dds_pf, (TRUE) as BOOL, (TRUE) as BOOL, (TRUE) as BOOL, (FALSE) as BOOL) != 0 {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                DDS_PF_BUMPDUDV => {
                    if dds_pixel_format_compare(pixel_format, dds_pf, (TRUE) as BOOL, (TRUE) as BOOL, (TRUE) as BOOL, (TRUE) as BOOL) != 0 {
                        return dds_pixel_formats[i as usize].d3dx_pixel_format;
                    }
                }
                _ => {
                    assert!(0);
                }
            }
        }
        i = i.wrapping_add(1);
    }

    WARN!(
        b"Unknown pixel format (flags %#lx, fourcc %#lx, bpp %lu, r %#lx, g %#lx, b %#lx, a %#lx).\n\0".as_ptr() as PCHAR,
        (*pixel_format).flags,
        (*pixel_format).fourcc,
        (*pixel_format).bpp,
        (*pixel_format).rmask,
        (*pixel_format).gmask,
        (*pixel_format).bmask,
        (*pixel_format).amask,
    );
    D3DX_PIXEL_FORMAT_COUNT
}
unsafe extern "C" fn dds_pixel_format_from_d3dx_pixel_format_id(
    pixel_format: *mut dds_pixel_format,
    d3dx_pixel_format: d3dx_pixel_format_id,
) -> HRESULT {
    let mut pf: *const dds_pixel_format = core::ptr::null::<dds_pixel_format>();
    let mut i: uint32_t = 0;
    while (i as usize) < (ARRAY_SIZE!(dds_pixel_formats) as usize) {
        if dds_pixel_formats[i as usize].d3dx_pixel_format as ::core::ffi::c_uint
            == d3dx_pixel_format as ::core::ffi::c_uint
        {
            pf = &raw const dds_pixel_formats[i as usize].dds_pixel_format;
            break;
        }
        i = i.wrapping_add(1);
    }
    if pf.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"dds_pixel_format_from_d3dx_pixel_format_id\0" as *const u8
                    as *const ::core::ffi::c_char,
                403 as ::core::ffi::c_int,
                b"Unhandled format %#x.\n\0" as *const u8 as *const ::core::ffi::c_char,
                d3dx_pixel_format as ::core::ffi::c_uint,
            );
        }
        return E_NOTIMPL;
    }
    if !pixel_format.is_null() {
        *pixel_format = *pf;
    }
    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_pixel_format_id_from_dxgi_format(
    mut format: uint32_t,
) -> d3dx_pixel_format_id {
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM => return D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_UNORM => return D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
        DXGI_FORMAT_B8G8R8X8_UNORM => return D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
        DXGI_FORMAT_B5G6R5_UNORM => return D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
        DXGI_FORMAT_B5G5R5A1_UNORM => return D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,
        DXGI_FORMAT_B4G4R4A4_UNORM => return D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,
        DXGI_FORMAT_R10G10B10A2_UNORM => return D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,
        DXGI_FORMAT_R16G16B16A16_UNORM => return D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,
        DXGI_FORMAT_R8_UNORM => return D3DX_PIXEL_FORMAT_R8_UNORM,
        DXGI_FORMAT_R8_SNORM => return D3DX_PIXEL_FORMAT_R8_SNORM,
        DXGI_FORMAT_R8G8_UNORM => return D3DX_PIXEL_FORMAT_R8G8_UNORM,
        DXGI_FORMAT_R16_UNORM => return D3DX_PIXEL_FORMAT_R16_UNORM,
        DXGI_FORMAT_R16G16_UNORM => return D3DX_PIXEL_FORMAT_R16G16_UNORM,
        DXGI_FORMAT_A8_UNORM => return D3DX_PIXEL_FORMAT_A8_UNORM,
        DXGI_FORMAT_R16_FLOAT => return D3DX_PIXEL_FORMAT_R16_FLOAT,
        DXGI_FORMAT_R16G16_FLOAT => return D3DX_PIXEL_FORMAT_R16G16_FLOAT,
        DXGI_FORMAT_R16G16B16A16_FLOAT => return D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT,
        DXGI_FORMAT_R32_FLOAT => return D3DX_PIXEL_FORMAT_R32_FLOAT,
        DXGI_FORMAT_R32G32_FLOAT => return D3DX_PIXEL_FORMAT_R32G32_FLOAT,
        DXGI_FORMAT_R32G32B32_FLOAT => return D3DX_PIXEL_FORMAT_R32G32B32_FLOAT,
        DXGI_FORMAT_R32G32B32A32_FLOAT => return D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT,
        DXGI_FORMAT_G8R8_G8B8_UNORM => return D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM,
        DXGI_FORMAT_R8G8_B8G8_UNORM => return D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM,
        DXGI_FORMAT_BC1_UNORM => return D3DX_PIXEL_FORMAT_BC1_UNORM,
        DXGI_FORMAT_BC2_UNORM => return D3DX_PIXEL_FORMAT_BC2_UNORM,
        DXGI_FORMAT_BC3_UNORM => return D3DX_PIXEL_FORMAT_BC3_UNORM,
        DXGI_FORMAT_BC4_UNORM => return D3DX_PIXEL_FORMAT_BC4_UNORM,
        DXGI_FORMAT_BC4_SNORM => return D3DX_PIXEL_FORMAT_BC4_SNORM,
        DXGI_FORMAT_BC5_UNORM => return D3DX_PIXEL_FORMAT_BC5_UNORM,
        DXGI_FORMAT_BC5_SNORM => return D3DX_PIXEL_FORMAT_BC5_SNORM,
        DXGI_FORMAT_R8G8B8A8_SNORM => return D3DX_PIXEL_FORMAT_R8G8B8A8_SNORM,
        DXGI_FORMAT_R8G8_SNORM => return D3DX_PIXEL_FORMAT_R8G8_SNORM,
        DXGI_FORMAT_R16G16_SNORM => return D3DX_PIXEL_FORMAT_R16G16_SNORM,
        DXGI_FORMAT_R16G16B16A16_SNORM => return D3DX_PIXEL_FORMAT_R16G16B16A16_SNORM,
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
                    b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"d3dx_pixel_format_id_from_dxgi_format\0" as *const u8
                        as *const ::core::ffi::c_char,
                    453 as ::core::ffi::c_int,
                    b"Unhandled DXGI format %#x.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    format,
                );
            }
            return D3DX_PIXEL_FORMAT_COUNT;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_get_next_mip_level_size(size: *mut volume) {
    (*size).width = max((*size).width / 2, 1);
    (*size).height = max((*size).height / 2, 1);
    (*size).depth = max((*size).depth / 2, 1);
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_get_mip_level_size(size: *mut volume, level: u32) {
    let mut i: u32;
    i = 0;
    while i < level {
        d3dx_get_next_mip_level_size(size);
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_get_max_mip_levels_for_size(width: uint32_t, height: uint32_t, depth: uint32_t) -> uint32_t {
    let mut tmp: volume = volume { width: width as UINT, height: height as UINT, depth: depth as UINT };
    let mut mip_levels: uint32_t = 1;

    while !(tmp.width == 1 && tmp.height == 1 && tmp.depth == 1) {
        d3dx_get_next_mip_level_size(core::ptr::addr_of_mut!(tmp));
        mip_levels += 1;
    }

    mip_levels
}
unsafe extern "C" fn d3dx_size_is_half(src: *mut volume, dst: *mut volume) -> BOOL {
    (max((*src).width / 2, 1) == (*dst).width
        && max((*src).height / 2, 1) == (*dst).height
        && max((*src).depth / 2, 1) == (*dst).depth) as BOOL
}
unsafe extern "C" fn d3dx_size_is_pow2(size: *mut volume) -> BOOL {
    (is_pow2((*size).width) != 0 && is_pow2((*size).height) != 0 && is_pow2((*size).depth) != 0) as BOOL
}
unsafe extern "C" fn debug_volume(volume: *const volume) -> *const core::ffi::c_char {
    if volume.is_null() {
        return b"(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    return wine_dbg_sprintf(
        b"(%ux%ux%u)\0".as_ptr() as *const core::ffi::c_char,
        (*volume).width,
        (*volume).height,
        (*volume).depth,
    );
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_calculate_pixels_size(format: d3dx_pixel_format_id, width: uint32_t, height: uint32_t, pitch: *mut uint32_t, size: *mut uint32_t) -> HRESULT {
    let format_desc: *const pixel_format_desc = get_d3dx_pixel_format_info(format);

    if is_unknown_format(format_desc) != 0 {
        return E_NOTIMPL;
    }

    if (*format_desc).block_width != 1 as UINT || (*format_desc).block_height != 1 as UINT {
        *pitch = ((*format_desc).block_byte_count as uint32_t).wrapping_mul(
            max(
                1 as uint32_t,
                width
                    .wrapping_add((*format_desc).block_width as uint32_t)
                    .wrapping_sub(1 as uint32_t)
                    .wrapping_div((*format_desc).block_width as uint32_t),
            ),
        );
        *size = (*pitch).wrapping_mul(
            max(
                1 as uint32_t,
                height
                    .wrapping_add((*format_desc).block_height as uint32_t)
                    .wrapping_sub(1 as uint32_t)
                    .wrapping_div((*format_desc).block_height as uint32_t),
            ),
        );
    } else {
        *pitch = width.wrapping_mul((*format_desc).bytes_per_pixel as uint32_t);
        *size = (*pitch).wrapping_mul(height);
    }

    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_calculate_layer_pixels_size(format: d3dx_pixel_format_id, width: uint32_t, height: uint32_t, depth: uint32_t, mip_levels: uint32_t) -> uint32_t {
    let mut layer_size: uint32_t = 0;
    let mut row_pitch: uint32_t = 0;
    let mut slice_pitch: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut dims: volume = volume {
        width: width as UINT,
        height: height as UINT,
        depth: depth as UINT,
    };
    while i < mip_levels {
        if (d3dx_calculate_pixels_size(format, dims.width as uint32_t, dims.height as uint32_t, core::ptr::addr_of_mut!(row_pitch), core::ptr::addr_of_mut!(slice_pitch)) < 0) {
            return 0;
        }
        layer_size = layer_size.wrapping_add(slice_pitch.wrapping_mul(dims.depth as uint32_t));
        d3dx_get_next_mip_level_size(core::ptr::addr_of_mut!(dims));
        i = i.wrapping_add(1);
    }

    return layer_size;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_init_dds_header(
    header: *mut dds_header,
    resource_type: d3dx_resource_type,
    format: d3dx_pixel_format_id,
    size: *const volume,
    mip_levels: uint32_t,
) -> HRESULT {
    let mut hr: HRESULT;

    memset(
        header as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<dds_header>() as size_t,
    );
    (*header).signature = ('D' as i32 as BYTE as DWORD)
        | (('D' as i32 as BYTE as DWORD) << 8)
        | (('S' as i32 as BYTE as DWORD) << 16)
        | ((' ' as i32 as BYTE as DWORD) << 24);
    (*header).size = (core::mem::size_of::<dds_header>() as usize)
        .wrapping_sub(FIELD_OFFSET!(dds_header, size) as usize) as DWORD;
    hr = dds_pixel_format_from_d3dx_pixel_format_id(core::ptr::addr_of_mut!((*header).pixel_format), format);
    if hr < 0 {
        return hr;
    }

    (*header).flags = (DDS_CAPS | DDS_HEIGHT | DDS_WIDTH | DDS_PIXELFORMAT) as DWORD;
    (*header).height = (*size).height as DWORD;
    (*header).width = (*size).width as DWORD;
    (*header).caps = DDS_CAPS_TEXTURE as DWORD;
    if (*size).depth > 1 {
        (*header).flags |= DDS_DEPTH as DWORD;
        (*header).depth = (*size).depth as DWORD;
        (*header).caps2 |= DDS_CAPS2_VOLUME as DWORD;
    }

    if mip_levels > 1 {
        (*header).flags |= DDS_MIPMAPCOUNT as DWORD;
        (*header).caps |= (DDS_CAPS_MIPMAP | DDS_CAPS_COMPLEX) as DWORD;
        (*header).miplevels = mip_levels as DWORD;
    }

    if resource_type as ::core::ffi::c_uint
        == D3DX_RESOURCE_TYPE_CUBE_TEXTURE as ::core::ffi::c_uint
    {
        (*header).caps |= DDS_CAPS_COMPLEX as DWORD;
        (*header).caps2 |= (DDS_CAPS2_CUBEMAP | DDS_CAPS2_CUBEMAP_ALL_FACES) as DWORD;
    }

    if ((*header).pixel_format.flags & (DDS_PF_ALPHA as DWORD) != 0)
        || ((*header).pixel_format.flags & (DDS_PF_ALPHA_ONLY as DWORD) != 0)
    {
        (*header).caps |= DDSCAPS_ALPHA as DWORD;
    }
    if (*header).pixel_format.flags & (DDS_PF_INDEXED as DWORD) != 0 {
        (*header).caps |= DDSCAPS_PALETTE as DWORD;
    }

    return D3D_OK;
}
unsafe extern "C" fn wic_container_guid_from_d3dx_file_format(iff: d3dx_image_file_format) -> *const GUID {
    match iff as ::core::ffi::c_uint {
        D3DX_IMAGE_FILE_FORMAT_DIB | D3DX_IMAGE_FILE_FORMAT_BMP => return &raw const GUID_ContainerFormatBmp,
        D3DX_IMAGE_FILE_FORMAT_JPG => return &raw const GUID_ContainerFormatJpeg,
        D3DX_IMAGE_FILE_FORMAT_PNG => return &raw const GUID_ContainerFormatPng,
        D3DX_IMAGE_FILE_FORMAT_TIFF => return &raw const GUID_ContainerFormatTiff,
        D3DX_IMAGE_FILE_FORMAT_GIF => return &raw const GUID_ContainerFormatGif,
        D3DX_IMAGE_FILE_FORMAT_WMP => return &raw const GUID_ContainerFormatWmp,
        _ => {
            assert!(0 != 0 && !b"Unexpected file format.\0".is_empty());
            return ::core::ptr::null::<GUID>();
        }
    }
}
unsafe extern "C" fn d3dx_pixels_save_wic(
    pixels: *mut d3dx_pixels,
    fmt_desc: *const pixel_format_desc,
    image_file_format: d3dx_image_file_format,
    wic_file: *mut *mut IStream,
    wic_file_size: *mut uint32_t,
) -> HRESULT {
    let container_format: *const GUID = wic_container_guid_from_d3dx_file_format(image_file_format);
    let mut pixel_format_guid: *const GUID = wic_guid_from_d3dx_pixel_format_id((*fmt_desc).format);
    let mut wic_frame: *mut IWICBitmapFrameEncode = core::ptr::null_mut();
    let mut encoder_options: *mut IPropertyBag2 = core::ptr::null_mut();
    let mut wic_encoder: *mut IWICBitmapEncoder = core::ptr::null_mut();
    let mut wic_pixel_format: WICPixelFormatGUID = core::mem::zeroed();
    let seek: LARGE_INTEGER = core::mem::zeroed();
    let mut wic_factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut wic_palette: *mut IWICPalette = core::ptr::null_mut();
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut stream_stats: STATSTG = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    assert!(!container_format.is_null() && !pixel_format_guid.is_null());
    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION, &raw mut wic_factory);
    if hr < 0 {
        return D3DERR_INVALIDCALL;
    }

    'exit: {
        hr = IWICImagingFactory_CreateEncoder(wic_factory, container_format, core::ptr::null(), &raw mut wic_encoder);
        if hr < 0 {
            hr = D3DERR_INVALIDCALL;
            break 'exit;
        }

        hr = CreateStreamOnHGlobal(core::ptr::null_mut(), TRUE, &raw mut stream);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapEncoder_Initialize(wic_encoder, stream, WICBitmapEncoderNoCache);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapEncoder_CreateNewFrame(wic_encoder, &raw mut wic_frame, &raw mut encoder_options);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapFrameEncode_Initialize(wic_frame, encoder_options);
        if hr < 0 {
            break 'exit;
        }

        if image_file_format == D3DX_IMAGE_FILE_FORMAT_JPG {
            FIXME!(b"JPEG saving quality adjustment currently unimplemented, expect lower quality JPEG.\n\0".as_ptr() as *const core::ffi::c_char);
        }

        hr = IWICBitmapFrameEncode_SetSize(wic_frame, (*pixels).size.width, (*pixels).size.height);
        if hr < 0 {
            break 'exit;
        }

        if !(*pixels).palette.is_null() {
            let mut tmp_palette: [WICColor; 256] = [0; 256];
            let mut i: usize = 0;

            hr = IWICImagingFactory_CreatePalette(wic_factory, &raw mut wic_palette);
            if hr < 0 {
                break 'exit;
            }

            while i < (ARRAY_SIZE!(tmp_palette) as usize) {
                let pe: *const PALETTEENTRY = (*pixels).palette.add(i) as *const PALETTEENTRY;
                tmp_palette[i] = (((*pe).peFlags as WICColor) << 24)
                    | (((*pe).peRed as WICColor) << 16)
                    | (((*pe).peGreen as WICColor) << 8)
                    | ((*pe).peBlue as WICColor);
                i += 1;
            }

            hr = IWICPalette_InitializeCustom(wic_palette, tmp_palette.as_mut_ptr(), ARRAY_SIZE!(tmp_palette) as UINT);
            if hr < 0 {
                break 'exit;
            }

            hr = IWICBitmapFrameEncode_SetPalette(wic_frame, wic_palette);
            if hr < 0 {
                break 'exit;
            }
        }

        /*
         * Encode 32bpp BGRA format surfaces as 32bpp BGRX for BMP.
         * This matches the behavior of native.
         */
        if IsEqualGUID!(&raw const GUID_ContainerFormatBmp, container_format)
            && (*fmt_desc).format == D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM
        {
            pixel_format_guid = wic_guid_from_d3dx_pixel_format_id(D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM);
        }

        wic_pixel_format = *pixel_format_guid;
        hr = IWICBitmapFrameEncode_SetPixelFormat(wic_frame, &raw mut wic_pixel_format);
        if hr < 0 {
            break 'exit;
        }

        if !IsEqualGUID!(pixel_format_guid, &raw const wic_pixel_format) {
            ERR!(b"SetPixelFormat returned a different pixel format.\n\0".as_ptr() as *const core::ffi::c_char);
            hr = E_FAIL;
            break 'exit;
        }

        hr = IWICBitmapFrameEncode_WritePixels(
            wic_frame,
            (*pixels).size.height,
            (*pixels).row_pitch,
            (*pixels).slice_pitch,
            (*pixels).data as *mut BYTE,
        );
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapFrameEncode_Commit(wic_frame);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapEncoder_Commit(wic_encoder);
        if hr < 0 {
            break 'exit;
        }

        hr = IStream_Seek(stream, seek, STREAM_SEEK_SET, core::ptr::null_mut());
        if hr < 0 {
            break 'exit;
        }

        hr = IStream_Stat(stream, &raw mut stream_stats, STATFLAG_NONAME);
        if hr < 0 {
            break 'exit;
        }

        if stream_stats.cbSize.u.HighPart == 0 && stream_stats.cbSize.u.LowPart != 0 {
            *wic_file = stream;
            *wic_file_size = stream_stats.cbSize.u.LowPart as uint32_t;
        } else {
            hr = D3DXERR_INVALIDDATA;
        }
    }

    if !wic_factory.is_null() {
        IWICImagingFactory_Release(wic_factory);
    }
    if !stream.is_null() && *wic_file != stream {
        IStream_Release(stream);
    }
    if !wic_frame.is_null() {
        IWICBitmapFrameEncode_Release(wic_frame);
    }
    if !wic_palette.is_null() {
        IWICPalette_Release(wic_palette);
    }
    if !encoder_options.is_null() {
        IPropertyBag2_Release(encoder_options);
    }
    if !wic_encoder.is_null() {
        IWICBitmapEncoder_Release(wic_encoder);
    }

    return hr;
}
unsafe extern "C" fn d3dx_get_closest_d3dx_pixel_format_id(
    format_ids: *const d3dx_pixel_format_id,
    format_ids_size: uint32_t,
    format_id: d3dx_pixel_format_id,
) -> d3dx_pixel_format_id {
    let mut fmt: *const pixel_format_desc = ::core::ptr::null::<pixel_format_desc>();
    let mut curfmt: *const pixel_format_desc = ::core::ptr::null::<pixel_format_desc>();
    let mut bestfmt: *const pixel_format_desc = ::core::ptr::null::<pixel_format_desc>();
    let mut bestscore: ::core::ffi::c_int = INT_MIN;
    let mut rgb_channels: ::core::ffi::c_int = 0;
    let mut a_channel: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut alpha_only: BOOL = 0;
    let mut rgb_only: BOOL = 0;
    i = 0;
    while (i as uint32_t) < format_ids_size {
        if *format_ids.offset(i as isize) == format_id {
            return format_id;
        }
        i += 1;
    }
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d3dx_get_closest_d3dx_pixel_format_id\0" as *const u8
                as *const ::core::ffi::c_char,
            815 as ::core::ffi::c_int,
            b"Requested format is not directly supported, looking for the best alternative.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    match format_id as ::core::ffi::c_uint {
        D3DX_PIXEL_FORMAT_P8_UINT | D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM | D3DX_PIXEL_FORMAT_DXT1_UNORM
        | D3DX_PIXEL_FORMAT_DXT2_UNORM | D3DX_PIXEL_FORMAT_DXT3_UNORM | D3DX_PIXEL_FORMAT_DXT4_UNORM
        | D3DX_PIXEL_FORMAT_DXT5_UNORM => {
            fmt = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM);
        }
        _ => {
            fmt = get_d3dx_pixel_format_info(format_id);
        }
    }
    rgb_only = FALSE as BOOL;
    alpha_only = rgb_only;
    if (*fmt).a_type as ::core::ffi::c_uint != CTYPE_EMPTY as ::core::ffi::c_uint
        && (*fmt).rgb_type as ::core::ffi::c_uint
            == CTYPE_EMPTY as ::core::ffi::c_uint
    {
        alpha_only = TRUE as BOOL;
    } else if (*fmt).a_type as ::core::ffi::c_uint
        == CTYPE_EMPTY as ::core::ffi::c_uint
        && (*fmt).rgb_type as ::core::ffi::c_uint
            != CTYPE_EMPTY as ::core::ffi::c_uint
    {
        rgb_only = TRUE as BOOL;
    }
    if (*fmt).rgb_type as ::core::ffi::c_uint == CTYPE_LUMA as ::core::ffi::c_uint {
        rgb_channels = 3;
    } else {
        rgb_channels = ((*fmt).bits[1 as usize] != 0) as ::core::ffi::c_int
            + ((*fmt).bits[2 as usize] != 0) as ::core::ffi::c_int
            + ((*fmt).bits[3 as usize] != 0) as ::core::ffi::c_int;
    }
    a_channel = ((*fmt).bits[0 as usize] != 0) as ::core::ffi::c_int;
    i = 0;
    while (i as uint32_t) < format_ids_size {
        let mut cur_rgb_channels: ::core::ffi::c_int = 0;
        let mut cur_a_channel: ::core::ffi::c_int = 0;
        let mut score: ::core::ffi::c_int = 0;
        curfmt = get_d3dx_pixel_format_info(*format_ids.offset(i as isize));
        if !(is_conversion_to_supported(curfmt) == 0) {
            if !(alpha_only != 0
                && (*curfmt).a_type as ::core::ffi::c_uint
                    == CTYPE_EMPTY as ::core::ffi::c_uint)
            {
                if !(rgb_only != 0
                    && (*curfmt).rgb_type as ::core::ffi::c_uint
                        == CTYPE_EMPTY as ::core::ffi::c_uint)
                {
                    if !((*fmt).rgb_type as ::core::ffi::c_uint
                        == CTYPE_SNORM as ::core::ffi::c_uint
                        && (*curfmt).rgb_type as ::core::ffi::c_uint
                            != CTYPE_SNORM as ::core::ffi::c_uint
                        || (*fmt).rgb_type as ::core::ffi::c_uint
                            == CTYPE_SHILO as ::core::ffi::c_uint
                            && (*curfmt).rgb_type as ::core::ffi::c_uint
                                != CTYPE_SHILO as ::core::ffi::c_uint)
                    {
                        cur_rgb_channels = ((*curfmt).bits[1 as usize] != 0)
                            as ::core::ffi::c_int
                            + ((*curfmt).bits[2 as usize] != 0)
                                as ::core::ffi::c_int
                            + ((*curfmt).bits[3 as usize] != 0)
                                as ::core::ffi::c_int;
                        cur_a_channel = ((*curfmt).bits[0 as usize] != 0)
                            as ::core::ffi::c_int;
                        score = (512 as BOOL
                            * format_types_match(curfmt, fmt))
                            as ::core::ffi::c_int;
                        score -= 32
                            * abs(cur_a_channel - a_channel);
                        score -= 32
                            * abs(cur_rgb_channels - rgb_channels);
                        j = 0;
                        while j < 4 {
                            let mut diff: ::core::ffi::c_int = (*curfmt).bits[j as usize]
                                as ::core::ffi::c_int
                                - (*fmt).bits[j as usize] as ::core::ffi::c_int;
                            score -= (if diff < 0 {
                                -diff * 8
                            } else {
                                diff
                            }) * (if j == 0 {
                                1
                            } else {
                                2
                            });
                            j += 1;
                        }
                        if score > bestscore {
                            bestscore = score;
                            bestfmt = curfmt;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    return (if !bestfmt.is_null() {
        (*bestfmt).format
    } else {
        D3DX_PIXEL_FORMAT_COUNT as d3dx_pixel_format_id
    }) as d3dx_pixel_format_id;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_save_pixels_to_memory(
    src_pixels: *mut d3dx_pixels,
    src_fmt_desc: *const pixel_format_desc,
    file_format: d3dx_image_file_format,
    wrapper: *const d3dx_buffer_wrapper,
    dst_buffer: *mut d3dx_buffer,
) -> HRESULT {
    let mut dst_format: d3dx_pixel_format_id = (*src_fmt_desc).format;
    let mut dst_fmt_desc: *const pixel_format_desc;
    let mut dst_row_pitch: uint32_t = 0;
    let mut dst_slice_pitch: uint32_t = 0;
    let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
    let mut pixels: *mut uint8_t = core::ptr::null_mut();
    let mut tmp_buf: *mut uint8_t = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    memset(
        dst_buffer as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<d3dx_buffer>() as size_t,
    );
    tmp_buf = core::ptr::null_mut();
    pixels = tmp_buf;

    'exit: {
        match file_format as core::ffi::c_uint {
            D3DX_IMAGE_FILE_FORMAT_DDS => {
                hr = dds_pixel_format_from_d3dx_pixel_format_id(core::ptr::null_mut(), dst_format);
                if hr < 0 {
                    return hr;
                }
            }
            D3DX_IMAGE_FILE_FORMAT_TGA => {
                dst_format = d3dx_get_closest_d3dx_pixel_format_id(
                    &raw const tga_save_pixel_formats as *const d3dx_pixel_format_id,
                    ARRAY_SIZE!(tga_save_pixel_formats) as uint32_t,
                    dst_format,
                );
            }
            D3DX_IMAGE_FILE_FORMAT_PNG => {
                dst_format = d3dx_get_closest_d3dx_pixel_format_id(
                    &raw const png_save_pixel_formats as *const d3dx_pixel_format_id,
                    ARRAY_SIZE!(png_save_pixel_formats) as uint32_t,
                    dst_format,
                );
            }
            D3DX_IMAGE_FILE_FORMAT_JPG => {
                dst_format = d3dx_get_closest_d3dx_pixel_format_id(
                    &raw const jpg_save_pixel_formats as *const d3dx_pixel_format_id,
                    ARRAY_SIZE!(jpg_save_pixel_formats) as uint32_t,
                    dst_format,
                );
            }
            D3DX_IMAGE_FILE_FORMAT_BMP | D3DX_IMAGE_FILE_FORMAT_DIB => {
                let mut i: core::ffi::c_uint;
                i = 0 as core::ffi::c_uint;
                while (i as usize) < ARRAY_SIZE!(unimplemented_bmp_save_pixel_formats) as usize {
                    if unimplemented_bmp_save_pixel_formats[i as usize] as core::ffi::c_uint
                        == dst_format as core::ffi::c_uint
                    {
                        return E_NOTIMPL;
                    }
                    i = i.wrapping_add(1);
                }
                dst_format = d3dx_get_closest_d3dx_pixel_format_id(
                    &raw const bmp_save_pixel_formats as *const d3dx_pixel_format_id,
                    ARRAY_SIZE!(bmp_save_pixel_formats) as uint32_t,
                    dst_format,
                );
            }
            _ => {
                assert!(
                    0 != 0
                        && !(b"Unexpected file format.\0".as_ptr() as PCHAR).is_null(),
                );
                return E_FAIL;
            }
        }

        if dst_format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_COUNT as core::ffi::c_uint {
            WARN!(b"Failed to find adequate replacement format for saving.\n\0".as_ptr() as PCHAR);
            return D3DERR_INVALIDCALL;
        }

        if dst_format as core::ffi::c_uint != (*src_fmt_desc).format as core::ffi::c_uint
            && is_conversion_from_supported(src_fmt_desc) == 0
        {
            return E_NOTIMPL;
        }

        dst_fmt_desc = get_d3dx_pixel_format_info(dst_format);
        (*src_pixels).size.depth = if file_format as core::ffi::c_uint
            == D3DX_IMAGE_FILE_FORMAT_DDS as core::ffi::c_uint
        {
            (*src_pixels).size.depth
        } else {
            1
        };
        hr = d3dx_calculate_pixels_size(
            dst_format,
            (*src_pixels).size.width,
            (*src_pixels).size.height,
            &raw mut dst_row_pitch,
            &raw mut dst_slice_pitch,
        );
        if hr < 0 {
            return hr;
        }

        match file_format as core::ffi::c_uint {
            D3DX_IMAGE_FILE_FORMAT_DDS => {
                let mut header: *mut dds_header = core::ptr::null_mut();
                let mut header_size: uint32_t;

                header_size = (if is_index_format(dst_fmt_desc) != 0 {
                    core::mem::size_of::<dds_header>() + DDS_PALETTE_SIZE as usize
                } else {
                    core::mem::size_of::<dds_header>()
                }) as uint32_t;
                hr = (*wrapper)
                    .d3dx_buffer_create
                    .unwrap_unchecked()(
                    (dst_slice_pitch * (*src_pixels).size.depth) + header_size,
                    dst_buffer,
                );
                if hr < 0 {
                    return hr;
                }
                header = (*dst_buffer).buffer_data as *mut dds_header;
                pixels = ((*dst_buffer).buffer_data as *mut uint8_t).offset(header_size as isize);
                hr = d3dx_init_dds_header(
                    header,
                    D3DX_RESOURCE_TYPE_TEXTURE_2D,
                    dst_format,
                    &raw mut (*src_pixels).size,
                    1,
                );
                if hr < 0 {
                    break 'exit;
                }
                if is_index_format(dst_fmt_desc) != 0 {
                    memcpy(
                        ((*dst_buffer).buffer_data as *mut uint8_t)
                            .offset(core::mem::size_of::<dds_header>() as isize)
                            as *mut core::ffi::c_void,
                        (*src_pixels).palette as *const core::ffi::c_void,
                        DDS_PALETTE_SIZE as size_t,
                    );
                }
            }

            D3DX_IMAGE_FILE_FORMAT_TGA => {
                let mut header_0: *mut tga_header = core::ptr::null_mut();

                hr = (*wrapper)
                    .d3dx_buffer_create
                    .unwrap_unchecked()(
                    dst_slice_pitch + core::mem::size_of::<tga_header>() as uint32_t,
                    dst_buffer,
                );
                if hr < 0 {
                    return hr;
                }
                header_0 = (*dst_buffer).buffer_data as *mut tga_header;
                pixels = ((*dst_buffer).buffer_data as *mut uint8_t)
                    .offset(core::mem::size_of::<tga_header>() as isize);

                memset(
                    header_0 as *mut core::ffi::c_void,
                    0,
                    core::mem::size_of::<tga_header>() as size_t,
                );
                (*header_0).image_type = TGA_IMAGETYPE_TRUECOLOR as uint8_t;
                (*header_0).width = (*src_pixels).size.width as uint16_t;
                (*header_0).height = (*src_pixels).size.height as uint16_t;
                (*header_0).image_descriptor = TGA_IMAGE_TOPTOBOTTOM as uint8_t;
                (*header_0).depth = ((*dst_fmt_desc).bytes_per_pixel * 8) as uint8_t;
                if (*dst_fmt_desc).format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM as core::ffi::c_uint {
                    (*header_0).image_descriptor |= 0x08 as uint8_t;
                }
            }

            D3DX_IMAGE_FILE_FORMAT_PNG | D3DX_IMAGE_FILE_FORMAT_JPG | D3DX_IMAGE_FILE_FORMAT_BMP | D3DX_IMAGE_FILE_FORMAT_DIB => {
                if src_fmt_desc == dst_fmt_desc {
                    dst_pixels = *src_pixels;
                } else {
                    tmp_buf = malloc(dst_slice_pitch as size_t) as *mut uint8_t;
                    pixels = tmp_buf;
                }
            }

            _ => {}
        }

        if (*src_pixels).size.width != 0 && (*src_pixels).size.height != 0 {
            if !pixels.is_null() {
                let dst_palette: *const PALETTEENTRY = if is_index_format(dst_fmt_desc) != 0 {
                    (*src_pixels).palette
                } else {
                    core::ptr::null()
                };
                let dst_rect: RECT = RECT {
                    left: 0 as LONG,
                    top: 0 as LONG,
                    right: (*src_pixels).size.width as LONG,
                    bottom: (*src_pixels).size.height as LONG,
                };

                set_d3dx_pixels(
                    &raw mut dst_pixels,
                    pixels as *const core::ffi::c_void,
                    dst_row_pitch,
                    dst_slice_pitch,
                    dst_palette,
                    (*src_pixels).size.width,
                    (*src_pixels).size.height,
                    (*src_pixels).size.depth,
                    &raw const dst_rect,
                );

                hr = d3dx_load_pixels_from_pixels(
                    &raw mut dst_pixels,
                    dst_fmt_desc,
                    src_pixels,
                    src_fmt_desc,
                    D3DX_FILTER_NONE,
                    0,
                );
                if hr < 0 {
                    break 'exit;
                }
            }

            /* WIC path, encode the image. */
            if (*dst_buffer).buffer_data.is_null() {
                let mut wic_file: *mut IStream = core::ptr::null_mut();
                let mut buf_size: uint32_t = 0 as uint32_t;

                hr = d3dx_pixels_save_wic(
                    &raw mut dst_pixels,
                    dst_fmt_desc,
                    file_format,
                    &raw mut wic_file,
                    &raw mut buf_size,
                );
                if hr < 0 {
                    break 'exit;
                }
                hr = (*wrapper)
                    .d3dx_buffer_create
                    .unwrap_unchecked()(buf_size, dst_buffer);
                if hr < 0 {
                    IStream_Release(wic_file);
                    break 'exit;
                }

                hr = IStream_Read(
                    wic_file,
                    (*dst_buffer).buffer_data,
                    buf_size as ULONG,
                    core::ptr::null_mut(),
                );
                IStream_Release(wic_file);
                if hr < 0 {
                    break 'exit;
                }
            }
        }
        /* Return an empty buffer for size 0 images via WIC. */
        else if (*dst_buffer).buffer_data.is_null() {
            hr = (*wrapper)
                .d3dx_buffer_create
                .unwrap_unchecked()(64 as uint32_t, dst_buffer);
            if hr < 0 {
                break 'exit;
            }
        }
    }

    free(tmp_buf as *mut core::ffi::c_void);
    if hr < 0 {
        (*wrapper)
            .d3dx_buffer_destroy
            .unwrap_unchecked()(dst_buffer);
    }
    return hr;
}
unsafe extern "C" fn d3dx_get_image_file_format_from_file_signature(src_data: *const core::ffi::c_void, src_data_size: uint32_t, out_iff: *mut d3dx_image_file_format) -> BOOL {
    let mut i: core::ffi::c_uint;
    i = 0;
    while (i as usize) < (ARRAY_SIZE!(file_format_signatures) as usize) {
        let signature: *const d3dx_file_format_signature = &raw const file_format_signatures[i as usize];
        if (src_data_size >= (*signature).file_signature_len)
            && memcmp(src_data, (*signature).file_signature as *const core::ffi::c_void, (*signature).file_signature_len as size_t) == 0
        {
            *out_iff = (*signature).image_file_format;
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn dxt10_resource_dimension_to_d3dx_resource_type(resource_dimension: uint32_t) -> d3dx_resource_type {
    match resource_dimension {
        DDS_RESOURCE_DIMENSION_TEXTURE1D => return D3DX_RESOURCE_TYPE_TEXTURE_1D,
        DDS_RESOURCE_DIMENSION_TEXTURE2D => return D3DX_RESOURCE_TYPE_TEXTURE_2D,
        DDS_RESOURCE_DIMENSION_TEXTURE3D => return D3DX_RESOURCE_TYPE_TEXTURE_3D,
        _ => {}
    }
    return D3DX_RESOURCE_TYPE_UNKNOWN;
}
unsafe extern "C" fn has_extended_header(header: *const dds_header) -> BOOL {
    (((*header).pixel_format.flags & DDS_PF_FOURCC) != 0
        && (*header).pixel_format.fourcc == MAKEFOURCC('D' as u8, 'X' as u8, '1' as u8, '0' as u8) as DWORD) as BOOL
}
unsafe extern "C" fn d3dx_initialize_image_from_dds(src_data: *const core::ffi::c_void, src_data_size: uint32_t, image: *mut d3dx_image, starting_mip_level: uint32_t, flags: uint32_t) -> HRESULT {
    let mut expected_src_data_size: uint32_t = 0;
    let mut header_size: uint32_t = 0;
    let header: *const dds_header = src_data as *const dds_header;
    let mut is_indexed_fmt: BOOL = 0;
    let mut hr: HRESULT = 0;

    if (src_data_size as usize) < core::mem::size_of::<dds_header>()
        || (*header).pixel_format.size as usize != core::mem::size_of::<dds_pixel_format>()
    {
        return D3DXERR_INVALIDDATA;
    }

    is_indexed_fmt = (((*header).pixel_format.flags & DDS_PF_INDEXED) != 0) as BOOL;
    header_size = if is_indexed_fmt != 0 {
        (core::mem::size_of::<dds_header>() as uint32_t).wrapping_add(DDS_PALETTE_SIZE)
    } else {
        core::mem::size_of::<dds_header>() as uint32_t
    };

    set_volume_struct(
        &raw mut (*image).size,
        (*header).width as uint32_t,
        (*header).height as uint32_t,
        1,
    );
    (*image).mip_levels = (if (*header).miplevels != 0 {
        (*header).miplevels
    } else {
        1
    }) as uint32_t;

    if (has_extended_header(header) != 0) && ((flags & D3DX_IMAGE_SUPPORT_DXT10) != 0) {
        let dxt10: *const dds_header_dxt10 =
            (src_data as *const uint8_t).offset(header_size as isize) as *const dds_header_dxt10;

        header_size = header_size.wrapping_add(core::mem::size_of::<dds_header_dxt10>() as uint32_t);
        if src_data_size < header_size {
            return D3DXERR_INVALIDDATA;
        }

        (*image).format = d3dx_pixel_format_id_from_dxgi_format((*dxt10).dxgi_format);
        if (*image).format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_COUNT as core::ffi::c_uint {
            return D3DXERR_INVALIDDATA;
        }

        if (*dxt10).misc_flags2 != 0 {
            ERR!(
                b"Invalid misc_flags2 field %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                (*dxt10).misc_flags2,
            );
            return D3DXERR_INVALIDDATA;
        }

        (*image).image_file_format = D3DX_IMAGE_FILE_FORMAT_DDS_DXT10;
        (*image).size.depth = if ((*header).flags & DDS_DEPTH) != 0 {
            max((*header).depth, 1)
        } else {
            1
        };
        (*image).layer_count = max(1, (*dxt10).array_size);
        (*image).resource_type = dxt10_resource_dimension_to_d3dx_resource_type((*dxt10).resource_dimension);
        if ((*dxt10).misc_flags & DDS_RESOURCE_MISC_TEXTURECUBE) != 0 {
            if (*image).resource_type as core::ffi::c_uint != D3DX_RESOURCE_TYPE_TEXTURE_2D as core::ffi::c_uint {
                return D3DXERR_INVALIDDATA;
            }
            (*image).resource_type = D3DX_RESOURCE_TYPE_CUBE_TEXTURE;
            (*image).layer_count = (*image).layer_count.wrapping_mul(6);
        }
    } else {
        (*image).format = d3dx_pixel_format_id_from_dds_pixel_format(&raw const (*header).pixel_format);
        if (*image).format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_COUNT as core::ffi::c_uint {
            return D3DXERR_INVALIDDATA;
        }
        if (flags & D3DX_IMAGE_SUPPORT_DXT10) != 0
            && ((*image).format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_DXT2_UNORM as core::ffi::c_uint
                || (*image).format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_DXT4_UNORM as core::ffi::c_uint)
        {
            if (*image).format as core::ffi::c_uint == D3DX_PIXEL_FORMAT_DXT2_UNORM as core::ffi::c_uint {
                (*image).format = D3DX_PIXEL_FORMAT_DXT3_UNORM;
            } else {
                (*image).format = D3DX_PIXEL_FORMAT_DXT5_UNORM;
            }
        }

        (*image).image_file_format = D3DX_IMAGE_FILE_FORMAT_DDS;
        (*image).layer_count = 1;
        if ((*header).flags & DDS_DEPTH) != 0 {
            (*image).size.depth = max((*header).depth, 1);
            (*image).resource_type = D3DX_RESOURCE_TYPE_TEXTURE_3D;
        } else if ((*header).caps2 & DDS_CAPS2_CUBEMAP) != 0 {
            if ((*header).caps2 & DDS_CAPS2_CUBEMAP_ALL_FACES) != DDS_CAPS2_CUBEMAP_ALL_FACES {
                WARN!(b"Tried to load a partial cubemap DDS file.\n\0".as_ptr() as *const core::ffi::c_char);
                return D3DXERR_INVALIDDATA;
            }

            (*image).layer_count = 6;
            (*image).resource_type = D3DX_RESOURCE_TYPE_CUBE_TEXTURE;
        } else {
            (*image).resource_type = D3DX_RESOURCE_TYPE_TEXTURE_2D;
        }
    }

    (*image).layer_pitch = d3dx_calculate_layer_pixels_size(
        (*image).format,
        (*image).size.width as uint32_t,
        (*image).size.height as uint32_t,
        (*image).size.depth as uint32_t,
        (*image).mip_levels,
    );
    if (*image).layer_pitch == 0 {
        return D3DXERR_INVALIDDATA;
    }
    expected_src_data_size = (*image)
        .layer_pitch
        .wrapping_mul((*image).layer_count)
        .wrapping_add(header_size);
    if src_data_size < expected_src_data_size {
        let dxt10_info_only_flags: uint32_t = D3DX_IMAGE_INFO_ONLY | D3DX_IMAGE_SUPPORT_DXT10;

        WARN!(
            b"File is too short %u, expected at least %u bytes.\n\0".as_ptr() as *const core::ffi::c_char,
            src_data_size,
            expected_src_data_size,
        );
        if (flags & dxt10_info_only_flags) != dxt10_info_only_flags {
            return D3DXERR_INVALIDDATA;
        }
    }

    (*image).palette = if is_indexed_fmt != 0 {
        (src_data as *mut uint8_t).offset(core::mem::size_of::<dds_header>() as isize) as *mut PALETTEENTRY
    } else {
        core::ptr::null_mut::<PALETTEENTRY>()
    };
    (*image).pixels = (src_data as *mut BYTE).offset(header_size as isize);
    if starting_mip_level != 0 && ((*image).mip_levels > 1) {
        let mut i: uint32_t;
        let mut row_pitch: uint32_t = 0;
        let mut slice_pitch: uint32_t = 0;
        let mut initial_mip_levels: uint32_t = 0;
        let initial_size: volume = (*image).size;

        initial_mip_levels = (*image).mip_levels;
        i = 0;
        while i < starting_mip_level {
            hr = d3dx_calculate_pixels_size(
                (*image).format,
                (*image).size.width as uint32_t,
                (*image).size.height as uint32_t,
                &raw mut row_pitch,
                &raw mut slice_pitch,
            );
            if hr < 0 {
                return hr;
            }

            (*image).pixels = (*image)
                .pixels
                .offset(slice_pitch.wrapping_mul((*image).size.depth as uint32_t) as isize);
            d3dx_get_next_mip_level_size(&raw mut (*image).size);
            (*image).mip_levels = (*image).mip_levels.wrapping_sub(1);
            if (*image).mip_levels == 1 {
                break;
            }
            i = i.wrapping_add(1);
        }
    }

    return D3D_OK;
}
unsafe extern "C" fn convert_dib_to_bmp(data: *mut *const core::ffi::c_void, size: *mut UINT) -> BOOL {
    let mut header_size: ULONG;
    let mut count: ULONG = 0;
    let mut offset: ULONG;
    let mut header: *mut BITMAPFILEHEADER;
    let mut new_data: *mut BYTE;
    let mut new_size: UINT;

    if *size < 4 {
        return (FALSE) as BOOL;
    }
    header_size = *(*data as *const ULONG);
    if *size < header_size {
        return (FALSE) as BOOL;
    }

    if header_size == (core::mem::size_of::<BITMAPINFOHEADER>()) as u32
        || header_size == (core::mem::size_of::<BITMAPV4HEADER>()) as u32
        || header_size == (core::mem::size_of::<BITMAPV5HEADER>()) as u32
        || header_size == 64
    {
        let info_header = *data as *mut BITMAPINFOHEADER;
        count = (*info_header).biClrUsed as ULONG;

        if count == 0 && ((*info_header).biBitCount as i32) <= 8 {
            count = (1 << (*info_header).biBitCount as i32) as ULONG;
        }

        offset = (core::mem::size_of::<BITMAPFILEHEADER>() as ULONG)
            .wrapping_add(header_size)
            .wrapping_add((core::mem::size_of::<RGBQUAD>() as ULONG).wrapping_mul(count));

        if (*info_header).biSize == (core::mem::size_of::<BITMAPINFOHEADER>()) as u32
            && (*info_header).biCompression == BI_BITFIELDS
        {
            offset = offset.wrapping_add(3 as ULONG * core::mem::size_of::<DWORD>() as ULONG);
        }
    } else if header_size == (core::mem::size_of::<BITMAPCOREHEADER>()) as u32 {
        let core_header = *data as *mut BITMAPCOREHEADER;

        if ((*core_header).bcBitCount as i32) <= 8 {
            count = (1 << (*core_header).bcBitCount as i32) as ULONG;
        }

        offset = (core::mem::size_of::<BITMAPFILEHEADER>() as ULONG)
            .wrapping_add(header_size)
            .wrapping_add((core::mem::size_of::<RGBTRIPLE>() as ULONG).wrapping_mul(count));
    } else {
        return (FALSE) as BOOL;
    }

    new_size = (*size).wrapping_add((core::mem::size_of::<BITMAPFILEHEADER>()) as _) as UINT;
    new_data = malloc(new_size as usize) as *mut BYTE;
    if new_data.is_null() {
        return (FALSE) as BOOL;
    }
    CopyMemory!(
        new_data.add(core::mem::size_of::<BITMAPFILEHEADER>() as usize) as *mut core::ffi::c_void,
        *data,
        *size as usize,
    );

    header = new_data as *mut BITMAPFILEHEADER;
    (*header).bfType = 0x4d42 as WORD;
    (*header).bfSize = new_size as DWORD;
    (*header).bfReserved1 = 0 as WORD;
    (*header).bfReserved2 = 0 as WORD;
    (*header).bfOffBits = offset as DWORD;

    *data = new_data as *const core::ffi::c_void;
    *size = new_size as UINT;

    return (TRUE) as BOOL;
}
unsafe extern "C" fn image_is_argb(frame: *mut IWICBitmapFrameDecode, image: *mut d3dx_image) -> BOOL {
    let mut size: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut buffer: *mut BYTE = ::core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if (*image).format as ::core::ffi::c_uint != D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM as ::core::ffi::c_uint
        || (*image).image_file_format as ::core::ffi::c_uint
            != D3DX_IMAGE_FILE_FORMAT_BMP as ::core::ffi::c_uint
    {
        return (FALSE) as BOOL;
    }

    size = (*image)
        .size
        .width
        .wrapping_mul((*image).size.height)
        .wrapping_mul(4 as UINT) as ::core::ffi::c_uint;
    buffer = malloc(size as size_t) as *mut BYTE;
    if buffer.is_null() {
        return (FALSE) as BOOL;
    }

    hr = IWICBitmapFrameDecode_CopyPixels(
        frame,
        core::ptr::null::<WICRect>(),
        (*image).size.width.wrapping_mul(4 as UINT),
        size as UINT,
        buffer,
    );
    if hr < 0 {
        ERR!(b"Failed to copy pixels, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(buffer as *mut ::core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    i = 0 as ::core::ffi::c_uint;
    while i < (*image).size.width.wrapping_mul((*image).size.height) {
        if *buffer.offset(
            i.wrapping_mul(4 as ::core::ffi::c_uint)
                .wrapping_add(3 as ::core::ffi::c_uint) as isize,
        ) != 0
        {
            free(buffer as *mut ::core::ffi::c_void);
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    free(buffer as *mut ::core::ffi::c_void);
    (FALSE as i32)
}
#[no_mangle]
pub unsafe extern "C" fn debug_d3dx_image_file_format(format: d3dx_image_file_format) -> *const core::ffi::c_char {
    match format {
        D3DX_IMAGE_FILE_FORMAT_BMP => return b"D3DX_IMAGE_FILE_FORMAT_BMP\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_JPG => return b"D3DX_IMAGE_FILE_FORMAT_JPG\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_TGA => return b"D3DX_IMAGE_FILE_FORMAT_TGA\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_PNG => return b"D3DX_IMAGE_FILE_FORMAT_PNG\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_DDS => return b"D3DX_IMAGE_FILE_FORMAT_DDS\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_PPM => return b"D3DX_IMAGE_FILE_FORMAT_PPM\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_DIB => return b"D3DX_IMAGE_FILE_FORMAT_DIB\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_HDR => return b"D3DX_IMAGE_FILE_FORMAT_HDR\0".as_ptr() as *const core::ffi::c_char,
        D3DX_IMAGE_FILE_FORMAT_PFM => return b"D3DX_IMAGE_FILE_FORMAT_PFM\0".as_ptr() as *const core::ffi::c_char,
        _ => return b"unrecognized\0".as_ptr() as *const core::ffi::c_char,
    }
}
unsafe extern "C" fn d3dx_image_wic_frame_decode(image: *mut d3dx_image, wic_factory: *mut IWICImagingFactory, bitmap_frame: *mut IWICBitmapFrameDecode) -> HRESULT {
    let mut fmt_desc: *const pixel_format_desc;
    let mut row_pitch: uint32_t = 0;
    let mut slice_pitch: uint32_t = 0;
    let mut wic_palette: *mut IWICPalette = core::ptr::null_mut();
    let mut palette: *mut PALETTEENTRY = core::ptr::null_mut();
    let mut colors: *mut WICColor = core::ptr::null_mut();
    let mut buffer: *mut BYTE = core::ptr::null_mut();
    let mut hr: HRESULT;

    fmt_desc = get_d3dx_pixel_format_info((*image).format);
    hr = d3dx_calculate_pixels_size((*image).format, (*image).size.width as uint32_t, (*image).size.height as uint32_t, &raw mut row_pitch, &raw mut slice_pitch);
    if hr < 0 {
        return hr;
    }

    buffer = malloc(slice_pitch as size_t) as *mut BYTE;
    if buffer.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = IWICBitmapFrameDecode_CopyPixels(bitmap_frame, core::ptr::null(), row_pitch as UINT, slice_pitch as UINT, buffer);
    if hr < 0 {
        free(buffer as *mut core::ffi::c_void);
        return hr;
    }

    'exit: {
        if is_index_format(fmt_desc) != 0 {
            let mut nb_colors: uint32_t = 0;
            let mut i: uint32_t = 0;

            hr = IWICImagingFactory_CreatePalette(wic_factory, &raw mut wic_palette);
            if hr < 0 {
                break 'exit;
            }

            hr = IWICBitmapFrameDecode_CopyPalette(bitmap_frame, wic_palette);
            if hr < 0 {
                break 'exit;
            }

            hr = IWICPalette_GetColorCount(wic_palette, &raw mut nb_colors);
            if hr < 0 {
                break 'exit;
            }

            colors = malloc((nb_colors as size_t).wrapping_mul(::core::mem::size_of::<WICColor>() + 0 * (0 as usize))) as *mut WICColor;
            palette = malloc((256 as size_t).wrapping_mul(::core::mem::size_of::<PALETTEENTRY>() + 0 * (0 as usize))) as *mut PALETTEENTRY;
            if colors.is_null() || palette.is_null() {
                hr = E_OUTOFMEMORY;
                break 'exit;
            }

            hr = IWICPalette_GetColors(wic_palette, nb_colors as UINT, colors, &raw mut nb_colors);
            if hr < 0 {
                break 'exit;
            }

            i = 0 as uint32_t;
            while i < nb_colors {
                (*palette.add(i as usize)).peRed = ((*colors.add(i as usize)) >> 16 & 0xff) as BYTE;
                (*palette.add(i as usize)).peGreen = ((*colors.add(i as usize)) >> 8 & 0xff) as BYTE;
                (*palette.add(i as usize)).peBlue = ((*colors.add(i as usize)) & 0xff) as BYTE;
                (*palette.add(i as usize)).peFlags = ((*colors.add(i as usize)) >> 24 & 0xff) as BYTE;
                i = i.wrapping_add(1);
            }
            if nb_colors < 256 {
                memset(
                    palette.add(nb_colors as usize) as *mut core::ffi::c_void,
                    0xff as core::ffi::c_int,
                    (::core::mem::size_of::<PALETTEENTRY>() as size_t).wrapping_mul((256 as uint32_t).wrapping_sub(nb_colors) as size_t),
                );
            }
        }

        (*image).pixels = buffer;
        (*image).image_buf = buffer as *mut core::ffi::c_void;
        (*image).palette = palette;
        (*image).image_palette = palette;
    }

    free(colors as *mut core::ffi::c_void);
    if (*image).image_buf != buffer as *mut core::ffi::c_void {
        free(buffer as *mut core::ffi::c_void);
    }
    if (*image).image_palette != palette {
        free(palette as *mut core::ffi::c_void);
    }
    if !wic_palette.is_null() {
        IWICPalette_Release(wic_palette);
    }

    return hr;
}
unsafe extern "C" fn d3dx_initialize_image_from_wic(src_data: *const core::ffi::c_void, src_data_size: uint32_t, image: *mut d3dx_image, d3dx_file_format: d3dx_image_file_format, flags: uint32_t) -> HRESULT {
    let container_format_guid: *const GUID = wic_container_guid_from_d3dx_file_format(d3dx_file_format);
    let mut bitmap_frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut bitmap_decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut wic_factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut pixel_format: WICPixelFormatGUID = core::mem::zeroed();
    let mut wic_stream: *mut IWICStream = core::ptr::null_mut();
    let mut frame_count: uint32_t = 0;
    let mut hr: HRESULT = 0;

    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION, &mut wic_factory);
    if hr < 0 {
        return hr;
    }

    'exit: {
        hr = IWICImagingFactory_CreateDecoder(wic_factory, container_format_guid, core::ptr::null(), &mut bitmap_decoder);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICImagingFactory_CreateStream(wic_factory, &mut wic_stream);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICStream_InitializeFromMemory(wic_stream, src_data as *mut BYTE, src_data_size as DWORD);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapDecoder_Initialize(bitmap_decoder, wic_stream as *mut IStream, 0);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapDecoder_GetFrameCount(bitmap_decoder, &mut frame_count);
        if hr < 0 || (hr >= 0 && frame_count == 0) {
            hr = D3DXERR_INVALIDDATA;
            break 'exit;
        }

        (*image).image_file_format = d3dx_file_format;
        hr = IWICBitmapDecoder_GetFrame(bitmap_decoder, 0, &mut bitmap_frame);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapFrameDecode_GetSize(bitmap_frame, &mut (*image).size.width, &mut (*image).size.height);
        if hr < 0 {
            break 'exit;
        }

        hr = IWICBitmapFrameDecode_GetPixelFormat(bitmap_frame, &mut pixel_format);
        if hr < 0 {
            break 'exit;
        }

        (*image).format = d3dx_pixel_format_id_from_wic_pixel_format(&mut pixel_format);
        let unsupported = match (*image).format {
            D3DX_PIXEL_FORMAT_P2_UINT => (*image).image_file_format == D3DX_IMAGE_FILE_FORMAT_BMP,
            D3DX_PIXEL_FORMAT_COUNT => true,
            _ => false,
        };
        if unsupported {
            WARN!(
                b"Unsupported pixel format %s.\n\0".as_ptr() as PCHAR,
                debugstr_guid(&mut pixel_format),
            );
            hr = D3DXERR_INVALIDDATA;
            break 'exit;
        }

        /* D3DX10/D3DX11 ignore alpha channels in X8 bitmaps. */
        if (flags & D3DX_IMAGE_SUPPORT_DXT10) == 0 && image_is_argb(bitmap_frame, image) != 0 {
            (*image).format = D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM;
        }

        if (flags & D3DX_IMAGE_INFO_ONLY) == 0 {
            hr = d3dx_image_wic_frame_decode(image, wic_factory, bitmap_frame);
            if hr < 0 {
                break 'exit;
            }
        }

        (*image).size.depth = 1;
        (*image).mip_levels = 1;
        (*image).layer_count = 1;
        (*image).resource_type = D3DX_RESOURCE_TYPE_TEXTURE_2D;
    }

    if !bitmap_frame.is_null() {
        IWICBitmapFrameDecode_Release(bitmap_frame);
    }
    if !bitmap_decoder.is_null() {
        IWICBitmapDecoder_Release(bitmap_decoder);
    }
    if !wic_stream.is_null() {
        IWICStream_Release(wic_stream);
    }
    IWICImagingFactory_Release(wic_factory);

    hr
}
unsafe extern "C" fn d3dx_get_tga_format_for_bpp(bpp: uint8_t) -> d3dx_pixel_format_id {
    let bpp_c = bpp as core::ffi::c_int;
    if bpp_c == 15 {
        return D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM;
    }
    if bpp_c == 16 {
        return D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM;
    }
    if bpp_c == 24 {
        return D3DX_PIXEL_FORMAT_B8G8R8_UNORM;
    }
    if bpp_c == 32 {
        return D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM;
    }
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_WARN as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"d3dx_get_tga_format_for_bpp\0" as *const u8
                as *const core::ffi::c_char,
            1617 as core::ffi::c_int,
            b"Unhandled bpp %u for targa.\n\0" as *const u8
                as *const core::ffi::c_char,
            bpp_c,
        );
    }
    D3DX_PIXEL_FORMAT_COUNT
}
unsafe extern "C" fn d3dx_image_tga_rle_decode_row(src: *mut *const uint8_t, mut src_bytes_left: uint32_t, row_width: uint32_t, bytes_per_pixel: uint32_t, dst_row: *mut uint8_t) -> HRESULT {
    let mut src_ptr: *const uint8_t = *src;
    let mut pixel_count: uint32_t = 0 as uint32_t;
    while src_bytes_left != 0 && pixel_count != row_width {
        let mut rle_count: uint32_t = ((*src_ptr.add(0 as usize) as uint32_t) & (0x7f as uint32_t)).wrapping_add(1 as uint32_t);
        let mut rle_packet_size: uint32_t = 1 as uint32_t;

        rle_packet_size = rle_packet_size.wrapping_add(
            if ((*src_ptr.add(0 as usize) as uint32_t) & (0x80 as uint32_t)) != 0 {
                bytes_per_pixel
            } else {
                bytes_per_pixel.wrapping_mul(rle_count)
            },
        );
        if rle_packet_size > src_bytes_left || pixel_count.wrapping_add(rle_count) > row_width {
            return D3DXERR_INVALIDDATA as HRESULT;
        }

        if ((*src_ptr.add(0 as usize) as uint32_t) & (0x80 as uint32_t)) != 0 {
            let mut i: uint32_t = 0 as uint32_t;
            while i < rle_count {
                memcpy(
                    dst_row.add(pixel_count.wrapping_add(i).wrapping_mul(bytes_per_pixel) as usize) as *mut core::ffi::c_void,
                    src_ptr.add(1 as usize) as *const core::ffi::c_void,
                    bytes_per_pixel as usize,
                );
                i = i.wrapping_add(1);
            }
        } else {
            memcpy(
                dst_row.add(pixel_count.wrapping_mul(bytes_per_pixel) as usize) as *mut core::ffi::c_void,
                src_ptr.add(1 as usize) as *const core::ffi::c_void,
                rle_packet_size.wrapping_sub(1 as uint32_t) as usize,
            );
        }

        src_ptr = src_ptr.add(rle_packet_size as usize);
        src_bytes_left = src_bytes_left.wrapping_sub(rle_packet_size);
        pixel_count = pixel_count.wrapping_add(rle_count);
    }
    if pixel_count != row_width {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    *src = src_ptr;
    return D3D_OK as HRESULT;
}
unsafe extern "C" fn d3dx_image_tga_decode(src_data: *const ::core::ffi::c_void, src_data_size: uint32_t, src_header_size: uint32_t, image: *mut d3dx_image) -> HRESULT {
    let fmt_desc: *const pixel_format_desc = get_d3dx_pixel_format_info((*image).format);
    let header: *const tga_header = src_data as *const tga_header;
    let right_to_left: BOOL = ((*header).image_descriptor as ::core::ffi::c_int & (TGA_IMAGE_RIGHTTOLEFT as i32) != 0) as BOOL;
    let bottom_to_top: BOOL = ((*header).image_descriptor as ::core::ffi::c_int & (TGA_IMAGE_TOPTOBOTTOM as i32) == 0) as BOOL;
    let is_rle: BOOL = ((*header).image_type as ::core::ffi::c_int & (TGA_IMAGETYPE_RLE as i32) != 0) as BOOL;
    let mut img_buf: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut src_row: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut row_pitch: uint32_t = 0;
    let mut slice_pitch: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut palette: *mut PALETTEENTRY = ::core::ptr::null_mut::<PALETTEENTRY>();
    let mut src_pos: *const uint8_t = ::core::ptr::null::<uint8_t>();
    let mut hr: HRESULT = 0;

    hr = d3dx_calculate_pixels_size(
        (*image).format,
        (*image).size.width as uint32_t,
        (*image).size.height as uint32_t,
        core::ptr::addr_of_mut!(row_pitch),
        core::ptr::addr_of_mut!(slice_pitch),
    );
    if hr < 0 {
        return hr;
    }

    /* File is too small. */
    if is_rle == 0 && src_header_size.wrapping_add(slice_pitch) > src_data_size {
        return D3DXERR_INVALIDDATA;
    }

    'exit: {
        if (*image).format == D3DX_PIXEL_FORMAT_P8_UINT {
            let src_palette: *const uint8_t = (src_data as *const uint8_t)
                .offset(::core::mem::size_of::<tga_header>() as isize)
                .offset((*header).id_length as isize);
            let image_map_size: volume = volume {
                width: (*header).color_map_length as UINT,
                height: 1,
                depth: 1,
            };
            let mut src_row_pitch: uint32_t = 0;
            let mut src_slice_pitch: uint32_t = 0;
            let mut dst_row_pitch: uint32_t = 0;
            let mut dst_slice_pitch: uint32_t = 0;
            let mut src_desc: *const pixel_format_desc = ::core::ptr::null::<pixel_format_desc>();
            let mut dst_desc: *const pixel_format_desc = ::core::ptr::null::<pixel_format_desc>();

            palette = malloc(
                (::core::mem::size_of::<PALETTEENTRY>() as size_t).wrapping_mul(256 as size_t),
            ) as *mut PALETTEENTRY;
            if palette.is_null() {
                return E_OUTOFMEMORY;
            }

            /*
             * Convert from a TGA colormap to PALETTEENTRY. TGA is BGRA,
             * PALETTEENTRY is RGBA.
             */
            src_desc = get_d3dx_pixel_format_info(d3dx_get_tga_format_for_bpp((*header).color_map_entrysize));
            hr = d3dx_calculate_pixels_size(
                (*src_desc).format,
                (*header).color_map_length as uint32_t,
                1,
                core::ptr::addr_of_mut!(src_row_pitch),
                core::ptr::addr_of_mut!(src_slice_pitch),
            );
            if hr < 0 {
                break 'exit;
            }

            dst_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
            d3dx_calculate_pixels_size(
                (*dst_desc).format,
                256,
                1,
                core::ptr::addr_of_mut!(dst_row_pitch),
                core::ptr::addr_of_mut!(dst_slice_pitch),
            );
            convert_argb_pixels(
                src_palette,
                src_row_pitch as UINT,
                src_slice_pitch as UINT,
                &image_map_size as *const volume,
                src_desc,
                palette as *mut BYTE,
                dst_row_pitch as UINT,
                dst_slice_pitch as UINT,
                &image_map_size as *const volume,
                dst_desc,
                ::core::ptr::null::<d3dx_color_key>(),
                ::core::ptr::null::<PALETTEENTRY>(),
                0,
            );

            /* Initialize unused palette entries to 0xff. */
            if ((*header).color_map_length as ::core::ffi::c_int) < 256 {
                memset(
                    palette.offset((*header).color_map_length as isize) as *mut ::core::ffi::c_void,
                    0xff,
                    (::core::mem::size_of::<PALETTEENTRY>() as size_t).wrapping_mul(
                        (256 - (*header).color_map_length as ::core::ffi::c_int) as size_t,
                    ),
                );
            }
        }

        if is_rle == 0 && bottom_to_top == 0 && right_to_left == 0 {
            (*image).pixels = (src_data as *mut uint8_t).offset(src_header_size as isize) as *mut BYTE;
            (*image).image_palette = palette;
            (*image).palette = palette;
            return D3D_OK;
        }

        img_buf = malloc(slice_pitch as size_t) as *mut uint8_t;
        if img_buf.is_null() {
            hr = E_OUTOFMEMORY;
            break 'exit;
        }

        /* Allocate an extra row to use as a temporary buffer. */
        if is_rle != 0 {
            src_row = malloc(row_pitch as size_t) as *mut uint8_t;
            if src_row.is_null() {
                hr = E_OUTOFMEMORY;
                break 'exit;
            }
        }

        src_pos = (src_data as *const uint8_t).offset(src_header_size as isize);
        i = 0;
        while i < (*image).size.height as uint32_t {
            let dst_row_idx: uint32_t = if bottom_to_top != 0 {
                ((*image).size.height as uint32_t)
                    .wrapping_sub(i)
                    .wrapping_sub(1)
            } else {
                i
            };
            let dst_row: *mut uint8_t = img_buf.offset(dst_row_idx.wrapping_mul(row_pitch) as isize);

            if is_rle != 0 {
                hr = d3dx_image_tga_rle_decode_row(
                    core::ptr::addr_of_mut!(src_pos),
                    src_data_size.wrapping_sub(src_pos.offset_from(src_data as *const uint8_t) as uint32_t),
                    (*image).size.width as uint32_t,
                    (*fmt_desc).bytes_per_pixel as uint32_t,
                    src_row,
                );
                if hr < 0 {
                    break 'exit;
                }
            } else {
                src_row = src_pos as *mut uint8_t;
                src_pos = src_pos.offset(row_pitch as isize);
            }

            if right_to_left != 0 {
                let mut src_pixel: *const uint8_t = src_row.offset(
                    (*image).size.width.wrapping_sub(1).wrapping_mul((*fmt_desc).bytes_per_pixel)
                        as isize,
                ) as *const uint8_t;
                let mut dst_pixel: *mut uint8_t = dst_row;
                let mut j: uint32_t = 0;

                while j < (*image).size.width as uint32_t {
                    memcpy(
                        dst_pixel as *mut ::core::ffi::c_void,
                        src_pixel as *const ::core::ffi::c_void,
                        (*fmt_desc).bytes_per_pixel as size_t,
                    );
                    src_pixel = src_pixel.offset(-((*fmt_desc).bytes_per_pixel as isize));
                    dst_pixel = dst_pixel.offset((*fmt_desc).bytes_per_pixel as isize);
                    j = j.wrapping_add(1);
                }
            } else {
                memcpy(
                    dst_row as *mut ::core::ffi::c_void,
                    src_row as *const ::core::ffi::c_void,
                    row_pitch as size_t,
                );
            }
            i = i.wrapping_add(1);
        }

        (*image).image_buf = img_buf as *mut ::core::ffi::c_void;
        (*image).pixels = img_buf as *mut BYTE;
        (*image).image_palette = palette;
        (*image).palette = palette;
    }

    if is_rle != 0 {
        free(src_row as *mut ::core::ffi::c_void);
    }
    if !img_buf.is_null() && (*image).image_buf != img_buf as *mut ::core::ffi::c_void {
        free(img_buf as *mut ::core::ffi::c_void);
    }
    if !palette.is_null() && (*image).image_palette != palette {
        free(palette as *mut ::core::ffi::c_void);
    }

    return hr;
}
unsafe extern "C" fn d3dx_initialize_image_from_tga(src_data: *const ::core::ffi::c_void, src_data_size: uint32_t, image: *mut d3dx_image, flags: uint32_t) -> HRESULT {
    let header = src_data as *const tga_header;
    let mut expected_header_size: uint32_t = ::core::mem::size_of::<tga_header>() as uint32_t;

    if (src_data_size as usize) < ::core::mem::size_of::<tga_header>() {
        return D3DXERR_INVALIDDATA;
    }

    expected_header_size = expected_header_size.wrapping_add((*header).id_length as uint32_t);
    expected_header_size = expected_header_size.wrapping_add(
        ((*header).color_map_length as uint32_t).wrapping_mul(
            (((*header).color_map_entrysize as uint32_t + 7) / CHAR_BIT)
        )
    );
    if src_data_size < expected_header_size {
        return D3DXERR_INVALIDDATA;
    }

    if (*header).color_map_type != 0
        && ((*header).color_map_type as ::core::ffi::c_int > 1 as ::core::ffi::c_int
            || (*header).color_map_length == 0
            || (d3dx_get_tga_format_for_bpp((*header).color_map_entrysize) as ::core::ffi::c_uint
                == D3DX_PIXEL_FORMAT_COUNT as ::core::ffi::c_uint))
    {
        return D3DXERR_INVALIDDATA;
    }

    let image_type = (*header).image_type as ::core::ffi::c_int & TGA_IMAGETYPE_MASK as ::core::ffi::c_int;
    if image_type == TGA_IMAGETYPE_COLORMAPPED as ::core::ffi::c_int {
        if (*header).depth as ::core::ffi::c_int != 8 as ::core::ffi::c_int
            || (*header).color_map_type == 0
        {
            return D3DXERR_INVALIDDATA;
        }
        (*image).format = D3DX_PIXEL_FORMAT_P8_UINT;
    } else if image_type == TGA_IMAGETYPE_TRUECOLOR as ::core::ffi::c_int {
        (*image).format = d3dx_get_tga_format_for_bpp((*header).depth);
        if (*image).format as ::core::ffi::c_uint == D3DX_PIXEL_FORMAT_COUNT as ::core::ffi::c_uint {
            return D3DXERR_INVALIDDATA;
        }
    } else if image_type == TGA_IMAGETYPE_GRAYSCALE as ::core::ffi::c_int {
        if (*header).depth as ::core::ffi::c_int != 8 as ::core::ffi::c_int {
            return D3DXERR_INVALIDDATA;
        }
        (*image).format = D3DX_PIXEL_FORMAT_L8_UNORM;
    } else {
        return D3DXERR_INVALIDDATA;
    }

    set_volume_struct(
        core::ptr::addr_of_mut!((*image).size),
        (*header).width as uint32_t,
        (*header).height as uint32_t,
        1,
    );
    (*image).mip_levels = 1;
    (*image).layer_count = 1;
    (*image).resource_type = D3DX_RESOURCE_TYPE_TEXTURE_2D;
    (*image).image_file_format = D3DX_IMAGE_FILE_FORMAT_TGA;

    if (flags & D3DX_IMAGE_INFO_ONLY) == 0 {
        return d3dx_image_tga_decode(src_data, src_data_size, expected_header_size, image);
    }

    D3D_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_image_init(src_data: *const core::ffi::c_void, src_data_size: uint32_t, image: *mut d3dx_image, starting_mip_level: uint32_t, flags: uint32_t) -> HRESULT {
    let mut iff: d3dx_image_file_format = D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD;
    let mut hr: HRESULT = 0;

    if src_data.is_null() || src_data_size == 0 || image.is_null() {
        return D3DERR_INVALIDCALL;
    }

    memset(image as *mut core::ffi::c_void, 0 as _, core::mem::size_of::<d3dx_image>() as _);
    if d3dx_get_image_file_format_from_file_signature(src_data, src_data_size, &raw mut iff) == 0 {
        let mut src_image_size: uint32_t = src_data_size;
        let mut src_image: *const core::ffi::c_void = src_data;

        if convert_dib_to_bmp(&raw mut src_image, &raw mut src_image_size) != 0 {
            hr = d3dx_image_init(src_image, src_image_size, image, starting_mip_level, flags);
            free(src_image as *mut core::ffi::c_void);
            if hr >= 0 {
                (*image).image_file_format = D3DX_IMAGE_FILE_FORMAT_DIB;
            }
            return hr;
        }

        /* Last resort, try TGA. */
        return d3dx_initialize_image_from_tga(src_data, src_data_size, image, flags);
    }

    match iff as core::ffi::c_uint {
        D3DX_IMAGE_FILE_FORMAT_BMP
        | D3DX_IMAGE_FILE_FORMAT_JPG
        | D3DX_IMAGE_FILE_FORMAT_PNG
        | D3DX_IMAGE_FILE_FORMAT_TIFF
        | D3DX_IMAGE_FILE_FORMAT_GIF
        | D3DX_IMAGE_FILE_FORMAT_WMP => {
            hr = d3dx_initialize_image_from_wic(src_data, src_data_size, image, iff, flags);
        }
        D3DX_IMAGE_FILE_FORMAT_DDS => {
            hr = d3dx_initialize_image_from_dds(src_data, src_data_size, image, starting_mip_level, flags);
        }
        D3DX_IMAGE_FILE_FORMAT_PPM
        | D3DX_IMAGE_FILE_FORMAT_HDR
        | D3DX_IMAGE_FILE_FORMAT_PFM => {
            WARN!(b"Unsupported file format %s.\n\0".as_ptr() as *const core::ffi::c_char, debug_d3dx_image_file_format(iff));
            hr = E_NOTIMPL;
        }
        D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD => {
            ERR!(b"Unrecognized file format.\n\0".as_ptr() as *const core::ffi::c_char);
            hr = D3DXERR_INVALIDDATA;
        }
        _ => {
            assert!(0);
            return E_FAIL;
        }
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_image_cleanup(image: *mut d3dx_image) {
    free((*image).image_buf);
    free((*image).image_palette as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_image_get_pixels(image: *mut d3dx_image, layer: uint32_t, mip_level: uint32_t, pixels: *mut d3dx_pixels) -> HRESULT {
    let mut mip_level_size: volume = (*image).size;
    let mut pixels_ptr: *const BYTE = (*image).pixels;
    let mut row_pitch: uint32_t = 0;
    let mut slice_pitch: uint32_t = row_pitch;
    let mut i: uint32_t = 0;
    let mut unaligned_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hr: HRESULT = S_OK;

    if mip_level >= (*image).mip_levels {
        if ((*__wine_dbch___default).flags as core::ffi::c_int)
            & ((1 as core::ffi::c_int) << __WINE_DBCL_ERR as core::ffi::c_int)
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_ERR;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0".as_ptr() as *const core::ffi::c_char,
                b"d3dx_image_get_pixels\0".as_ptr() as *const core::ffi::c_char,
                1925 as core::ffi::c_int,
                b"Tried to retrieve mip level %u, but image only has %u mip levels.\n\0".as_ptr() as *const core::ffi::c_char,
                mip_level,
                (*image).mip_levels,
            );
        }
        return E_FAIL;
    }

    if layer >= (*image).layer_count {
        if ((*__wine_dbch___default).flags as core::ffi::c_int)
            & ((1 as core::ffi::c_int) << __WINE_DBCL_ERR as core::ffi::c_int)
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_ERR;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0".as_ptr() as *const core::ffi::c_char,
                b"d3dx_image_get_pixels\0".as_ptr() as *const core::ffi::c_char,
                1931 as core::ffi::c_int,
                b"Tried to retrieve layer %u, but image only has %u layers.\n\0".as_ptr() as *const core::ffi::c_char,
                layer,
                (*image).layer_count,
            );
        }
        return E_FAIL;
    }

    row_pitch = 0;
    slice_pitch = row_pitch;
    i = 0;
    while i < (*image).mip_levels {
        hr = d3dx_calculate_pixels_size(
            (*image).format,
            mip_level_size.width,
            mip_level_size.height,
            &raw mut row_pitch,
            &raw mut slice_pitch,
        );
        if hr < 0 {
            return hr;
        }

        if i == mip_level {
            break;
        }

        pixels_ptr = pixels_ptr.offset(
            slice_pitch.wrapping_mul(mip_level_size.depth as uint32_t) as isize,
        );
        d3dx_get_next_mip_level_size(&raw mut mip_level_size);
        i = i.wrapping_add(1);
    }

    pixels_ptr = pixels_ptr.offset(layer.wrapping_mul((*image).layer_pitch) as isize);
    SetRect(
        &raw mut unaligned_rect,
        0,
        0,
        mip_level_size.width as core::ffi::c_int,
        mip_level_size.height as core::ffi::c_int,
    );
    set_d3dx_pixels(
        pixels,
        pixels_ptr as *const core::ffi::c_void,
        row_pitch,
        slice_pitch,
        (*image).palette,
        mip_level_size.width as uint32_t,
        mip_level_size.height as uint32_t,
        mip_level_size.depth as uint32_t,
        &raw mut unaligned_rect,
    );

    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "C" fn float_32_to_16(in_0: f32) -> u16 {
    let mut exp: i32 = 0;
    let mut origexp: i32;
    let mut tmp: f32 = fabsf(in_0);
    let mut sign: i32 = (copysignf(1, in_0) < (0 as f32)) as i32;
    let mut mantissa: u32;
    let mut ret: u16;

    /* Deal with special numbers */
    if isinf(in_0) != 0 {
        return if sign != 0 { 0xffff } else { 0x7fff };
    }
    if isnan(in_0) != 0 {
        return if sign != 0 { 0xffff } else { 0x7fff };
    }
    if in_0 == 0.0f32 {
        return if sign != 0 { 0x8000 } else { 0x0000 };
    }

    if tmp < (((1 as u32) << 10) as f32) {
        loop {
            tmp *= 2.0f32;
            exp -= 1;
            if !(tmp < (((1 as u32) << 10) as f32)) {
                break;
            }
        }
    } else if tmp >= (((1 as u32) << 11) as f32) {
        loop {
            tmp /= 2.0f32;
            exp += 1;
            if !(tmp >= (((1 as u32) << 11) as f32)) {
                break;
            }
        }
    }

    exp += 10; /* Normalize the mantissa */
    exp += 15; /* Exponent is encoded with excess 15 */

    origexp = exp;

    mantissa = tmp as u32;
    if (tmp - (mantissa as f32) == 0.5f32 && mantissa % 2 == 1) || /* round half to even */
        (tmp - (mantissa as f32) > 0.5f32)
    {
        mantissa = mantissa.wrapping_add(1); /* round to nearest, away from zero */
    }
    if mantissa == 2048 {
        mantissa = 1024;
        exp += 1;
    }

    if exp > 31 {
        /* too big */
        ret = 0x7fff; /* INF */
    } else if exp <= 0 {
        let mut rounding: u32 = 0;

        /* Denormalized half float */

        /* return 0x0000 (=0.0) for numbers too small to represent in half floats */
        if exp < -(11) {
            return if sign != 0 { 0x8000 } else { 0x0000 };
        }

        exp = origexp;

        /* the 13 extra bits from single precision are used for rounding */
        mantissa = (tmp * (((1 as u32) << 13) as f32)) as u32;
        mantissa >>= 1 - exp; /* denormalize */

        mantissa = mantissa.wrapping_sub(!(mantissa >> 13) & 1); /* round half to even */
        /* remove 13 least significant bits to get half float precision */
        mantissa >>= 12;
        rounding = mantissa & 1;
        mantissa >>= 1;

        ret = mantissa.wrapping_add(rounding) as u16;
    } else {
        ret = (((exp << 10) as u32) | (mantissa & 0x3ff)) as u16;
    }

    ret |= (((if sign != 0 { 1 } else { 0 }) << 15)) as u16; /* Add the sign */
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn float_16_to_32(in_0: u16) -> f32 {
    let s: u16 = in_0 & 0x8000;
    let e: u16 = (in_0 & 0x7C00) >> 10;
    let m: u16 = in_0 & 0x3FF;
    let sgn: f32 = if s != 0 { -1.0f32 } else { 1.0f32 };
    if e == 0 {
        if m == 0 {
            return sgn * 0.0f32;
        } else {
            return sgn
                * powf(2, -14.0f32)
                * (m as f32 / 1024.0f32);
        }
    } else {
        return sgn
            * powf(2, e as f32 - 15.0f32)
            * (1.0f32 + (m as f32 / 1024.0f32));
    }
}
unsafe extern "C" fn init_argb_conversion_info(srcformat: *const pixel_format_desc, destformat: *const pixel_format_desc, info: *mut argb_conversion_info) {
    let mut i: UINT;
    ZeroMemory!(core::ptr::addr_of_mut!((*info).process_channel) as *mut core::ffi::c_void, 4 as usize * core::mem::size_of::<BOOL>());
    (*info).channelmask = 0 as DWORD;

    (*info).srcformat = srcformat;
    (*info).destformat = destformat;

    i = 0 as UINT;
    while i < 4 as UINT {
        (*info).srcshift[i as usize] = ((*srcformat).shift[i as usize] as core::ffi::c_int
            + max(
                (*srcformat).bits[i as usize] as core::ffi::c_int - (*destformat).bits[i as usize] as core::ffi::c_int,
                0 as core::ffi::c_int,
            )) as DWORD;

        (*info).destshift[i as usize] = ((*destformat).shift[i as usize] as core::ffi::c_int
            + max(
                (*destformat).bits[i as usize] as core::ffi::c_int - (*srcformat).bits[i as usize] as core::ffi::c_int,
                0 as core::ffi::c_int,
            )) as DWORD;

        (*info).srcmask[i as usize] = (((1 as core::ffi::c_int)
            << (*srcformat).bits[i as usize] as core::ffi::c_int)
            - 1 as (core::ffi::c_int)
            << (*srcformat).shift[i as usize] as core::ffi::c_int) as DWORD;
        (*info).destmask[i as usize] = (((1 as core::ffi::c_int)
            << (*destformat).bits[i as usize] as core::ffi::c_int)
            - 1 as (core::ffi::c_int)
            << (*destformat).shift[i as usize] as core::ffi::c_int) as DWORD;

        if (*destformat).bits[i as usize] != 0 {
            if (*srcformat).bits[i as usize] != 0 {
                (*info).process_channel[i as usize] = TRUE as BOOL;
            } else {
                (*info).channelmask |= (*info).destmask[i as usize];
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn get_relevant_argb_components(info: *const argb_conversion_info, col: *const BYTE, out: *mut DWORD) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint;
    let mut component: ::core::ffi::c_uint;
    let mut mask: ::core::ffi::c_uint;
    while i < 4 {
        if !((*info).process_channel[i as usize] == 0) {
            component = 0;
            mask = (*info).srcmask[i as usize] as ::core::ffi::c_uint;
            j = 0;
            while j < 4 && mask != 0 {
                if (*info).srcshift[i as usize] < j.wrapping_mul(8) {
                    component |= ((*col.offset(j as isize) as ::core::ffi::c_uint) & mask)
                        .wrapping_shl(
                            (j as DWORD)
                                .wrapping_mul(8)
                                .wrapping_sub((*info).srcshift[i as usize]),
                        );
                } else {
                    component |= ((*col.offset(j as isize) as ::core::ffi::c_uint) & mask)
                        .wrapping_shr(
                            (*info).srcshift[i as usize]
                                .wrapping_sub(j.wrapping_mul(8)),
                        );
                }
                mask >>= 8;
                j = j.wrapping_add(1);
            }
            *out.offset(i as isize) = component as DWORD;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn d3dx_clamp(value: f32, min_value: f32, max_value: f32) -> f32 {
    if isnan(value as ::core::ffi::c_double) != 0 {
        return max_value;
    }
    if value < min_value {
        min_value
    } else if value > max_value {
        max_value
    } else {
        value
    }
}
unsafe extern "C" fn make_argb_color(info: *const argb_conversion_info, in_: *const DWORD) -> DWORD {
    let mut i: UINT = 0 as UINT;
    let mut val: DWORD = 0 as DWORD;
    while i < 4 as UINT {
        if (*info).process_channel[i as usize] != 0 {
            let mut shift: core::ffi::c_int = (*info).destshift[i as usize] as core::ffi::c_int;
            while shift > (*(*info).destformat).shift[i as usize] as core::ffi::c_int {
                val |= *in_.add(i as usize) << shift;
                shift -= (*(*info).srcformat).bits[i as usize] as core::ffi::c_int;
            }
            val |= (*in_.add(i as usize)
                >> ((*(*info).destformat).shift[i as usize] as core::ffi::c_int - shift))
                << ((*(*info).destformat).shift[i as usize] as core::ffi::c_int);
        }
        i = i.wrapping_add(1);
    }
    val |= (*info).channelmask;
    val
}
unsafe extern "C" fn get_range_for_component_type(type_: component_type) -> range {
    match type_ {
        CTYPE_SNORM | CTYPE_SHILO => {
            return RANGE_SNORM;
        }
        CTYPE_LUMA | CTYPE_INDEX | CTYPE_UNORM => {
            return RANGE_UNORM;
        }
        CTYPE_EMPTY | CTYPE_FLOAT => {
            return RANGE_FULL;
        }
        _ => {
            assert!(0);
            return RANGE_FULL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn format_to_d3dx_color(format: *const pixel_format_desc, src: *const BYTE, palette: *const PALETTEENTRY, dst: *mut d3dx_color) {
    let mut mask: DWORD = 0;
    let mut tmp: DWORD = 0;
    let mut c: u32;
    (*dst).rgb_range = get_range_for_component_type((*format).rgb_type);
    (*dst).a_range = get_range_for_component_type((*format).a_type);
    c = 0;
    while c < 4 {
        let dst_ctype: u32 = if c == 0 { (*format).a_type as u32 } else { (*format).rgb_type as u32 };
        static component_offsets: [u32; 4] = [
            3,
            0,
            1,
            2,
        ];
        let dst_component: *mut f32 = core::ptr::addr_of_mut!((*dst).value.x).add(component_offsets[c as usize] as usize);

        if (*format).bits[c as usize] != 0 {
            mask = !0 >> (32 - (*format).bits[c as usize] as u32);

            let n = min(
                core::mem::size_of::<DWORD>(),
                (((*format).shift[c as usize] as usize % 8)
                    + (*format).bits[c as usize] as usize
                    + 7)
                    / 8,
            );
            memcpy(
                core::ptr::addr_of_mut!(tmp) as *mut core::ffi::c_void,
                src.add((*format).shift[c as usize] as usize / 8) as *const core::ffi::c_void,
                n,
            );
            tmp = (tmp >> ((*format).shift[c as usize] as u32 % 8)) & mask;

            match dst_ctype {
                CTYPE_FLOAT => {
                    if (*format).bits[c as usize] as u32 == 16 {
                        *dst_component = float_16_to_32(tmp as u16);
                    } else {
                        *dst_component = *(core::ptr::addr_of_mut!(tmp) as *mut f32);
                    }
                }
                CTYPE_INDEX => {
                    *dst_component = *(core::ptr::addr_of!((*palette.add(tmp as usize)).peRed) as *const BYTE)
                        .add(component_offsets[c as usize] as usize) as f32
                        / 255.0f32;
                }
                CTYPE_LUMA | CTYPE_UNORM => {
                    *dst_component = tmp as f32 / mask as f32;
                }
                CTYPE_SHILO | CTYPE_SNORM => {
                    let sign_bit: uint32_t = (1 as uint32_t)
                        << ((*format).bits[c as usize] as u32 - 1);
                    let mut tmp_extended: uint32_t = if (tmp & sign_bit) != 0 {
                        tmp | !(sign_bit.wrapping_sub(1))
                    } else {
                        tmp
                    };

                    if tmp == sign_bit {
                        tmp_extended |= 1;
                    }

                    *dst_component = (tmp_extended as i32) as f32
                        / (sign_bit.wrapping_sub(1)) as f32;
                }
                _ => {}
            }
        } else if dst_ctype == CTYPE_LUMA {
            assert!((*format).bits[1 as usize] != 0);
            *dst_component = (*dst).value.x;
        } else if dst_ctype == CTYPE_SHILO {
            let cx_val: f32;

            assert!(
                ((*format).bits[1 as usize] != 0
                    && (*format).bits[2 as usize] != 0
                    && c == 3),
            );
            cx_val = 1.0f32 - (*dst).value.x * (*dst).value.x - (*dst).value.y * (*dst).value.y;
            if cx_val <= 0.0f32 || cx_val > 1.0f32 {
                *dst_component = 0.0f32;
            } else {
                *dst_component = sqrtf(cx_val);
            }
        } else {
            *dst_component = 1.0f32;
        }
        c = c.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn format_from_d3dx_color(format: *const pixel_format_desc, src: *const d3dx_color, dst: *mut BYTE) {
    let mut v: DWORD = 0;
    let mut mask32: DWORD = 0;
    let mut c: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;

    memset(dst as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, (*format).bytes_per_pixel as usize);

    c = 0 as ::core::ffi::c_uint;
    while c < 4 as ::core::ffi::c_uint {
        let dst_ctype: component_type = (if c == 0 {
            (*format).a_type as ::core::ffi::c_uint
        } else {
            (*format).rgb_type as ::core::ffi::c_uint
        }) as component_type;
        static component_offsets: [::core::ffi::c_uint; 4] = [
            3,
            0,
            1,
            2,
        ];
        let src_component: ::core::ffi::c_float =
            *(core::ptr::addr_of!((*src).value.x)).offset(component_offsets[c as usize] as isize);
        let src_range: range = (if c == 0 {
            (*src).a_range as ::core::ffi::c_uint
        } else {
            (*src).rgb_range as ::core::ffi::c_uint
        }) as range;

        if !((*format).bits[c as usize] == 0) {
            mask32 = (!(0 as ::core::ffi::c_uint)
                >> (32 as ::core::ffi::c_uint - (*format).bits[c as usize] as ::core::ffi::c_uint))
                as DWORD;

            match dst_ctype as ::core::ffi::c_uint {
                CTYPE_FLOAT => {
                    if (*format).bits[c as usize] as ::core::ffi::c_uint == 16 as ::core::ffi::c_uint {
                        v = float_32_to_16(src_component) as DWORD;
                    } else {
                        v = *(core::ptr::addr_of!(src_component) as *const DWORD);
                    }
                }
                CTYPE_LUMA => {
                    let mut val: ::core::ffi::c_float = (*src).value.x * 0.2125f32
                        + (*src).value.y * 0.7154f32
                        + (*src).value.z * 0.0721f32;

                    if src_range == RANGE_SNORM as ::core::ffi::c_uint {
                        val = (val + 1.0f32) / 2.0f32;
                    }

                    v = (d3dx_clamp(val, 0.0f32, 1.0f32)
                        * (((1 as ::core::ffi::c_uint) << (*format).bits[c as usize] as ::core::ffi::c_uint)
                            .wrapping_sub(1 as ::core::ffi::c_uint)) as ::core::ffi::c_float
                        + 0.5f32) as DWORD;
                }
                CTYPE_UNORM => {
                    let mut val_0: ::core::ffi::c_float = src_component;

                    if src_range == RANGE_SNORM as ::core::ffi::c_uint {
                        val_0 = (val_0 + 1.0f32) / 2.0f32;
                    }

                    v = (d3dx_clamp(val_0, 0.0f32, 1.0f32)
                        * (((1 as ::core::ffi::c_uint) << (*format).bits[c as usize] as ::core::ffi::c_uint)
                            .wrapping_sub(1 as ::core::ffi::c_uint)) as ::core::ffi::c_float
                        + 0.5f32) as DWORD;
                }
                CTYPE_SNORM => {
                    let max_value: uint32_t = ((1 as uint32_t)
                        << ((*format).bits[c as usize] as uint32_t - 1 as uint32_t))
                        .wrapping_sub(1 as uint32_t);
                    let mut val_1: ::core::ffi::c_float = src_component;

                    if src_range == RANGE_UNORM as ::core::ffi::c_uint {
                        val_1 = val_1 * 2.0f32 - 1.0f32;
                    }

                    v = (d3dx_clamp(val_1, -1.0f32, 1.0f32) * max_value as ::core::ffi::c_float
                        + 0.5f32) as DWORD;
                }
                CTYPE_INDEX | CTYPE_SHILO => {
                    assert!(0 != 0);
                }
                _ => {
                    v = 0 as DWORD;
                }
            }

            i = ((*format).shift[c as usize] as ::core::ffi::c_uint / 8 as ::core::ffi::c_uint)
                * 8 as ::core::ffi::c_uint;
            while i < ((*format).shift[c as usize] as ::core::ffi::c_uint + (*format).bits[c as usize] as ::core::ffi::c_uint) {
                let mut mask: BYTE = 0;
                let mut byte: BYTE = 0;

                if (*format).shift[c as usize] as ::core::ffi::c_uint > i {
                    mask = (mask32 << ((*format).shift[c as usize] as ::core::ffi::c_uint).wrapping_sub(i)) as BYTE;
                    byte = ((v << ((*format).shift[c as usize] as ::core::ffi::c_uint).wrapping_sub(i)) & mask as DWORD) as BYTE;
                } else {
                    mask = (mask32 >> i.wrapping_sub((*format).shift[c as usize] as ::core::ffi::c_uint)) as BYTE;
                    byte = ((v >> i.wrapping_sub((*format).shift[c as usize] as ::core::ffi::c_uint)) & mask as DWORD) as BYTE;
                }

                *dst.offset((i / 8 as ::core::ffi::c_uint) as isize) |= byte;
                i = i.wrapping_add(8 as ::core::ffi::c_uint);
            }
        }
        c = c.wrapping_add(1);
    }
}
unsafe extern "C" fn debug_d3dx_color_key(color_key: *const d3dx_color_key) -> *const ::core::ffi::c_char {
    if color_key.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    wine_dbg_sprintf(
        b"(0x%02x->0x%02x)-(0x%02x->0x%02x)-(0x%02x->0x%02x)-(0x%02x->0x%02x)\0".as_ptr() as *const ::core::ffi::c_char,
        (*color_key).color_key_min[0] as ::core::ffi::c_int,
        (*color_key).color_key_max[0] as ::core::ffi::c_int,
        (*color_key).color_key_min[1] as ::core::ffi::c_int,
        (*color_key).color_key_max[1] as ::core::ffi::c_int,
        (*color_key).color_key_min[2] as ::core::ffi::c_int,
        (*color_key).color_key_max[2] as ::core::ffi::c_int,
        (*color_key).color_key_min[3] as ::core::ffi::c_int,
        (*color_key).color_key_max[3] as ::core::ffi::c_int,
    )
}
unsafe extern "C" fn d3dx_init_color_key(src_fmt: *const pixel_format_desc, color_key: uint32_t, color_key_out: *mut d3dx_color_key) {
    let mut i: ::core::ffi::c_uint = 0;
    while i < 4 {
        let src_ctype: ::core::ffi::c_uint = if i == 0 {
            (*src_fmt).a_type as ::core::ffi::c_uint
        } else {
            (*src_fmt).rgb_type as ::core::ffi::c_uint
        };
        let channel_bits: uint8_t = if src_ctype == CTYPE_LUMA {
            (*src_fmt).bits[1 as usize]
        } else {
            (*src_fmt).bits[i as usize]
        };
        let ck_channel: uint8_t = ((color_key >> (24 - (i * 8)))
            & 0xff) as uint8_t;
        let mut slop: ::core::ffi::c_float;
        let mut channel_conv: ::core::ffi::c_float;
        let mut unique_values: ::core::ffi::c_float;

        if channel_bits == 0 {
            (*color_key_out).color_key_min[i as usize] = 0x00 as uint8_t;
            (*color_key_out).color_key_max[i as usize] = 0xff as uint8_t;
            i = i.wrapping_add(1);
            continue;
        }

        if src_ctype == CTYPE_FLOAT
            || (src_ctype == CTYPE_SNORM && channel_bits as ::core::ffi::c_int > 8)
            || (src_ctype != CTYPE_SNORM && channel_bits as ::core::ffi::c_int >= 8)
        {
            (*color_key_out).color_key_max[i as usize] = ck_channel;
            (*color_key_out).color_key_min[i as usize] = (*color_key_out).color_key_max[i as usize];
            i = i.wrapping_add(1);
            continue;
        }

        channel_conv = ck_channel as ::core::ffi::c_float / 255.0f32;
        if src_ctype == CTYPE_SNORM {
            let max_value: uint32_t = ((1 as uint32_t)
                << (channel_bits as uint32_t - 1))
                .wrapping_sub(1);

            unique_values = ((1 as ::core::ffi::c_uint) << channel_bits)
                .wrapping_sub(2) as ::core::ffi::c_float;
            channel_conv = channel_conv * 2.0f32 - 1.0f32;
            channel_conv = rintf(channel_conv * max_value as ::core::ffi::c_float)
                / max_value as ::core::ffi::c_float;
            channel_conv = (channel_conv + 1.0f32) / 2.0f32;
        } else {
            unique_values = ((1 as ::core::ffi::c_uint) << channel_bits)
                .wrapping_sub(1) as ::core::ffi::c_float;
            channel_conv = rintf(channel_conv * unique_values) / unique_values;
        }

        channel_conv = channel_conv * 255.0f32;
        slop = (255.0f32 - unique_values) / unique_values / 2.0f32;
        (*color_key_out).color_key_min[i as usize] =
            rintf(d3dx_clamp(channel_conv - slop, 0.0f32, 255.0f32)) as uint8_t;
        (*color_key_out).color_key_max[i as usize] =
            rintf(d3dx_clamp(channel_conv + slop, 0.0f32, 255.0f32)) as uint8_t;

        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn copy_pixels(
    src: *const BYTE,
    src_row_pitch: UINT,
    src_slice_pitch: UINT,
    dst: *mut BYTE,
    dst_row_pitch: UINT,
    dst_slice_pitch: UINT,
    size: *const volume,
    format: *const pixel_format_desc,
) {
    let mut row: UINT;
    let mut slice: UINT;
    let mut dst_addr: *mut BYTE;
    let mut src_addr: *const BYTE;
    let row_block_count: UINT = (*size)
        .width
        .wrapping_add((*format).block_width)
        .wrapping_sub(1 as UINT)
        .wrapping_div((*format).block_width);
    let row_count: UINT = (*size)
        .height
        .wrapping_add((*format).block_height)
        .wrapping_sub(1 as UINT)
        .wrapping_div((*format).block_height);

    slice = 0 as UINT;
    while slice < (*size).depth {
        src_addr = src.offset(slice.wrapping_mul(src_slice_pitch) as isize);
        dst_addr = dst.offset(slice.wrapping_mul(dst_slice_pitch) as isize);

        row = 0 as UINT;
        while row < row_count {
            memcpy(
                dst_addr as *mut ::core::ffi::c_void,
                src_addr as *const ::core::ffi::c_void,
                row_block_count.wrapping_mul((*format).block_byte_count) as size_t,
            );
            src_addr = src_addr.offset(src_row_pitch as isize);
            dst_addr = dst_addr.offset(dst_row_pitch as isize);
            row = row.wrapping_add(1);
        }
        slice = slice.wrapping_add(1);
    }
}
unsafe extern "C" fn premultiplied_alpha_from_straight_alpha(vec: *mut vec4) {
    (*vec).x *= (*vec).w;
    (*vec).y *= (*vec).w;
    (*vec).z *= (*vec).w;
}
unsafe extern "C" fn straight_alpha_from_premultiplied_alpha(vec: *mut vec4) {
    (*vec).x = if (*vec).w == 0.0f32 {
        0.0f32
    } else {
        (*vec).x / (*vec).w
    };
    (*vec).y = if (*vec).w == 0.0f32 {
        0.0f32
    } else {
        (*vec).y / (*vec).w
    };
    (*vec).z = if (*vec).w == 0.0f32 {
        0.0f32
    } else {
        (*vec).z / (*vec).w
    };
}
unsafe extern "C" fn srgb_from_linear_rgb(vec: *mut vec4) {
    (*vec).x = powf((*vec).x, 1.0f32 / 2.2f32);
    (*vec).y = powf((*vec).y, 1.0f32 / 2.2f32);
    (*vec).z = powf((*vec).z, 1.0f32 / 2.2f32);
}
unsafe extern "C" fn linear_rgb_from_srgb(vec: *mut vec4) {
    (*vec).x = powf((*vec).x, 2.2f32);
    (*vec).y = powf((*vec).y, 2.2f32);
    (*vec).z = powf((*vec).z, 2.2f32);
}
unsafe extern "C" fn check_color_key(color: *mut d3dx_color, color_key: *const d3dx_color_key, ck_format: *const pixel_format_desc) {
    let mut tmp: d3dx_color = *color;
    let mut ck_pixel: DWORD = 0;
    let mut i: ::core::ffi::c_uint;

    format_from_d3dx_color(ck_format, &mut tmp as *mut d3dx_color, &mut ck_pixel as *mut DWORD as *mut BYTE);
    i = 0;
    while i < 4 {
        let ck_channel: uint8_t = ((ck_pixel >> (24 - (i * 8))) & 0xff) as uint8_t;

        if (ck_channel < (*color_key).color_key_min[i as usize]) || (ck_channel > (*color_key).color_key_max[i as usize]) {
            break;
        }
        i += 1;
    }

    if i == 4 {
        tmp.value.x = 0.0f32;
        tmp.value.y = 0.0f32;
        tmp.value.z = 0.0f32;
        tmp.value.w = 0.0f32;
    }

    *color = tmp;
}
unsafe extern "C" fn linear_color_from_format(format: *const pixel_format_desc, src: *const uint8_t, palette: *const PALETTEENTRY, color_key: *const d3dx_color_key, conv_flags: uint32_t, dst: *mut d3dx_color) {
    let ck_format: *const pixel_format_desc = if !color_key.is_null() { get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM) } else { core::ptr::null() };

    format_to_d3dx_color(format, src as *const BYTE, palette, dst);
    if (conv_flags & CONV_FLAG_PM_ALPHA_IN) != 0 {
        straight_alpha_from_premultiplied_alpha(core::ptr::addr_of_mut!((*dst).value));
    }
    if (conv_flags & CONV_FLAG_SRGB_IN) != 0 {
        linear_rgb_from_srgb(core::ptr::addr_of_mut!((*dst).value));
    }
    if !color_key.is_null() {
        check_color_key(dst, color_key, ck_format);
    }
}
unsafe extern "C" fn format_from_linear_color(format: *const pixel_format_desc, src: *const d3dx_color, conv_flags: uint32_t, dst: *mut uint8_t) {
    let mut color: d3dx_color = *src;
    if (conv_flags & CONV_FLAG_SRGB_OUT as uint32_t) != 0 {
        srgb_from_linear_rgb(&raw mut color.value);
    }
    if (conv_flags & CONV_FLAG_PM_ALPHA_OUT as uint32_t) != 0 {
        premultiplied_alpha_from_straight_alpha(&raw mut color.value);
    }
    format_from_d3dx_color(format, &raw mut color, dst as *mut BYTE);
}
unsafe extern "C" fn convert_argb_pixel(src_ptr: *const uint8_t, src_fmt: *const pixel_format_desc, dst_ptr: *mut uint8_t, dst_fmt: *const pixel_format_desc, palette: *const PALETTEENTRY, conv_info: *mut argb_conversion_info, color_key: *const d3dx_color_key, ck_format: *const pixel_format_desc, ck_conv_info: *mut argb_conversion_info, conv_flags: uint32_t) {
    let mut i: core::ffi::c_uint = 0;
    if format_types_match(src_fmt, dst_fmt) != 0
        && (*src_fmt).bytes_per_pixel <= 4 as UINT
        && (*dst_fmt).bytes_per_pixel <= 4 as UINT
        && conv_flags == 0
    {
        let mut channels: [DWORD; 4] = [0; 4];
        let mut val: DWORD = 0;

        get_relevant_argb_components(conv_info, src_ptr as *const BYTE, channels.as_mut_ptr());
        val = make_argb_color(conv_info, channels.as_mut_ptr());

        if !color_key.is_null() {
            let mut ck_pixel: DWORD = 0;

            get_relevant_argb_components(ck_conv_info, src_ptr as *const BYTE, channels.as_mut_ptr());
            ck_pixel = make_argb_color(ck_conv_info, channels.as_mut_ptr());
            i = 0 as core::ffi::c_uint;
            while i < 4 as core::ffi::c_uint {
                let ck_channel: uint8_t = ((ck_pixel >> (24 as core::ffi::c_uint).wrapping_sub(i.wrapping_mul(8 as core::ffi::c_uint)))
                    & 0xff as DWORD) as uint8_t;

                if (ck_channel as core::ffi::c_int) < (*color_key).color_key_min[i as usize] as core::ffi::c_int
                    || (ck_channel as core::ffi::c_int) > (*color_key).color_key_max[i as usize] as core::ffi::c_int
                {
                    break;
                }
                i = i.wrapping_add(1);
            }
            if i == 4 as core::ffi::c_uint {
                val = 0 as DWORD;
            }
        }
        memcpy(
            dst_ptr as *mut core::ffi::c_void,
            &val as *const DWORD as *const core::ffi::c_void,
            (*dst_fmt).bytes_per_pixel as usize,
        );
    } else {
        let mut color: d3dx_color = d3dx_color {
            value: vec4 {
                x: 0.,
                y: 0.,
                z: 0.,
                w: 0.,
            },
            rgb_range: RANGE_FULL,
            a_range: RANGE_FULL,
        };
        linear_color_from_format(src_fmt, src_ptr, palette, color_key, conv_flags, &mut color);
        format_from_linear_color(dst_fmt, &color, conv_flags, dst_ptr);
    }
}
unsafe extern "C" fn convert_argb_pixels(src: *const BYTE, src_row_pitch: UINT, src_slice_pitch: UINT, src_size: *const volume, src_format: *const pixel_format_desc, dst: *mut BYTE, dst_row_pitch: UINT, dst_slice_pitch: UINT, dst_size: *const volume, dst_format: *const pixel_format_desc, color_key: *const d3dx_color_key, palette: *const PALETTEENTRY, conv_flags: uint32_t) {
    let ck_format: *const pixel_format_desc = if !color_key.is_null() {
        get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM)
    } else {
        core::ptr::null::<pixel_format_desc>()
    };
    let mut conv_info: argb_conversion_info = core::mem::zeroed();
    let mut ck_conv_info: argb_conversion_info = core::mem::zeroed();
    let mut min_width: UINT;
    let mut min_height: UINT;
    let mut min_depth: UINT;
    let mut x: UINT;
    let mut y: UINT;
    let mut z: UINT;

    init_argb_conversion_info(src_format, dst_format, &mut conv_info);

    min_width = min((*src_size).width, (*dst_size).width);
    min_height = min((*src_size).height, (*dst_size).height);
    min_depth = min((*src_size).depth, (*dst_size).depth);

    if !color_key.is_null() {
        init_argb_conversion_info(src_format, ck_format, &mut ck_conv_info);
    }

    z = 0;
    while z < min_depth {
        let src_slice_ptr: *const BYTE = src.offset(z.wrapping_mul(src_slice_pitch) as isize);
        let dst_slice_ptr: *mut BYTE = dst.offset(z.wrapping_mul(dst_slice_pitch) as isize);

        y = 0;
        while y < min_height {
            let mut src_ptr: *const BYTE = src_slice_ptr.offset(y.wrapping_mul(src_row_pitch) as isize);
            let mut dst_ptr: *mut BYTE = dst_slice_ptr.offset(y.wrapping_mul(dst_row_pitch) as isize);

            x = 0;
            while x < min_width {
                convert_argb_pixel(
                    src_ptr as *const uint8_t,
                    src_format,
                    dst_ptr as *mut uint8_t,
                    dst_format,
                    palette,
                    &mut conv_info,
                    color_key,
                    ck_format,
                    &mut ck_conv_info,
                    conv_flags,
                );

                src_ptr = src_ptr.offset((*src_format).bytes_per_pixel as isize);
                dst_ptr = dst_ptr.offset((*dst_format).bytes_per_pixel as isize);
                x = x.wrapping_add(1);
            }

            if (*src_size).width < (*dst_size).width {
                memset(
                    dst_ptr as *mut ::core::ffi::c_void,
                    0,
                    (*dst_format).bytes_per_pixel.wrapping_mul((*dst_size).width.wrapping_sub((*src_size).width)) as size_t,
                );
            }

            y = y.wrapping_add(1);
        }

        if (*src_size).height < (*dst_size).height {
            memset(
                dst.offset((*src_size).height.wrapping_mul(dst_row_pitch) as isize) as *mut ::core::ffi::c_void,
                0,
                dst_row_pitch.wrapping_mul((*dst_size).height.wrapping_sub((*src_size).height)) as size_t,
            );
        }

        z = z.wrapping_add(1);
    }

    if (*src_size).depth < (*dst_size).depth {
        memset(
            dst.offset((*src_size).depth.wrapping_mul(dst_slice_pitch) as isize) as *mut ::core::ffi::c_void,
            0,
            dst_slice_pitch.wrapping_mul((*dst_size).depth.wrapping_sub((*src_size).depth)) as size_t,
        );
    }
}
unsafe extern "C" fn point_filter_argb_pixels(
    src: *const BYTE,
    src_row_pitch: UINT,
    src_slice_pitch: UINT,
    src_size: *const volume,
    src_format: *const pixel_format_desc,
    dst: *mut BYTE,
    dst_row_pitch: UINT,
    dst_slice_pitch: UINT,
    dst_size: *const volume,
    dst_format: *const pixel_format_desc,
    color_key: *const d3dx_color_key,
    palette: *const PALETTEENTRY,
    conv_flags: uint32_t,
) {
    let ck_format: *const pixel_format_desc = if !color_key.is_null() {
        get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM)
    } else {
        core::ptr::null::<pixel_format_desc>()
    };
    let mut conv_info: argb_conversion_info = argb_conversion_info {
        srcformat: core::ptr::null::<pixel_format_desc>(),
        destformat: core::ptr::null::<pixel_format_desc>(),
        srcshift: [0; 4],
        destshift: [0; 4],
        srcmask: [0; 4],
        destmask: [0; 4],
        process_channel: [0; 4],
        channelmask: 0,
    };
    let mut ck_conv_info: argb_conversion_info = argb_conversion_info {
        srcformat: core::ptr::null::<pixel_format_desc>(),
        destformat: core::ptr::null::<pixel_format_desc>(),
        srcshift: [0; 4],
        destshift: [0; 4],
        srcmask: [0; 4],
        destmask: [0; 4],
        process_channel: [0; 4],
        channelmask: 0,
    };
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut z: UINT = 0;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"point_filter_argb_pixels\0" as *const u8 as *const ::core::ffi::c_char,
            2673 as ::core::ffi::c_int,
            b"src %p, src_row_pitch %u, src_slice_pitch %u, src_size %p, src_format %p, dst %p, dst_row_pitch %u, dst_slice_pitch %u, dst_size %p, dst_format %p, color_key %s, palette %p.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            src,
            src_row_pitch,
            src_slice_pitch,
            src_size,
            src_format,
            dst,
            dst_row_pitch,
            dst_slice_pitch,
            dst_size,
            dst_format,
            debug_d3dx_color_key(color_key),
            palette,
        );
    }

    init_argb_conversion_info(src_format, dst_format, &raw mut conv_info);

    if !color_key.is_null() {
        init_argb_conversion_info(src_format, ck_format, &raw mut ck_conv_info);
    }

    z = 0 as UINT;
    while z < (*dst_size).depth {
        let dst_slice_ptr: *mut BYTE = dst.offset(z.wrapping_mul(dst_slice_pitch) as isize);
        let src_slice_ptr: *const BYTE = src.offset(
            src_slice_pitch.wrapping_mul(
                z.wrapping_mul((*src_size).depth)
                    .wrapping_div((*dst_size).depth),
            ) as isize,
        );
        y = 0 as UINT;
        while y < (*dst_size).height {
            let mut dst_ptr: *mut BYTE =
                dst_slice_ptr.offset(y.wrapping_mul(dst_row_pitch) as isize);
            let src_row_ptr: *const BYTE = src_slice_ptr.offset(
                src_row_pitch.wrapping_mul(
                    y.wrapping_mul((*src_size).height)
                        .wrapping_div((*dst_size).height),
                ) as isize,
            );
            x = 0 as UINT;
            while x < (*dst_size).width {
                let src_ptr: *const BYTE = src_row_ptr.offset(
                    x.wrapping_mul((*src_size).width)
                        .wrapping_div((*dst_size).width)
                        .wrapping_mul((*src_format).bytes_per_pixel) as isize,
                );
                convert_argb_pixel(
                    src_ptr as *const uint8_t,
                    src_format,
                    dst_ptr as *mut uint8_t,
                    dst_format,
                    palette,
                    &raw mut conv_info,
                    color_key,
                    ck_format,
                    &raw mut ck_conv_info,
                    conv_flags,
                );
                dst_ptr = dst_ptr.offset((*dst_format).bytes_per_pixel as isize);
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
        z = z.wrapping_add(1);
    }
}
unsafe extern "C" fn vec4_add(out: *mut vec4, in_0: *const vec4) {
    (*out).x += (*in_0).x;
    (*out).y += (*in_0).y;
    (*out).z += (*in_0).z;
    (*out).w += (*in_0).w;
}
unsafe extern "C" fn vec4_scale(out: *mut vec4, scale: f32) {
    (*out).x *= scale;
    (*out).y *= scale;
    (*out).z *= scale;
    (*out).w *= scale;
}
unsafe extern "C" fn box_filter_argb_pixels(
    src: *const BYTE,
    src_row_pitch: UINT,
    src_slice_pitch: UINT,
    src_size: *const volume,
    src_format: *const pixel_format_desc,
    dst: *mut BYTE,
    dst_row_pitch: UINT,
    dst_slice_pitch: UINT,
    dst_size: *const volume,
    dst_format: *const pixel_format_desc,
    color_key: *const d3dx_color_key,
    palette: *const PALETTEENTRY,
    conv_flags: uint32_t,
) {
    let ck_format: *const pixel_format_desc = if !color_key.is_null() {
        get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM)
    } else {
        core::ptr::null::<pixel_format_desc>()
    };
    let mut conv_info: argb_conversion_info = core::mem::zeroed();
    let mut ck_conv_info: argb_conversion_info = core::mem::zeroed();
    let mut color: d3dx_color = core::mem::zeroed();
    let mut tmp: d3dx_color = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut z: UINT = 0;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"box_filter_argb_pixels\0" as *const u8 as *const ::core::ffi::c_char,
            2733 as ::core::ffi::c_int,
            b"src %p, src_row_pitch %u, src_slice_pitch %u, src_size %p, src_format %p, dst %p, dst_row_pitch %u, dst_slice_pitch %u, dst_size %p, dst_format %p, color_key %s, palette %p.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            src,
            src_row_pitch,
            src_slice_pitch,
            src_size,
            src_format,
            dst,
            dst_row_pitch,
            dst_slice_pitch,
            dst_size,
            dst_format,
            debug_d3dx_color_key(color_key),
            palette,
        );
    }

    init_argb_conversion_info(src_format, dst_format, &raw mut conv_info);

    if !color_key.is_null() {
        init_argb_conversion_info(src_format, ck_format, &raw mut ck_conv_info);
    }

    color.rgb_range = get_range_for_component_type((*src_format).rgb_type);
    color.a_range = get_range_for_component_type((*src_format).a_type);

    z = 0 as UINT;
    while z < (*src_size).depth {
        let dst_slice_ptr: *mut BYTE =
            dst.offset(((z >> 1) * dst_slice_pitch) as isize);
        let src_slice_ptr: *const BYTE = src.offset((src_slice_pitch * z) as isize);

        y = 0 as UINT;
        while y < (*src_size).height {
            let src_row_ptr: *const BYTE = src_slice_ptr.offset((src_row_pitch * y) as isize);
            let mut dst_ptr: *mut BYTE =
                dst_slice_ptr.offset(((y >> 1) * dst_row_pitch) as isize);

            x = 0 as UINT;
            while x < (*src_size).width {
                let src_ptr: *const BYTE =
                    src_row_ptr.offset((x * (*src_format).bytes_per_pixel) as isize);

                memset(
                    &raw mut color.value as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<vec4>() as size_t,
                );

                i = 0 as ::core::ffi::c_uint;
                while i
                    < (if (*src_size).depth > 1 {
                        2
                    } else {
                        1
                    }) as ::core::ffi::c_uint
                {
                    let mut ptr: *const BYTE =
                        src_ptr.offset(((i as UINT) * src_slice_pitch) as isize);

                    linear_color_from_format(
                        src_format,
                        ptr as *const uint8_t,
                        palette,
                        color_key,
                        conv_flags,
                        &raw mut tmp,
                    );
                    vec4_add(&raw mut color.value, &raw mut tmp.value);

                    linear_color_from_format(
                        src_format,
                        ptr.offset((*src_format).bytes_per_pixel as isize),
                        palette,
                        color_key,
                        conv_flags,
                        &raw mut tmp,
                    );
                    vec4_add(&raw mut color.value, &raw mut tmp.value);

                    ptr = ptr.offset(src_row_pitch as isize);
                    linear_color_from_format(
                        src_format,
                        ptr as *const uint8_t,
                        palette,
                        color_key,
                        conv_flags,
                        &raw mut tmp,
                    );
                    vec4_add(&raw mut color.value, &raw mut tmp.value);

                    linear_color_from_format(
                        src_format,
                        ptr.offset((*src_format).bytes_per_pixel as isize),
                        palette,
                        color_key,
                        conv_flags,
                        &raw mut tmp,
                    );
                    vec4_add(&raw mut color.value, &raw mut tmp.value);

                    i = i.wrapping_add(1);
                }

                vec4_scale(
                    &raw mut color.value,
                    if (*src_size).depth > 1 {
                        0.125f32
                    } else {
                        0.25f32
                    },
                );
                format_from_linear_color(
                    dst_format,
                    &raw mut color,
                    conv_flags,
                    dst_ptr as *mut uint8_t,
                );
                dst_ptr = dst_ptr.offset((*dst_format).bytes_per_pixel as isize);

                x += 2;
            }

            y += 2;
        }

        z += 2;
    }
}
unsafe extern "C" fn d3dx_pixels_decompress(
    pixels: *mut d3dx_pixels,
    desc: *const pixel_format_desc,
    is_dst: BOOL,
    out_memory: *mut *mut core::ffi::c_void,
    out_row_pitch: *mut uint32_t,
    out_slice_pitch: *mut uint32_t,
    out_desc: *mut *const pixel_format_desc,
) -> HRESULT {
    let mut uncompressed_slice_pitch: uint32_t = 0;
    let mut uncompressed_row_pitch: uint32_t = 0;
    let mut block_buf_row_pitch: uint32_t = 0;
    let mut block_width_mask: uint32_t = 0;
    let mut block_height_mask: uint32_t = 0;
    let mut decompress_bcn_block: Option<
        unsafe extern "C" fn(
            *const core::ffi::c_void,
            *mut core::ffi::c_void,
            core::ffi::c_int,
        ),
    > = None;
    let mut uncompressed_desc: *const pixel_format_desc = core::ptr::null();
    let size: *const volume = core::ptr::addr_of!((*pixels).size);
    let mut uncompressed_mem: *mut BYTE = core::ptr::null_mut();
    let mut block_buf: [uint8_t; 64] = [0; 64];
    let mut x: core::ffi::c_uint = 0;
    let mut y: core::ffi::c_uint = 0;
    let mut z: core::ffi::c_uint = 0;
    let mut aligned_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    match (*desc).format as core::ffi::c_uint {
        D3DX_PIXEL_FORMAT_DXT1_UNORM => {
            uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
            decompress_bcn_block = Some(
                bcdec_bc1
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                    ),
            );
        }
        D3DX_PIXEL_FORMAT_DXT2_UNORM | D3DX_PIXEL_FORMAT_DXT3_UNORM => {
            uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
            decompress_bcn_block = Some(
                bcdec_bc2
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                    ),
            );
        }
        D3DX_PIXEL_FORMAT_DXT4_UNORM | D3DX_PIXEL_FORMAT_DXT5_UNORM => {
            uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
            decompress_bcn_block = Some(
                bcdec_bc3
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                    ),
            );
        }
        D3DX_PIXEL_FORMAT_BC4_UNORM | D3DX_PIXEL_FORMAT_BC4_SNORM => {
            if (*desc).rgb_type as core::ffi::c_uint == CTYPE_UNORM as core::ffi::c_uint {
                uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8_UNORM);
            } else {
                uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8_SNORM);
            }
            decompress_bcn_block = Some(
                bcdec_bc4
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                    ),
            );
        }
        D3DX_PIXEL_FORMAT_BC5_UNORM | D3DX_PIXEL_FORMAT_BC5_SNORM => {
            if (*desc).rgb_type as core::ffi::c_uint == CTYPE_UNORM as core::ffi::c_uint {
                uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8_UNORM);
            } else {
                uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8_SNORM);
            }
            decompress_bcn_block = Some(
                bcdec_bc5
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                    ),
            );
        }
        _ => {
            if ((*__wine_dbch___default).flags as core::ffi::c_int
                & ((1 as core::ffi::c_int) << __WINE_DBCL_FIXME as core::ffi::c_int))
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                        as *const u8 as *const core::ffi::c_char,
                    b"d3dx_pixels_decompress\0" as *const u8 as *const core::ffi::c_char,
                    2837 as core::ffi::c_int,
                    b"Unexpected compressed texture format %u.\n\0" as *const u8
                        as *const core::ffi::c_char,
                    (*desc).format as core::ffi::c_uint,
                );
            }
            return E_NOTIMPL;
        }
    }

    block_width_mask = (*desc).block_width.wrapping_sub(1 as UINT) as uint32_t;
    block_height_mask = (*desc).block_height.wrapping_sub(1 as UINT) as uint32_t;
    block_buf_row_pitch = (*desc)
        .block_width
        .wrapping_mul((*uncompressed_desc).bytes_per_pixel) as uint32_t;
    uncompressed_row_pitch = (*size)
        .width
        .wrapping_mul((*uncompressed_desc).bytes_per_pixel) as uint32_t;
    uncompressed_slice_pitch = uncompressed_row_pitch.wrapping_mul((*size).height as uint32_t);
    uncompressed_mem = malloc(
        ((*size).depth as uint32_t).wrapping_mul(uncompressed_slice_pitch) as size_t,
    ) as *mut BYTE;
    if uncompressed_mem.is_null() {
        return E_OUTOFMEMORY;
    }

    'exit_block: {
        if is_dst != 0 {
            SetRect(
                core::ptr::addr_of_mut!(aligned_rect),
                0 as core::ffi::c_int,
                0 as core::ffi::c_int,
                (*size).width as core::ffi::c_int,
                (*size).height as core::ffi::c_int,
            );
            if EqualRect(
                core::ptr::addr_of_mut!(aligned_rect) as LPCRECT,
                core::ptr::addr_of_mut!((*pixels).unaligned_rect) as LPCRECT,
            ) != 0
            {
                break 'exit_block;
            }
        } else {
            SetRect(
                core::ptr::addr_of_mut!(aligned_rect),
                0 as core::ffi::c_int,
                0 as core::ffi::c_int,
                (((*pixels).unaligned_rect.right as uint32_t).wrapping_add(block_width_mask)
                    & !block_width_mask) as core::ffi::c_int,
                (((*pixels).unaligned_rect.bottom as uint32_t).wrapping_add(block_height_mask)
                    & !block_height_mask) as core::ffi::c_int,
            );
        }

        if ((*__wine_dbch___default).flags as core::ffi::c_int
            & ((1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int))
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                    as *const u8 as *const core::ffi::c_char,
                b"d3dx_pixels_decompress\0" as *const u8 as *const core::ffi::c_char,
                2877 as core::ffi::c_int,
                b"Decompressing pixels.\n\0" as *const u8 as *const core::ffi::c_char,
            );
        }

        z = 0;
        while z < (*size).depth {
            let src_slice: *const uint8_t = ((*pixels).data as *const uint8_t)
                .offset((z as uint32_t).wrapping_mul((*pixels).slice_pitch) as isize)
                as *const uint8_t;
            let dst_slice: *mut uint8_t = uncompressed_mem
                .offset((z as uint32_t).wrapping_mul(uncompressed_slice_pitch) as isize)
                as *mut uint8_t;

            y = 0;
            while y < aligned_rect.bottom as core::ffi::c_uint {
                let mut src_ptr: *const uint8_t = src_slice.offset(
                    (y as uint32_t)
                        .wrapping_div((*desc).block_height as uint32_t)
                        .wrapping_mul((*pixels).row_pitch) as isize,
                ) as *const uint8_t;

                x = 0;
                while x < aligned_rect.right as core::ffi::c_uint {
                    let mut dst_block_size: volume = volume {
                        width: 0,
                        height: 0,
                        depth: 0,
                    };
                    let mut src_rect: RECT = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    let mut dst_rect: RECT = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    let mut dst_ptr: *mut uint8_t = core::ptr::null_mut();

                    SetRect(
                        core::ptr::addr_of_mut!(src_rect),
                        x as core::ffi::c_int,
                        y as core::ffi::c_int,
                        (x as UINT).wrapping_add((*desc).block_width) as core::ffi::c_int,
                        (y as UINT).wrapping_add((*desc).block_height) as core::ffi::c_int,
                    );
                    IntersectRect(
                        core::ptr::addr_of_mut!(src_rect),
                        core::ptr::addr_of_mut!(src_rect) as LPCRECT,
                        core::ptr::addr_of_mut!((*pixels).unaligned_rect) as LPCRECT,
                    );
                    dst_rect = src_rect;
                    OffsetRect(
                        core::ptr::addr_of_mut!(dst_rect),
                        -((*pixels).unaligned_rect.left as core::ffi::c_int),
                        -((*pixels).unaligned_rect.top as core::ffi::c_int),
                    );

                    set_volume_struct(
                        core::ptr::addr_of_mut!(dst_block_size),
                        (dst_rect.right - dst_rect.left) as uint32_t,
                        (dst_rect.bottom - dst_rect.top) as uint32_t,
                        1 as uint32_t,
                    );
                    dst_ptr = dst_slice.offset(
                        (dst_rect.top as uint32_t).wrapping_mul(uncompressed_row_pitch) as isize,
                    ) as *mut uint8_t;
                    dst_ptr = dst_ptr.offset(
                        (dst_rect.left as UINT).wrapping_mul((*uncompressed_desc).bytes_per_pixel)
                            as isize,
                    );

                    if dst_block_size.width != (*desc).block_width
                        || dst_block_size.height != (*desc).block_height
                    {
                        if is_dst == 0 {
                            let mut block_buf_offset: core::ffi::c_uint = 0;

                            (decompress_bcn_block.unwrap_unchecked())(
                                src_ptr as *const core::ffi::c_void,
                                block_buf.as_mut_ptr() as *mut core::ffi::c_void,
                                block_buf_row_pitch as core::ffi::c_int,
                            );
                            block_buf_offset = (src_rect.top as uint32_t)
                                .wrapping_sub(y as uint32_t)
                                .wrapping_mul(block_buf_row_pitch)
                                as core::ffi::c_uint;
                            block_buf_offset = block_buf_offset.wrapping_add(
                                ((*uncompressed_desc).bytes_per_pixel as core::ffi::c_uint)
                                    .wrapping_mul((src_rect.left as core::ffi::c_uint).wrapping_sub(x)),
                            );
                            copy_pixels(
                                block_buf.as_mut_ptr().offset(block_buf_offset as isize)
                                    as *const BYTE,
                                block_buf_row_pitch as UINT,
                                0 as UINT,
                                dst_ptr as *mut BYTE,
                                uncompressed_row_pitch as UINT,
                                0 as UINT,
                                core::ptr::addr_of_mut!(dst_block_size) as *const volume,
                                uncompressed_desc,
                            );
                        } else {
                            dst_ptr = dst_slice.offset(
                                (y as uint32_t)
                                    .wrapping_mul(uncompressed_row_pitch)
                                    .wrapping_add(
                                        (x as uint32_t)
                                            .wrapping_mul((*uncompressed_desc).bytes_per_pixel as uint32_t),
                                    ) as isize,
                            ) as *mut uint8_t;
                            (decompress_bcn_block.unwrap_unchecked())(
                                src_ptr as *const core::ffi::c_void,
                                dst_ptr as *mut core::ffi::c_void,
                                uncompressed_row_pitch as core::ffi::c_int,
                            );
                        }
                    } else if is_dst == 0 {
                        (decompress_bcn_block.unwrap_unchecked())(
                            src_ptr as *const core::ffi::c_void,
                            dst_ptr as *mut core::ffi::c_void,
                            uncompressed_row_pitch as core::ffi::c_int,
                        );
                    }
                    src_ptr = src_ptr.offset((*desc).block_byte_count as isize);
                    x = x.wrapping_add((*desc).block_width as core::ffi::c_uint);
                }
                y = y.wrapping_add((*desc).block_height as core::ffi::c_uint);
            }
            z = z.wrapping_add(1);
        }
    }

    *out_memory = uncompressed_mem as *mut core::ffi::c_void;
    *out_row_pitch = uncompressed_row_pitch;
    *out_slice_pitch = uncompressed_slice_pitch;
    *out_desc = uncompressed_desc;

    return S_OK;
}
unsafe extern "C" fn d3dx_pixels_unpack_index(
    pixels: *mut d3dx_pixels,
    desc: *const pixel_format_desc,
    out_memory: *mut *mut ::core::ffi::c_void,
    out_row_pitch: *mut uint32_t,
    out_slice_pitch: *mut uint32_t,
    out_desc: *mut *const pixel_format_desc,
) -> HRESULT {
    let mut x: uint32_t = 0;
    let mut y: uint32_t = 0;
    let mut z: uint32_t = 0;
    let mut unpacked_slice_pitch: uint32_t = 0;
    let mut unpacked_row_pitch: uint32_t = 0;
    let mut unpacked_desc: *const pixel_format_desc = core::ptr::null();
    let size: *const volume = core::ptr::addr_of_mut!((*pixels).size);
    let mut unpacked_mem: *mut uint8_t = core::ptr::null_mut();
    let mut mask: uint8_t = 0;
    let mut shift: uint8_t = 0;

    match (*desc).format as ::core::ffi::c_uint {
        D3DX_PIXEL_FORMAT_P1_UINT | D3DX_PIXEL_FORMAT_P2_UINT | D3DX_PIXEL_FORMAT_P4_UINT => {
            unpacked_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_P8_UINT);
        }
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
                    b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"d3dx_pixels_unpack_index\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2962 as ::core::ffi::c_int,
                    b"Unexpected format %u.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*desc).format as ::core::ffi::c_uint,
                );
            }
            return E_NOTIMPL;
        }
    }

    unpacked_row_pitch = (*size).width.wrapping_mul((*unpacked_desc).bytes_per_pixel) as uint32_t;
    unpacked_slice_pitch = unpacked_row_pitch.wrapping_mul((*size).height as uint32_t);
    unpacked_mem = malloc(
        ((*size).depth as uint32_t).wrapping_mul(unpacked_slice_pitch) as size_t,
    ) as *mut uint8_t;
    if unpacked_mem.is_null() {
        return E_OUTOFMEMORY;
    }

    shift = (8 as UINT).wrapping_div((*desc).block_width as UINT) as uint8_t;
    mask = ((1 as ::core::ffi::c_uint) << shift as ::core::ffi::c_int)
        .wrapping_sub(1 as ::core::ffi::c_uint) as uint8_t;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_0: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl_0,
            __dbch_0,
            b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"d3dx_pixels_unpack_index\0" as *const u8 as *const ::core::ffi::c_char,
            2974 as ::core::ffi::c_int,
            b"Unpacking pixels.\n\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }

    z = 0 as uint32_t;
    while z < (*size).depth as uint32_t {
        let slice_data: *const uint8_t = ((*pixels).data as *const uint8_t)
            .offset((*pixels).slice_pitch.wrapping_mul(z) as isize);
        y = 0 as uint32_t;
        while y < (*size).height as uint32_t {
            let mut ptr: *mut uint8_t = unpacked_mem.offset(
                z.wrapping_mul(unpacked_slice_pitch)
                    .wrapping_add(y.wrapping_mul(unpacked_row_pitch)) as isize,
            );
            let row_data_init: *const uint8_t =
                slice_data.offset((*pixels).row_pitch.wrapping_mul(y) as isize);
            let mut row_data: *const uint8_t = row_data_init;
            x = 0 as uint32_t;
            while x < (*size).width as uint32_t {
                let packed_data: uint8_t = *row_data;
                let mut i: ::core::ffi::c_uint = 0;
                i = 0 as ::core::ffi::c_uint;
                while i < (*desc).block_width as ::core::ffi::c_uint {
                    let cur_shift: uint8_t = ((*desc).block_width as ::core::ffi::c_uint)
                        .wrapping_sub(1 as ::core::ffi::c_uint)
                        .wrapping_sub(i)
                        .wrapping_mul(shift as ::core::ffi::c_uint)
                        as uint8_t;
                    if x.wrapping_add(i as uint32_t) >= (*size).width as uint32_t {
                        break;
                    }
                    *ptr.offset(i as isize) =
                        ((packed_data as ::core::ffi::c_int >> cur_shift as ::core::ffi::c_int)
                            & mask as ::core::ffi::c_int) as uint8_t;
                    i = i.wrapping_add(1);
                }
                ptr = ptr.offset(
                    (*unpacked_desc)
                        .bytes_per_pixel
                        .wrapping_mul((*desc).block_width as uint32_t) as isize,
                );
                row_data = row_data.offset(1);
                x = x.wrapping_add((*desc).block_width as uint32_t);
            }
            y = y.wrapping_add(1);
        }
        z = z.wrapping_add(1);
    }

    *out_memory = unpacked_mem as *mut ::core::ffi::c_void;
    *out_row_pitch = unpacked_row_pitch;
    *out_slice_pitch = unpacked_slice_pitch;
    *out_desc = unpacked_desc;

    S_OK
}
unsafe extern "C" fn d3dx_compress_block(fmt: d3dx_pixel_format_id, block_buf: *mut uint8_t, dst_buf: *mut ::core::ffi::c_void) {
    match fmt {
        D3DX_PIXEL_FORMAT_DXT1_UNORM => {
            stb_compress_dxt_block(dst_buf as *mut uint8_t, block_buf, FALSE, 0);
        }
        D3DX_PIXEL_FORMAT_DXT2_UNORM | D3DX_PIXEL_FORMAT_DXT3_UNORM => {
            let mut dst_data_offset: *mut uint8_t = dst_buf as *mut uint8_t;
            let mut y: u32 = 0;
            while y < 4 {
                let tmp_row: *mut uint8_t = block_buf.add(
                    (y as usize) * (4 as usize) * (4 as usize),
                );

                *dst_data_offset.add(0 as usize) =
                    *tmp_row.add(7 as usize) & 0xf0;
                *dst_data_offset.add(0 as usize) |=
                    *tmp_row.add(3 as usize) >> 4;
                *dst_data_offset.add(1 as usize) =
                    *tmp_row.add(15 as usize) & 0xf0;
                *dst_data_offset.add(1 as usize) |=
                    *tmp_row.add(11 as usize) >> 4;

                let alpha_val: uint8_t = 0xff as uint8_t;
                *tmp_row.add(15 as usize) = alpha_val;
                *tmp_row.add(11 as usize) = alpha_val;
                *tmp_row.add(7 as usize) = alpha_val;
                *tmp_row.add(3 as usize) = alpha_val;

                dst_data_offset = dst_data_offset.add(2 as usize);
                y += 1;
            }
            stb_compress_dxt_block(dst_data_offset, block_buf, FALSE, 0);
        }
        D3DX_PIXEL_FORMAT_DXT4_UNORM | D3DX_PIXEL_FORMAT_DXT5_UNORM => {
            stb_compress_dxt_block(dst_buf as *mut uint8_t, block_buf, TRUE, 0);
        }
        D3DX_PIXEL_FORMAT_BC4_UNORM | D3DX_PIXEL_FORMAT_BC4_SNORM => {
            stb_compress_bc4_block(dst_buf as *mut uint8_t, block_buf);
        }
        D3DX_PIXEL_FORMAT_BC5_UNORM | D3DX_PIXEL_FORMAT_BC5_SNORM => {
            stb_compress_bc5_block(dst_buf as *mut uint8_t, block_buf);
        }
        _ => {
            assert!(0);
        }
    }
}
unsafe extern "C" fn d3dx_pixels_compress(
    src_pixels: *mut d3dx_pixels,
    src_desc: *const pixel_format_desc,
    dst_pixels: *mut d3dx_pixels,
    dst_desc: *const pixel_format_desc,
) -> HRESULT {
    let mut x: ::core::ffi::c_uint;
    let mut y: ::core::ffi::c_uint;
    let mut z: ::core::ffi::c_uint;
    let mut block_buf_row_pitch: ::core::ffi::c_uint;
    let mut block_buf: [uint8_t; 64] = [0; 64];

    match (*dst_desc).format {
        D3DX_PIXEL_FORMAT_DXT1_UNORM | D3DX_PIXEL_FORMAT_DXT2_UNORM | D3DX_PIXEL_FORMAT_DXT3_UNORM | D3DX_PIXEL_FORMAT_DXT4_UNORM | D3DX_PIXEL_FORMAT_DXT5_UNORM => {
            assert!((*src_desc).format == D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
        }
        D3DX_PIXEL_FORMAT_BC4_UNORM => {
            assert!((*src_desc).format == D3DX_PIXEL_FORMAT_R8_UNORM);
        }
        D3DX_PIXEL_FORMAT_BC4_SNORM => {
            assert!((*src_desc).format == D3DX_PIXEL_FORMAT_R8_SNORM);
        }
        D3DX_PIXEL_FORMAT_BC5_UNORM => {
            assert!((*src_desc).format == D3DX_PIXEL_FORMAT_R8G8_UNORM);
        }
        D3DX_PIXEL_FORMAT_BC5_SNORM => {
            assert!((*src_desc).format == D3DX_PIXEL_FORMAT_R8G8_SNORM);
        }
        _ => {
            FIXME!(
                b"Unexpected compressed texture format %u.\n\0".as_ptr() as PCHAR,
                (*dst_desc).format,
            );
            return E_NOTIMPL;
        }
    }

    block_buf_row_pitch = (*src_desc).bytes_per_pixel * (*dst_desc).block_width;
    z = 0;
    while z < (*src_pixels).size.depth {
        let src_slice: *const uint8_t = ((*src_pixels).data as *const uint8_t)
            .add((z as usize) * ((*src_pixels).slice_pitch as usize));
        let dst_slice: *mut uint8_t = ((*dst_pixels).data as *mut uint8_t)
            .add((z as usize) * ((*dst_pixels).slice_pitch as usize));

        y = 0;
        while y < (*src_pixels).size.height {
            let tmp_src_height: ::core::ffi::c_uint = min(
                (*dst_desc).block_height,
                (*src_pixels).size.height - y,
            );
            let mut dst_ptr: *mut uint8_t = dst_slice.add(
                ((y / (*dst_desc).block_height) as usize) * ((*dst_pixels).row_pitch as usize),
            );
            let mut src_ptr: *const uint8_t =
                src_slice.add((y as usize) * ((*src_pixels).row_pitch as usize));

            x = 0;
            while x < (*src_pixels).size.width {
                let tmp_src_width: ::core::ffi::c_uint = min(
                    (*dst_desc).block_width,
                    (*src_pixels).size.width - x,
                );
                let mut block_buf_size: volume = volume {
                    width: tmp_src_width as UINT,
                    height: tmp_src_height as UINT,
                    depth: 1 as UINT,
                };

                if tmp_src_width != (*dst_desc).block_width || tmp_src_height != (*dst_desc).block_height {
                    memset(
                        block_buf.as_mut_ptr() as *mut ::core::ffi::c_void,
                        0,
                        ::core::mem::size_of::<[uint8_t; 64]>() as size_t,
                    );
                }
                copy_pixels(
                    src_ptr as *const BYTE,
                    (*src_pixels).row_pitch as UINT,
                    (*src_pixels).slice_pitch as UINT,
                    block_buf.as_mut_ptr() as *mut BYTE,
                    block_buf_row_pitch as UINT,
                    0 as UINT,
                    &mut block_buf_size,
                    src_desc,
                );
                d3dx_compress_block(
                    (*dst_desc).format,
                    block_buf.as_mut_ptr(),
                    dst_ptr as *mut ::core::ffi::c_void,
                );
                src_ptr = src_ptr.add(((*src_desc).bytes_per_pixel * (*dst_desc).block_width) as usize);
                dst_ptr = dst_ptr.add((*dst_desc).block_byte_count as usize);
                x += (*dst_desc).block_width;
            }
            y += (*dst_desc).block_height;
        }
        z += 1;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_pixels_init(data: *const core::ffi::c_void, mut row_pitch: uint32_t, mut slice_pitch: uint32_t, palette: *const PALETTEENTRY, format: d3dx_pixel_format_id, left: uint32_t, top: uint32_t, right: uint32_t, bottom: uint32_t, front: uint32_t, back: uint32_t, pixels: *mut d3dx_pixels) -> HRESULT {
    let fmt_desc: *const pixel_format_desc = get_d3dx_pixel_format_info(format);
    let mut ptr: *const BYTE = data as *const BYTE;
    let mut unaligned_rect: RECT = core::mem::zeroed();

    memset(pixels as *mut core::ffi::c_void, 0, core::mem::size_of::<d3dx_pixels>() as size_t);
    if is_unknown_format(fmt_desc) != 0 {
        return E_NOTIMPL;
    }

    ptr = ptr.offset(front.wrapping_mul(slice_pitch) as isize);
    ptr = ptr.offset(top.wrapping_div((*fmt_desc).block_height as uint32_t).wrapping_mul(row_pitch) as isize);
    ptr = ptr.offset(left.wrapping_div((*fmt_desc).block_width as uint32_t).wrapping_mul((*fmt_desc).block_byte_count as uint32_t) as isize);

    if is_compressed_format(fmt_desc) != 0 {
        let mut left_aligned: uint32_t = 0;
        let mut top_aligned: uint32_t = 0;

        top_aligned = top & !((*fmt_desc).block_height as uint32_t).wrapping_sub(1);
        left_aligned = left & !((*fmt_desc).block_width as uint32_t).wrapping_sub(1);
        SetRect(&raw mut unaligned_rect, left as core::ffi::c_int, top as core::ffi::c_int, right as core::ffi::c_int, bottom as core::ffi::c_int);
        OffsetRect(&raw mut unaligned_rect, left_aligned.wrapping_neg() as core::ffi::c_int, top_aligned.wrapping_neg() as core::ffi::c_int);
    } else {
        SetRect(&raw mut unaligned_rect, 0, 0, right.wrapping_sub(left) as core::ffi::c_int, bottom.wrapping_sub(top) as core::ffi::c_int);
    }

    if slice_pitch == 0 {
        slice_pitch = row_pitch.wrapping_mul(bottom.wrapping_sub(top));
    }
    set_d3dx_pixels(pixels, ptr as *const core::ffi::c_void, row_pitch, slice_pitch, palette, right.wrapping_sub(left), bottom.wrapping_sub(top), back.wrapping_sub(front), &raw mut unaligned_rect);

    return S_OK;
}
unsafe extern "C" fn debug_d3dx_pixels(pixels: *mut d3dx_pixels) -> *const core::ffi::c_char {
    if pixels.is_null() {
        return b"(null)\0".as_ptr() as *const core::ffi::c_char;
    }
    return wine_dbg_sprintf(
        b"(data %p, row_pitch %d, slice_pitch %d, palette %p, width %d, height %d, depth %d, unaligned_rect %s)\0".as_ptr() as *const core::ffi::c_char,
        (*pixels).data,
        (*pixels).row_pitch,
        (*pixels).slice_pitch,
        (*pixels).palette,
        (*pixels).size.width,
        (*pixels).size.height,
        (*pixels).size.depth,
        wine_dbgstr_rect(core::ptr::addr_of_mut!((*pixels).unaligned_rect)),
    );
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_pixels_from_pixels(
    dst_pixels: *mut d3dx_pixels,
    dst_desc: *const pixel_format_desc,
    src_pixels: *mut d3dx_pixels,
    src_desc: *const pixel_format_desc,
    mut filter_flags: uint32_t,
    mut color_key: uint32_t,
) -> HRESULT {
    let mut src_size: volume = core::mem::zeroed();
    let mut dst_size: volume = core::mem::zeroed();
    let mut dst_size_aligned: volume = core::mem::zeroed();
    let mut d3dx_ck: *const d3dx_color_key = core::ptr::null();
    let mut d3dx_color_key: d3dx_color_key = core::mem::zeroed();
    let mut conv_flags: uint32_t = 0;
    let mut hr: HRESULT = S_OK;

    if ((*src_desc).flags & (FMT_FLAG_PM_ALPHA as uint32_t)) != 0 {
        filter_flags |= D3DX_FILTER_PMA_IN as uint32_t;
    }

    if ((*dst_desc).flags & (FMT_FLAG_PM_ALPHA as uint32_t)) != 0 {
        filter_flags |= D3DX_FILTER_PMA_OUT as uint32_t;
    }

    conv_flags = d3dx_conv_flags_from_filter(filter_flags);
    if is_compressed_format(src_desc) != 0 {
        set_volume_struct(
            &raw mut src_size,
            ((*src_pixels).unaligned_rect.right - (*src_pixels).unaligned_rect.left) as uint32_t,
            ((*src_pixels).unaligned_rect.bottom - (*src_pixels).unaligned_rect.top) as uint32_t,
            (*src_pixels).size.depth as uint32_t,
        );
    } else {
        src_size = (*src_pixels).size;
    }

    dst_size_aligned = (*dst_pixels).size;
    if is_compressed_format(dst_desc) != 0 {
        set_volume_struct(
            &raw mut dst_size,
            ((*dst_pixels).unaligned_rect.right - (*dst_pixels).unaligned_rect.left) as uint32_t,
            ((*dst_pixels).unaligned_rect.bottom - (*dst_pixels).unaligned_rect.top) as uint32_t,
            (*dst_pixels).size.depth as uint32_t,
        );
    } else {
        dst_size = dst_size_aligned;
    }

    /* Everything matches, simply copy the pixels. */
    if (*src_desc).format as ::core::ffi::c_uint == (*dst_desc).format as ::core::ffi::c_uint
        && (dst_size.width == src_size.width
            && dst_size.width.wrapping_rem((*dst_desc).block_width) == 0)
        && (dst_size.height == src_size.height
            && dst_size.height.wrapping_rem((*dst_desc).block_height) == 0)
        && dst_size.depth == src_size.depth
        && color_key == 0 as uint32_t
        && conv_flags == 0
        && (((*src_pixels).unaligned_rect.left as UINT)
            & (*src_desc).block_width.wrapping_sub(1 as UINT))
            == 0
        && (((*src_pixels).unaligned_rect.top as UINT)
            & (*src_desc).block_height.wrapping_sub(1 as UINT))
            == 0
        && (((*dst_pixels).unaligned_rect.left as UINT)
            & (*dst_desc).block_width.wrapping_sub(1 as UINT))
            == 0
        && (((*dst_pixels).unaligned_rect.top as UINT)
            & (*dst_desc).block_height.wrapping_sub(1 as UINT))
            == 0
    {
        copy_pixels(
            (*src_pixels).data as *const BYTE,
            (*src_pixels).row_pitch as UINT,
            (*src_pixels).slice_pitch as UINT,
            (*dst_pixels).data as *mut ::core::ffi::c_void as *mut BYTE,
            (*dst_pixels).row_pitch as UINT,
            (*dst_pixels).slice_pitch as UINT,
            &raw mut src_size,
            src_desc,
        );
        return S_OK;
    }

    /* Stretching or format conversion. */
    if is_conversion_from_supported(src_desc) == 0
        || is_conversion_to_supported(dst_desc) == 0
    {
        FIXME!(
            b"Unsupported format conversion %#x -> %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*src_desc).format as ::core::ffi::c_uint,
            (*dst_desc).format as ::core::ffi::c_uint,
        );
        return E_NOTIMPL;
    }

    /*
     * Check to see if we potentially need to change to linear or triangle
     * filtering.
     */
    if (filter_flags & (0xf as uint32_t)) == (D3DX_FILTER_BOX as uint32_t)
    {
        if d3dx_size_is_half(&raw mut src_size, &raw mut dst_size) != 0 {
            filter_flags = if d3dx_size_is_pow2(&raw mut src_size) == 0 {
                (filter_flags & !(0xf as uint32_t))
                    | (D3DX_FILTER_LINEAR as uint32_t)
            } else {
                filter_flags
            };
        } else {
            filter_flags = (filter_flags & !(0xf as uint32_t))
                | (D3DX_FILTER_TRIANGLE as uint32_t);
        }
    }

    'exit: {
        if is_index_format(src_desc) != 0
            && (*src_desc).block_width > 1 as UINT
        {
            let mut unpacked_row_pitch: uint32_t = 0;
            let mut unpacked_slice_pitch: uint32_t = 0;
            let mut unpacked_desc: *const pixel_format_desc = core::ptr::null();
            let mut unpacked_mem: *mut ::core::ffi::c_void = core::ptr::null_mut();

            hr = d3dx_pixels_unpack_index(
                src_pixels,
                src_desc,
                &raw mut unpacked_mem,
                &raw mut unpacked_row_pitch,
                &raw mut unpacked_slice_pitch,
                &raw mut unpacked_desc,
            );
            if hr >= 0 {
                let mut unpacked_pixels: d3dx_pixels = core::mem::zeroed();

                d3dx_pixels_init(
                    unpacked_mem,
                    unpacked_row_pitch,
                    unpacked_slice_pitch,
                    (*src_pixels).palette,
                    (*unpacked_desc).format,
                    0 as uint32_t,
                    0 as uint32_t,
                    (*src_pixels).size.width as uint32_t,
                    (*src_pixels).size.height as uint32_t,
                    0 as uint32_t,
                    (*src_pixels).size.depth as uint32_t,
                    &raw mut unpacked_pixels,
                );

                hr = d3dx_load_pixels_from_pixels(
                    dst_pixels,
                    dst_desc,
                    &raw mut unpacked_pixels,
                    unpacked_desc,
                    filter_flags,
                    color_key,
                );
            }
            free(unpacked_mem);
            break 'exit;
        }

        /*
         * If the source is a compressed image, we need to decompress it first
         * before doing any modifications.
         */
        if is_compressed_format(src_desc) != 0 {
            let mut uncompressed_row_pitch: uint32_t = 0;
            let mut uncompressed_slice_pitch: uint32_t = 0;
            let mut uncompressed_desc: *const pixel_format_desc = core::ptr::null();
            let mut uncompressed_mem: *mut ::core::ffi::c_void = core::ptr::null_mut();

            hr = d3dx_pixels_decompress(
                src_pixels,
                src_desc,
                FALSE as BOOL,
                &raw mut uncompressed_mem,
                &raw mut uncompressed_row_pitch,
                &raw mut uncompressed_slice_pitch,
                &raw mut uncompressed_desc,
            );
            if hr >= 0 {
                let mut uncompressed_pixels: d3dx_pixels = core::mem::zeroed();

                d3dx_pixels_init(
                    uncompressed_mem,
                    uncompressed_row_pitch,
                    uncompressed_slice_pitch,
                    core::ptr::null(),
                    (*uncompressed_desc).format,
                    0 as uint32_t,
                    0 as uint32_t,
                    (*src_pixels).size.width as uint32_t,
                    (*src_pixels).size.height as uint32_t,
                    0 as uint32_t,
                    (*src_pixels).size.depth as uint32_t,
                    &raw mut uncompressed_pixels,
                );

                if ::core::mem::size_of::<*mut ::core::ffi::c_void>() == 4 as usize
                    && color_key != 0
                {
                    FIXME!(
                        b"Clearing color key value on compressed source pixels.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    color_key = 0 as uint32_t;
                }
                hr = d3dx_load_pixels_from_pixels(
                    dst_pixels,
                    dst_desc,
                    &raw mut uncompressed_pixels,
                    uncompressed_desc,
                    filter_flags,
                    color_key,
                );
            }
            free(uncompressed_mem);
            break 'exit;
        }

        /* Same as the above, need to decompress the destination prior to modifying. */
        if is_compressed_format(dst_desc) != 0 {
            let mut uncompressed_row_pitch: uint32_t = 0;
            let mut uncompressed_slice_pitch: uint32_t = 0;
            let mut uncompressed_desc: *const pixel_format_desc = core::ptr::null();
            let mut uncompressed_pixels: d3dx_pixels = core::mem::zeroed();
            let mut uncompressed_mem: *mut ::core::ffi::c_void = core::ptr::null_mut();

            hr = d3dx_pixels_decompress(
                dst_pixels,
                dst_desc,
                TRUE as BOOL,
                &raw mut uncompressed_mem,
                &raw mut uncompressed_row_pitch,
                &raw mut uncompressed_slice_pitch,
                &raw mut uncompressed_desc,
            );
            if hr < 0 {
                break 'exit;
            }

            d3dx_pixels_init(
                uncompressed_mem,
                uncompressed_row_pitch,
                uncompressed_slice_pitch,
                core::ptr::null(),
                (*uncompressed_desc).format,
                (*dst_pixels).unaligned_rect.left as uint32_t,
                (*dst_pixels).unaligned_rect.top as uint32_t,
                (*dst_pixels).unaligned_rect.right as uint32_t,
                (*dst_pixels).unaligned_rect.bottom as uint32_t,
                0 as uint32_t,
                (*dst_pixels).size.depth as uint32_t,
                &raw mut uncompressed_pixels,
            );

            hr = d3dx_load_pixels_from_pixels(
                &raw mut uncompressed_pixels,
                uncompressed_desc,
                src_pixels,
                src_desc,
                filter_flags,
                color_key,
            );
            if hr >= 0 {
                d3dx_pixels_init(
                    uncompressed_mem,
                    uncompressed_row_pitch,
                    uncompressed_slice_pitch,
                    core::ptr::null(),
                    (*uncompressed_desc).format,
                    0 as uint32_t,
                    0 as uint32_t,
                    dst_size_aligned.width as uint32_t,
                    dst_size_aligned.height as uint32_t,
                    0 as uint32_t,
                    (*dst_pixels).size.depth as uint32_t,
                    &raw mut uncompressed_pixels,
                );

                hr = d3dx_pixels_compress(
                    &raw mut uncompressed_pixels,
                    uncompressed_desc,
                    dst_pixels,
                    dst_desc,
                );
                if hr < 0 {
                    WARN!(
                        b"Failed to compress pixels, hr %#lx.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        hr,
                    );
                }
            }
            free(uncompressed_mem);
            break 'exit;
        }

        if color_key != 0 {
            d3dx_init_color_key(src_desc, color_key, &raw mut d3dx_color_key);
            d3dx_ck = &raw mut d3dx_color_key;
        }

        if (filter_flags & (0xf as uint32_t))
            == (D3DX_FILTER_NONE as uint32_t)
        {
            convert_argb_pixels(
                (*src_pixels).data as *const BYTE,
                (*src_pixels).row_pitch as UINT,
                (*src_pixels).slice_pitch as UINT,
                &raw mut src_size,
                src_desc,
                (*dst_pixels).data as *mut BYTE,
                (*dst_pixels).row_pitch as UINT,
                (*dst_pixels).slice_pitch as UINT,
                &raw mut dst_size,
                dst_desc,
                d3dx_ck,
                (*src_pixels).palette,
                conv_flags,
            );
        } else if (filter_flags & (0xf as uint32_t))
            == (D3DX_FILTER_BOX as uint32_t)
        {
            box_filter_argb_pixels(
                (*src_pixels).data as *const BYTE,
                (*src_pixels).row_pitch as UINT,
                (*src_pixels).slice_pitch as UINT,
                &raw mut src_size,
                src_desc,
                (*dst_pixels).data as *mut BYTE,
                (*dst_pixels).row_pitch as UINT,
                (*dst_pixels).slice_pitch as UINT,
                &raw mut dst_size,
                dst_desc,
                d3dx_ck,
                (*src_pixels).palette,
                conv_flags,
            );
        } else {
            /* if ((filter & 0xf) == D3DX_FILTER_POINT) */
            if (filter_flags & (0xf as uint32_t))
                != (D3DX_FILTER_POINT as uint32_t)
            {
                FIXME!(
                    b"Unhandled filter %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    filter_flags,
                );
            }

            /* Always apply a point filter until D3DX_FILTER_LINEAR,
             * D3DX_FILTER_TRIANGLE and D3DX_FILTER_BOX are implemented. */
            point_filter_argb_pixels(
                (*src_pixels).data as *const BYTE,
                (*src_pixels).row_pitch as UINT,
                (*src_pixels).slice_pitch as UINT,
                &raw mut src_size,
                src_desc,
                (*dst_pixels).data as *mut BYTE,
                (*dst_pixels).row_pitch as UINT,
                (*dst_pixels).slice_pitch as UINT,
                &raw mut dst_size,
                dst_desc,
                d3dx_ck,
                (*src_pixels).palette,
                conv_flags,
            );
        }
    }

    if hr < 0 {
        WARN!(
            b"Failed to load pixels, hr %#lx.\n\0".as_ptr() as *const ::core::ffi::c_char,
            hr,
        );
    }
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn get_aligned_rect(left: uint32_t, top: uint32_t, right: uint32_t, bottom: uint32_t, width: uint32_t, height: uint32_t, fmt_desc: *const pixel_format_desc, aligned_rect: *mut RECT) {
    SetRect(aligned_rect as LPRECT, left as ::core::ffi::c_int, top as ::core::ffi::c_int, right as ::core::ffi::c_int, bottom as ::core::ffi::c_int);
    if ((*aligned_rect).left as UINT & (*fmt_desc).block_width.wrapping_sub(1)) != 0 {
        (*aligned_rect).left = ((*aligned_rect).left as UINT & !((*fmt_desc).block_width.wrapping_sub(1))) as LONG;
    }
    if ((*aligned_rect).top as UINT & (*fmt_desc).block_height.wrapping_sub(1)) != 0 {
        (*aligned_rect).top = ((*aligned_rect).top as UINT & !((*fmt_desc).block_height.wrapping_sub(1))) as LONG;
    }
    if ((*aligned_rect).right as UINT & (*fmt_desc).block_width.wrapping_sub(1)) != 0
        && ((*aligned_rect).right as uint32_t != width)
    {
        let r: uint32_t = ((*aligned_rect).right as uint32_t)
            .wrapping_add((*fmt_desc).block_width as uint32_t)
            .wrapping_sub(1)
            & !(((*fmt_desc).block_width as uint32_t).wrapping_sub(1));
        (*aligned_rect).right = min(r, width) as LONG;
    }
    if ((*aligned_rect).bottom as UINT & (*fmt_desc).block_height.wrapping_sub(1)) != 0
        && ((*aligned_rect).bottom as uint32_t != height)
    {
        let b: uint32_t = ((*aligned_rect).bottom as uint32_t)
            .wrapping_add((*fmt_desc).block_height as uint32_t)
            .wrapping_sub(1)
            & !(((*fmt_desc).block_height as uint32_t).wrapping_sub(1));
        (*aligned_rect).bottom = min(b, height) as LONG;
    }
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_create_subresource_data_for_texture(
    width: uint32_t,
    height: uint32_t,
    depth: uint32_t,
    mip_levels: uint32_t,
    layer_count: uint32_t,
    fmt_desc: *const pixel_format_desc,
    out_sub_rsrc_data: *mut *mut d3dx_subresource_data,
) -> HRESULT {
    let mut sub_rsrcs: *mut d3dx_subresource_data = core::ptr::null_mut::<d3dx_subresource_data>();
    let mut sub_rsrc_data: *mut uint8_t = core::ptr::null_mut::<uint8_t>();
    let mut pixels_ptr: *mut uint8_t = core::ptr::null_mut::<uint8_t>();
    let mut pixels_size: uint32_t;
    let mut pixels_offset: uint32_t;
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    let mut hr: HRESULT = S_OK;

    *out_sub_rsrc_data = core::ptr::null_mut::<d3dx_subresource_data>();
    pixels_offset = (core::mem::size_of::<d3dx_subresource_data>() as uint32_t)
        .wrapping_mul(mip_levels)
        .wrapping_mul(layer_count);
    pixels_size = d3dx_calculate_layer_pixels_size((*fmt_desc).format, width, height, depth, mip_levels)
        .wrapping_mul(layer_count);
    sub_rsrc_data = malloc(pixels_size.wrapping_add(pixels_offset) as size_t) as *mut uint8_t;
    if sub_rsrc_data.is_null() {
        return E_OUTOFMEMORY;
    }

    sub_rsrcs = sub_rsrc_data as *mut d3dx_subresource_data;
    pixels_ptr = sub_rsrc_data.offset(pixels_offset as isize);
    i = 0;
    'exit: {
        while (i as uint32_t) < layer_count {
            let mut size: volume = volume {
                width: width as UINT,
                height: height as UINT,
                depth: depth as UINT,
            };

            j = 0;
            while (j as uint32_t) < mip_levels {
                let mut row_pitch: uint32_t = 0;
                let mut slice_pitch: uint32_t = 0;

                hr = d3dx_calculate_pixels_size(
                    (*fmt_desc).format,
                    size.width as uint32_t,
                    size.height as uint32_t,
                    &raw mut row_pitch,
                    &raw mut slice_pitch,
                );
                if hr < 0 {
                    break 'exit;
                }

                let idx = (i as uint32_t)
                    .wrapping_mul(mip_levels)
                    .wrapping_add(j as uint32_t) as isize;
                (*sub_rsrcs.offset(idx)).data = pixels_ptr as *const ::core::ffi::c_void;
                (*sub_rsrcs.offset(idx)).row_pitch = row_pitch as UINT;
                (*sub_rsrcs.offset(idx)).slice_pitch = slice_pitch as UINT;

                pixels_ptr = pixels_ptr.offset(slice_pitch.wrapping_mul(size.depth as uint32_t) as isize);
                d3dx_get_next_mip_level_size(&raw mut size);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        *out_sub_rsrc_data = sub_rsrcs;
        sub_rsrc_data = core::ptr::null_mut::<uint8_t>();
    }

    free(sub_rsrc_data as *mut ::core::ffi::c_void);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_file(path: *const WCHAR, data: *mut *mut core::ffi::c_void, size: *mut uint32_t) -> HRESULT {
    let mut read_len: DWORD = 0;
    let mut file: HANDLE;
    let mut ret: BOOL;

    file = CreateFileW(
        path as LPCWSTR,
        GENERIC_READ as DWORD,
        (FILE_SHARE_READ | FILE_SHARE_WRITE) as DWORD,
        core::ptr::null_mut(),
        OPEN_EXISTING as DWORD,
        FILE_ATTRIBUTE_NORMAL as DWORD,
        core::ptr::null_mut(),
    );
    if file == INVALID_HANDLE_VALUE {
        return (ERROR_FILE_NOT_FOUND) as HRESULT;
    }

    *size = GetFileSize(file, core::ptr::null_mut()) as uint32_t;
    *data = malloc(*size as size_t);
    if (*data).is_null() {
        CloseHandle(file);
        return E_OUTOFMEMORY;
    }

    ret = ReadFile(
        file,
        *data,
        *size,
        &raw mut read_len,
        core::ptr::null_mut(),
    );
    CloseHandle(file);
    if ret == 0 || read_len as uint32_t != *size {
        WARN!(b"Failed to read file contents.\n\0".as_ptr() as *const core::ffi::c_char);
        free(*data);
        return E_FAIL;
    }

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_resource_init_a(module: HMODULE, resource: *const core::ffi::c_char, rsrc: *mut HRSRC) -> HRESULT {
    *rsrc = FindResourceA(module, resource as LPCSTR, RT_RCDATA as LPCSTR);
    if (*rsrc).is_null() {
        *rsrc = FindResourceA(module, resource as LPCSTR, RT_BITMAP as LPCSTR);
    }
    if (*rsrc).is_null() {
        if (*__wine_dbch___default).flags as core::ffi::c_int & (1 as core::ffi::c_int) << __WINE_DBCL_WARN as core::ffi::c_int != 0 {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0".as_ptr() as *const core::ffi::c_char,
                b"d3dx_load_resource_init_a\0".as_ptr() as *const core::ffi::c_char,
                3493 as core::ffi::c_int,
                b"Failed to find resource.\n\0".as_ptr() as *const core::ffi::c_char,
            );
        }
        return D3DXERR_INVALIDDATA as HRESULT;
    }
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_resource_init_w(module: HMODULE, resource: *const WCHAR, rsrc: *mut HRSRC) -> HRESULT {
    *rsrc = FindResourceW(module, resource as LPCWSTR, RT_RCDATA as LPCWSTR);
    if (*rsrc).is_null() {
        *rsrc = FindResourceW(module, resource as LPCWSTR, RT_BITMAP as LPCWSTR);
    }
    if (*rsrc).is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & ((1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int)
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/d3dx_helpers.c\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                b"d3dx_load_resource_init_w\0".as_ptr() as *const ::core::ffi::c_char,
                3505 as ::core::ffi::c_int,
                b"Failed to find resource.\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        return D3DXERR_INVALIDDATA as HRESULT;
    }
    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_resource(module: HMODULE, rsrc: HRSRC, data: *mut *mut core::ffi::c_void, size: *mut u32) -> HRESULT {
    let mut hglobal: HGLOBAL;

    *size = SizeofResource(module, rsrc) as u32;
    if *size == 0 {
        return D3DXERR_INVALIDDATA;
    }
    hglobal = LoadResource(module, rsrc);
    if hglobal.is_null() {
        return D3DXERR_INVALIDDATA;
    }
    *data = LockResource(hglobal) as *mut core::ffi::c_void;
    if (*data).is_null() {
        return D3DXERR_INVALIDDATA;
    }
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_resource_a(module: HMODULE, resource: *const core::ffi::c_char, data: *mut *mut core::ffi::c_void, size: *mut u32) -> HRESULT {
    let mut hr: HRESULT;
    let mut rsrc: HRSRC = core::ptr::null_mut();
    hr = d3dx_load_resource_init_a(module, resource, &raw mut rsrc);
    if hr < 0 {
        return hr;
    }
    return d3dx_load_resource(module, rsrc, data, size);
}
#[no_mangle]
pub unsafe extern "C" fn d3dx_load_resource_w(module: HMODULE, resource: *const WCHAR, data: *mut *mut core::ffi::c_void, size: *mut u32) -> HRESULT {
    let mut hr: HRESULT;
    let mut rsrc: HRSRC = core::ptr::null_mut();
    hr = d3dx_load_resource_init_w(module, resource, &mut rsrc);
    if hr < 0 {
        return hr;
    }
    return d3dx_load_resource(module, rsrc, data, size);
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2025 Connor McAdams for CodeWeavers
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
// #include "wine/debug.h"
// #include "d3dx_helpers.h"
//
// #define COBJMACROS
// #include "ole2.h"
// #include "wincodec.h"
//
// #define BCDEC_IMPLEMENTATION
// #define BCDEC_STATIC
// #include "bcdec.h"
// #define STB_DXT_IMPLEMENTATION
// #define STB_DXT_STATIC
// #include "stb_dxt.h"
// #include <assert.h>
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// #define D3DERR_INVALIDCALL  0x8876086c
// #define D3DXERR_INVALIDDATA 0x88760b59
// #define D3D_OK              S_OK
//
// #define D3DX_FILTER_NONE             0x00000001
// #define D3DX_FILTER_POINT            0x00000002
// #define D3DX_FILTER_LINEAR           0x00000003
// #define D3DX_FILTER_TRIANGLE         0x00000004
// #define D3DX_FILTER_BOX              0x00000005
// #define D3DX_FILTER_MIRROR_U         0x00010000
// #define D3DX_FILTER_MIRROR_V         0x00020000
// #define D3DX_FILTER_MIRROR_W         0x00040000
// #define D3DX_FILTER_MIRROR           0x00070000
// #define D3DX_FILTER_DITHER           0x00080000
// #define D3DX_FILTER_DITHER_DIFFUSION 0x00100000
// #define D3DX_FILTER_SRGB_IN          0x00200000
// #define D3DX_FILTER_SRGB_OUT         0x00400000
// #define D3DX_FILTER_SRGB             0x00600000
//
// /* These are custom Wine only filter flags. */
// #define D3DX_FILTER_PMA_IN  0x00800000
// #define D3DX_FILTER_PMA_OUT 0x01000000
// #define D3DX_FILTER_PMA     0x01800000
//
// #define D3DX_FILTER_INVALID_BITS     0xff80fff8
// HRESULT d3dx_validate_filter(uint32_t filter)
// {
//     if ((filter & D3DX_FILTER_INVALID_BITS) || !(filter & 0x7) || ((filter & 0x7) > D3DX_FILTER_BOX))
//         return D3DERR_INVALIDCALL;
//
//     return D3D_OK;
// }
//
// static uint32_t d3dx_conv_flags_from_filter(uint32_t filter)
// {
//     uint32_t conv_flags = 0;
//
//     if ((filter & D3DX_FILTER_PMA) && ((filter & D3DX_FILTER_PMA) != D3DX_FILTER_PMA))
//         conv_flags |= (filter & D3DX_FILTER_PMA_IN) ? CONV_FLAG_PM_ALPHA_IN : CONV_FLAG_PM_ALPHA_OUT;
//     if ((filter & D3DX_FILTER_SRGB) && ((filter & D3DX_FILTER_SRGB) != D3DX_FILTER_SRGB))
//         conv_flags |= (filter & D3DX_FILTER_SRGB_IN) ? CONV_FLAG_SRGB_IN : CONV_FLAG_SRGB_OUT;
//
//     return conv_flags;
// }
//
// HRESULT WINAPI WICCreateImagingFactory_Proxy(UINT, IWICImagingFactory**);
//
// /************************************************************
//  * pixel format table providing info about number of bytes per pixel,
//  * number of bits per channel and format type.
//  *
//  * Call get_format_info to request information about a specific format.
//  */
// static const struct pixel_format_desc formats[] =
// {
//     /* format                                    bpc               shifts             bpp blocks   alpha type   rgb type     flags */
//     {D3DX_PIXEL_FORMAT_B8G8R8_UNORM,             { 0,  8,  8,  8}, { 0, 16,  8,  0},  3, 1, 1,  3, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,           { 8,  8,  8,  8}, {24, 16,  8,  0},  4, 1, 1,  4, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,           { 0,  8,  8,  8}, { 0, 16,  8,  0},  4, 1, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,           { 8,  8,  8,  8}, {24,  0,  8, 16},  4, 1, 1,  4, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM,           { 0,  8,  8,  8}, { 0,  0,  8, 16},  4, 1, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B5G6R5_UNORM,             { 0,  5,  6,  5}, { 0, 11,  5,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,           { 0,  5,  5,  5}, { 0, 10,  5,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,           { 1,  5,  5,  5}, {15, 10,  5,  0},  2, 1, 1,  2, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B2G3R3_UNORM,             { 0,  3,  3,  2}, { 0,  5,  2,  0},  1, 1, 1,  1, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM,           { 8,  3,  3,  2}, { 8,  5,  2,  0},  2, 1, 1,  2, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,           { 4,  4,  4,  4}, {12,  8,  4,  0},  2, 1, 1,  2, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM,           { 0,  4,  4,  4}, { 0,  8,  4,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM,        { 2, 10, 10, 10}, {30, 20, 10,  0},  4, 1, 1,  4, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,        { 2, 10, 10, 10}, {30,  0, 10, 20},  4, 1, 1,  4, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_R16G16B16_UNORM,          { 0, 16, 16, 16}, { 0,  0, 16, 32},  6, 1, 1,  6, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_INTERNAL},
//     {D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM,       {16, 16, 16, 16}, {48,  0, 16, 32},  8, 1, 1,  8, CTYPE_UNORM, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_R8_UNORM,                 { 0,  8,  0,  0}, { 0,  0,  0,  0},  1, 1, 1,  1, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_R8_SNORM,                 { 0,  8,  0,  0}, { 0,  0,  0,  0},  1, 1, 1,  1, CTYPE_EMPTY, CTYPE_SNORM, FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_R8G8_UNORM,               { 0,  8,  8,  0}, { 0,  0,  8,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_R16_UNORM,                { 0, 16,  0,  0}, { 0,  0,  0,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_R16G16_UNORM,             { 0, 16, 16,  0}, { 0,  0, 16,  0},  4, 1, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, 0           },
//     {D3DX_PIXEL_FORMAT_A8_UNORM,                 { 8,  0,  0,  0}, { 0,  0,  0,  0},  1, 1, 1,  1, CTYPE_UNORM, CTYPE_EMPTY, 0           },
//     {D3DX_PIXEL_FORMAT_L8A8_UNORM,               { 8,  8,  0,  0}, { 8,  0,  0,  0},  2, 1, 1,  2, CTYPE_UNORM, CTYPE_LUMA,  0           },
//     {D3DX_PIXEL_FORMAT_L4A4_UNORM,               { 4,  4,  0,  0}, { 4,  0,  0,  0},  1, 1, 1,  1, CTYPE_UNORM, CTYPE_LUMA,  0           },
//     {D3DX_PIXEL_FORMAT_L8_UNORM,                 { 0,  8,  0,  0}, { 0,  0,  0,  0},  1, 1, 1,  1, CTYPE_EMPTY, CTYPE_LUMA,  0           },
//     {D3DX_PIXEL_FORMAT_L16_UNORM,                { 0, 16,  0,  0}, { 0,  0,  0,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_LUMA,  0           },
//     {D3DX_PIXEL_FORMAT_DXT1_UNORM,               { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4,  8, CTYPE_UNORM, CTYPE_UNORM, FMT_FLAG_DXT},
//     {D3DX_PIXEL_FORMAT_DXT2_UNORM,               { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4, 16, CTYPE_UNORM, CTYPE_UNORM, FMT_FLAG_DXT|FMT_FLAG_PM_ALPHA},
//     {D3DX_PIXEL_FORMAT_DXT3_UNORM,               { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4, 16, CTYPE_UNORM, CTYPE_UNORM, FMT_FLAG_DXT},
//     {D3DX_PIXEL_FORMAT_DXT4_UNORM,               { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4, 16, CTYPE_UNORM, CTYPE_UNORM, FMT_FLAG_DXT|FMT_FLAG_PM_ALPHA},
//     {D3DX_PIXEL_FORMAT_DXT5_UNORM,               { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4, 16, CTYPE_UNORM, CTYPE_UNORM, FMT_FLAG_DXT},
//     {D3DX_PIXEL_FORMAT_BC4_UNORM,                { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4,  8, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_DXT|FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_BC4_SNORM,                { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4,  8, CTYPE_EMPTY, CTYPE_SNORM, FMT_FLAG_DXT|FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_BC5_UNORM,                { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4, 16, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_DXT|FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_BC5_SNORM,                { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 4, 4, 16, CTYPE_EMPTY, CTYPE_SNORM, FMT_FLAG_DXT|FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_R16_FLOAT,                { 0, 16,  0,  0}, { 0,  0,  0,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_FLOAT, 0           },
//     {D3DX_PIXEL_FORMAT_R16G16_FLOAT,             { 0, 16, 16,  0}, { 0,  0, 16,  0},  4, 1, 1,  4, CTYPE_EMPTY, CTYPE_FLOAT, 0           },
//     {D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT,       {16, 16, 16, 16}, {48,  0, 16, 32},  8, 1, 1,  8, CTYPE_FLOAT, CTYPE_FLOAT, 0           },
//     {D3DX_PIXEL_FORMAT_R32_FLOAT,                { 0, 32,  0,  0}, { 0,  0,  0,  0},  4, 1, 1,  4, CTYPE_EMPTY, CTYPE_FLOAT, 0           },
//     {D3DX_PIXEL_FORMAT_R32G32_FLOAT,             { 0, 32, 32,  0}, { 0,  0, 32,  0},  8, 1, 1,  8, CTYPE_EMPTY, CTYPE_FLOAT, 0           },
//     {D3DX_PIXEL_FORMAT_R32G32B32_FLOAT,          { 0, 32, 32, 32}, { 0,  0, 32, 64}, 12, 1, 1, 12, CTYPE_EMPTY, CTYPE_FLOAT, FMT_FLAG_DXGI},
//     {D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT,       {32, 32, 32, 32}, {96,  0, 32, 64}, 16, 1, 1, 16, CTYPE_FLOAT, CTYPE_FLOAT, 0           },
//     {D3DX_PIXEL_FORMAT_P1_UINT,                  { 8,  8,  8,  8}, { 0,  0,  0,  0},  1, 8, 1,  1, CTYPE_INDEX, CTYPE_INDEX, FMT_FLAG_INTERNAL},
//     {D3DX_PIXEL_FORMAT_P2_UINT,                  { 8,  8,  8,  8}, { 0,  0,  0,  0},  1, 4, 1,  1, CTYPE_INDEX, CTYPE_INDEX, FMT_FLAG_INTERNAL},
//     {D3DX_PIXEL_FORMAT_P4_UINT,                  { 8,  8,  8,  8}, { 0,  0,  0,  0},  1, 2, 1,  1, CTYPE_INDEX, CTYPE_INDEX, FMT_FLAG_INTERNAL},
//     {D3DX_PIXEL_FORMAT_P8_UINT,                  { 8,  8,  8,  8}, { 0,  0,  0,  0},  1, 1, 1,  1, CTYPE_INDEX, CTYPE_INDEX, 0           },
//     {D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM,         { 8,  8,  8,  8}, { 8,  0,  0,  0},  2, 1, 1,  2, CTYPE_UNORM, CTYPE_INDEX, 0           },
//     {D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM,           { 8,  8,  8,  8}, {24,  0,  8, 16},  4, 1, 1,  4, CTYPE_SNORM, CTYPE_SNORM, 0           },
//     {D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM,       {16, 16, 16, 16}, {48,  0, 16, 32},  8, 1, 1,  8, CTYPE_SNORM, CTYPE_SNORM, 0           },
//     {D3DX_PIXEL_FORMAT_U8V8_SNORM,               { 0,  8,  8,  0}, { 0,  0,  8,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_SNORM, 0           },
//     {D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx,            { 0,  8,  8,  0}, { 0,  0,  8,  0},  2, 1, 1,  2, CTYPE_EMPTY, CTYPE_SHILO, 0           },
//     {D3DX_PIXEL_FORMAT_U16V16_SNORM,             { 0, 16, 16,  0}, { 0,  0, 16,  0},  4, 1, 1,  4, CTYPE_EMPTY, CTYPE_SNORM, 0           },
//     {D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM,    { 8,  8,  8,  0}, {16,  0,  8,  0},  4, 1, 1,  4, CTYPE_UNORM, CTYPE_SNORM, 0           },
//     {D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM, { 2, 10, 10, 10}, {30,  0, 10, 20},  4, 1, 1,  4, CTYPE_UNORM, CTYPE_SNORM, 0           },
//     {D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM,          { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 2, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_PACKED},
//     {D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM,          { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 2, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_PACKED},
//     {D3DX_PIXEL_FORMAT_UYVY,                     { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 2, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_PACKED},
//     {D3DX_PIXEL_FORMAT_YUY2,                     { 0,  0,  0,  0}, { 0,  0,  0,  0},  1, 2, 1,  4, CTYPE_EMPTY, CTYPE_UNORM, FMT_FLAG_PACKED},
//     /* marks last element */
//     {D3DX_PIXEL_FORMAT_COUNT,                    { 0,  0,  0,  0}, { 0,  0,  0,  0},  0, 1, 1,  0, CTYPE_EMPTY, CTYPE_EMPTY, 0           },
// };
//
// const struct pixel_format_desc *get_d3dx_pixel_format_info(enum d3dx_pixel_format_id format)
// {
//     return &formats[min(format, D3DX_PIXEL_FORMAT_COUNT)];
// }
//
// static const struct
// {
//     const GUID *wic_guid;
//     enum d3dx_pixel_format_id d3dx_pixel_format;
// } wic_pixel_formats[] =
// {
//     { &GUID_WICPixelFormat8bppIndexed, D3DX_PIXEL_FORMAT_P8_UINT },
//     { &GUID_WICPixelFormat1bppIndexed, D3DX_PIXEL_FORMAT_P1_UINT },
//     { &GUID_WICPixelFormat2bppIndexed, D3DX_PIXEL_FORMAT_P2_UINT },
//     { &GUID_WICPixelFormat4bppIndexed, D3DX_PIXEL_FORMAT_P4_UINT },
//     { &GUID_WICPixelFormat8bppGray,    D3DX_PIXEL_FORMAT_L8_UNORM },
//     { &GUID_WICPixelFormat16bppBGR555, D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM },
//     { &GUID_WICPixelFormat16bppBGR565, D3DX_PIXEL_FORMAT_B5G6R5_UNORM },
//     { &GUID_WICPixelFormat24bppBGR,    D3DX_PIXEL_FORMAT_B8G8R8_UNORM },
//     { &GUID_WICPixelFormat32bppBGR,    D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM },
//     { &GUID_WICPixelFormat32bppBGRA,   D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM },
//     { &GUID_WICPixelFormat48bppRGB,    D3DX_PIXEL_FORMAT_R16G16B16_UNORM },
//     { &GUID_WICPixelFormat64bppRGBA,   D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM },
// };
//
// static enum d3dx_pixel_format_id d3dx_pixel_format_id_from_wic_pixel_format(const GUID *guid)
// {
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE(wic_pixel_formats); i++)
//     {
//         if (IsEqualGUID(wic_pixel_formats[i].wic_guid, guid))
//             return wic_pixel_formats[i].d3dx_pixel_format;
//     }
//
//     return D3DX_PIXEL_FORMAT_COUNT;
//
// }
//
// static const GUID *wic_guid_from_d3dx_pixel_format_id(enum d3dx_pixel_format_id d3dx_pixel_format)
// {
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE(wic_pixel_formats); i++)
//     {
//         if (wic_pixel_formats[i].d3dx_pixel_format == d3dx_pixel_format)
//             return wic_pixel_formats[i].wic_guid;
//     }
//
//     return NULL;
// }
//
// #define TGA_IMAGETYPE_COLORMAPPED 1
// #define TGA_IMAGETYPE_TRUECOLOR 2
// #define TGA_IMAGETYPE_GRAYSCALE 3
// #define TGA_IMAGETYPE_MASK 0x07
// #define TGA_IMAGETYPE_RLE 8
//
// #define TGA_IMAGE_RIGHTTOLEFT 0x10
// #define TGA_IMAGE_TOPTOBOTTOM 0x20
//
// #pragma pack(push,1)
// struct tga_header
// {
//     uint8_t  id_length;
//     uint8_t  color_map_type;
//     uint8_t  image_type;
//     uint16_t color_map_firstentry;
//     uint16_t color_map_length;
//     uint8_t  color_map_entrysize;
//     uint16_t xorigin;
//     uint16_t yorigin;
//     uint16_t width;
//     uint16_t height;
//     uint8_t  depth;
//     uint8_t  image_descriptor;
// };
// #pragma pack(pop)
//
// #ifndef MAKEFOURCC
// #define MAKEFOURCC(ch0, ch1, ch2, ch3)  \
//     ((DWORD)(BYTE)(ch0) | ((DWORD)(BYTE)(ch1) << 8) |  \
//     ((DWORD)(BYTE)(ch2) << 16) | ((DWORD)(BYTE)(ch3) << 24 ))
// #endif
//
// static const struct
// {
//     struct dds_pixel_format dds_pixel_format;
//     enum d3dx_pixel_format_id d3dx_pixel_format;
// } dds_pixel_formats[] =
// {
//     /* DDS_PF_FOURCC. */
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('U','Y','V','Y') }, D3DX_PIXEL_FORMAT_UYVY },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('Y','U','Y','2') }, D3DX_PIXEL_FORMAT_YUY2 },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('R','G','B','G') }, D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('G','R','G','B') }, D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('D','X','T','1') }, D3DX_PIXEL_FORMAT_DXT1_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('D','X','T','2') }, D3DX_PIXEL_FORMAT_DXT2_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('D','X','T','3') }, D3DX_PIXEL_FORMAT_DXT3_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('D','X','T','4') }, D3DX_PIXEL_FORMAT_DXT4_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('D','X','T','5') }, D3DX_PIXEL_FORMAT_DXT5_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('B','C','4','U') }, D3DX_PIXEL_FORMAT_BC4_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('B','C','4','S') }, D3DX_PIXEL_FORMAT_BC4_SNORM },
//     /* ATI2 is treated identically to BC5U in d3dx10+. */
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('A','T','I','2') }, D3DX_PIXEL_FORMAT_BC5_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('B','C','5','U') }, D3DX_PIXEL_FORMAT_BC5_UNORM },
//     { { 32, DDS_PF_FOURCC, MAKEFOURCC('B','C','5','S') }, D3DX_PIXEL_FORMAT_BC5_SNORM },
//     /* These aren't actually fourcc values, they're just D3DFMT values. */
//     { { 32, DDS_PF_FOURCC, 0x24 }, D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM },
//     { { 32, DDS_PF_FOURCC, 0x6e }, D3DX_PIXEL_FORMAT_U16V16W16Q16_SNORM },
//     { { 32, DDS_PF_FOURCC, 0x6f }, D3DX_PIXEL_FORMAT_R16_FLOAT },
//     { { 32, DDS_PF_FOURCC, 0x70 }, D3DX_PIXEL_FORMAT_R16G16_FLOAT },
//     { { 32, DDS_PF_FOURCC, 0x71 }, D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT },
//     { { 32, DDS_PF_FOURCC, 0x72 }, D3DX_PIXEL_FORMAT_R32_FLOAT },
//     { { 32, DDS_PF_FOURCC, 0x73 }, D3DX_PIXEL_FORMAT_R32G32_FLOAT },
//     { { 32, DDS_PF_FOURCC, 0x74 }, D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT },
//     { { 32, DDS_PF_FOURCC, 0x75 }, D3DX_PIXEL_FORMAT_U8V8_SNORM_Cx },
//     /* DDS_PF_RGB. */
//     { { 32, DDS_PF_RGB,  0, 8,  0xe0,       0x1c,       0x03,       0x00       }, D3DX_PIXEL_FORMAT_B2G3R3_UNORM },
//     { { 32, DDS_PF_RGB,  0, 16, 0xf800,     0x07e0,     0x001f,     0x0000     }, D3DX_PIXEL_FORMAT_B5G6R5_UNORM },
//     { { 32, DDS_PF_RGB,  0, 16, 0x7c00,     0x03e0,     0x001f,     0x0000     }, D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM },
//     { { 32, DDS_PF_RGB,  0, 16, 0x0f00,     0x00f0,     0x000f,     0x0000     }, D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM },
//     { { 32, DDS_PF_RGB,  0, 24, 0xff0000,   0x00ff00,   0x0000ff,   0x000000   }, D3DX_PIXEL_FORMAT_B8G8R8_UNORM },
//     { { 32, DDS_PF_RGB,  0, 32, 0x00ff0000, 0x0000ff00, 0x000000ff, 0x00000000 }, D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM },
//     { { 32, DDS_PF_RGB,  0, 32, 0x0000ffff, 0xffff0000, 0x00000000, 0x00000000 }, D3DX_PIXEL_FORMAT_R16G16_UNORM },
//     { { 32, DDS_PF_RGB,  0, 32, 0x000000ff, 0x0000ff00, 0x00ff0000, 0x00000000 }, D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 16, 0x00e0,     0x001c,     0x0003,     0xff00     }, D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 16, 0x7c00,     0x03e0,     0x001f,     0x8000     }, D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 16, 0x0f00,     0x00f0,     0x000f,     0xf000     }, D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 32, 0x00ff0000, 0x0000ff00, 0x000000ff, 0xff000000 }, D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 32, 0x000000ff, 0x0000ff00, 0x00ff0000, 0xff000000 }, D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 32, 0x3ff00000, 0x000ffc00, 0x000003ff, 0xc0000000 }, D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM },
//     { { 32, DDS_PF_RGB | DDS_PF_ALPHA, 0, 32, 0x000003ff, 0x000ffc00, 0x3ff00000, 0xc0000000 }, D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM },
//     /* DDS_PF_INDEXED. */
//     { { 32, DDS_PF_INDEXED, 0, 8 },                                   D3DX_PIXEL_FORMAT_P8_UINT },
//     { { 32, DDS_PF_INDEXED | DDS_PF_ALPHA, 0, 16, 0, 0, 0, 0xff00, }, D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM },
//     /* DDS_PF_LUMINANCE. */
//     { { 32, DDS_PF_LUMINANCE, 0,  8, 0x00ff },                              D3DX_PIXEL_FORMAT_L8_UNORM },
//     { { 32, DDS_PF_LUMINANCE, 0, 16, 0xffff },                              D3DX_PIXEL_FORMAT_L16_UNORM },
//     { { 32, DDS_PF_LUMINANCE | DDS_PF_ALPHA, 0,  8, 0x000f, 0, 0, 0x00f0 }, D3DX_PIXEL_FORMAT_L4A4_UNORM },
//     { { 32, DDS_PF_LUMINANCE | DDS_PF_ALPHA, 0, 16, 0x00ff, 0, 0, 0xff00 }, D3DX_PIXEL_FORMAT_L8A8_UNORM },
//     /* Exceptional case, A8L8 can also have 8bpp. */
//     { { 32, DDS_PF_LUMINANCE | DDS_PF_ALPHA, 0, 8,  0x00ff, 0, 0, 0xff00 }, D3DX_PIXEL_FORMAT_L8A8_UNORM },
//     /* DDS_PF_ALPHA_ONLY. */
//     { { 32, DDS_PF_ALPHA_ONLY, 0, 8, 0, 0, 0, 0xff }, D3DX_PIXEL_FORMAT_A8_UNORM },
//     /* DDS_PF_BUMPDUDV. */
//     { { 32, DDS_PF_BUMPDUDV, 0, 16, 0x000000ff, 0x0000ff00, 0x00000000, 0x00000000 }, D3DX_PIXEL_FORMAT_U8V8_SNORM },
//     { { 32, DDS_PF_BUMPDUDV, 0, 32, 0x0000ffff, 0xffff0000, 0x00000000, 0x00000000 }, D3DX_PIXEL_FORMAT_U16V16_SNORM },
//     { { 32, DDS_PF_BUMPDUDV, 0, 32, 0x000000ff, 0x0000ff00, 0x00ff0000, 0xff000000 }, D3DX_PIXEL_FORMAT_U8V8W8Q8_SNORM },
//     { { 32, DDS_PF_BUMPDUDV | DDS_PF_ALPHA, 0, 32, 0x3ff00000, 0x000ffc00, 0x000003ff, 0xc0000000 }, D3DX_PIXEL_FORMAT_U10V10W10_SNORM_A2_UNORM },
//     /* DDS_PF_BUMPLUMINANCE. */
//     { { 32, DDS_PF_BUMPLUMINANCE, 0, 32, 0x000000ff, 0x0000ff00, 0x00ff0000, 0x00000000 }, D3DX_PIXEL_FORMAT_U8V8_SNORM_L8X8_UNORM },
// };
//
// static BOOL dds_pixel_format_compare(const struct dds_pixel_format *pf_a, const struct dds_pixel_format *pf_b,
//         BOOL check_rmask, BOOL check_gmask, BOOL check_bmask, BOOL check_amask)
// {
//     return pf_a->bpp == pf_b->bpp && !((check_rmask && pf_a->rmask != pf_b->rmask)
//             || (check_gmask && pf_a->gmask != pf_b->gmask) || (check_bmask && pf_a->bmask != pf_b->bmask)
//             || (check_amask && pf_a->amask != pf_b->amask));
// }
//
// static enum d3dx_pixel_format_id d3dx_pixel_format_id_from_dds_pixel_format(const struct dds_pixel_format *pixel_format)
// {
//     DWORD flags = pixel_format->flags;
//     uint32_t i;
//
//     TRACE("pixel_format: size %lu, flags %#lx, fourcc %#lx, bpp %lu.\n", pixel_format->size,
//             pixel_format->flags, pixel_format->fourcc, pixel_format->bpp);
//     TRACE("rmask %#lx, gmask %#lx, bmask %#lx, amask %#lx.\n", pixel_format->rmask, pixel_format->gmask,
//             pixel_format->bmask, pixel_format->amask);
//
//     /* DDS_PF_FOURCC overrides all other flags. */
//     if (flags & DDS_PF_FOURCC)
//         flags = DDS_PF_FOURCC;
//     for (i = 0; i < ARRAY_SIZE(dds_pixel_formats); ++i)
//     {
//         const struct dds_pixel_format *dds_pf = &dds_pixel_formats[i].dds_pixel_format;
//
//         if (flags != dds_pf->flags)
//             continue;
//
//         switch (flags & ~DDS_PF_ALPHA)
//         {
//             case DDS_PF_ALPHA_ONLY:
//                 if (dds_pixel_format_compare(pixel_format, dds_pf, FALSE, FALSE, FALSE, TRUE))
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             case DDS_PF_FOURCC:
//                 if (pixel_format->fourcc == dds_pf->fourcc)
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             case DDS_PF_INDEXED:
//                 if (dds_pixel_format_compare(pixel_format, dds_pf, FALSE, FALSE, FALSE, pixel_format->flags & DDS_PF_ALPHA))
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             case DDS_PF_RGB:
//                 if (dds_pixel_format_compare(pixel_format, dds_pf, TRUE, TRUE, TRUE, pixel_format->flags & DDS_PF_ALPHA))
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             case DDS_PF_LUMINANCE:
//                 if (dds_pixel_format_compare(pixel_format, dds_pf, TRUE, FALSE, FALSE, pixel_format->flags & DDS_PF_ALPHA))
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             case DDS_PF_BUMPLUMINANCE:
//                 if (dds_pixel_format_compare(pixel_format, dds_pf, TRUE, TRUE, TRUE, FALSE))
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             case DDS_PF_BUMPDUDV:
//                 if (dds_pixel_format_compare(pixel_format, dds_pf, TRUE, TRUE, TRUE, TRUE))
//                     return dds_pixel_formats[i].d3dx_pixel_format;
//                 break;
//
//             default:
//                 assert(0); /* Should not happen. */
//                 break;
//         }
//     }
//
//     WARN("Unknown pixel format (flags %#lx, fourcc %#lx, bpp %lu, r %#lx, g %#lx, b %#lx, a %#lx).\n",
//         pixel_format->flags, pixel_format->fourcc, pixel_format->bpp,
//         pixel_format->rmask, pixel_format->gmask, pixel_format->bmask, pixel_format->amask);
//     return D3DX_PIXEL_FORMAT_COUNT;
// }
//
// static HRESULT dds_pixel_format_from_d3dx_pixel_format_id(struct dds_pixel_format *pixel_format,
//         enum d3dx_pixel_format_id d3dx_pixel_format)
// {
//     const struct dds_pixel_format *pf = NULL;
//     uint32_t i;
//
//     for (i = 0; i < ARRAY_SIZE(dds_pixel_formats); ++i)
//     {
//         if (dds_pixel_formats[i].d3dx_pixel_format == d3dx_pixel_format)
//         {
//             pf = &dds_pixel_formats[i].dds_pixel_format;
//             break;
//         }
//     }
//
//     if (!pf)
//     {
//         WARN("Unhandled format %#x.\n", d3dx_pixel_format);
//         return E_NOTIMPL;
//     }
//
//     if (pixel_format)
//         *pixel_format = *pf;
//
//     return D3D_OK;
// }
//
// enum d3dx_pixel_format_id d3dx_pixel_format_id_from_dxgi_format(uint32_t format)
// {
//     switch (format)
//     {
//         case DXGI_FORMAT_R8G8B8A8_UNORM:           return D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM;
//         case DXGI_FORMAT_B8G8R8A8_UNORM:           return D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM;
//         case DXGI_FORMAT_B8G8R8X8_UNORM:           return D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM;
//         case DXGI_FORMAT_B5G6R5_UNORM:             return D3DX_PIXEL_FORMAT_B5G6R5_UNORM;
//         case DXGI_FORMAT_B5G5R5A1_UNORM:           return D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM;
//         case DXGI_FORMAT_B4G4R4A4_UNORM:           return D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM;
//         case DXGI_FORMAT_R10G10B10A2_UNORM:        return D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM;
//         case DXGI_FORMAT_R16G16B16A16_UNORM:       return D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM;
//         case DXGI_FORMAT_R8_UNORM:                 return D3DX_PIXEL_FORMAT_R8_UNORM;
//         case DXGI_FORMAT_R8_SNORM:                 return D3DX_PIXEL_FORMAT_R8_SNORM;
//         case DXGI_FORMAT_R8G8_UNORM:               return D3DX_PIXEL_FORMAT_R8G8_UNORM;
//         case DXGI_FORMAT_R16_UNORM:                return D3DX_PIXEL_FORMAT_R16_UNORM;
//         case DXGI_FORMAT_R16G16_UNORM:             return D3DX_PIXEL_FORMAT_R16G16_UNORM;
//         case DXGI_FORMAT_A8_UNORM:                 return D3DX_PIXEL_FORMAT_A8_UNORM;
//         case DXGI_FORMAT_R16_FLOAT:                return D3DX_PIXEL_FORMAT_R16_FLOAT;
//         case DXGI_FORMAT_R16G16_FLOAT:             return D3DX_PIXEL_FORMAT_R16G16_FLOAT;
//         case DXGI_FORMAT_R16G16B16A16_FLOAT:       return D3DX_PIXEL_FORMAT_R16G16B16A16_FLOAT;
//         case DXGI_FORMAT_R32_FLOAT:                return D3DX_PIXEL_FORMAT_R32_FLOAT;
//         case DXGI_FORMAT_R32G32_FLOAT:             return D3DX_PIXEL_FORMAT_R32G32_FLOAT;
//         case DXGI_FORMAT_R32G32B32_FLOAT:          return D3DX_PIXEL_FORMAT_R32G32B32_FLOAT;
//         case DXGI_FORMAT_R32G32B32A32_FLOAT:       return D3DX_PIXEL_FORMAT_R32G32B32A32_FLOAT;
//         case DXGI_FORMAT_G8R8_G8B8_UNORM:          return D3DX_PIXEL_FORMAT_G8R8_G8B8_UNORM;
//         case DXGI_FORMAT_R8G8_B8G8_UNORM:          return D3DX_PIXEL_FORMAT_R8G8_B8G8_UNORM;
//         case DXGI_FORMAT_BC1_UNORM:                return D3DX_PIXEL_FORMAT_BC1_UNORM;
//         case DXGI_FORMAT_BC2_UNORM:                return D3DX_PIXEL_FORMAT_BC2_UNORM;
//         case DXGI_FORMAT_BC3_UNORM:                return D3DX_PIXEL_FORMAT_BC3_UNORM;
//         case DXGI_FORMAT_BC4_UNORM:                return D3DX_PIXEL_FORMAT_BC4_UNORM;
//         case DXGI_FORMAT_BC4_SNORM:                return D3DX_PIXEL_FORMAT_BC4_SNORM;
//         case DXGI_FORMAT_BC5_UNORM:                return D3DX_PIXEL_FORMAT_BC5_UNORM;
//         case DXGI_FORMAT_BC5_SNORM:                return D3DX_PIXEL_FORMAT_BC5_SNORM;
//         case DXGI_FORMAT_R8G8B8A8_SNORM:           return D3DX_PIXEL_FORMAT_R8G8B8A8_SNORM;
//         case DXGI_FORMAT_R8G8_SNORM:               return D3DX_PIXEL_FORMAT_R8G8_SNORM;
//         case DXGI_FORMAT_R16G16_SNORM:             return D3DX_PIXEL_FORMAT_R16G16_SNORM;
//         case DXGI_FORMAT_R16G16B16A16_SNORM:       return D3DX_PIXEL_FORMAT_R16G16B16A16_SNORM;
//
//         default:
//             FIXME("Unhandled DXGI format %#x.\n", format);
//             return D3DX_PIXEL_FORMAT_COUNT;
//     }
// }
//
// void d3dx_get_next_mip_level_size(struct volume *size)
// {
//     size->width  = max(size->width  / 2, 1);
//     size->height = max(size->height / 2, 1);
//     size->depth  = max(size->depth  / 2, 1);
// }
//
// void d3dx_get_mip_level_size(struct volume *size, uint32_t level)
// {
//     uint32_t i;
//
//     for (i = 0; i < level; ++i)
//         d3dx_get_next_mip_level_size(size);
// }
//
// uint32_t d3dx_get_max_mip_levels_for_size(uint32_t width, uint32_t height, uint32_t depth)
// {
//     struct volume tmp = { width, height, depth };
//     uint32_t mip_levels = 1;
//
//     while (!(tmp.width == 1 && tmp.height == 1 && tmp.depth == 1))
//     {
//         d3dx_get_next_mip_level_size(&tmp);
//         mip_levels++;
//     }
//
//     return mip_levels;
// }
//
// static BOOL d3dx_size_is_half(struct volume *src, struct volume *dst)
// {
//     return (max(src->width / 2, 1) == dst->width) && (max(src->height / 2, 1) == dst->height)
//         && (max(src->depth / 2, 1) == dst->depth);
// }
//
// static BOOL d3dx_size_is_pow2(struct volume *size)
// {
//     return is_pow2(size->width) && is_pow2(size->height) && is_pow2(size->depth);
// }
//
// static const char *debug_volume(const struct volume *volume)
// {
//     if (!volume)
//         return "(null)";
//     return wine_dbg_sprintf("(%ux%ux%u)", volume->width, volume->height, volume->depth);
// }
//
// HRESULT d3dx_calculate_pixels_size(enum d3dx_pixel_format_id format, uint32_t width, uint32_t height,
//     uint32_t *pitch, uint32_t *size)
// {
//     const struct pixel_format_desc *format_desc = get_d3dx_pixel_format_info(format);
//
//     if (is_unknown_format(format_desc))
//         return E_NOTIMPL;
//
//     if (format_desc->block_width != 1 || format_desc->block_height != 1)
//     {
//         *pitch = format_desc->block_byte_count
//             * max(1, (width + format_desc->block_width - 1) / format_desc->block_width);
//         *size = *pitch
//             * max(1, (height + format_desc->block_height - 1) / format_desc->block_height);
//     }
//     else
//     {
//         *pitch = width * format_desc->bytes_per_pixel;
//         *size = *pitch * height;
//     }
//
//     return D3D_OK;
// }
//
// uint32_t d3dx_calculate_layer_pixels_size(enum d3dx_pixel_format_id format, uint32_t width, uint32_t height, uint32_t depth,
//         uint32_t mip_levels)
// {
//     uint32_t layer_size, row_pitch, slice_pitch, i;
//     struct volume dims = { width, height, depth };
//
//     layer_size = 0;
//     for (i = 0; i < mip_levels; ++i)
//     {
//         if (FAILED(d3dx_calculate_pixels_size(format, dims.width, dims.height, &row_pitch, &slice_pitch)))
//             return 0;
//         layer_size += slice_pitch * dims.depth;
//         d3dx_get_next_mip_level_size(&dims);
//     }
//
//     return layer_size;
// }
//
// HRESULT d3dx_init_dds_header(struct dds_header *header, enum d3dx_resource_type resource_type,
//         enum d3dx_pixel_format_id format, const struct volume *size, uint32_t mip_levels)
// {
//     HRESULT hr;
//
//     memset(header, 0, sizeof(*header));
//     header->signature = MAKEFOURCC('D','D','S',' ');
//     /* The signature is not really part of the DDS header. */
//     header->size = sizeof(*header) - FIELD_OFFSET(struct dds_header, size);
//     hr = dds_pixel_format_from_d3dx_pixel_format_id(&header->pixel_format, format);
//     if (FAILED(hr))
//         return hr;
//
//     header->flags = DDS_CAPS | DDS_HEIGHT | DDS_WIDTH | DDS_PIXELFORMAT;
//     header->height = size->height;
//     header->width = size->width;
//     header->caps = DDS_CAPS_TEXTURE;
//     if (size->depth > 1)
//     {
//         header->flags |= DDS_DEPTH;
//         header->depth = size->depth;
//         header->caps2 |= DDS_CAPS2_VOLUME;
//     }
//
//     if (mip_levels > 1)
//     {
//         header->flags |= DDS_MIPMAPCOUNT;
//         header->caps |= (DDS_CAPS_MIPMAP | DDS_CAPS_COMPLEX);
//         header->miplevels = mip_levels;
//     }
//
//     if (resource_type == D3DX_RESOURCE_TYPE_CUBE_TEXTURE)
//     {
//         header->caps |= DDS_CAPS_COMPLEX;
//         header->caps2 |= (DDS_CAPS2_CUBEMAP | DDS_CAPS2_CUBEMAP_ALL_FACES);
//     }
//
//     if (header->pixel_format.flags & DDS_PF_ALPHA || header->pixel_format.flags & DDS_PF_ALPHA_ONLY)
//         header->caps |= DDSCAPS_ALPHA;
//     if (header->pixel_format.flags & DDS_PF_INDEXED)
//         header->caps |= DDSCAPS_PALETTE;
//
//     return D3D_OK;
// }
//
// static const GUID *wic_container_guid_from_d3dx_file_format(enum d3dx_image_file_format iff)
// {
//     switch (iff)
//     {
//         case D3DX_IMAGE_FILE_FORMAT_DIB:
//         case D3DX_IMAGE_FILE_FORMAT_BMP: return &GUID_ContainerFormatBmp;
//         case D3DX_IMAGE_FILE_FORMAT_JPG: return &GUID_ContainerFormatJpeg;
//         case D3DX_IMAGE_FILE_FORMAT_PNG: return &GUID_ContainerFormatPng;
//         case D3DX_IMAGE_FILE_FORMAT_TIFF: return &GUID_ContainerFormatTiff;
//         case D3DX_IMAGE_FILE_FORMAT_GIF:  return &GUID_ContainerFormatGif;
//         case D3DX_IMAGE_FILE_FORMAT_WMP:  return &GUID_ContainerFormatWmp;
//         default:
//             assert(0 && "Unexpected file format.");
//             return NULL;
//     }
// }
//
// static HRESULT d3dx_pixels_save_wic(struct d3dx_pixels *pixels, const struct pixel_format_desc *fmt_desc,
//         enum d3dx_image_file_format image_file_format, IStream **wic_file, uint32_t *wic_file_size)
// {
//     const GUID *container_format = wic_container_guid_from_d3dx_file_format(image_file_format);
//     const GUID *pixel_format_guid = wic_guid_from_d3dx_pixel_format_id(fmt_desc->format);
//     IWICBitmapFrameEncode *wic_frame = NULL;
//     IPropertyBag2 *encoder_options = NULL;
//     IWICBitmapEncoder *wic_encoder = NULL;
//     WICPixelFormatGUID wic_pixel_format;
//     const LARGE_INTEGER seek = { 0 };
//     IWICImagingFactory *wic_factory;
//     IWICPalette *wic_palette = NULL;
//     IStream *stream = NULL;
//     STATSTG stream_stats;
//     HRESULT hr;
//
//     assert(container_format && pixel_format_guid);
//     hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION, &wic_factory);
//     if (FAILED(hr))
//         return D3DERR_INVALIDCALL;
//
//     hr = IWICImagingFactory_CreateEncoder(wic_factory, container_format, NULL, &wic_encoder);
//     if (FAILED(hr))
//     {
//         hr = D3DERR_INVALIDCALL;
//         goto exit;
//     }
//
//     hr = CreateStreamOnHGlobal(NULL, TRUE, &stream);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapEncoder_Initialize(wic_encoder, stream, WICBitmapEncoderNoCache);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapEncoder_CreateNewFrame(wic_encoder, &wic_frame, &encoder_options);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapFrameEncode_Initialize(wic_frame, encoder_options);
//     if (FAILED(hr))
//         goto exit;
//
//     if (image_file_format == D3DX_IMAGE_FILE_FORMAT_JPG)
//         FIXME("JPEG saving quality adjustment currently unimplemented, expect lower quality JPEG.\n");
//
//     hr = IWICBitmapFrameEncode_SetSize(wic_frame, pixels->size.width, pixels->size.height);
//     if (FAILED(hr))
//         goto exit;
//
//     if (pixels->palette)
//     {
//         WICColor tmp_palette[256];
//         unsigned int i;
//
//         hr = IWICImagingFactory_CreatePalette(wic_factory, &wic_palette);
//         if (FAILED(hr))
//             goto exit;
//
//         for (i = 0; i < ARRAY_SIZE(tmp_palette); ++i)
//         {
//             const PALETTEENTRY *pe = &pixels->palette[i];
//
//             tmp_palette[i] = (pe->peFlags << 24) | (pe->peRed << 16) | (pe->peGreen << 8) | (pe->peBlue);
//         }
//
//         hr = IWICPalette_InitializeCustom(wic_palette, tmp_palette, ARRAY_SIZE(tmp_palette));
//         if (FAILED(hr))
//             goto exit;
//
//         hr = IWICBitmapFrameEncode_SetPalette(wic_frame, wic_palette);
//         if (FAILED(hr))
//             goto exit;
//     }
//
//     /*
//      * Encode 32bpp BGRA format surfaces as 32bpp BGRX for BMP.
//      * This matches the behavior of native.
//      */
//     if (IsEqualGUID(&GUID_ContainerFormatBmp, container_format) && (fmt_desc->format == D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM))
//         pixel_format_guid = wic_guid_from_d3dx_pixel_format_id(D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM);
//
//     wic_pixel_format = *pixel_format_guid;
//     hr = IWICBitmapFrameEncode_SetPixelFormat(wic_frame, &wic_pixel_format);
//     if (FAILED(hr))
//         goto exit;
//
//     if (!IsEqualGUID(pixel_format_guid, &wic_pixel_format))
//     {
//         ERR("SetPixelFormat returned a different pixel format.\n");
//         hr = E_FAIL;
//         goto exit;
//     }
//
//     hr = IWICBitmapFrameEncode_WritePixels(wic_frame, pixels->size.height, pixels->row_pitch, pixels->slice_pitch,
//             (BYTE *)pixels->data);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapFrameEncode_Commit(wic_frame);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapEncoder_Commit(wic_encoder);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IStream_Seek(stream, seek, STREAM_SEEK_SET, NULL);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IStream_Stat(stream, &stream_stats, STATFLAG_NONAME);
//     if (FAILED(hr))
//         goto exit;
//
//     if (!stream_stats.cbSize.u.HighPart && !!stream_stats.cbSize.u.LowPart)
//     {
//         *wic_file = stream;
//         *wic_file_size = stream_stats.cbSize.u.LowPart;
//     }
//     else
//     {
//         hr = D3DXERR_INVALIDDATA;
//     }
//
// exit:
//     if (wic_factory)
//         IWICImagingFactory_Release(wic_factory);
//     if (stream && (*wic_file != stream))
//         IStream_Release(stream);
//     if (wic_frame)
//         IWICBitmapFrameEncode_Release(wic_frame);
//     if (wic_palette)
//         IWICPalette_Release(wic_palette);
//     if (encoder_options)
//         IPropertyBag2_Release(encoder_options);
//     if (wic_encoder)
//         IWICBitmapEncoder_Release(wic_encoder);
//
//     return hr;
// }
//
// static const enum d3dx_pixel_format_id tga_save_pixel_formats[] =
// {
//     D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
//     D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM
// };
//
// static const enum d3dx_pixel_format_id png_save_pixel_formats[] =
// {
//     D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
//     D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
//     D3DX_PIXEL_FORMAT_R16G16B16A16_UNORM
// };
//
// static const enum d3dx_pixel_format_id jpg_save_pixel_formats[] =
// {
//     D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
// };
//
// static const enum d3dx_pixel_format_id bmp_save_pixel_formats[] =
// {
//     D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM,
//     D3DX_PIXEL_FORMAT_B5G6R5_UNORM,
//     D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
//     D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM,
//     D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM,
//     D3DX_PIXEL_FORMAT_P8_UINT,
// };
//
// static const enum d3dx_pixel_format_id unimplemented_bmp_save_pixel_formats[] =
// {
//     D3DX_PIXEL_FORMAT_A8_UNORM,
//     D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM,
//     D3DX_PIXEL_FORMAT_L8A8_UNORM,
//     D3DX_PIXEL_FORMAT_L16_UNORM,
//     D3DX_PIXEL_FORMAT_B2G3R3_UNORM,
//     D3DX_PIXEL_FORMAT_R16_FLOAT,
//     D3DX_PIXEL_FORMAT_R16G16_FLOAT,
//     D3DX_PIXEL_FORMAT_R16G16_UNORM,
//     D3DX_PIXEL_FORMAT_R32_FLOAT,
//     D3DX_PIXEL_FORMAT_R32G32_FLOAT,
//     D3DX_PIXEL_FORMAT_B4G4R4X4_UNORM,
//     D3DX_PIXEL_FORMAT_B4G4R4A4_UNORM,
//     D3DX_PIXEL_FORMAT_B2G3R3A8_UNORM,
//     D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM,
//     D3DX_PIXEL_FORMAT_R8G8B8X8_UNORM,
//     D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM,
//     D3DX_PIXEL_FORMAT_B10G10R10A2_UNORM,
//     D3DX_PIXEL_FORMAT_R10G10B10A2_UNORM,
// };
//
// static enum d3dx_pixel_format_id d3dx_get_closest_d3dx_pixel_format_id(const enum d3dx_pixel_format_id *format_ids,
//         uint32_t format_ids_size, enum d3dx_pixel_format_id format_id)
// {
//     const struct pixel_format_desc *fmt, *curfmt, *bestfmt = NULL;
//     int bestscore = INT_MIN, rgb_channels, a_channel, i, j;
//     BOOL alpha_only, rgb_only;
//
//     for (i = 0; i < format_ids_size; ++i)
//     {
//         if (format_ids[i] == format_id)
//             return format_id;
//     }
//
//     TRACE("Requested format is not directly supported, looking for the best alternative.\n");
//     switch (format_id)
//     {
//         case D3DX_PIXEL_FORMAT_P8_UINT:
//         case D3DX_PIXEL_FORMAT_P8_UINT_A8_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT1_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT2_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT3_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT4_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT5_UNORM:
//             fmt = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM);
//             break;
//
//         default:
//             fmt = get_d3dx_pixel_format_info(format_id);
//             break;
//     }
//
//     alpha_only = rgb_only = FALSE;
//     if (fmt->a_type != CTYPE_EMPTY && fmt->rgb_type == CTYPE_EMPTY)
//         alpha_only = TRUE;
//     else if (fmt->a_type == CTYPE_EMPTY && fmt->rgb_type != CTYPE_EMPTY)
//         rgb_only = TRUE;
//
//     if (fmt->rgb_type == CTYPE_LUMA)
//         rgb_channels = 3;
//     else
//         rgb_channels = !!fmt->bits[1] + !!fmt->bits[2] + !!fmt->bits[3];
//     a_channel = !!fmt->bits[0];
//     for (i = 0; i < format_ids_size; ++i)
//     {
//         int cur_rgb_channels, cur_a_channel, score;
//
//         curfmt = get_d3dx_pixel_format_info(format_ids[i]);
//         if (!is_conversion_to_supported(curfmt))
//             continue;
//         if (alpha_only && curfmt->a_type == CTYPE_EMPTY)
//             continue;
//         if (rgb_only && curfmt->rgb_type == CTYPE_EMPTY)
//             continue;
//         if ((fmt->rgb_type == CTYPE_SNORM && curfmt->rgb_type != CTYPE_SNORM)
//                 || (fmt->rgb_type == CTYPE_SHILO && curfmt->rgb_type != CTYPE_SHILO))
//             continue;
//
//         cur_rgb_channels = !!curfmt->bits[1] + !!curfmt->bits[2] + !!curfmt->bits[3];
//         cur_a_channel = !!curfmt->bits[0];
//         /* Calculate a score for this format. */
//         score = 512 * (format_types_match(curfmt, fmt));
//         score -= 32 * abs(cur_a_channel - a_channel);
//         score -= 32 * abs(cur_rgb_channels - rgb_channels);
//         for (j = 0; j < 4; ++j)
//         {
//             int diff = curfmt->bits[j] - fmt->bits[j];
//
//             score -= (diff < 0 ? -diff * 8 : diff) * (j == 0 ? 1 : 2);
//         }
//
//         if (score > bestscore)
//         {
//             bestscore = score;
//             bestfmt = curfmt;
//         }
//     }
//
//     return (bestfmt) ? bestfmt->format : D3DX_PIXEL_FORMAT_COUNT;
// }
//
// HRESULT d3dx_save_pixels_to_memory(struct d3dx_pixels *src_pixels, const struct pixel_format_desc *src_fmt_desc,
//         enum d3dx_image_file_format file_format, const struct d3dx_buffer_wrapper *wrapper,
//         struct d3dx_buffer *dst_buffer)
// {
//     enum d3dx_pixel_format_id dst_format = src_fmt_desc->format;
//     const struct pixel_format_desc *dst_fmt_desc;
//     uint32_t dst_row_pitch, dst_slice_pitch;
//     struct d3dx_pixels dst_pixels;
//     uint8_t *pixels, *tmp_buf;
//     HRESULT hr;
//
//     memset(dst_buffer, 0, sizeof(*dst_buffer));
//     pixels = tmp_buf = NULL;
//     switch (file_format)
//     {
//         case D3DX_IMAGE_FILE_FORMAT_DDS:
//             hr = dds_pixel_format_from_d3dx_pixel_format_id(NULL, dst_format);
//             if (FAILED(hr))
//                 return hr;
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_TGA:
//             dst_format = d3dx_get_closest_d3dx_pixel_format_id(tga_save_pixel_formats, ARRAY_SIZE(tga_save_pixel_formats),
//                     dst_format);
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_PNG:
//             dst_format = d3dx_get_closest_d3dx_pixel_format_id(png_save_pixel_formats, ARRAY_SIZE(png_save_pixel_formats),
//                     dst_format);
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_JPG:
//             dst_format = d3dx_get_closest_d3dx_pixel_format_id(jpg_save_pixel_formats, ARRAY_SIZE(jpg_save_pixel_formats),
//                     dst_format);
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_BMP:
//         case D3DX_IMAGE_FILE_FORMAT_DIB:
//         {
//             unsigned int i;
//
//             for (i = 0; i < ARRAY_SIZE(unimplemented_bmp_save_pixel_formats); ++i)
//             {
//                 if (unimplemented_bmp_save_pixel_formats[i] == dst_format)
//                 {
//                     FIXME("Saving pixel format %d to BMP files is currently unsupported.\n", dst_format);
//                     return E_NOTIMPL;
//                 }
//             }
//             dst_format = d3dx_get_closest_d3dx_pixel_format_id(bmp_save_pixel_formats, ARRAY_SIZE(bmp_save_pixel_formats),
//                     dst_format);
//             break;
//         }
//
//         default:
//             assert(0 && "Unexpected file format.");
//             return E_FAIL;
//     }
//
//     if (dst_format == D3DX_PIXEL_FORMAT_COUNT)
//     {
//         WARN("Failed to find adequate replacement format for saving.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (dst_format != src_fmt_desc->format && !is_conversion_from_supported(src_fmt_desc))
//     {
//         FIXME("Cannot convert d3dx pixel format %d, can't save.\n", src_fmt_desc->format);
//         return E_NOTIMPL;
//     }
//
//     dst_fmt_desc = get_d3dx_pixel_format_info(dst_format);
//     src_pixels->size.depth = (file_format == D3DX_IMAGE_FILE_FORMAT_DDS) ? src_pixels->size.depth : 1;
//     hr = d3dx_calculate_pixels_size(dst_format, src_pixels->size.width, src_pixels->size.height, &dst_row_pitch,
//             &dst_slice_pitch);
//     if (FAILED(hr))
//         return hr;
//
//     switch (file_format)
//     {
//         case D3DX_IMAGE_FILE_FORMAT_DDS:
//         {
//             struct dds_header *header;
//             uint32_t header_size;
//
//             header_size = is_index_format(dst_fmt_desc) ? sizeof(*header) + DDS_PALETTE_SIZE : sizeof(*header);
//             hr = wrapper->d3dx_buffer_create((dst_slice_pitch * src_pixels->size.depth) + header_size, dst_buffer);
//             if (FAILED(hr))
//                 return hr;
//
//             header = dst_buffer->buffer_data;
//             pixels = (uint8_t *)dst_buffer->buffer_data + header_size;
//             hr = d3dx_init_dds_header(header, D3DX_RESOURCE_TYPE_TEXTURE_2D, dst_format, &src_pixels->size, 1);
//             if (FAILED(hr))
//                 goto exit;
//             if (is_index_format(dst_fmt_desc))
//                 memcpy((uint8_t *)dst_buffer->buffer_data + sizeof(*header), src_pixels->palette, DDS_PALETTE_SIZE);
//             break;
//         }
//
//         case D3DX_IMAGE_FILE_FORMAT_TGA:
//         {
//             struct tga_header *header;
//
//             hr = wrapper->d3dx_buffer_create(dst_slice_pitch + sizeof(*header), dst_buffer);
//             if (FAILED(hr))
//                 return hr;
//
//             header = dst_buffer->buffer_data;
//             pixels = (uint8_t *)dst_buffer->buffer_data + sizeof(*header);
//
//             memset(header, 0, sizeof(*header));
//             header->image_type = TGA_IMAGETYPE_TRUECOLOR;
//             header->width = src_pixels->size.width;
//             header->height = src_pixels->size.height;
//             header->image_descriptor = TGA_IMAGE_TOPTOBOTTOM;
//             header->depth = dst_fmt_desc->bytes_per_pixel * 8;
//             if (dst_fmt_desc->format == D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM)
//                 header->image_descriptor |= 0x08;
//              break;
//         }
//
//         case D3DX_IMAGE_FILE_FORMAT_PNG:
//         case D3DX_IMAGE_FILE_FORMAT_JPG:
//         case D3DX_IMAGE_FILE_FORMAT_BMP:
//         case D3DX_IMAGE_FILE_FORMAT_DIB:
//             if (src_fmt_desc == dst_fmt_desc)
//                 dst_pixels = *src_pixels;
//             else
//                 pixels = tmp_buf = malloc(dst_slice_pitch);
//             break;
//
//         default:
//             break;
//     }
//
//     if (src_pixels->size.width != 0 && src_pixels->size.height != 0)
//     {
//         if (pixels)
//         {
//             const PALETTEENTRY *dst_palette = is_index_format(dst_fmt_desc) ? src_pixels->palette : NULL;
//             const RECT dst_rect = { 0, 0, src_pixels->size.width, src_pixels->size.height };
//
//             set_d3dx_pixels(&dst_pixels, pixels, dst_row_pitch, dst_slice_pitch, dst_palette,
//                     src_pixels->size.width, src_pixels->size.height, src_pixels->size.depth, &dst_rect);
//
//             hr = d3dx_load_pixels_from_pixels(&dst_pixels, dst_fmt_desc, src_pixels, src_fmt_desc, D3DX_FILTER_NONE, 0);
//             if (FAILED(hr))
//                 goto exit;
//         }
//
//         /* WIC path, encode the image. */
//         if (!dst_buffer->buffer_data)
//         {
//             IStream *wic_file = NULL;
//             uint32_t buf_size = 0;
//
//             hr = d3dx_pixels_save_wic(&dst_pixels, dst_fmt_desc, file_format, &wic_file, &buf_size);
//             if (FAILED(hr))
//                 goto exit;
//             hr = wrapper->d3dx_buffer_create(buf_size, dst_buffer);
//             if (FAILED(hr))
//             {
//                 IStream_Release(wic_file);
//                 goto exit;
//             }
//
//             hr = IStream_Read(wic_file, dst_buffer->buffer_data, buf_size, NULL);
//             IStream_Release(wic_file);
//             if (FAILED(hr))
//                 goto exit;
//         }
//     }
//     /* Return an empty buffer for size 0 images via WIC. */
//     else if (!dst_buffer->buffer_data)
//     {
//         FIXME("Returning empty buffer for size 0 image.\n");
//         hr = wrapper->d3dx_buffer_create(64, dst_buffer);
//         if (FAILED(hr))
//             goto exit;
//     }
//
// exit:
//     free(tmp_buf);
//     if (FAILED(hr))
//         wrapper->d3dx_buffer_destroy(dst_buffer);
//     return hr;
// }
//
// static const uint8_t bmp_file_signature[] =       { 'B', 'M' };
// static const uint8_t jpg_file_signature[] =       { 0xff, 0xd8 };
// static const uint8_t png_file_signature[] =       { 0x89, 'P', 'N', 'G', 0x0d, 0x0a, 0x1a, 0x0a };
// static const uint8_t dds_file_signature[] =       { 'D', 'D', 'S', ' ' };
// static const uint8_t ppm_plain_file_signature[] = { 'P', '3' };
// static const uint8_t ppm_raw_file_signature[] =   { 'P', '6' };
// static const uint8_t hdr_file_signature[] =       { '#', '?', 'R', 'A', 'D', 'I', 'A', 'N', 'C', 'E', '\n' };
// static const uint8_t pfm_color_file_signature[] = { 'P', 'F' };
// static const uint8_t pfm_gray_file_signature[] =  { 'P', 'f' };
// static const uint8_t tiff_le_file_signature[] =  { 'I', 'I', 0x2a, 0x00 };
// static const uint8_t tiff_be_file_signature[] =  { 'M', 'M', 0x00, 0x2a };
// static const uint8_t gif_87a_file_signature[] =  { 'G', 'I', 'F', '8', '7', 'a' };
// static const uint8_t gif_89a_file_signature[] =  { 'G', 'I', 'F', '8', '9', 'a' };
// static const uint8_t wmp_v0_file_signature[] =   { 'I', 'I', 0xbc, 0x00 };
// static const uint8_t wmp_v1_file_signature[] =   { 'I', 'I', 0xbc, 0x01 };
//
// /*
//  * If none of these match, the file is either DIB, TGA, or something we don't
//  * support.
//  */
// struct d3dx_file_format_signature
// {
//     const uint8_t *file_signature;
//     uint32_t file_signature_len;
//     enum d3dx_image_file_format image_file_format;
// };
//
// static const struct d3dx_file_format_signature file_format_signatures[] =
// {
//     { bmp_file_signature,       sizeof(bmp_file_signature),       D3DX_IMAGE_FILE_FORMAT_BMP },
//     { jpg_file_signature,       sizeof(jpg_file_signature),       D3DX_IMAGE_FILE_FORMAT_JPG },
//     { png_file_signature,       sizeof(png_file_signature),       D3DX_IMAGE_FILE_FORMAT_PNG },
//     { dds_file_signature,       sizeof(dds_file_signature),       D3DX_IMAGE_FILE_FORMAT_DDS },
//     { ppm_plain_file_signature, sizeof(ppm_plain_file_signature), D3DX_IMAGE_FILE_FORMAT_PPM },
//     { ppm_raw_file_signature,   sizeof(ppm_raw_file_signature),   D3DX_IMAGE_FILE_FORMAT_PPM },
//     { hdr_file_signature,       sizeof(hdr_file_signature),       D3DX_IMAGE_FILE_FORMAT_HDR },
//     { pfm_color_file_signature, sizeof(pfm_color_file_signature), D3DX_IMAGE_FILE_FORMAT_PFM },
//     { pfm_gray_file_signature,  sizeof(pfm_gray_file_signature),  D3DX_IMAGE_FILE_FORMAT_PFM },
//     { tiff_le_file_signature,   sizeof(tiff_le_file_signature),   D3DX_IMAGE_FILE_FORMAT_TIFF },
//     { tiff_be_file_signature,   sizeof(tiff_be_file_signature),   D3DX_IMAGE_FILE_FORMAT_TIFF },
//     { gif_87a_file_signature,   sizeof(gif_87a_file_signature),   D3DX_IMAGE_FILE_FORMAT_GIF },
//     { gif_89a_file_signature,   sizeof(gif_89a_file_signature),   D3DX_IMAGE_FILE_FORMAT_GIF },
//     { wmp_v0_file_signature,    sizeof(wmp_v0_file_signature),    D3DX_IMAGE_FILE_FORMAT_WMP },
//     { wmp_v1_file_signature,    sizeof(wmp_v1_file_signature),    D3DX_IMAGE_FILE_FORMAT_WMP },
// };
//
// static BOOL d3dx_get_image_file_format_from_file_signature(const void *src_data, uint32_t src_data_size,
//         enum d3dx_image_file_format *out_iff)
// {
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE(file_format_signatures); ++i)
//     {
//         const struct d3dx_file_format_signature *signature = &file_format_signatures[i];
//
//         if ((src_data_size >= signature->file_signature_len)
//                 && !memcmp(src_data, signature->file_signature, signature->file_signature_len))
//         {
//             *out_iff = signature->image_file_format;
//             return TRUE;
//         }
//     }
//
//     return FALSE;
// }
//
// /* These defines match D3D10/D3D11 values. */
// #define DDS_RESOURCE_MISC_TEXTURECUBE 0x04
// #define DDS_RESOURCE_DIMENSION_TEXTURE1D 2
// #define DDS_RESOURCE_DIMENSION_TEXTURE2D 3
// #define DDS_RESOURCE_DIMENSION_TEXTURE3D 4
// struct dds_header_dxt10
// {
//     uint32_t dxgi_format;
//     uint32_t resource_dimension;
//     uint32_t misc_flags;
//     uint32_t array_size;
//     uint32_t misc_flags2;
// };
//
// static enum d3dx_resource_type dxt10_resource_dimension_to_d3dx_resource_type(uint32_t resource_dimension)
// {
//     switch (resource_dimension)
//     {
//         case DDS_RESOURCE_DIMENSION_TEXTURE1D: return D3DX_RESOURCE_TYPE_TEXTURE_1D;
//         case DDS_RESOURCE_DIMENSION_TEXTURE2D: return D3DX_RESOURCE_TYPE_TEXTURE_2D;
//         case DDS_RESOURCE_DIMENSION_TEXTURE3D: return D3DX_RESOURCE_TYPE_TEXTURE_3D;
//
//         default:
//             break;
//     }
//
//     FIXME("Unhandled DXT10 resource dimension value %u.\n", resource_dimension);
//     return D3DX_RESOURCE_TYPE_UNKNOWN;
// }
//
// static BOOL has_extended_header(const struct dds_header *header)
// {
//     return (header->pixel_format.flags & DDS_PF_FOURCC) &&
//            (header->pixel_format.fourcc == MAKEFOURCC('D', 'X', '1', '0'));
// }
//
// static HRESULT d3dx_initialize_image_from_dds(const void *src_data, uint32_t src_data_size,
//         struct d3dx_image *image, uint32_t starting_mip_level, uint32_t flags)
// {
//     uint32_t expected_src_data_size, header_size;
//     const struct dds_header *header = src_data;
//     BOOL is_indexed_fmt;
//     HRESULT hr;
//
//     if (src_data_size < sizeof(*header) || header->pixel_format.size != sizeof(header->pixel_format))
//         return D3DXERR_INVALIDDATA;
//
//     is_indexed_fmt = !!(header->pixel_format.flags & DDS_PF_INDEXED);
//     header_size = is_indexed_fmt ? sizeof(*header) + DDS_PALETTE_SIZE : sizeof(*header);
//
//     set_volume_struct(&image->size, header->width, header->height, 1);
//     image->mip_levels = header->miplevels ? header->miplevels : 1;
//     if (has_extended_header(header) && (flags & D3DX_IMAGE_SUPPORT_DXT10))
//     {
//         const struct dds_header_dxt10 *dxt10 = (const struct dds_header_dxt10 *)((uint8_t *)src_data + header_size);
//
//         header_size += sizeof(*dxt10);
//         if (src_data_size < header_size)
//             return D3DXERR_INVALIDDATA;
//
//         TRACE("File type is DXT10 DDS.\n");
//         if ((image->format = d3dx_pixel_format_id_from_dxgi_format(dxt10->dxgi_format)) == D3DX_PIXEL_FORMAT_COUNT)
//             return D3DXERR_INVALIDDATA;
//
//         if (dxt10->misc_flags2)
//         {
//             ERR("Invalid misc_flags2 field %#x.\n", dxt10->misc_flags2);
//             return D3DXERR_INVALIDDATA;
//         }
//
//         image->image_file_format = D3DX_IMAGE_FILE_FORMAT_DDS_DXT10;
//         image->size.depth = (header->flags & DDS_DEPTH) ? max(header->depth, 1) : 1;
//         image->layer_count = max(1, dxt10->array_size);
//         image->resource_type = dxt10_resource_dimension_to_d3dx_resource_type(dxt10->resource_dimension);
//         if (dxt10->misc_flags & DDS_RESOURCE_MISC_TEXTURECUBE)
//         {
//             if (image->resource_type != D3DX_RESOURCE_TYPE_TEXTURE_2D)
//                 return D3DXERR_INVALIDDATA;
//             image->resource_type = D3DX_RESOURCE_TYPE_CUBE_TEXTURE;
//             image->layer_count *= 6;
//         }
//     }
//     else
//     {
//         TRACE("File type is DDS.\n");
//
//         if ((image->format = d3dx_pixel_format_id_from_dds_pixel_format(&header->pixel_format)) == D3DX_PIXEL_FORMAT_COUNT)
//             return D3DXERR_INVALIDDATA;
//         if (flags & D3DX_IMAGE_SUPPORT_DXT10 && (image->format == D3DX_PIXEL_FORMAT_DXT2_UNORM
//                     || image->format == D3DX_PIXEL_FORMAT_DXT4_UNORM))
//         {
//             TRACE("Loading a DXT%d texture on d3dx10+, ignoring premultiplied alpha.\n",
//                     image->format == D3DX_PIXEL_FORMAT_DXT2_UNORM ? 2 : 4);
//             if (image->format == D3DX_PIXEL_FORMAT_DXT2_UNORM)
//                 image->format = D3DX_PIXEL_FORMAT_DXT3_UNORM;
//             else
//                 image->format = D3DX_PIXEL_FORMAT_DXT5_UNORM;
//         }
//
//         image->image_file_format = D3DX_IMAGE_FILE_FORMAT_DDS;
//         image->layer_count = 1;
//         if (header->flags & DDS_DEPTH)
//         {
//             image->size.depth = max(header->depth, 1);
//             image->resource_type = D3DX_RESOURCE_TYPE_TEXTURE_3D;
//         }
//         else if (header->caps2 & DDS_CAPS2_CUBEMAP)
//         {
//             if ((header->caps2 & DDS_CAPS2_CUBEMAP_ALL_FACES) != DDS_CAPS2_CUBEMAP_ALL_FACES)
//             {
//                 WARN("Tried to load a partial cubemap DDS file.\n");
//                 return D3DXERR_INVALIDDATA;
//             }
//
//             image->layer_count = 6;
//             image->resource_type = D3DX_RESOURCE_TYPE_CUBE_TEXTURE;
//         }
//         else
//             image->resource_type = D3DX_RESOURCE_TYPE_TEXTURE_2D;
//     }
//
//     TRACE("Pixel format is %#x.\n", image->format);
//     image->layer_pitch = d3dx_calculate_layer_pixels_size(image->format, image->size.width, image->size.height,
//             image->size.depth, image->mip_levels);
//     if (!image->layer_pitch)
//         return D3DXERR_INVALIDDATA;
//     expected_src_data_size = (image->layer_pitch * image->layer_count) + header_size;
//     if (src_data_size < expected_src_data_size)
//     {
//         const uint32_t dxt10_info_only_flags = D3DX_IMAGE_INFO_ONLY | D3DX_IMAGE_SUPPORT_DXT10;
//
//         WARN("File is too short %u, expected at least %u bytes.\n", src_data_size, expected_src_data_size);
//         /*
//          * D3DX10/D3DX11 do not validate the size of the pixels, only the header.
//          * This is safe if we're only getting image info, but we should avoid
//          * matching native behavior here when loading image data until we have
//          * a reason to do otherwise.
//          */
//         if ((flags & dxt10_info_only_flags) != dxt10_info_only_flags)
//             return D3DXERR_INVALIDDATA;
//     }
//
//     image->palette = (is_indexed_fmt) ? (PALETTEENTRY *)(((uint8_t *)src_data) + sizeof(*header)) : NULL;
//     image->pixels = ((BYTE *)src_data) + header_size;
//     if (starting_mip_level && (image->mip_levels > 1))
//     {
//         uint32_t i, row_pitch, slice_pitch, initial_mip_levels;
//         const struct volume initial_size = image->size;
//
//         initial_mip_levels = image->mip_levels;
//         for (i = 0; i < starting_mip_level; i++)
//         {
//             hr = d3dx_calculate_pixels_size(image->format, image->size.width, image->size.height, &row_pitch, &slice_pitch);
//             if (FAILED(hr))
//                 return hr;
//
//             image->pixels += slice_pitch * image->size.depth;
//             d3dx_get_next_mip_level_size(&image->size);
//             if (--image->mip_levels == 1)
//                 break;
//         }
//
//         TRACE("Requested starting mip level %u, actual starting mip level is %u (of %u total in image).\n",
//                 starting_mip_level, (initial_mip_levels - image->mip_levels), initial_mip_levels);
//         TRACE("Original dimensions %s, new dimensions %s.\n", debug_volume(&initial_size), debug_volume(&image->size));
//     }
//
//     return D3D_OK;
// }
//
// static BOOL convert_dib_to_bmp(const void **data, unsigned int *size)
// {
//     ULONG header_size;
//     ULONG count = 0;
//     ULONG offset;
//     BITMAPFILEHEADER *header;
//     BYTE *new_data;
//     UINT new_size;
//
//     if ((*size < 4) || (*size < (header_size = *(ULONG*)*data)))
//         return FALSE;
//
//     if ((header_size == sizeof(BITMAPINFOHEADER)) ||
//         (header_size == sizeof(BITMAPV4HEADER)) ||
//         (header_size == sizeof(BITMAPV5HEADER)) ||
//         (header_size == 64 /* sizeof(BITMAPCOREHEADER2) */))
//     {
//         /* All structures begin with the same memory layout as BITMAPINFOHEADER */
//         BITMAPINFOHEADER *info_header = (BITMAPINFOHEADER*)*data;
//         count = info_header->biClrUsed;
//
//         if (!count && info_header->biBitCount <= 8)
//             count = 1 << info_header->biBitCount;
//
//         offset = sizeof(BITMAPFILEHEADER) + header_size + sizeof(RGBQUAD) * count;
//
//         /* For BITMAPINFOHEADER with BI_BITFIELDS compression, there are 3 additional color masks after header */
//         if ((info_header->biSize == sizeof(BITMAPINFOHEADER)) && (info_header->biCompression == BI_BITFIELDS))
//             offset += 3 * sizeof(DWORD);
//     }
//     else if (header_size == sizeof(BITMAPCOREHEADER))
//     {
//         BITMAPCOREHEADER *core_header = (BITMAPCOREHEADER*)*data;
//
//         if (core_header->bcBitCount <= 8)
//             count = 1 << core_header->bcBitCount;
//
//         offset = sizeof(BITMAPFILEHEADER) + header_size + sizeof(RGBTRIPLE) * count;
//     }
//     else
//     {
//         return FALSE;
//     }
//
//     TRACE("Converting DIB file to BMP\n");
//
//     new_size = *size + sizeof(BITMAPFILEHEADER);
//     new_data = malloc(new_size);
//     if (!new_data)
//         return FALSE;
//     CopyMemory(new_data + sizeof(BITMAPFILEHEADER), *data, *size);
//
//     /* Add BMP header */
//     header = (BITMAPFILEHEADER*)new_data;
//     header->bfType = 0x4d42; /* BM */
//     header->bfSize = new_size;
//     header->bfReserved1 = 0;
//     header->bfReserved2 = 0;
//     header->bfOffBits = offset;
//
//     /* Update input data */
//     *data = new_data;
//     *size = new_size;
//
//     return TRUE;
// }
//
// /* windowscodecs always returns xRGB, but we should return ARGB if and only if
//  * at least one pixel has a non-zero alpha component. */
// static BOOL image_is_argb(IWICBitmapFrameDecode *frame, struct d3dx_image *image)
// {
//     unsigned int size, i;
//     BYTE *buffer;
//     HRESULT hr;
//
//     if (image->format != D3DX_PIXEL_FORMAT_B8G8R8X8_UNORM || image->image_file_format != D3DX_IMAGE_FILE_FORMAT_BMP)
//         return FALSE;
//
//     size = image->size.width * image->size.height * 4;
//     if (!(buffer = malloc(size)))
//         return FALSE;
//
//     if (FAILED(hr = IWICBitmapFrameDecode_CopyPixels(frame, NULL, image->size.width * 4, size, buffer)))
//     {
//         ERR("Failed to copy pixels, hr %#lx.\n", hr);
//         free(buffer);
//         return FALSE;
//     }
//
//     for (i = 0; i < image->size.width * image->size.height; ++i)
//     {
//         if (buffer[i * 4 + 3])
//         {
//             free(buffer);
//             return TRUE;
//         }
//     }
//
//     free(buffer);
//     return FALSE;
// }
//
// const char *debug_d3dx_image_file_format(enum d3dx_image_file_format format)
// {
//     switch (format)
//     {
//
//         case D3DX_IMAGE_FILE_FORMAT_BMP: return #D3DX_IMAGE_FILE_FORMAT_BMP;
//         case D3DX_IMAGE_FILE_FORMAT_JPG: return #D3DX_IMAGE_FILE_FORMAT_JPG;
//         case D3DX_IMAGE_FILE_FORMAT_TGA: return #D3DX_IMAGE_FILE_FORMAT_TGA;
//         case D3DX_IMAGE_FILE_FORMAT_PNG: return #D3DX_IMAGE_FILE_FORMAT_PNG;
//         case D3DX_IMAGE_FILE_FORMAT_DDS: return #D3DX_IMAGE_FILE_FORMAT_DDS;
//         case D3DX_IMAGE_FILE_FORMAT_PPM: return #D3DX_IMAGE_FILE_FORMAT_PPM;
//         case D3DX_IMAGE_FILE_FORMAT_DIB: return #D3DX_IMAGE_FILE_FORMAT_DIB;
//         case D3DX_IMAGE_FILE_FORMAT_HDR: return #D3DX_IMAGE_FILE_FORMAT_HDR;
//         case D3DX_IMAGE_FILE_FORMAT_PFM: return #D3DX_IMAGE_FILE_FORMAT_PFM;
// #undef FMT_TO_STR
//         default:
//             return "unrecognized";
//     }
// }
//
// static HRESULT d3dx_image_wic_frame_decode(struct d3dx_image *image,
//         IWICImagingFactory *wic_factory, IWICBitmapFrameDecode *bitmap_frame)
// {
//     const struct pixel_format_desc *fmt_desc;
//     uint32_t row_pitch, slice_pitch;
//     IWICPalette *wic_palette = NULL;
//     PALETTEENTRY *palette = NULL;
//     WICColor *colors = NULL;
//     BYTE *buffer = NULL;
//     HRESULT hr;
//
//     fmt_desc = get_d3dx_pixel_format_info(image->format);
//     hr = d3dx_calculate_pixels_size(image->format, image->size.width, image->size.height, &row_pitch, &slice_pitch);
//     if (FAILED(hr))
//         return hr;
//
//     /* Allocate a buffer for our image. */
//     if (!(buffer = malloc(slice_pitch)))
//         return E_OUTOFMEMORY;
//
//     hr = IWICBitmapFrameDecode_CopyPixels(bitmap_frame, NULL, row_pitch, slice_pitch, buffer);
//     if (FAILED(hr))
//     {
//         free(buffer);
//         return hr;
//     }
//
//     if (is_index_format(fmt_desc))
//     {
//         uint32_t nb_colors, i;
//
//         hr = IWICImagingFactory_CreatePalette(wic_factory, &wic_palette);
//         if (FAILED(hr))
//             goto exit;
//
//         hr = IWICBitmapFrameDecode_CopyPalette(bitmap_frame, wic_palette);
//         if (FAILED(hr))
//             goto exit;
//
//         hr = IWICPalette_GetColorCount(wic_palette, &nb_colors);
//         if (FAILED(hr))
//             goto exit;
//
//         colors = malloc(nb_colors * sizeof(colors[0]));
//         palette = malloc(256 * sizeof(palette[0]));
//         if (!colors || !palette)
//         {
//             hr = E_OUTOFMEMORY;
//             goto exit;
//         }
//
//         hr = IWICPalette_GetColors(wic_palette, nb_colors, colors, &nb_colors);
//         if (FAILED(hr))
//             goto exit;
//
//         /* Convert colors from WICColor (ARGB) to PALETTEENTRY (ABGR) */
//         for (i = 0; i < nb_colors; i++)
//         {
//             palette[i].peRed   = (colors[i] >> 16) & 0xff;
//             palette[i].peGreen = (colors[i] >> 8) & 0xff;
//             palette[i].peBlue  = colors[i] & 0xff;
//             palette[i].peFlags = (colors[i] >> 24) & 0xff; /* peFlags is the alpha component in DX8 and higher */
//         }
//         if (nb_colors < 256)
//             memset(&palette[nb_colors], 0xff, sizeof(*palette) * (256 - nb_colors));
//     }
//
//     image->image_buf = image->pixels = buffer;
//     image->image_palette = image->palette = palette;
//
// exit:
//     free(colors);
//     if (image->image_buf != buffer)
//         free(buffer);
//     if (image->image_palette != palette)
//         free(palette);
//     if (wic_palette)
//         IWICPalette_Release(wic_palette);
//
//     return hr;
// }
//
// static HRESULT d3dx_initialize_image_from_wic(const void *src_data, uint32_t src_data_size,
//         struct d3dx_image *image, enum d3dx_image_file_format d3dx_file_format, uint32_t flags)
// {
//     const GUID *container_format_guid = wic_container_guid_from_d3dx_file_format(d3dx_file_format);
//     IWICBitmapFrameDecode *bitmap_frame = NULL;
//     IWICBitmapDecoder *bitmap_decoder = NULL;
//     IWICImagingFactory *wic_factory;
//     WICPixelFormatGUID pixel_format;
//     IWICStream *wic_stream = NULL;
//     uint32_t frame_count = 0;
//     HRESULT hr;
//
//     hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION, &wic_factory);
//     if (FAILED(hr))
//         return hr;
//
//     hr = IWICImagingFactory_CreateDecoder(wic_factory, container_format_guid, NULL, &bitmap_decoder);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICImagingFactory_CreateStream(wic_factory, &wic_stream);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICStream_InitializeFromMemory(wic_stream, (BYTE *)src_data, src_data_size);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapDecoder_Initialize(bitmap_decoder, (IStream *)wic_stream, 0);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapDecoder_GetFrameCount(bitmap_decoder, &frame_count);
//     if (FAILED(hr) || (SUCCEEDED(hr) && !frame_count))
//     {
//         hr = D3DXERR_INVALIDDATA;
//         goto exit;
//     }
//
//     image->image_file_format = d3dx_file_format;
//     hr = IWICBitmapDecoder_GetFrame(bitmap_decoder, 0, &bitmap_frame);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapFrameDecode_GetSize(bitmap_frame, &image->size.width, &image->size.height);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = IWICBitmapFrameDecode_GetPixelFormat(bitmap_frame, &pixel_format);
//     if (FAILED(hr))
//         goto exit;
//
//     image->format = d3dx_pixel_format_id_from_wic_pixel_format(&pixel_format);
//     switch (image->format)
//     {
//         case D3DX_PIXEL_FORMAT_P2_UINT:
//             if (image->image_file_format != D3DX_IMAGE_FILE_FORMAT_BMP)
//                 break;
//             /* Fall through. */
//
//         case D3DX_PIXEL_FORMAT_COUNT:
//             WARN("Unsupported pixel format %s.\n", debugstr_guid(&pixel_format));
//             hr = D3DXERR_INVALIDDATA;
//             goto exit;
//
//         default:
//             break;
//     }
//
//     /* D3DX10/D3DX11 ignore alpha channels in X8 bitmaps. */
//     if (!(flags & D3DX_IMAGE_SUPPORT_DXT10) && image_is_argb(bitmap_frame, image))
//         image->format = D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM;
//
//     if (!(flags & D3DX_IMAGE_INFO_ONLY))
//     {
//         hr = d3dx_image_wic_frame_decode(image, wic_factory, bitmap_frame);
//         if (FAILED(hr))
//             goto exit;
//     }
//
//     image->size.depth = 1;
//     image->mip_levels = 1;
//     image->layer_count = 1;
//     image->resource_type = D3DX_RESOURCE_TYPE_TEXTURE_2D;
//
// exit:
//     if (bitmap_frame)
//         IWICBitmapFrameDecode_Release(bitmap_frame);
//     if (bitmap_decoder)
//         IWICBitmapDecoder_Release(bitmap_decoder);
//     if (wic_stream)
//         IWICStream_Release(wic_stream);
//     IWICImagingFactory_Release(wic_factory);
//
//     return hr;
// }
//
// static enum d3dx_pixel_format_id d3dx_get_tga_format_for_bpp(uint8_t bpp)
// {
//     switch (bpp)
//     {
//         case 15: return D3DX_PIXEL_FORMAT_B5G5R5X1_UNORM;
//         case 16: return D3DX_PIXEL_FORMAT_B5G5R5A1_UNORM;
//         case 24: return D3DX_PIXEL_FORMAT_B8G8R8_UNORM;
//         case 32: return D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM;
//         default:
//             WARN("Unhandled bpp %u for targa.\n", bpp);
//             return D3DX_PIXEL_FORMAT_COUNT;
//     }
// }
//
// static HRESULT d3dx_image_tga_rle_decode_row(const uint8_t **src, uint32_t src_bytes_left, uint32_t row_width,
//         uint32_t bytes_per_pixel, uint8_t *dst_row)
// {
//     const uint8_t *src_ptr = *src;
//     uint32_t pixel_count = 0;
//
//     while (src_bytes_left && pixel_count != row_width)
//     {
//         uint32_t rle_count = (src_ptr[0] & 0x7f) + 1;
//         uint32_t rle_packet_size = 1;
//
//         rle_packet_size += (src_ptr[0] & 0x80) ? bytes_per_pixel : (bytes_per_pixel * rle_count);
//         if ((rle_packet_size > src_bytes_left) || (pixel_count + rle_count) > row_width)
//             return D3DXERR_INVALIDDATA;
//
//         if (src_ptr[0] & 0x80)
//         {
//             uint32_t i;
//
//             for (i = 0; i < rle_count; ++i)
//                 memcpy(&dst_row[(pixel_count + i) * bytes_per_pixel], src_ptr + 1, bytes_per_pixel);
//         }
//         else
//         {
//             memcpy(&dst_row[pixel_count * bytes_per_pixel], src_ptr + 1, rle_packet_size - 1);
//         }
//
//         src_ptr += rle_packet_size;
//         src_bytes_left -= rle_packet_size;
//         pixel_count += rle_count;
//     }
//     if (pixel_count != row_width)
//         return D3DXERR_INVALIDDATA;
//
//     *src = src_ptr;
//     return D3D_OK;
// }
//
// struct d3dx_color_key;
// static void convert_argb_pixels(const BYTE *src, UINT src_row_pitch, UINT src_slice_pitch, const struct volume *src_size,
//         const struct pixel_format_desc *src_format, BYTE *dst, UINT dst_row_pitch, UINT dst_slice_pitch,
//         const struct volume *dst_size, const struct pixel_format_desc *dst_format, const struct d3dx_color_key *color_key,
//         const PALETTEENTRY *palette, uint32_t conv_flags);
//
// static HRESULT d3dx_image_tga_decode(const void *src_data, uint32_t src_data_size, uint32_t src_header_size,
//         struct d3dx_image *image)
// {
//     const struct pixel_format_desc *fmt_desc = get_d3dx_pixel_format_info(image->format);
//     const struct tga_header *header = (const struct tga_header *)src_data;
//     const BOOL right_to_left = !!(header->image_descriptor & TGA_IMAGE_RIGHTTOLEFT);
//     const BOOL bottom_to_top = !(header->image_descriptor & TGA_IMAGE_TOPTOBOTTOM);
//     const BOOL is_rle = !!(header->image_type & TGA_IMAGETYPE_RLE);
//     uint8_t *img_buf = NULL, *src_row = NULL;
//     uint32_t row_pitch, slice_pitch, i;
//     PALETTEENTRY *palette = NULL;
//     const uint8_t *src_pos;
//     HRESULT hr;
//
//     hr = d3dx_calculate_pixels_size(image->format, image->size.width, image->size.height, &row_pitch, &slice_pitch);
//     if (FAILED(hr))
//         return hr;
//
//     /* File is too small. */
//     if (!is_rle && (src_header_size + slice_pitch) > src_data_size)
//         return D3DXERR_INVALIDDATA;
//
//     if (image->format == D3DX_PIXEL_FORMAT_P8_UINT)
//     {
//         const uint8_t *src_palette = ((const uint8_t *)src_data) + sizeof(*header) + header->id_length;
//         const struct volume image_map_size = { header->color_map_length, 1, 1 };
//         uint32_t src_row_pitch, src_slice_pitch, dst_row_pitch, dst_slice_pitch;
//         const struct pixel_format_desc *src_desc, *dst_desc;
//
//         if (!(palette = malloc(sizeof(*palette) * 256)))
//             return E_OUTOFMEMORY;
//
//         /*
//          * Convert from a TGA colormap to PALETTEENTRY. TGA is BGRA,
//          * PALETTEENTRY is RGBA.
//          */
//         src_desc = get_d3dx_pixel_format_info(d3dx_get_tga_format_for_bpp(header->color_map_entrysize));
//         hr = d3dx_calculate_pixels_size(src_desc->format, header->color_map_length, 1, &src_row_pitch, &src_slice_pitch);
//         if (FAILED(hr))
//             goto exit;
//
//         dst_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
//         d3dx_calculate_pixels_size(dst_desc->format, 256, 1, &dst_row_pitch, &dst_slice_pitch);
//         convert_argb_pixels(src_palette, src_row_pitch, src_slice_pitch, &image_map_size, src_desc, (BYTE *)palette,
//                 dst_row_pitch, dst_slice_pitch, &image_map_size, dst_desc, NULL, NULL, 0);
//
//         /* Initialize unused palette entries to 0xff. */
//         if (header->color_map_length < 256)
//             memset(&palette[header->color_map_length], 0xff, sizeof(*palette) * (256 - header->color_map_length));
//     }
//
//     if (!is_rle && !bottom_to_top && !right_to_left)
//     {
//         image->pixels = (uint8_t *)src_data + src_header_size;
//         image->image_palette = image->palette = palette;
//         return D3D_OK;
//     }
//
//     if (!(img_buf = malloc(slice_pitch)))
//     {
//         hr = E_OUTOFMEMORY;
//         goto exit;
//     }
//
//     /* Allocate an extra row to use as a temporary buffer. */
//     if (is_rle)
//     {
//         if (!(src_row = malloc(row_pitch)))
//         {
//             hr = E_OUTOFMEMORY;
//             goto exit;
//         }
//     }
//
//     src_pos = (const uint8_t *)src_data + src_header_size;
//     for (i = 0; i < image->size.height; ++i)
//     {
//         const uint32_t dst_row_idx = bottom_to_top ? (image->size.height - i - 1) : i;
//         uint8_t *dst_row = img_buf + (dst_row_idx * row_pitch);
//
//         if (is_rle)
//         {
//             hr = d3dx_image_tga_rle_decode_row(&src_pos, src_data_size - (src_pos - (const uint8_t *)src_data),
//                     image->size.width, fmt_desc->bytes_per_pixel, src_row);
//             if (FAILED(hr))
//                 goto exit;
//         }
//         else
//         {
//             src_row = (uint8_t *)src_pos;
//             src_pos += row_pitch;
//         }
//
//         if (right_to_left)
//         {
//             const uint8_t *src_pixel = &src_row[((image->size.width - 1)) * fmt_desc->bytes_per_pixel];
//             uint8_t *dst_pixel = dst_row;
//             uint32_t j;
//
//             for (j = 0; j < image->size.width; ++j)
//             {
//                 memcpy(dst_pixel, src_pixel, fmt_desc->bytes_per_pixel);
//                 src_pixel -= fmt_desc->bytes_per_pixel;
//                 dst_pixel += fmt_desc->bytes_per_pixel;
//             }
//         }
//         else
//         {
//             memcpy(dst_row, src_row, row_pitch);
//         }
//     }
//
//     image->image_buf = image->pixels = img_buf;
//     image->image_palette = image->palette = palette;
//
// exit:
//     if (is_rle)
//         free(src_row);
//     if (img_buf && (image->image_buf != img_buf))
//         free(img_buf);
//     if (palette && (image->image_palette != palette))
//         free(palette);
//
//     return hr;
// }
//
// static HRESULT d3dx_initialize_image_from_tga(const void *src_data, uint32_t src_data_size, struct d3dx_image *image,
//         uint32_t flags)
// {
//     const struct tga_header *header = (const struct tga_header *)src_data;
//     uint32_t expected_header_size = sizeof(*header);
//
//     if (src_data_size < sizeof(*header))
//         return D3DXERR_INVALIDDATA;
//
//     expected_header_size += header->id_length;
//     expected_header_size += header->color_map_length * ((header->color_map_entrysize + 7) / CHAR_BIT);
//     if (src_data_size < expected_header_size)
//         return D3DXERR_INVALIDDATA;
//
//     if (header->color_map_type && ((header->color_map_type > 1) || (!header->color_map_length)
//                 || (d3dx_get_tga_format_for_bpp(header->color_map_entrysize) == D3DX_PIXEL_FORMAT_COUNT)))
//         return D3DXERR_INVALIDDATA;
//
//     switch (header->image_type & TGA_IMAGETYPE_MASK)
//     {
//         case TGA_IMAGETYPE_COLORMAPPED:
//             if (header->depth != 8 || !header->color_map_type)
//                 return D3DXERR_INVALIDDATA;
//             image->format = D3DX_PIXEL_FORMAT_P8_UINT;
//             break;
//
//         case TGA_IMAGETYPE_TRUECOLOR:
//             if ((image->format = d3dx_get_tga_format_for_bpp(header->depth)) == D3DX_PIXEL_FORMAT_COUNT)
//                 return D3DXERR_INVALIDDATA;
//             break;
//
//         case TGA_IMAGETYPE_GRAYSCALE:
//             if (header->depth != 8)
//                 return D3DXERR_INVALIDDATA;
//             image->format = D3DX_PIXEL_FORMAT_L8_UNORM;
//             break;
//
//         default:
//             return D3DXERR_INVALIDDATA;
//     }
//
//     set_volume_struct(&image->size, header->width, header->height, 1);
//     image->mip_levels = 1;
//     image->layer_count = 1;
//     image->resource_type = D3DX_RESOURCE_TYPE_TEXTURE_2D;
//     image->image_file_format = D3DX_IMAGE_FILE_FORMAT_TGA;
//
//     if (!(flags & D3DX_IMAGE_INFO_ONLY))
//         return d3dx_image_tga_decode(src_data, src_data_size, expected_header_size, image);
//
//     return D3D_OK;
// }
//
// HRESULT d3dx_image_init(const void *src_data, uint32_t src_data_size, struct d3dx_image *image,
//         uint32_t starting_mip_level, uint32_t flags)
// {
//     enum d3dx_image_file_format iff = D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD;
//     HRESULT hr;
//
//     if (!src_data || !src_data_size || !image)
//         return D3DERR_INVALIDCALL;
//
//     memset(image, 0, sizeof(*image));
//     if (!d3dx_get_image_file_format_from_file_signature(src_data, src_data_size, &iff))
//     {
//         uint32_t src_image_size = src_data_size;
//         const void *src_image = src_data;
//
//         if (convert_dib_to_bmp(&src_image, &src_image_size))
//         {
//             hr = d3dx_image_init(src_image, src_image_size, image, starting_mip_level, flags);
//             free((void *)src_image);
//             if (SUCCEEDED(hr))
//                 image->image_file_format = D3DX_IMAGE_FILE_FORMAT_DIB;
//             return hr;
//         }
//
//         /* Last resort, try TGA. */
//         return d3dx_initialize_image_from_tga(src_data, src_data_size, image, flags);
//     }
//
//     switch (iff)
//     {
//         case D3DX_IMAGE_FILE_FORMAT_BMP:
//         case D3DX_IMAGE_FILE_FORMAT_JPG:
//         case D3DX_IMAGE_FILE_FORMAT_PNG:
//         case D3DX_IMAGE_FILE_FORMAT_TIFF:
//         case D3DX_IMAGE_FILE_FORMAT_GIF:
//         case D3DX_IMAGE_FILE_FORMAT_WMP:
//             hr = d3dx_initialize_image_from_wic(src_data, src_data_size, image, iff, flags);
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_DDS:
//             hr = d3dx_initialize_image_from_dds(src_data, src_data_size, image, starting_mip_level, flags);
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_PPM:
//         case D3DX_IMAGE_FILE_FORMAT_HDR:
//         case D3DX_IMAGE_FILE_FORMAT_PFM:
//             WARN("Unsupported file format %s.\n", debug_d3dx_image_file_format(iff));
//             hr = E_NOTIMPL;
//             break;
//
//         case D3DX_IMAGE_FILE_FORMAT_FORCE_DWORD:
//             ERR("Unrecognized file format.\n");
//             hr = D3DXERR_INVALIDDATA;
//             break;
//
//         default:
//             assert(0);
//             return E_FAIL;
//     }
//
//     return hr;
// }
//
// void d3dx_image_cleanup(struct d3dx_image *image)
// {
//     free(image->image_buf);
//     free(image->image_palette);
// }
//
// HRESULT d3dx_image_get_pixels(struct d3dx_image *image, uint32_t layer, uint32_t mip_level,
//         struct d3dx_pixels *pixels)
// {
//     struct volume mip_level_size = image->size;
//     const BYTE *pixels_ptr = image->pixels;
//     uint32_t row_pitch, slice_pitch, i;
//     RECT unaligned_rect;
//     HRESULT hr = S_OK;
//
//     if (mip_level >= image->mip_levels)
//     {
//         ERR("Tried to retrieve mip level %u, but image only has %u mip levels.\n", mip_level, image->mip_levels);
//         return E_FAIL;
//     }
//
//     if (layer >= image->layer_count)
//     {
//         ERR("Tried to retrieve layer %u, but image only has %u layers.\n", layer, image->layer_count);
//         return E_FAIL;
//     }
//
//     slice_pitch = row_pitch = 0;
//     for (i = 0; i < image->mip_levels; i++)
//     {
//         hr = d3dx_calculate_pixels_size(image->format, mip_level_size.width, mip_level_size.height, &row_pitch, &slice_pitch);
//         if (FAILED(hr))
//             return hr;
//
//         if (i == mip_level)
//             break;
//
//         pixels_ptr += slice_pitch * mip_level_size.depth;
//         d3dx_get_next_mip_level_size(&mip_level_size);
//     }
//
//     pixels_ptr += (layer * image->layer_pitch);
//     SetRect(&unaligned_rect, 0, 0, mip_level_size.width, mip_level_size.height);
//     set_d3dx_pixels(pixels, pixels_ptr, row_pitch, slice_pitch, image->palette, mip_level_size.width,
//             mip_level_size.height, mip_level_size.depth, &unaligned_rect);
//
//     return D3D_OK;
// }
//
// unsigned short float_32_to_16(const float in)
// {
//     int exp = 0, origexp;
//     float tmp = fabsf(in);
//     int sign = (copysignf(1, in) < 0);
//     unsigned int mantissa;
//     unsigned short ret;
//
//     /* Deal with special numbers */
//     if (isinf(in)) return (sign ? 0xffff : 0x7fff);
//     if (isnan(in)) return (sign ? 0xffff : 0x7fff);
//     if (in == 0.0f) return (sign ? 0x8000 : 0x0000);
//
//     if (tmp < (float)(1u << 10))
//     {
//         do
//         {
//             tmp *= 2.0f;
//             exp--;
//         } while (tmp < (float)(1u << 10));
//     }
//     else if (tmp >= (float)(1u << 11))
//     {
//         do
//         {
//             tmp /= 2.0f;
//             exp++;
//         } while (tmp >= (float)(1u << 11));
//     }
//
//     exp += 10;  /* Normalize the mantissa */
//     exp += 15;  /* Exponent is encoded with excess 15 */
//
//     origexp = exp;
//
//     mantissa = (unsigned int) tmp;
//     if ((tmp - mantissa == 0.5f && mantissa % 2 == 1) || /* round half to even */
//         (tmp - mantissa > 0.5f))
//     {
//         mantissa++; /* round to nearest, away from zero */
//     }
//     if (mantissa == 2048)
//     {
//         mantissa = 1024;
//         exp++;
//     }
//
//     if (exp > 31)
//     {
//         /* too big */
//         ret = 0x7fff; /* INF */
//     }
//     else if (exp <= 0)
//     {
//         unsigned int rounding = 0;
//
//         /* Denormalized half float */
//
//         /* return 0x0000 (=0.0) for numbers too small to represent in half floats */
//         if (exp < -11)
//             return (sign ? 0x8000 : 0x0000);
//
//         exp = origexp;
//
//         /* the 13 extra bits from single precision are used for rounding */
//         mantissa = (unsigned int)(tmp * (1u << 13));
//         mantissa >>= 1 - exp; /* denormalize */
//
//         mantissa -= ~(mantissa >> 13) & 1; /* round half to even */
//         /* remove 13 least significant bits to get half float precision */
//         mantissa >>= 12;
//         rounding = mantissa & 1;
//         mantissa >>= 1;
//
//         ret = mantissa + rounding;
//     }
//     else
//     {
//         ret = (exp << 10) | (mantissa & 0x3ff);
//     }
//
//     ret |= ((sign ? 1 : 0) << 15); /* Add the sign */
//     return ret;
// }
//
// /* Native d3dx9's D3DXFloat16to32Array lacks support for NaN and Inf. Specifically, e = 16 is treated as a
//  * regular number - e.g., 0x7fff is converted to 131008.0 and 0xffff to -131008.0. */
// float float_16_to_32(const unsigned short in)
// {
//     const unsigned short s = (in & 0x8000);
//     const unsigned short e = (in & 0x7C00) >> 10;
//     const unsigned short m = in & 0x3FF;
//     const float sgn = (s ? -1.0f : 1.0f);
//
//     if (e == 0)
//     {
//         if (m == 0) return sgn * 0.0f; /* +0.0 or -0.0 */
//         else return sgn * powf(2, -14.0f) * (m / 1024.0f);
//     }
//     else
//     {
//         return sgn * powf(2, e - 15.0f) * (1.0f + (m / 1024.0f));
//     }
// }
//
// struct argb_conversion_info
// {
//     const struct pixel_format_desc *srcformat;
//     const struct pixel_format_desc *destformat;
//     DWORD srcshift[4], destshift[4];
//     DWORD srcmask[4], destmask[4];
//     BOOL process_channel[4];
//     DWORD channelmask;
// };
//
// static void init_argb_conversion_info(const struct pixel_format_desc *srcformat, const struct pixel_format_desc *destformat, struct argb_conversion_info *info)
// {
//     UINT i;
//     ZeroMemory(info->process_channel, 4 * sizeof(BOOL));
//     info->channelmask = 0;
//
//     info->srcformat  =  srcformat;
//     info->destformat = destformat;
//
//     for(i = 0;i < 4;i++) {
//         /* srcshift is used to extract the _relevant_ components */
//         info->srcshift[i]  =  srcformat->shift[i] + max( srcformat->bits[i] - destformat->bits[i], 0);
//
//         /* destshift is used to move the components to the correct position */
//         info->destshift[i] = destformat->shift[i] + max(destformat->bits[i] -  srcformat->bits[i], 0);
//
//         info->srcmask[i]  = ((1 <<  srcformat->bits[i]) - 1) <<  srcformat->shift[i];
//         info->destmask[i] = ((1 << destformat->bits[i]) - 1) << destformat->shift[i];
//
//         /* channelmask specifies bits which aren't used in the source format but in the destination one */
//         if(destformat->bits[i]) {
//             if(srcformat->bits[i]) info->process_channel[i] = TRUE;
//             else info->channelmask |= info->destmask[i];
//         }
//     }
// }
//
// /************************************************************
//  * get_relevant_argb_components
//  *
//  * Extracts the relevant components from the source color and
//  * drops the less significant bits if they aren't used by the destination format.
//  */
// static void get_relevant_argb_components(const struct argb_conversion_info *info, const BYTE *col, DWORD *out)
// {
//     unsigned int i, j;
//     unsigned int component, mask;
//
//     for (i = 0; i < 4; ++i)
//     {
//         if (!info->process_channel[i])
//             continue;
//
//         component = 0;
//         mask = info->srcmask[i];
//         for (j = 0; j < 4 && mask; ++j)
//         {
//             if (info->srcshift[i] < j * 8)
//                 component |= (col[j] & mask) << (j * 8 - info->srcshift[i]);
//             else
//                 component |= (col[j] & mask) >> (info->srcshift[i] - j * 8);
//             mask >>= 8;
//         }
//         out[i] = component;
//     }
// }
//
// static float d3dx_clamp(float value, float min_value, float max_value)
// {
//     if (isnan(value))
//         return max_value;
//     return value < min_value ? min_value : value > max_value ? max_value : value;
// }
//
// /************************************************************
//  * make_argb_color
//  *
//  * Recombines the output of get_relevant_argb_components and converts
//  * it to the destination format.
//  */
// static DWORD make_argb_color(const struct argb_conversion_info *info, const DWORD *in)
// {
//     UINT i;
//     DWORD val = 0;
//
//     for(i = 0;i < 4;i++) {
//         if(info->process_channel[i]) {
//             /* necessary to make sure that e.g. an X4R4G4B4 white maps to an R8G8B8 white instead of 0xf0f0f0 */
//             signed int shift;
//             for(shift = info->destshift[i]; shift > info->destformat->shift[i]; shift -= info->srcformat->bits[i]) val |= in[i] << shift;
//             val |= (in[i] >> (info->destformat->shift[i] - shift)) << info->destformat->shift[i];
//         }
//     }
//     val |= info->channelmask;   /* new channels are set to their maximal value */
//     return val;
// }
//
// static enum range get_range_for_component_type(enum component_type type)
// {
//     switch (type)
//     {
//         case CTYPE_SNORM:
//         case CTYPE_SHILO:
//             return RANGE_SNORM;
//
//         case CTYPE_LUMA:
//         case CTYPE_INDEX:
//         case CTYPE_UNORM:
//             return RANGE_UNORM;
//
//         case CTYPE_EMPTY:
//         case CTYPE_FLOAT:
//             return RANGE_FULL;
//
//         default:
//             assert(0);
//             return RANGE_FULL;
//     }
// }
//
// /* It doesn't work for components bigger than 32 bits (or somewhat smaller but unaligned). */
// void format_to_d3dx_color(const struct pixel_format_desc *format, const BYTE *src, const PALETTEENTRY *palette,
//         struct d3dx_color *dst)
// {
//     DWORD mask, tmp;
//     unsigned int c;
//
//     dst->rgb_range = get_range_for_component_type(format->rgb_type);
//     dst->a_range = get_range_for_component_type(format->a_type);
//     for (c = 0; c < 4; ++c)
//     {
//         const enum component_type dst_ctype = !c ? format->a_type : format->rgb_type;
//         static const unsigned int component_offsets[4] = {3, 0, 1, 2};
//         float *dst_component = &dst->value.x + component_offsets[c];
//
//         if (format->bits[c])
//         {
//             mask = ~0u >> (32 - format->bits[c]);
//
//             memcpy(&tmp, src + format->shift[c] / 8,
//                     min(sizeof(DWORD), (format->shift[c] % 8 + format->bits[c] + 7) / 8));
//             tmp = (tmp >> (format->shift[c] % 8)) & mask;
//
//             switch (dst_ctype)
//             {
//             case CTYPE_FLOAT:
//                 if (format->bits[c] == 16)
//                     *dst_component = float_16_to_32(tmp);
//                 else
//                     *dst_component = *(float *)&tmp;
//                 break;
//
//             case CTYPE_INDEX:
//                 *dst_component = (&palette[tmp].peRed)[component_offsets[c]] / 255.0f;
//                 break;
//
//             case CTYPE_LUMA:
//             case CTYPE_UNORM:
//                 *dst_component = (float)tmp / mask;
//                 break;
//
//             case CTYPE_SHILO:
//             case CTYPE_SNORM:
//             {
//                 const uint32_t sign_bit = (1u << (format->bits[c] - 1));
//                 uint32_t tmp_extended = (tmp & sign_bit) ? (tmp | ~(sign_bit - 1)) : tmp;
//
//                 /*
//                  * In order to clamp to an even range, we need to ignore
//                  * the maximum negative value.
//                  */
//                 if (tmp == sign_bit)
//                     tmp_extended |= 1;
//
//                 *dst_component = (float)(((int32_t)tmp_extended)) / (sign_bit - 1);
//                 break;
//             }
//
//             default:
//                 break;
//             }
//         }
//         else if (dst_ctype == CTYPE_LUMA)
//         {
//             assert(format->bits[1]);
//             *dst_component = dst->value.x;
//         }
//         else if (dst_ctype == CTYPE_SHILO)
//         {
//             float cx_val;
//
//             assert(format->bits[1] && format->bits[2] && c == 3);
//             cx_val = 1.0f - dst->value.x * dst->value.x - dst->value.y * dst->value.y;
//             if (cx_val <= 0.0f || cx_val > 1.0f)
//                 *dst_component = 0.0f;
//             else
//                 *dst_component = sqrtf(cx_val);
//         }
//         else
//         {
//             *dst_component = 1.0f;
//         }
//     }
// }
//
// /* It doesn't work for components bigger than 32 bits. */
// void format_from_d3dx_color(const struct pixel_format_desc *format, const struct d3dx_color *src, BYTE *dst)
// {
//     DWORD v, mask32;
//     unsigned int c, i;
//
//     memset(dst, 0, format->bytes_per_pixel);
//
//     for (c = 0; c < 4; ++c)
//     {
//         const enum component_type dst_ctype = !c ? format->a_type : format->rgb_type;
//         static const unsigned int component_offsets[4] = {3, 0, 1, 2};
//         const float src_component = *(&src->value.x + component_offsets[c]);
//         const enum range src_range = !c ? src->a_range : src->rgb_range;
//
//         if (!format->bits[c])
//             continue;
//
//         mask32 = ~0u >> (32 - format->bits[c]);
//
//         switch (dst_ctype)
//         {
//         case CTYPE_FLOAT:
//             if (format->bits[c] == 16)
//                 v = float_32_to_16(src_component);
//             else
//                 v = *(DWORD *)&src_component;
//             break;
//
//         case CTYPE_LUMA:
//         {
//             float val = src->value.x * 0.2125f + src->value.y * 0.7154f + src->value.z * 0.0721f;
//
//             if (src_range == RANGE_SNORM)
//                 val = (val + 1.0f) / 2.0f;
//
//             v = d3dx_clamp(val, 0.0f, 1.0f) * ((1u << format->bits[c]) - 1) + 0.5f;
//             break;
//         }
//
//         case CTYPE_UNORM:
//         {
//             float val = src_component;
//
//             if (src_range == RANGE_SNORM)
//                 val = (val + 1.0f) / 2.0f;
//
//             v = d3dx_clamp(val, 0.0f, 1.0f) * ((1u << format->bits[c]) - 1) + 0.5f;
//             break;
//         }
//
//         case CTYPE_SNORM:
//         {
//             const uint32_t max_value = (1u << (format->bits[c] - 1)) - 1;
//             float val = src_component;
//
//             if (src_range == RANGE_UNORM)
//                 val = (val * 2.0f) - 1.0f;
//
//             v = d3dx_clamp(val, -1.0f, 1.0f) * max_value + 0.5f;
//             break;
//         }
//
//         /* We shouldn't be trying to output to CTYPE_INDEX or CTYPE_SHILO. */
//         case CTYPE_INDEX:
//         case CTYPE_SHILO:
//             assert(0);
//             break;
//
//         default:
//             v = 0;
//             break;
//         }
//
//         for (i = format->shift[c] / 8 * 8; i < format->shift[c] + format->bits[c]; i += 8)
//         {
//             BYTE mask, byte;
//
//             if (format->shift[c] > i)
//             {
//                 mask = mask32 << (format->shift[c] - i);
//                 byte = (v << (format->shift[c] - i)) & mask;
//             }
//             else
//             {
//                 mask = mask32 >> (i - format->shift[c]);
//                 byte = (v >> (i - format->shift[c])) & mask;
//             }
//             dst[i / 8] |= byte;
//         }
//     }
// }
//
// struct d3dx_color_key
// {
//     uint8_t color_key_min[4];
//     uint8_t color_key_max[4];
// };
//
// static const char *debug_d3dx_color_key(const struct d3dx_color_key *color_key)
// {
//     if (!color_key)
//         return "(null)";
//     return wine_dbg_sprintf("(0x%02x->0x%02x)-(0x%02x->0x%02x)-(0x%02x->0x%02x)-(0x%02x->0x%02x)",
//             color_key->color_key_min[0], color_key->color_key_max[0],
//             color_key->color_key_min[1], color_key->color_key_max[1],
//             color_key->color_key_min[2], color_key->color_key_max[2],
//             color_key->color_key_min[3], color_key->color_key_max[3]);
// }
//
// static void d3dx_init_color_key(const struct pixel_format_desc *src_fmt, uint32_t color_key,
//         struct d3dx_color_key *color_key_out)
// {
//     unsigned int i;
//
//     for (i = 0; i < 4; ++i)
//     {
//         const enum component_type src_ctype = !i ? src_fmt->a_type : src_fmt->rgb_type;
//         const uint8_t channel_bits = (src_ctype == CTYPE_LUMA) ? src_fmt->bits[1] : src_fmt->bits[i];
//         const uint8_t ck_channel = (color_key >> (24 - (i * 8))) & 0xff;
//         float slop, channel_conv, unique_values;
//
//         if (!channel_bits)
//         {
//             color_key_out->color_key_min[i] = 0x00;
//             color_key_out->color_key_max[i] = 0xff;
//             continue;
//         }
//
//         /*
//          * If the source format channel can represent all unique channel
//          * values in the color key, no extra processing is necessary.
//          */
//         if (src_ctype == CTYPE_FLOAT || (src_ctype == CTYPE_SNORM && channel_bits > 8)
//                 || (src_ctype != CTYPE_SNORM && channel_bits >= 8))
//         {
//             color_key_out->color_key_min[i] = color_key_out->color_key_max[i] = ck_channel;
//             continue;
//         }
//
//         channel_conv = ck_channel / 255.0f;
//         if (src_ctype == CTYPE_SNORM)
//         {
//             const uint32_t max_value = (1u << (channel_bits - 1)) - 1;
//
//             unique_values = (1u << channel_bits) - 2;
//             channel_conv = (channel_conv * 2.0f) - 1.0f;
//             channel_conv = rintf(channel_conv * max_value) / max_value;
//             channel_conv = (channel_conv + 1.0f) / 2.0f;
//         }
//         else
//         {
//             unique_values = (1u << channel_bits) - 1;
//             channel_conv = rintf(channel_conv * unique_values) / unique_values;
//         }
//
//         channel_conv = channel_conv * 255.0f;
//         slop = (255.0f - unique_values) / unique_values / 2.0f;
//         color_key_out->color_key_min[i] = rintf(d3dx_clamp(channel_conv - slop, 0.0f, 255.0f));
//         color_key_out->color_key_max[i] = rintf(d3dx_clamp(channel_conv + slop, 0.0f, 255.0f));
//     }
// }
//
// /************************************************************
//  * copy_pixels
//  *
//  * Copies the source buffer to the destination buffer.
//  * Works for any pixel format.
//  * The source and the destination must be block-aligned.
//  */
// static void copy_pixels(const BYTE *src, UINT src_row_pitch, UINT src_slice_pitch,
//         BYTE *dst, UINT dst_row_pitch, UINT dst_slice_pitch, const struct volume *size,
//         const struct pixel_format_desc *format)
// {
//     UINT row, slice;
//     BYTE *dst_addr;
//     const BYTE *src_addr;
//     UINT row_block_count = (size->width + format->block_width - 1) / format->block_width;
//     UINT row_count = (size->height + format->block_height - 1) / format->block_height;
//
//     for (slice = 0; slice < size->depth; slice++)
//     {
//         src_addr = src + slice * src_slice_pitch;
//         dst_addr = dst + slice * dst_slice_pitch;
//
//         for (row = 0; row < row_count; row++)
//         {
//             memcpy(dst_addr, src_addr, row_block_count * format->block_byte_count);
//             src_addr += src_row_pitch;
//             dst_addr += dst_row_pitch;
//         }
//     }
// }
//
// static void premultiplied_alpha_from_straight_alpha(struct vec4 *vec)
// {
//     vec->x *= vec->w;
//     vec->y *= vec->w;
//     vec->z *= vec->w;
// }
//
// static void straight_alpha_from_premultiplied_alpha(struct vec4 *vec)
// {
//     vec->x = (vec->w == 0.0f) ? 0.0f : vec->x / vec->w;
//     vec->y = (vec->w == 0.0f) ? 0.0f : vec->y / vec->w;
//     vec->z = (vec->w == 0.0f) ? 0.0f : vec->z / vec->w;
// }
//
// /*
//  * All versions of d3dx (9-11) treat sRGB as "simplified sRGB." Rather
//  * than using the sRGB transfer function defined in IEC 61966-2-1:1999, they
//  * use a plain gamma 2.2 transfer function which ignores the special handling
//  * of the linear section near 0.
//  *
//  * Native d3dx also seems to use a lookup table to do this conversion, which
//  * matches the output of earlier versions of DirectXTex (prior to commit
//  * 98699f90f9177cee0f1be5ff441d0c42c32d9b69). If it's determined later on that
//  * an application needs to more closely match native's conversion values for
//  * formats larger than 8bpc this should be considered, but for now these
//  * functions result in matching native's output for 8bpc formats.
//  */
// static void srgb_from_linear_rgb(struct vec4 *vec)
// {
//     vec->x = powf(vec->x, 1.0f / 2.2f);
//     vec->y = powf(vec->y, 1.0f / 2.2f);
//     vec->z = powf(vec->z, 1.0f / 2.2f);
// }
//
// static void linear_rgb_from_srgb(struct vec4 *vec)
// {
//     vec->x = powf(vec->x, 2.2f);
//     vec->y = powf(vec->y, 2.2f);
//     vec->z = powf(vec->z, 2.2f);
// }
//
// static void check_color_key(struct d3dx_color *color, const struct d3dx_color_key *color_key,
//         const struct pixel_format_desc *ck_format)
// {
//     struct d3dx_color tmp;
//     DWORD ck_pixel = 0;
//     unsigned int i;
//
//     tmp = *color;
//     format_from_d3dx_color(ck_format, &tmp, (BYTE *)&ck_pixel);
//     for (i = 0; i < 4; ++i)
//     {
//         const uint8_t ck_channel = (ck_pixel >> (24 - (i * 8))) & 0xff;
//
//         if ((ck_channel < color_key->color_key_min[i]) || (ck_channel > color_key->color_key_max[i]))
//             break;
//     }
//
//     if (i == 4)
//         tmp.value.x = tmp.value.y = tmp.value.z = tmp.value.w = 0.0f;
//
//     *color = tmp;
// }
//
// static void linear_color_from_format(const struct pixel_format_desc *format, const uint8_t *src,
//         const PALETTEENTRY *palette, const struct d3dx_color_key *color_key, uint32_t conv_flags, struct d3dx_color *dst)
// {
//     const struct pixel_format_desc *ck_format = color_key ? get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM) : NULL;
//
//     format_to_d3dx_color(format, src, palette, dst);
//     if (conv_flags & CONV_FLAG_PM_ALPHA_IN)
//         straight_alpha_from_premultiplied_alpha(&dst->value);
//     if (conv_flags & CONV_FLAG_SRGB_IN)
//         linear_rgb_from_srgb(&dst->value);
//     if (color_key)
//         check_color_key(dst, color_key, ck_format);
// }
//
// static void format_from_linear_color(const struct pixel_format_desc *format, const struct d3dx_color *src,
//         uint32_t conv_flags, uint8_t *dst)
// {
//     struct d3dx_color color = *src;
//
//     if (conv_flags & CONV_FLAG_SRGB_OUT)
//         srgb_from_linear_rgb(&color.value);
//     if (conv_flags & CONV_FLAG_PM_ALPHA_OUT)
//         premultiplied_alpha_from_straight_alpha(&color.value);
//     format_from_d3dx_color(format, &color, dst);
// }
//
// static void convert_argb_pixel(const uint8_t *src_ptr, const struct pixel_format_desc *src_fmt,
//         uint8_t *dst_ptr, const struct pixel_format_desc *dst_fmt, const PALETTEENTRY *palette,
//         struct argb_conversion_info *conv_info, const struct d3dx_color_key *color_key,
//         const struct pixel_format_desc *ck_format, struct argb_conversion_info *ck_conv_info, uint32_t conv_flags)
// {
//     unsigned int i;
//
//     if (format_types_match(src_fmt, dst_fmt) && src_fmt->bytes_per_pixel <= 4 && dst_fmt->bytes_per_pixel <= 4
//             && !conv_flags)
//     {
//         DWORD channels[4];
//         DWORD val;
//
//         get_relevant_argb_components(conv_info, src_ptr, channels);
//         val = make_argb_color(conv_info, channels);
//
//         if (color_key)
//         {
//             DWORD ck_pixel;
//
//             get_relevant_argb_components(ck_conv_info, src_ptr, channels);
//             ck_pixel = make_argb_color(ck_conv_info, channels);
//             for (i = 0; i < 4; ++i)
//             {
//                 const uint8_t ck_channel = (ck_pixel >> (24 - (i * 8))) & 0xff;
//
//                 if ((ck_channel < color_key->color_key_min[i]) || (ck_channel > color_key->color_key_max[i]))
//                     break;
//             }
//             if (i == 4)
//                 val = 0;
//         }
//         memcpy(dst_ptr, &val, dst_fmt->bytes_per_pixel);
//     }
//     else
//     {
//         struct d3dx_color color;
//
//         linear_color_from_format(src_fmt, src_ptr, palette, color_key, conv_flags, &color);
//         format_from_linear_color(dst_fmt, &color, conv_flags, dst_ptr);
//     }
// }
//
// /************************************************************
//  * convert_argb_pixels
//  *
//  * Copies the source buffer to the destination buffer, performing
//  * any necessary format conversion and color keying.
//  * Pixels outsize the source rect are blacked out.
//  */
// static void convert_argb_pixels(const BYTE *src, UINT src_row_pitch, UINT src_slice_pitch, const struct volume *src_size,
//         const struct pixel_format_desc *src_format, BYTE *dst, UINT dst_row_pitch, UINT dst_slice_pitch,
//         const struct volume *dst_size, const struct pixel_format_desc *dst_format, const struct d3dx_color_key *color_key,
//         const PALETTEENTRY *palette, uint32_t conv_flags)
// {
//     /* Color keys are always represented in D3DFMT_A8R8G8B8 format. */
//     const struct pixel_format_desc *ck_format = color_key ? get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM) : NULL;
//     struct argb_conversion_info conv_info, ck_conv_info;
//     UINT min_width, min_height, min_depth;
//     UINT x, y, z;
//
//     TRACE("src %p, src_row_pitch %u, src_slice_pitch %u, src_size %p, src_format %p, dst %p, "
//             "dst_row_pitch %u, dst_slice_pitch %u, dst_size %p, dst_format %p, color_key %s, palette %p.\n",
//             src, src_row_pitch, src_slice_pitch, src_size, src_format, dst, dst_row_pitch, dst_slice_pitch, dst_size,
//             dst_format, debug_d3dx_color_key(color_key), palette);
//
//     init_argb_conversion_info(src_format, dst_format, &conv_info);
//
//     min_width = min(src_size->width, dst_size->width);
//     min_height = min(src_size->height, dst_size->height);
//     min_depth = min(src_size->depth, dst_size->depth);
//
//     if (color_key)
//         init_argb_conversion_info(src_format, ck_format, &ck_conv_info);
//
//     for (z = 0; z < min_depth; z++) {
//         const BYTE *src_slice_ptr = src + z * src_slice_pitch;
//         BYTE *dst_slice_ptr = dst + z * dst_slice_pitch;
//
//         for (y = 0; y < min_height; y++) {
//             const BYTE *src_ptr = src_slice_ptr + y * src_row_pitch;
//             BYTE *dst_ptr = dst_slice_ptr + y * dst_row_pitch;
//
//             for (x = 0; x < min_width; x++) {
//                 convert_argb_pixel(src_ptr, src_format, dst_ptr, dst_format, palette,
//                         &conv_info, color_key, ck_format, &ck_conv_info, conv_flags);
//
//                 src_ptr += src_format->bytes_per_pixel;
//                 dst_ptr += dst_format->bytes_per_pixel;
//             }
//
//             if (src_size->width < dst_size->width) /* black out remaining pixels */
//                 memset(dst_ptr, 0, dst_format->bytes_per_pixel * (dst_size->width - src_size->width));
//         }
//
//         if (src_size->height < dst_size->height) /* black out remaining pixels */
//             memset(dst + src_size->height * dst_row_pitch, 0, dst_row_pitch * (dst_size->height - src_size->height));
//     }
//     if (src_size->depth < dst_size->depth) /* black out remaining pixels */
//         memset(dst + src_size->depth * dst_slice_pitch, 0, dst_slice_pitch * (dst_size->depth - src_size->depth));
// }
//
// /************************************************************
//  * point_filter_argb_pixels
//  *
//  * Copies the source buffer to the destination buffer, performing
//  * any necessary format conversion, color keying and stretching
//  * using a point filter.
//  */
// static void point_filter_argb_pixels(const BYTE *src, UINT src_row_pitch, UINT src_slice_pitch,
//         const struct volume *src_size, const struct pixel_format_desc *src_format, BYTE *dst, UINT dst_row_pitch,
//         UINT dst_slice_pitch, const struct volume *dst_size, const struct pixel_format_desc *dst_format,
//         const struct d3dx_color_key *color_key, const PALETTEENTRY *palette, uint32_t conv_flags)
// {
//     /* Color keys are always represented in D3DFMT_A8R8G8B8 format. */
//     const struct pixel_format_desc *ck_format = color_key ? get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM) : NULL;
//     struct argb_conversion_info conv_info, ck_conv_info;
//     UINT x, y, z;
//
//     TRACE("src %p, src_row_pitch %u, src_slice_pitch %u, src_size %p, src_format %p, dst %p, "
//             "dst_row_pitch %u, dst_slice_pitch %u, dst_size %p, dst_format %p, color_key %s, palette %p.\n",
//             src, src_row_pitch, src_slice_pitch, src_size, src_format, dst, dst_row_pitch, dst_slice_pitch, dst_size,
//             dst_format, debug_d3dx_color_key(color_key), palette);
//
//     init_argb_conversion_info(src_format, dst_format, &conv_info);
//
//     if (color_key)
//         init_argb_conversion_info(src_format, ck_format, &ck_conv_info);
//
//     for (z = 0; z < dst_size->depth; z++)
//     {
//         BYTE *dst_slice_ptr = dst + z * dst_slice_pitch;
//         const BYTE *src_slice_ptr = src + src_slice_pitch * (z * src_size->depth / dst_size->depth);
//
//         for (y = 0; y < dst_size->height; y++)
//         {
//             BYTE *dst_ptr = dst_slice_ptr + y * dst_row_pitch;
//             const BYTE *src_row_ptr = src_slice_ptr + src_row_pitch * (y * src_size->height / dst_size->height);
//
//             for (x = 0; x < dst_size->width; x++)
//             {
//                 const BYTE *src_ptr = src_row_ptr + (x * src_size->width / dst_size->width) * src_format->bytes_per_pixel;
//
//                 convert_argb_pixel(src_ptr, src_format, dst_ptr, dst_format, palette,
//                         &conv_info, color_key, ck_format, &ck_conv_info, conv_flags);
//                 dst_ptr += dst_format->bytes_per_pixel;
//             }
//         }
//     }
// }
//
// static inline void vec4_add(struct vec4 *out, const struct vec4 *in)
// {
//     out->x += in->x;
//     out->y += in->y;
//     out->z += in->z;
//     out->w += in->w;
// }
//
// static inline void vec4_scale(struct vec4 *out, const float scale)
// {
//     out->x *= scale;
//     out->y *= scale;
//     out->z *= scale;
//     out->w *= scale;
// }
//
// static void box_filter_argb_pixels(const BYTE *src, UINT src_row_pitch, UINT src_slice_pitch,
//         const struct volume *src_size, const struct pixel_format_desc *src_format, BYTE *dst, UINT dst_row_pitch,
//         UINT dst_slice_pitch, const struct volume *dst_size, const struct pixel_format_desc *dst_format,
//         const struct d3dx_color_key *color_key, const PALETTEENTRY *palette, uint32_t conv_flags)
// {
//     /* Color keys are always represented in D3DFMT_A8R8G8B8 format. */
//     const struct pixel_format_desc *ck_format = color_key ? get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_B8G8R8A8_UNORM) : NULL;
//     struct argb_conversion_info conv_info, ck_conv_info;
//     struct d3dx_color color, tmp;
//     unsigned int i;
//     UINT x, y, z;
//
//     TRACE("src %p, src_row_pitch %u, src_slice_pitch %u, src_size %p, src_format %p, dst %p, "
//             "dst_row_pitch %u, dst_slice_pitch %u, dst_size %p, dst_format %p, color_key %s, palette %p.\n",
//             src, src_row_pitch, src_slice_pitch, src_size, src_format, dst, dst_row_pitch, dst_slice_pitch, dst_size,
//             dst_format, debug_d3dx_color_key(color_key), palette);
//
//     init_argb_conversion_info(src_format, dst_format, &conv_info);
//
//     if (color_key)
//         init_argb_conversion_info(src_format, ck_format, &ck_conv_info);
//
//     color.rgb_range = get_range_for_component_type(src_format->rgb_type);
//     color.a_range = get_range_for_component_type(src_format->a_type);
//     for (z = 0; z < src_size->depth; z += 2)
//     {
//         BYTE *dst_slice_ptr = dst + (z >> 1) * dst_slice_pitch;
//         const BYTE *src_slice_ptr = src + src_slice_pitch * z;
//
//         for (y = 0; y < src_size->height; y += 2)
//         {
//             const BYTE *src_row_ptr = src_slice_ptr + src_row_pitch * y;
//             BYTE *dst_ptr = dst_slice_ptr + (y >> 1) * dst_row_pitch;
//
//             for (x = 0; x < src_size->width; x += 2)
//             {
//                 const BYTE *src_ptr = src_row_ptr + x * src_format->bytes_per_pixel;
//
//                 memset(&color.value, 0, sizeof(color.value));
//                 for (i = 0; i < (src_size->depth > 1 ? 2 : 1); ++i)
//                 {
//                     const BYTE *ptr = src_ptr + i * src_slice_pitch;
//
//                     linear_color_from_format(src_format, ptr, palette, color_key, conv_flags, &tmp);
//                     vec4_add(&color.value, &tmp.value);
//
//                     linear_color_from_format(src_format, ptr + src_format->bytes_per_pixel, palette,
//                             color_key, conv_flags, &tmp);
//                     vec4_add(&color.value, &tmp.value);
//
//                     ptr += src_row_pitch;
//                     linear_color_from_format(src_format, ptr, palette, color_key, conv_flags, &tmp);
//                     vec4_add(&color.value, &tmp.value);
//
//                     linear_color_from_format(src_format, ptr + src_format->bytes_per_pixel, palette,
//                             color_key, conv_flags, &tmp);
//                     vec4_add(&color.value, &tmp.value);
//                 }
//
//                 vec4_scale(&color.value, src_size->depth > 1 ? 0.125f : 0.25f);
//                 format_from_linear_color(dst_format, &color, conv_flags, dst_ptr);
//                 dst_ptr += dst_format->bytes_per_pixel;
//             }
//         }
//     }
// }
//
// static HRESULT d3dx_pixels_decompress(struct d3dx_pixels *pixels, const struct pixel_format_desc *desc,
//         BOOL is_dst, void **out_memory, uint32_t *out_row_pitch, uint32_t *out_slice_pitch,
//         const struct pixel_format_desc **out_desc)
// {
//     uint32_t uncompressed_slice_pitch, uncompressed_row_pitch, block_buf_row_pitch, block_width_mask, block_height_mask;
//     void (*decompress_bcn_block)(const void *src, void *dst, int dst_row_pitch);
//     const struct pixel_format_desc *uncompressed_desc = NULL;
//     const struct volume *size = &pixels->size;
//     BYTE *uncompressed_mem;
//     uint8_t block_buf[64];
//     unsigned int x, y, z;
//     RECT aligned_rect;
//
//     switch (desc->format)
//     {
//         case D3DX_PIXEL_FORMAT_DXT1_UNORM:
//             uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
//             decompress_bcn_block = bcdec_bc1;
//             break;
//
//         case D3DX_PIXEL_FORMAT_DXT2_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT3_UNORM:
//             uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
//             decompress_bcn_block = bcdec_bc2;
//             break;
//
//         case D3DX_PIXEL_FORMAT_DXT4_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT5_UNORM:
//             uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
//             decompress_bcn_block = bcdec_bc3;
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC4_UNORM:
//         case D3DX_PIXEL_FORMAT_BC4_SNORM:
//             if (desc->rgb_type == CTYPE_UNORM)
//                 uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8_UNORM);
//             else
//                 uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8_SNORM);
//             decompress_bcn_block = bcdec_bc4;
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC5_UNORM:
//         case D3DX_PIXEL_FORMAT_BC5_SNORM:
//             if (desc->rgb_type == CTYPE_UNORM)
//                 uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8_UNORM);
//             else
//                 uncompressed_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_R8G8_SNORM);
//             decompress_bcn_block = bcdec_bc5;
//             break;
//
//
//         default:
//             FIXME("Unexpected compressed texture format %u.\n", desc->format);
//             return E_NOTIMPL;
//     }
//
//     block_width_mask = desc->block_width - 1;
//     block_height_mask = desc->block_height - 1;
//     block_buf_row_pitch = desc->block_width * uncompressed_desc->bytes_per_pixel;
//     uncompressed_row_pitch = size->width * uncompressed_desc->bytes_per_pixel;
//     uncompressed_slice_pitch = uncompressed_row_pitch * size->height;
//     if (!(uncompressed_mem = malloc(size->depth * uncompressed_slice_pitch)))
//         return E_OUTOFMEMORY;
//
//     /*
//      * For compressed destination pixels, width/height will represent
//      * the entire set of compressed blocks our destination rectangle touches.
//      * If we're only updating a sub-area of any blocks, we need to decompress
//      * the pixels outside of the sub-area.
//      */
//     if (is_dst)
//     {
//         SetRect(&aligned_rect, 0, 0, size->width, size->height);
//
//         /*
//          * If our destination covers the entire set of blocks, no
//          * decompression needs to be done, just return the allocated memory.
//          */
//         if (EqualRect(&aligned_rect, &pixels->unaligned_rect))
//             goto exit;
//     }
//     /*
//      * For compressed source pixels, width/height will represent the size of
//      * the unaligned rectangle. I.e, if we have an 8x8 source with an
//      * unaligned rect of (2,2)-(6,6) our width/height will be 4.
//      */
//     else
//     {
//         SetRect(&aligned_rect, 0, 0, (pixels->unaligned_rect.right + block_width_mask) & ~block_width_mask,
//                 (pixels->unaligned_rect.bottom + block_height_mask) & ~block_height_mask);
//     }
//
//     TRACE("Decompressing pixels.\n");
//     for (z = 0; z < size->depth; ++z)
//     {
//         const uint8_t *src_slice = &((const uint8_t *)pixels->data)[z * pixels->slice_pitch];
//         uint8_t *dst_slice = &uncompressed_mem[z * uncompressed_slice_pitch];
//
//         for (y = 0; y < aligned_rect.bottom; y += desc->block_height)
//         {
//             const uint8_t *src_ptr = &src_slice[(y / desc->block_height) * pixels->row_pitch];
//
//             for (x = 0; x < aligned_rect.right; x += desc->block_width)
//             {
//                 struct volume dst_block_size;
//                 RECT src_rect, dst_rect;
//                 uint8_t *dst_ptr;
//
//                 SetRect(&src_rect, x, y, x + desc->block_width, y + desc->block_height);
//                 IntersectRect(&src_rect, &src_rect, &pixels->unaligned_rect);
//                 dst_rect = src_rect;
//                 OffsetRect(&dst_rect, -pixels->unaligned_rect.left, -pixels->unaligned_rect.top);
//
//                 set_volume_struct(&dst_block_size, dst_rect.right - dst_rect.left, dst_rect.bottom - dst_rect.top, 1);
//                 dst_ptr = &dst_slice[(dst_rect.top * uncompressed_row_pitch)];
//                 dst_ptr += dst_rect.left * uncompressed_desc->bytes_per_pixel;
//
//                 if (dst_block_size.width != desc->block_width || dst_block_size.height != desc->block_height)
//                 {
//                     if (!is_dst)
//                     {
//                         unsigned int block_buf_offset;
//
//                         decompress_bcn_block(src_ptr, block_buf, block_buf_row_pitch);
//                         block_buf_offset = (src_rect.top - y) * block_buf_row_pitch;
//                         block_buf_offset += uncompressed_desc->bytes_per_pixel * (src_rect.left - x);
//                         copy_pixels(&block_buf[block_buf_offset], block_buf_row_pitch, 0, dst_ptr,
//                                 uncompressed_row_pitch, 0, &dst_block_size, uncompressed_desc);
//                     }
//                     /*
//                      * If this is the destination, we can just copy the whole
//                      * block. It will be partially overwritten later.
//                      */
//                     else
//                     {
//                         dst_ptr = &dst_slice[y * uncompressed_row_pitch + x * uncompressed_desc->bytes_per_pixel];
//                         decompress_bcn_block(src_ptr, dst_ptr, uncompressed_row_pitch);
//                     }
//
//                 }
//                 /* Full block copy. */
//                 else if (!is_dst)
//                 {
//                     decompress_bcn_block(src_ptr, dst_ptr, uncompressed_row_pitch);
//                 }
//                 src_ptr += desc->block_byte_count;
//             }
//         }
//     }
//
// exit:
//     *out_memory = uncompressed_mem;
//     *out_row_pitch = uncompressed_row_pitch;
//     *out_slice_pitch = uncompressed_slice_pitch;
//     *out_desc = uncompressed_desc;
//
//     return S_OK;
// }
//
// static HRESULT d3dx_pixels_unpack_index(struct d3dx_pixels *pixels, const struct pixel_format_desc *desc,
//         void **out_memory, uint32_t *out_row_pitch, uint32_t *out_slice_pitch, const struct pixel_format_desc **out_desc)
// {
//     uint32_t x, y, z, unpacked_slice_pitch, unpacked_row_pitch;
//     const struct pixel_format_desc *unpacked_desc = NULL;
//     const struct volume *size = &pixels->size;
//     uint8_t *unpacked_mem;
//     uint8_t mask, shift;
//
//     switch (desc->format)
//     {
//         case D3DX_PIXEL_FORMAT_P1_UINT:
//         case D3DX_PIXEL_FORMAT_P2_UINT:
//         case D3DX_PIXEL_FORMAT_P4_UINT:
//             unpacked_desc = get_d3dx_pixel_format_info(D3DX_PIXEL_FORMAT_P8_UINT);
//             break;
//
//         default:
//             FIXME("Unexpected format %u.\n", desc->format);
//             return E_NOTIMPL;
//     }
//
//     unpacked_row_pitch = size->width * unpacked_desc->bytes_per_pixel;
//     unpacked_slice_pitch = unpacked_row_pitch * size->height;
//     if (!(unpacked_mem = malloc(size->depth * unpacked_slice_pitch)))
//         return E_OUTOFMEMORY;
//
//     shift = 8 / desc->block_width;
//     mask = (1u << shift) - 1;
//
//     TRACE("Unpacking pixels.\n");
//     for (z = 0; z < size->depth; ++z)
//     {
//         const uint8_t *slice_data = (const uint8_t *)pixels->data + (pixels->slice_pitch * z);
//
//         for (y = 0; y < size->height; ++y)
//         {
//             uint8_t *ptr = &unpacked_mem[(z * unpacked_slice_pitch) + (y * unpacked_row_pitch)];
//             const uint8_t *row_data = slice_data + (pixels->row_pitch * y);
//
//             for (x = 0; x < size->width; x += desc->block_width)
//             {
//                 const uint8_t packed_data = *row_data;
//                 unsigned int i;
//
//                 for (i = 0; i < desc->block_width; ++i)
//                 {
//                     const uint8_t cur_shift = ((desc->block_width - 1) - i) * shift;
//
//                     if (x + i >= size->width)
//                         break;
//                     ptr[i] = (packed_data >> cur_shift) & mask;
//                 }
//                 ptr += unpacked_desc->bytes_per_pixel * desc->block_width;
//                 row_data++;
//             }
//         }
//     }
//
//     *out_memory = unpacked_mem;
//     *out_row_pitch = unpacked_row_pitch;
//     *out_slice_pitch = unpacked_slice_pitch;
//     *out_desc = unpacked_desc;
//
//     return S_OK;
// }
//
// static void d3dx_compress_block(enum d3dx_pixel_format_id fmt, uint8_t *block_buf, void *dst_buf)
// {
//     switch (fmt)
//     {
//         case D3DX_PIXEL_FORMAT_DXT1_UNORM:
//             stb_compress_dxt_block(dst_buf, block_buf, FALSE, 0);
//             break;
//
//         case D3DX_PIXEL_FORMAT_DXT2_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT3_UNORM:
//         {
//             uint8_t *dst_data_offset = dst_buf;
//             unsigned int y;
//
//             /* STB doesn't do DXT2/DXT3, we'll do the alpha part ourselves. */
//             for (y = 0; y < 4; ++y)
//             {
//                 uint8_t *tmp_row = &block_buf[y * 4 * 4];
//
//                 dst_data_offset[0]  = (tmp_row[7] & 0xf0);
//                 dst_data_offset[0] |= (tmp_row[3] >> 4);
//                 dst_data_offset[1]  = (tmp_row[15] & 0xf0);
//                 dst_data_offset[1] |= (tmp_row[11] >> 4);
//
//                 /*
//                  * Set all alpha values to 0xff so they aren't considered during
//                  * compression. This modifies the source data being passed in.
//                  */
//                 tmp_row[3] = tmp_row[7] = tmp_row[11] = tmp_row[15] = 0xff;
//                 dst_data_offset += 2;
//             }
//             stb_compress_dxt_block(dst_data_offset, block_buf, FALSE, 0);
//             break;
//         }
//
//         case D3DX_PIXEL_FORMAT_DXT4_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT5_UNORM:
//             stb_compress_dxt_block(dst_buf, block_buf, TRUE, 0);
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC4_UNORM:
//         case D3DX_PIXEL_FORMAT_BC4_SNORM:
//             stb_compress_bc4_block(dst_buf, block_buf);
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC5_UNORM:
//         case D3DX_PIXEL_FORMAT_BC5_SNORM:
//             stb_compress_bc5_block(dst_buf, block_buf);
//             break;
//
//         default:
//             assert(0);
//             break;
//     }
// }
//
// /*
//  * Source data passed into this function is potentially modified (currently
//  * only in the case of DXT2/DXT3). As of now we only pass temporary buffers
//  * into this function, but this should be taken to account if used elsewhere
//  * outside of d3dx_load_pixels_from_pixels() in the future.
//  */
// static HRESULT d3dx_pixels_compress(struct d3dx_pixels *src_pixels,
//         const struct pixel_format_desc *src_desc, struct d3dx_pixels *dst_pixels,
//         const struct pixel_format_desc *dst_desc)
// {
//     unsigned int x, y, z, block_buf_row_pitch;
//     uint8_t block_buf[64];
//
//     switch (dst_desc->format)
//     {
//         case D3DX_PIXEL_FORMAT_DXT1_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT2_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT3_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT4_UNORM:
//         case D3DX_PIXEL_FORMAT_DXT5_UNORM:
//             assert(src_desc->format == D3DX_PIXEL_FORMAT_R8G8B8A8_UNORM);
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC4_UNORM:
//             assert(src_desc->format == D3DX_PIXEL_FORMAT_R8_UNORM);
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC4_SNORM:
//             assert(src_desc->format == D3DX_PIXEL_FORMAT_R8_SNORM);
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC5_UNORM:
//             assert(src_desc->format == D3DX_PIXEL_FORMAT_R8G8_UNORM);
//             break;
//
//         case D3DX_PIXEL_FORMAT_BC5_SNORM:
//             assert(src_desc->format == D3DX_PIXEL_FORMAT_R8G8_SNORM);
//             break;
//
//         default:
//             FIXME("Unexpected compressed texture format %u.\n", dst_desc->format);
//             return E_NOTIMPL;
//     }
//
//     TRACE("Compressing pixels.\n");
//     block_buf_row_pitch = src_desc->bytes_per_pixel * dst_desc->block_width;
//     for (z = 0; z < src_pixels->size.depth; ++z)
//     {
//         const uint8_t *src_slice = &((const uint8_t *)src_pixels->data)[z * src_pixels->slice_pitch];
//         uint8_t *dst_slice = &((uint8_t *)dst_pixels->data)[z * dst_pixels->slice_pitch];
//
//         for (y = 0; y < src_pixels->size.height; y += dst_desc->block_height)
//         {
//             const unsigned int tmp_src_height = min(dst_desc->block_height, src_pixels->size.height - y);
//             uint8_t *dst_ptr = &dst_slice[(y / dst_desc->block_height) * dst_pixels->row_pitch];
//             const uint8_t *src_ptr = &src_slice[y * src_pixels->row_pitch];
//
//             for (x = 0; x < src_pixels->size.width; x += dst_desc->block_width)
//             {
//                 const unsigned int tmp_src_width = min(dst_desc->block_width, src_pixels->size.width - x);
//                 struct volume block_buf_size = { tmp_src_width, tmp_src_height, 1 };
//
//                 if (tmp_src_width != dst_desc->block_width || tmp_src_height != dst_desc->block_height)
//                     memset(block_buf, 0, sizeof(block_buf));
//                 copy_pixels(src_ptr, src_pixels->row_pitch, src_pixels->slice_pitch, block_buf, block_buf_row_pitch, 0,
//                         &block_buf_size, src_desc);
//                 d3dx_compress_block(dst_desc->format, block_buf, dst_ptr);
//                 src_ptr += (src_desc->bytes_per_pixel * dst_desc->block_width);
//                 dst_ptr += dst_desc->block_byte_count;
//             }
//         }
//     }
//
//     return S_OK;
// }
//
// HRESULT d3dx_pixels_init(const void *data, uint32_t row_pitch, uint32_t slice_pitch,
//         const PALETTEENTRY *palette, enum d3dx_pixel_format_id format, uint32_t left, uint32_t top, uint32_t right,
//         uint32_t bottom, uint32_t front, uint32_t back, struct d3dx_pixels *pixels)
// {
//     const struct pixel_format_desc *fmt_desc = get_d3dx_pixel_format_info(format);
//     const BYTE *ptr = data;
//     RECT unaligned_rect;
//
//     memset(pixels, 0, sizeof(*pixels));
//     if (is_unknown_format(fmt_desc))
//     {
//         FIXME("Unsupported format %#x.\n", format);
//         return E_NOTIMPL;
//     }
//
//     ptr += front * slice_pitch;
//     ptr += (top / fmt_desc->block_height) * row_pitch;
//     ptr += (left / fmt_desc->block_width) * fmt_desc->block_byte_count;
//
//     if (is_compressed_format(fmt_desc))
//     {
//         uint32_t left_aligned, top_aligned;
//
//         top_aligned = top & ~(fmt_desc->block_height - 1);
//         left_aligned = left & ~(fmt_desc->block_width - 1);
//         SetRect(&unaligned_rect, left, top, right, bottom);
//         OffsetRect(&unaligned_rect, -left_aligned, -top_aligned);
//     }
//     else
//     {
//         SetRect(&unaligned_rect, 0, 0, (right - left), (bottom - top));
//     }
//
//     if (!slice_pitch)
//         slice_pitch = row_pitch * (bottom - top);
//     set_d3dx_pixels(pixels, ptr, row_pitch, slice_pitch, palette, (right - left), (bottom - top), (back - front),
//             &unaligned_rect);
//
//     return S_OK;
// }
//
// static const char *debug_d3dx_pixels(struct d3dx_pixels *pixels)
// {
//     if (!pixels)
//         return "(null)";
//     return wine_dbg_sprintf("(data %p, row_pitch %d, slice_pitch %d, palette %p, width %d, height %d, depth %d, "
//             "unaligned_rect %s)", pixels->data, pixels->row_pitch, pixels->slice_pitch, pixels->palette,
//             pixels->size.width, pixels->size.height, pixels->size.depth, wine_dbgstr_rect(&pixels->unaligned_rect));
// }
//
// HRESULT d3dx_load_pixels_from_pixels(struct d3dx_pixels *dst_pixels,
//        const struct pixel_format_desc *dst_desc, struct d3dx_pixels *src_pixels,
//        const struct pixel_format_desc *src_desc, uint32_t filter_flags, uint32_t color_key)
// {
//     struct volume src_size, dst_size, dst_size_aligned;
//     const struct d3dx_color_key *d3dx_ck = NULL;
//     struct d3dx_color_key d3dx_color_key;
//     uint32_t conv_flags;
//     HRESULT hr = S_OK;
//
//     TRACE("dst_pixels %s, dst_desc %p, src_pixels %s, src_desc %p, filter_flags %#x, color_key %#x.\n",
//             debug_d3dx_pixels(dst_pixels), dst_desc, debug_d3dx_pixels(src_pixels), src_desc,
//             filter_flags, color_key);
//
//     if (src_desc->flags & FMT_FLAG_PM_ALPHA)
//         filter_flags |= D3DX_FILTER_PMA_IN;
//
//     if (dst_desc->flags & FMT_FLAG_PM_ALPHA)
//         filter_flags |= D3DX_FILTER_PMA_OUT;
//
//     conv_flags = d3dx_conv_flags_from_filter(filter_flags);
//     if (is_compressed_format(src_desc))
//         set_volume_struct(&src_size, (src_pixels->unaligned_rect.right - src_pixels->unaligned_rect.left),
//                 (src_pixels->unaligned_rect.bottom - src_pixels->unaligned_rect.top), src_pixels->size.depth);
//     else
//         src_size = src_pixels->size;
//
//     dst_size_aligned = dst_pixels->size;
//     if (is_compressed_format(dst_desc))
//         set_volume_struct(&dst_size, (dst_pixels->unaligned_rect.right - dst_pixels->unaligned_rect.left),
//                 (dst_pixels->unaligned_rect.bottom - dst_pixels->unaligned_rect.top), dst_pixels->size.depth);
//     else
//         dst_size = dst_size_aligned;
//
//     /* Everything matches, simply copy the pixels. */
//     if (src_desc->format == dst_desc->format
//             && (dst_size.width == src_size.width && !(dst_size.width % dst_desc->block_width))
//             && (dst_size.height == src_size.height && !(dst_size.height % dst_desc->block_height))
//             && (dst_size.depth == src_size.depth)
//             && color_key == 0
//             && !conv_flags
//             && !(src_pixels->unaligned_rect.left & (src_desc->block_width - 1))
//             && !(src_pixels->unaligned_rect.top & (src_desc->block_height - 1))
//             && !(dst_pixels->unaligned_rect.left & (dst_desc->block_width - 1))
//             && !(dst_pixels->unaligned_rect.top & (dst_desc->block_height - 1)))
//     {
//         TRACE("Simple copy.\n");
//         copy_pixels(src_pixels->data, src_pixels->row_pitch, src_pixels->slice_pitch, (void *)dst_pixels->data,
//                 dst_pixels->row_pitch, dst_pixels->slice_pitch, &src_size, src_desc);
//         return S_OK;
//     }
//
//     /* Stretching or format conversion. */
//     if (!is_conversion_from_supported(src_desc)
//             || !is_conversion_to_supported(dst_desc))
//     {
//         FIXME("Unsupported format conversion %#x -> %#x.\n", src_desc->format, dst_desc->format);
//         return E_NOTIMPL;
//     }
//
//     /*
//      * Check to see if we potentially need to change to linear or triangle
//      * filtering.
//      */
//     if ((filter_flags & 0xf) == D3DX_FILTER_BOX)
//     {
//         if (d3dx_size_is_half(&src_size, &dst_size))
//             filter_flags = !d3dx_size_is_pow2(&src_size) ? ((filter_flags & ~0xf) | D3DX_FILTER_LINEAR) : filter_flags;
//         else
//             filter_flags = (filter_flags & ~0xf) | D3DX_FILTER_TRIANGLE;
//     }
//
//     if (is_index_format(src_desc) && (src_desc->block_width > 1))
//     {
//         uint32_t unpacked_row_pitch, unpacked_slice_pitch;
//         const struct pixel_format_desc *unpacked_desc;
//         void *unpacked_mem = NULL;
//
//         hr = d3dx_pixels_unpack_index(src_pixels, src_desc, &unpacked_mem, &unpacked_row_pitch,
//                 &unpacked_slice_pitch, &unpacked_desc);
//         if (SUCCEEDED(hr))
//         {
//             struct d3dx_pixels unpacked_pixels;
//
//             d3dx_pixels_init(unpacked_mem, unpacked_row_pitch, unpacked_slice_pitch, src_pixels->palette,
//                     unpacked_desc->format, 0, 0, src_pixels->size.width, src_pixels->size.height,
//                     0, src_pixels->size.depth, &unpacked_pixels);
//
//             hr = d3dx_load_pixels_from_pixels(dst_pixels, dst_desc, &unpacked_pixels, unpacked_desc,
//                     filter_flags, color_key);
//         }
//         free(unpacked_mem);
//         goto exit;
//     }
//
//     /*
//      * If the source is a compressed image, we need to decompress it first
//      * before doing any modifications.
//      */
//     if (is_compressed_format(src_desc))
//     {
//         uint32_t uncompressed_row_pitch, uncompressed_slice_pitch;
//         const struct pixel_format_desc *uncompressed_desc;
//         void *uncompressed_mem = NULL;
//
//         hr = d3dx_pixels_decompress(src_pixels, src_desc, FALSE, &uncompressed_mem, &uncompressed_row_pitch,
//                 &uncompressed_slice_pitch, &uncompressed_desc);
//         if (SUCCEEDED(hr))
//         {
//             struct d3dx_pixels uncompressed_pixels;
//
//             d3dx_pixels_init(uncompressed_mem, uncompressed_row_pitch, uncompressed_slice_pitch, NULL,
//                     uncompressed_desc->format, 0, 0, src_pixels->size.width, src_pixels->size.height,
//                     0, src_pixels->size.depth, &uncompressed_pixels);
//
//             if (sizeof(void *) == 4 && color_key)
//             {
//                 TRACE("Clearing color key value on compressed source pixels.\n");
//                 color_key = 0;
//             }
//             hr = d3dx_load_pixels_from_pixels(dst_pixels, dst_desc, &uncompressed_pixels, uncompressed_desc,
//                     filter_flags, color_key);
//         }
//         free(uncompressed_mem);
//         goto exit;
//     }
//
//     /* Same as the above, need to decompress the destination prior to modifying. */
//     if (is_compressed_format(dst_desc))
//     {
//         uint32_t uncompressed_row_pitch, uncompressed_slice_pitch;
//         const struct pixel_format_desc *uncompressed_desc;
//         struct d3dx_pixels uncompressed_pixels;
//         void *uncompressed_mem = NULL;
//
//         hr = d3dx_pixels_decompress(dst_pixels, dst_desc, TRUE, &uncompressed_mem, &uncompressed_row_pitch,
//                 &uncompressed_slice_pitch, &uncompressed_desc);
//         if (FAILED(hr))
//             goto exit;
//
//         d3dx_pixels_init(uncompressed_mem, uncompressed_row_pitch, uncompressed_slice_pitch, NULL,
//                 uncompressed_desc->format, dst_pixels->unaligned_rect.left, dst_pixels->unaligned_rect.top,
//                 dst_pixels->unaligned_rect.right, dst_pixels->unaligned_rect.bottom, 0, dst_pixels->size.depth,
//                 &uncompressed_pixels);
//
//         hr = d3dx_load_pixels_from_pixels(&uncompressed_pixels, uncompressed_desc, src_pixels, src_desc, filter_flags,
//                 color_key);
//         if (SUCCEEDED(hr))
//         {
//             d3dx_pixels_init(uncompressed_mem, uncompressed_row_pitch, uncompressed_slice_pitch, NULL,
//                     uncompressed_desc->format, 0, 0, dst_size_aligned.width, dst_size_aligned.height, 0,
//                     dst_pixels->size.depth, &uncompressed_pixels);
//
//             hr = d3dx_pixels_compress(&uncompressed_pixels, uncompressed_desc, dst_pixels, dst_desc);
//             if (FAILED(hr))
//                 WARN("Failed to compress pixels, hr %#lx.\n", hr);
//         }
//         free(uncompressed_mem);
//         goto exit;
//     }
//
//     if (color_key)
//     {
//         d3dx_init_color_key(src_desc, color_key, &d3dx_color_key);
//         d3dx_ck = &d3dx_color_key;
//     }
//
//     if ((filter_flags & 0xf) == D3DX_FILTER_NONE)
//     {
//         convert_argb_pixels(src_pixels->data, src_pixels->row_pitch, src_pixels->slice_pitch, &src_size, src_desc,
//                 (BYTE *)dst_pixels->data, dst_pixels->row_pitch, dst_pixels->slice_pitch, &dst_size, dst_desc,
//                 d3dx_ck, src_pixels->palette, conv_flags);
//     }
//     else if ((filter_flags & 0xf) == D3DX_FILTER_BOX)
//     {
//         box_filter_argb_pixels(src_pixels->data, src_pixels->row_pitch, src_pixels->slice_pitch, &src_size,
//                 src_desc, (BYTE *)dst_pixels->data, dst_pixels->row_pitch, dst_pixels->slice_pitch, &dst_size,
//                 dst_desc, d3dx_ck, src_pixels->palette, conv_flags);
//     }
//     else /* if ((filter & 0xf) == D3DX_FILTER_POINT) */
//     {
//         if ((filter_flags & 0xf) != D3DX_FILTER_POINT)
//             FIXME("Unhandled filter %#x.\n", filter_flags);
//
//         /* Always apply a point filter until D3DX_FILTER_LINEAR,
//          * D3DX_FILTER_TRIANGLE and D3DX_FILTER_BOX are implemented. */
//         point_filter_argb_pixels(src_pixels->data, src_pixels->row_pitch, src_pixels->slice_pitch, &src_size,
//                 src_desc, (BYTE *)dst_pixels->data, dst_pixels->row_pitch, dst_pixels->slice_pitch, &dst_size,
//                 dst_desc, d3dx_ck, src_pixels->palette, conv_flags);
//     }
//
// exit:
//     if (FAILED(hr))
//         WARN("Failed to load pixels, hr %#lx.\n", hr);
//     return hr;
// }
//
// void get_aligned_rect(uint32_t left, uint32_t top, uint32_t right, uint32_t bottom, uint32_t width, uint32_t height,
//         const struct pixel_format_desc *fmt_desc, RECT *aligned_rect)
// {
//     SetRect(aligned_rect, left, top, right, bottom);
//     if (aligned_rect->left & (fmt_desc->block_width - 1))
//         aligned_rect->left = aligned_rect->left & ~(fmt_desc->block_width - 1);
//     if (aligned_rect->top & (fmt_desc->block_height - 1))
//         aligned_rect->top = aligned_rect->top & ~(fmt_desc->block_height - 1);
//     if (aligned_rect->right & (fmt_desc->block_width - 1) && aligned_rect->right != width)
//         aligned_rect->right = min((aligned_rect->right + fmt_desc->block_width - 1)
//                 & ~(fmt_desc->block_width - 1), width);
//     if (aligned_rect->bottom & (fmt_desc->block_height - 1) && aligned_rect->bottom != height)
//         aligned_rect->bottom = min((aligned_rect->bottom + fmt_desc->block_height - 1)
//                 & ~(fmt_desc->block_height - 1), height);
// }
//
// HRESULT d3dx_create_subresource_data_for_texture(uint32_t width, uint32_t height, uint32_t depth,
//         uint32_t mip_levels, uint32_t layer_count, const struct pixel_format_desc *fmt_desc,
//         struct d3dx_subresource_data **out_sub_rsrc_data)
// {
//     struct d3dx_subresource_data *sub_rsrcs = NULL;
//     uint8_t *sub_rsrc_data = NULL, *pixels_ptr;
//     uint32_t pixels_size, pixels_offset;
//     unsigned int i, j;
//     HRESULT hr = S_OK;
//
//     *out_sub_rsrc_data = NULL;
//     pixels_offset = sizeof(*sub_rsrcs) * mip_levels * layer_count;
//     pixels_size = d3dx_calculate_layer_pixels_size(fmt_desc->format, width, height, depth, mip_levels) * layer_count;
//     if (!(sub_rsrc_data = malloc(pixels_size + pixels_offset)))
//         return E_OUTOFMEMORY;
//
//     sub_rsrcs = (struct d3dx_subresource_data *)sub_rsrc_data;
//     pixels_ptr = sub_rsrc_data + pixels_offset;
//     for (i = 0; i < layer_count; ++i)
//     {
//         struct volume size = { width, height, depth };
//
//         for (j = 0; j < mip_levels; ++j)
//         {
//             uint32_t row_pitch, slice_pitch;
//
//             hr = d3dx_calculate_pixels_size(fmt_desc->format, size.width, size.height, &row_pitch, &slice_pitch);
//             if (FAILED(hr))
//                 goto exit;
//
//             sub_rsrcs[i * mip_levels + j].data = pixels_ptr;
//             sub_rsrcs[i * mip_levels + j].row_pitch = row_pitch;
//             sub_rsrcs[i * mip_levels + j].slice_pitch = slice_pitch;
//
//             pixels_ptr += slice_pitch * size.depth;
//             d3dx_get_next_mip_level_size(&size);
//         }
//     }
//
//     *out_sub_rsrc_data = sub_rsrcs;
//     sub_rsrc_data = NULL;
//
// exit:
//     free(sub_rsrc_data);
//     return hr;
// }
//
// /*
//  * File/resource loading helper functions.
//  */
// HRESULT d3dx_load_file(const WCHAR *path, void **data, uint32_t *size)
// {
//     DWORD read_len;
//     HANDLE file;
//     BOOL ret;
//
//     file = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING,
//             FILE_ATTRIBUTE_NORMAL, NULL);
//     if (file == INVALID_HANDLE_VALUE)
//         return ERROR_FILE_NOT_FOUND;
//
//     *size = GetFileSize(file, NULL);
//     *data = malloc(*size);
//     if (!*data)
//     {
//         CloseHandle(file);
//         return E_OUTOFMEMORY;
//     }
//
//     ret = ReadFile(file, *data, *size, &read_len, NULL);
//     CloseHandle(file);
//     if (!ret || read_len != *size)
//     {
//         WARN("Failed to read file contents.\n");
//         free(*data);
//         return E_FAIL;
//     }
//
//     return S_OK;
// }
//
// HRESULT d3dx_load_resource_init_a(HMODULE module, const char *resource, HRSRC *rsrc)
// {
//     if (!(*rsrc = FindResourceA(module, resource, (const char *)RT_RCDATA)))
//         *rsrc = FindResourceA(module, resource, (const char *)RT_BITMAP);
//     if (!*rsrc)
//     {
//         WARN("Failed to find resource.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//     return S_OK;
// }
//
// HRESULT d3dx_load_resource_init_w(HMODULE module, const WCHAR *resource, HRSRC *rsrc)
// {
//     if (!(*rsrc = FindResourceW(module, resource, (const WCHAR *)RT_RCDATA)))
//         *rsrc = FindResourceW(module, resource, (const WCHAR *)RT_BITMAP);
//     if (!*rsrc)
//     {
//         WARN("Failed to find resource.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//     return S_OK;
// }
//
// HRESULT d3dx_load_resource(HMODULE module, HRSRC rsrc, void **data, uint32_t *size)
// {
//     HGLOBAL hglobal;
//
//     if (!(*size = SizeofResource(module, rsrc)))
//         return D3DXERR_INVALIDDATA;
//     if (!(hglobal = LoadResource(module, rsrc)))
//         return D3DXERR_INVALIDDATA;
//     if (!(*data = LockResource(hglobal)))
//         return D3DXERR_INVALIDDATA;
//     return S_OK;
// }
//
// HRESULT d3dx_load_resource_a(HMODULE module, const char *resource, void **data, uint32_t *size)
// {
//     HRESULT hr;
//     HRSRC rsrc;
//
//     if (FAILED((hr = d3dx_load_resource_init_a(module, resource, &rsrc))))
//         return hr;
//     return d3dx_load_resource(module, rsrc, data, size);
// }
//
// HRESULT d3dx_load_resource_w(HMODULE module, const WCHAR *resource, void **data, uint32_t *size)
// {
//     HRESULT hr;
//     HRSRC rsrc;
//
//     if ((FAILED(hr = d3dx_load_resource_init_w(module, resource, &rsrc))))
//         return hr;
//     return d3dx_load_resource(module, rsrc, data, size);
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
