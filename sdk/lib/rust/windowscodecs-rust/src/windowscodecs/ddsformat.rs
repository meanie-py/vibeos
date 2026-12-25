use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut dds_format_table: [dds_format; 58] =
    [
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'D' as i32 as BYTE as DWORD
                    | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('1' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppPBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC1_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'D' as i32 as BYTE as DWORD
                    | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('2' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppPBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC2_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'D' as i32 as BYTE as DWORD
                    | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('3' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC2_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'D' as i32 as BYTE as DWORD
                    | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('4' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppPBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC3_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'D' as i32 as BYTE as DWORD
                    | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('T' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('5' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC3_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'B' as i32 as BYTE as DWORD
                    | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('4' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('U' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC4_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'B' as i32 as BYTE as DWORD
                    | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('4' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('S' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC4_SNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'B' as i32 as BYTE as DWORD
                    | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('5' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('U' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC5_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'B' as i32 as BYTE as DWORD
                    | ('C' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('5' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('S' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC5_SNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'A' as i32 as BYTE as DWORD
                    | ('T' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('I' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('1' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC4_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'A' as i32 as BYTE as DWORD
                    | ('T' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('I' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('2' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_BC5_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'R' as i32 as BYTE as DWORD
                    | ('G' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('B' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('G' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bpp4Channels,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R8G8_B8G8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'G' as i32 as BYTE as DWORD
                    | ('R' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('G' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('B' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bpp4Channels,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_G8R8_G8B8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 'D' as i32 as BYTE as DWORD
                    | ('X' as i32 as BYTE as DWORD) << 8 as ::core::ffi::c_int
                    | ('1' as i32 as BYTE as DWORD) << 16 as ::core::ffi::c_int
                    | ('0' as i32 as BYTE as DWORD) << 24 as ::core::ffi::c_int,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 0 as UINT,
            dxgi_format: DXGI_FORMAT_UNKNOWN,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x24 as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat64bppRGBA,
            wic_format_bpp: 64 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x6e as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat64bppRGBA,
            wic_format_bpp: 64 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_SNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x6f as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppGrayHalf,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_R16_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x70 as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 0 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x71 as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat64bppRGBAHalf,
            wic_format_bpp: 64 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x72 as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppGrayFloat,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x73 as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R32G32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_FOURCC as DWORD,
                fourCC: 0x74 as DWORD,
                rgbBitCount: 0 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat128bppRGBAFloat,
            wic_format_bpp: 128 as UINT,
            dxgi_format: DXGI_FORMAT_R32G32B32A32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0xff as DWORD,
                gBitMask: 0xff00 as DWORD,
                bBitMask: 0xff0000 as DWORD,
                aBitMask: 0xff000000 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppRGBA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R8G8B8A8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0xff as DWORD,
                gBitMask: 0xff00 as DWORD,
                bBitMask: 0xff0000 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppRGB,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_UNKNOWN,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0xff0000 as DWORD,
                gBitMask: 0xff00 as DWORD,
                bBitMask: 0xff as DWORD,
                aBitMask: 0xff000000 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_B8G8R8A8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0xff0000 as DWORD,
                gBitMask: 0xff00 as DWORD,
                bBitMask: 0xff as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGR,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_B8G8R8X8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0x3ff00000 as DWORD,
                gBitMask: 0xffc00 as DWORD,
                bBitMask: 0x3ff as DWORD,
                aBitMask: 0xc0000000 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppR10G10B10A2,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R10G10B10A2_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0x3ff as DWORD,
                gBitMask: 0xffc00 as DWORD,
                bBitMask: 0x3ff00000 as DWORD,
                aBitMask: 0xc0000000 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppRGBA1010102,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R10G10B10A2_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0xffff as DWORD,
                gBitMask: 0xffff0000 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 0 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 32 as DWORD,
                rBitMask: 0xffffffff as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppGrayFloat,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 24 as DWORD,
                rBitMask: 0xff0000 as DWORD,
                gBitMask: 0xff00 as DWORD,
                bBitMask: 0xff as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat24bppBGR,
            wic_format_bpp: 24 as UINT,
            dxgi_format: DXGI_FORMAT_UNKNOWN,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 24 as DWORD,
                rBitMask: 0xff as DWORD,
                gBitMask: 0xff00 as DWORD,
                bBitMask: 0xff0000 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat24bppRGB,
            wic_format_bpp: 24 as UINT,
            dxgi_format: DXGI_FORMAT_UNKNOWN,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 16 as DWORD,
                rBitMask: 0xf800 as DWORD,
                gBitMask: 0x7e0 as DWORD,
                bBitMask: 0x1f as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppBGR565,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_B5G6R5_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 16 as DWORD,
                rBitMask: 0x7c00 as DWORD,
                gBitMask: 0x3e0 as DWORD,
                bBitMask: 0x1f as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppBGR555,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_UNKNOWN,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 16 as DWORD,
                rBitMask: 0x7c00 as DWORD,
                gBitMask: 0x3e0 as DWORD,
                bBitMask: 0x1f as DWORD,
                aBitMask: 0x8000 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppBGRA5551,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_B5G5R5A1_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_RGB as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 16 as DWORD,
                rBitMask: 0xf00 as DWORD,
                gBitMask: 0xf0 as DWORD,
                bBitMask: 0xf as DWORD,
                aBitMask: 0xf000 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 0 as UINT,
            dxgi_format: DXGI_FORMAT_B4G4R4A4_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_ALPHA as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 8 as DWORD,
                rBitMask: 0 as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0xff as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat8bppAlpha,
            wic_format_bpp: 8 as UINT,
            dxgi_format: DXGI_FORMAT_A8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_LUMINANCE as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 16 as DWORD,
                rBitMask: 0xffff as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppGray,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_R16_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_LUMINANCE as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 16 as DWORD,
                rBitMask: 0xff as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0xff00 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 0 as UINT,
            dxgi_format: DXGI_FORMAT_R8G8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: ::core::mem::size_of::<DDS_PIXELFORMAT>() as DWORD,
                flags: DDPF_LUMINANCE as DWORD,
                fourCC: 0 as DWORD,
                rgbBitCount: 8 as DWORD,
                rBitMask: 0xff as DWORD,
                gBitMask: 0 as DWORD,
                bBitMask: 0 as DWORD,
                aBitMask: 0 as DWORD,
            },
            wic_format: &raw const GUID_WICPixelFormat8bppGray,
            wic_format_bpp: 8 as UINT,
            dxgi_format: DXGI_FORMAT_R8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat8bppAlpha,
            wic_format_bpp: 8 as UINT,
            dxgi_format: DXGI_FORMAT_A8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat8bppGray,
            wic_format_bpp: 8 as UINT,
            dxgi_format: DXGI_FORMAT_R8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppGray,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_R16_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppGrayHalf,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_R16_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppBGR565,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_B5G6R5_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat16bppBGRA5551,
            wic_format_bpp: 16 as UINT,
            dxgi_format: DXGI_FORMAT_B5G5R5A1_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppGrayFloat,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppRGBA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R8G8B8A8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_B8G8R8A8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppBGR,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_B8G8R8X8_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppR10G10B10A2,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R10G10B10A2_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppRGBE,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R9G9B9E5_SHAREDEXP,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat32bppRGBA1010102XR,
            wic_format_bpp: 32 as UINT,
            dxgi_format: DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat64bppRGBA,
            wic_format_bpp: 64 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_UNORM,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat64bppRGBAHalf,
            wic_format_bpp: 64 as UINT,
            dxgi_format: DXGI_FORMAT_R16G16B16A16_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat96bppRGBFloat,
            wic_format_bpp: 96 as UINT,
            dxgi_format: DXGI_FORMAT_R32G32B32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormat128bppRGBAFloat,
            wic_format_bpp: 128 as UINT,
            dxgi_format: DXGI_FORMAT_R32G32B32A32_FLOAT,
        },
        dds_format {
            pixel_format: DDS_PIXELFORMAT {
                size: 0 as DWORD,
                flags: 0,
                fourCC: 0,
                rgbBitCount: 0,
                rBitMask: 0,
                gBitMask: 0,
                bBitMask: 0,
                aBitMask: 0,
            },
            wic_format: &raw const GUID_WICPixelFormatDontCare,
            wic_format_bpp: 0 as UINT,
            dxgi_format: DXGI_FORMAT_UNKNOWN,
        },
    ];

static mut compressed_formats: [DXGI_FORMAT; 21] = [
    DXGI_FORMAT_BC1_TYPELESS,
    DXGI_FORMAT_BC1_UNORM,
    DXGI_FORMAT_BC1_UNORM_SRGB,
    DXGI_FORMAT_BC2_TYPELESS,
    DXGI_FORMAT_BC2_UNORM,
    DXGI_FORMAT_BC2_UNORM_SRGB,
    DXGI_FORMAT_BC3_TYPELESS,
    DXGI_FORMAT_BC3_UNORM,
    DXGI_FORMAT_BC3_UNORM_SRGB,
    DXGI_FORMAT_BC4_TYPELESS,
    DXGI_FORMAT_BC4_UNORM,
    DXGI_FORMAT_BC4_SNORM,
    DXGI_FORMAT_BC5_TYPELESS,
    DXGI_FORMAT_BC5_UNORM,
    DXGI_FORMAT_BC5_SNORM,
    DXGI_FORMAT_BC6H_TYPELESS,
    DXGI_FORMAT_BC6H_UF16,
    DXGI_FORMAT_BC6H_SF16,
    DXGI_FORMAT_BC7_TYPELESS,
    DXGI_FORMAT_BC7_UNORM,
    DXGI_FORMAT_BC7_UNORM_SRGB,
];

pub const DDS_MAGIC: u32 = 0x20534444;

pub const DDPF_ALPHAPIXELS: u32 = 0x00000001;
pub const DDPF_ALPHA: u32 = 0x00000002;
pub const DDPF_FOURCC: u32 = 0x00000004;
pub const DDPF_PALETTEINDEXED8: u32 = 0x00000020;
pub const DDPF_RGB: u32 = 0x00000040;
pub const DDPF_LUMINANCE: u32 = 0x00020000;
pub const DDPF_BUMPDUDV: u32 = 0x00080000;

pub const DDSCAPS2_CUBEMAP: u32 = 0x00000200;
pub const DDSCAPS2_VOLUME: u32 = 0x00200000;

pub const DDS_DIMENSION_TEXTURE1D: u32 = 2;
pub const DDS_DIMENSION_TEXTURE2D: u32 = 3;
pub const DDS_DIMENSION_TEXTURE3D: u32 = 4;

pub const DDS_RESOURCE_MISC_TEXTURECUBE: u32 = 0x00000004;

pub const DDS_BLOCK_WIDTH: u32 = 4;
pub const DDS_BLOCK_HEIGHT: u32 = 4;

#[repr(C)]
pub struct DDS_PIXELFORMAT {
    pub size: DWORD,
    pub flags: DWORD,
    pub fourCC: DWORD,
    pub rgbBitCount: DWORD,
    pub rBitMask: DWORD,
    pub gBitMask: DWORD,
    pub bBitMask: DWORD,
    pub aBitMask: DWORD,
}
pub type PDDS_PIXELFORMAT = *mut DDS_PIXELFORMAT;

#[repr(C)]
pub struct DDS_HEADER {
    pub size: DWORD,
    pub flags: DWORD,
    pub height: DWORD,
    pub width: DWORD,
    pub pitchOrLinearSize: DWORD,
    pub depth: DWORD,
    pub mipMapCount: DWORD,
    pub reserved1: [DWORD; 11],
    pub ddspf: DDS_PIXELFORMAT,
    pub caps: DWORD,
    pub caps2: DWORD,
    pub caps3: DWORD,
    pub caps4: DWORD,
    pub reserved2: DWORD,
}
pub type PDDS_HEADER = *mut DDS_HEADER;

#[repr(C)]
pub struct DDS_HEADER_DXT10 {
    pub dxgiFormat: DWORD,
    pub resourceDimension: DWORD,
    pub miscFlag: DWORD,
    pub arraySize: DWORD,
    pub miscFlags2: DWORD,
}
pub type PDDS_HEADER_DXT10 = *mut DDS_HEADER_DXT10;

#[repr(C)]
pub struct dds_info {
    pub width: UINT,
    pub height: UINT,
    pub depth: UINT,
    pub mip_levels: UINT,
    pub array_size: UINT,
    pub frame_count: UINT,
    pub data_offset: UINT,
    pub bytes_per_block: UINT,
    pub format: DXGI_FORMAT,
    pub dimension: WICDdsDimension,
    pub alpha_mode: WICDdsAlphaMode,
    pub pixel_format: *const GUID,
    pub pixel_format_bpp: UINT,
}

#[repr(C)]
pub struct dds_frame_info {
    pub width: UINT,
    pub height: UINT,
    pub format: DXGI_FORMAT,
    pub bytes_per_block: UINT,
    pub block_width: UINT,
    pub block_height: UINT,
    pub width_in_blocks: UINT,
    pub height_in_blocks: UINT,
    pub pixel_format: *const GUID,
    pub pixel_format_bpp: UINT,
}

#[repr(C)]
pub struct DdsDecoder {
    pub IWICBitmapDecoder_iface: IWICBitmapDecoder,
    pub IWICDdsDecoder_iface: IWICDdsDecoder,
    pub IWICWineDecoder_iface: IWICWineDecoder,
    pub ref_: LONG,
    pub initialized: BOOL,
    pub stream: *mut IStream,
    pub lock: CRITICAL_SECTION,
    pub info: dds_info,
}

#[repr(C)]
pub struct DdsFrameDecode {
    pub IWICBitmapFrameDecode_iface: IWICBitmapFrameDecode,
    pub IWICDdsFrameDecode_iface: IWICDdsFrameDecode,
    pub ref_: LONG,
    pub block_data: *mut BYTE,
    pub pixel_data: *mut BYTE,
    pub lock: CRITICAL_SECTION,
    pub info: dds_frame_info,
}

#[repr(C)]
pub struct DdsEncoder {
    pub IWICBitmapEncoder_iface: IWICBitmapEncoder,
    pub IWICDdsEncoder_iface: IWICDdsEncoder,
    pub ref_: LONG,
    pub lock: CRITICAL_SECTION,
    pub stream: *mut IStream,
    pub frame_count: UINT,
    pub frame_index: UINT,
    pub uncommitted_frame: BOOL,
    pub committed: BOOL,
    pub info: dds_info,
}

#[repr(C)]
pub struct DdsFrameEncode {
    pub IWICBitmapFrameEncode_iface: IWICBitmapFrameEncode,
    pub ref_: LONG,
    pub parent: *mut DdsEncoder,
    pub initialized: BOOL,
    pub frame_created: BOOL,
    pub width: UINT,
    pub height: UINT,
    pub dpi_x: f64,
    pub dpi_y: f64,
}

#[repr(C)]
pub struct dds_format {
    pub pixel_format: DDS_PIXELFORMAT,
    pub wic_format: *const GUID,
    pub wic_format_bpp: UINT,
    pub dxgi_format: DXGI_FORMAT,
}


unsafe extern "C" fn rgb565_to_argb(color: WORD, alpha: BYTE) -> DWORD {
    return MAKE_ARGB!(
        alpha,
        ((GET_RGB565_R!(color) as ::core::ffi::c_int * 0xFF + 0x0F) / 0x1F),
        ((GET_RGB565_G!(color) as ::core::ffi::c_int * 0xFF + 0x1F) / 0x3F),
        ((GET_RGB565_B!(color) as ::core::ffi::c_int * 0xFF + 0x0F) / 0x1F),
    );
}

unsafe extern "C" fn has_extended_header(header: *mut DDS_HEADER) -> BOOL {
    return (((*header).ddspf.flags & DDPF_FOURCC) != 0
        && (*header).ddspf.fourCC == MAKEFOURCC!('D' as u8, 'X' as u8, '1' as u8, '0' as u8)) as BOOL;
}

unsafe extern "C" fn get_dimension(header: *mut DDS_HEADER, header_dxt10: *mut DDS_HEADER_DXT10) -> WICDdsDimension {
    if !header_dxt10.is_null() {
        if ((*header_dxt10).miscFlag & DDS_RESOURCE_MISC_TEXTURECUBE as DWORD) != 0 {
            return WICDdsTextureCube;
        }
        match (*header_dxt10).resourceDimension {
            d if d == DDS_DIMENSION_TEXTURE1D as DWORD => return WICDdsTexture1D,
            d if d == DDS_DIMENSION_TEXTURE2D as DWORD => return WICDdsTexture2D,
            d if d == DDS_DIMENSION_TEXTURE3D as DWORD => return WICDdsTexture3D,
            _ => return WICDdsTexture2D,
        }
    } else {
        if ((*header).caps2 & DDSCAPS2_CUBEMAP as DWORD) != 0 {
            return WICDdsTextureCube;
        } else if ((*header).caps2 & DDSCAPS2_VOLUME as DWORD) != 0 {
            return WICDdsTexture3D;
        } else {
            return WICDdsTexture2D;
        }
    }
}

unsafe extern "C" fn get_dds_format(mut pixel_format: *mut DDS_PIXELFORMAT) -> *mut dds_format {
    let mut i: UINT = 0;
    i = 0 as UINT;
    while i < ARRAY_SIZE!(dds_format_table) as UINT {
        if (*pixel_format).flags & dds_format_table[i as usize].pixel_format.flags != 0
            && (*pixel_format).fourCC == dds_format_table[i as usize].pixel_format.fourCC
            && (*pixel_format).rgbBitCount == dds_format_table[i as usize].pixel_format.rgbBitCount
            && (*pixel_format).rBitMask == dds_format_table[i as usize].pixel_format.rBitMask
            && (*pixel_format).gBitMask == dds_format_table[i as usize].pixel_format.gBitMask
            && (*pixel_format).bBitMask == dds_format_table[i as usize].pixel_format.bBitMask
            && (*pixel_format).aBitMask == dds_format_table[i as usize].pixel_format.aBitMask
        {
            return (&raw mut dds_format_table as *mut dds_format).offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return (&raw mut dds_format_table as *mut dds_format)
        .offset(ARRAY_SIZE!(dds_format_table) as isize)
        .offset(-(1 as isize));
}

unsafe extern "C" fn get_alpha_mode_from_fourcc(fourcc: DWORD) -> WICDdsAlphaMode {
    match fourcc {
        f if f == MAKEFOURCC!(b'D', b'X', b'T', b'1')
            || f == MAKEFOURCC!(b'D', b'X', b'T', b'2')
            || f == MAKEFOURCC!(b'D', b'X', b'T', b'4') =>
        {
            return WICDdsAlphaModePremultiplied;
        }
        _ => {
            return WICDdsAlphaModeUnknown;
        }
    }
}

unsafe extern "C" fn get_bytes_per_block_from_format(format: DXGI_FORMAT) -> UINT {
    /* for uncompressed format, return bytes per pixel*/
    match format {
        DXGI_FORMAT_R8_TYPELESS | DXGI_FORMAT_R8_UNORM | DXGI_FORMAT_R8_UINT | DXGI_FORMAT_R8_SNORM | DXGI_FORMAT_R8_SINT | DXGI_FORMAT_A8_UNORM => {
            return 1;
        }
        DXGI_FORMAT_R8G8_TYPELESS | DXGI_FORMAT_R8G8_UNORM | DXGI_FORMAT_R8G8_UINT | DXGI_FORMAT_R8G8_SNORM | DXGI_FORMAT_R8G8_SINT | DXGI_FORMAT_R16_TYPELESS | DXGI_FORMAT_R16_FLOAT | DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_R16_UNORM | DXGI_FORMAT_R16_UINT | DXGI_FORMAT_R16_SNORM | DXGI_FORMAT_R16_SINT | DXGI_FORMAT_B5G6R5_UNORM | DXGI_FORMAT_B5G5R5A1_UNORM | DXGI_FORMAT_B4G4R4A4_UNORM => {
            return 2;
        }
        DXGI_FORMAT_R10G10B10A2_TYPELESS | DXGI_FORMAT_R10G10B10A2_UNORM | DXGI_FORMAT_R10G10B10A2_UINT | DXGI_FORMAT_R11G11B10_FLOAT | DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_R8G8B8A8_UINT | DXGI_FORMAT_R8G8B8A8_SNORM | DXGI_FORMAT_R8G8B8A8_SINT | DXGI_FORMAT_R16G16_TYPELESS | DXGI_FORMAT_R16G16_FLOAT | DXGI_FORMAT_R16G16_UNORM | DXGI_FORMAT_R16G16_UINT | DXGI_FORMAT_R16G16_SNORM | DXGI_FORMAT_R16G16_SINT | DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_FLOAT | DXGI_FORMAT_R32_UINT | DXGI_FORMAT_R32_SINT | DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_R24_UNORM_X8_TYPELESS | DXGI_FORMAT_X24_TYPELESS_G8_UINT | DXGI_FORMAT_R9G9B9E5_SHAREDEXP | DXGI_FORMAT_R8G8_B8G8_UNORM | DXGI_FORMAT_G8R8_G8B8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8X8_UNORM | DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM | DXGI_FORMAT_B8G8R8A8_TYPELESS | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8X8_TYPELESS | DXGI_FORMAT_B8G8R8X8_UNORM_SRGB => {
            return 4;
        }
        DXGI_FORMAT_BC1_UNORM | DXGI_FORMAT_BC1_TYPELESS | DXGI_FORMAT_BC1_UNORM_SRGB | DXGI_FORMAT_BC4_TYPELESS | DXGI_FORMAT_BC4_UNORM | DXGI_FORMAT_BC4_SNORM | DXGI_FORMAT_R16G16B16A16_TYPELESS | DXGI_FORMAT_R16G16B16A16_FLOAT | DXGI_FORMAT_R16G16B16A16_UNORM | DXGI_FORMAT_R16G16B16A16_UINT | DXGI_FORMAT_R16G16B16A16_SNORM | DXGI_FORMAT_R16G16B16A16_SINT | DXGI_FORMAT_R32G32_TYPELESS | DXGI_FORMAT_R32G32_FLOAT | DXGI_FORMAT_R32G32_UINT | DXGI_FORMAT_R32G32_SINT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT | DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS | DXGI_FORMAT_X32_TYPELESS_G8X24_UINT => {
            return 8;
        }
        DXGI_FORMAT_R32G32B32_TYPELESS | DXGI_FORMAT_R32G32B32_FLOAT | DXGI_FORMAT_R32G32B32_UINT | DXGI_FORMAT_R32G32B32_SINT => {
            return 12;
        }
        DXGI_FORMAT_BC2_UNORM | DXGI_FORMAT_BC2_TYPELESS | DXGI_FORMAT_BC2_UNORM_SRGB | DXGI_FORMAT_BC3_UNORM | DXGI_FORMAT_BC3_TYPELESS | DXGI_FORMAT_BC3_UNORM_SRGB | DXGI_FORMAT_BC5_TYPELESS | DXGI_FORMAT_BC5_UNORM | DXGI_FORMAT_BC5_SNORM | DXGI_FORMAT_BC6H_TYPELESS | DXGI_FORMAT_BC6H_UF16 | DXGI_FORMAT_BC6H_SF16 | DXGI_FORMAT_BC7_TYPELESS | DXGI_FORMAT_BC7_UNORM | DXGI_FORMAT_BC7_UNORM_SRGB | DXGI_FORMAT_R32G32B32A32_TYPELESS | DXGI_FORMAT_R32G32B32A32_FLOAT | DXGI_FORMAT_R32G32B32A32_UINT | DXGI_FORMAT_R32G32B32A32_SINT => {
            return 16;
        }
        _ => {
            WARN!("DXGI format 0x%x is not supported in DDS decoder\n", format);
            return 0;
        }
    }
}

unsafe extern "C" fn get_frame_count(
    mut depth: UINT,
    mut mip_levels: UINT,
    mut array_size: UINT,
    mut dimension: WICDdsDimension,
) -> UINT {
    let mut frame_count: UINT = 0;
    let mut i: UINT = 0;
    if depth == 1 {
        frame_count = mip_levels;
    } else {
        frame_count = 0;
        i = 0;
        while i < mip_levels {
            frame_count = frame_count.wrapping_add(depth);
            if depth > 1 {
                depth = depth.wrapping_div(2);
            }
            i = i.wrapping_add(1);
        }
    }
    frame_count = frame_count.wrapping_mul(array_size);
    if dimension as ::core::ffi::c_uint
        == WICDdsTextureCube as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        frame_count = frame_count.wrapping_mul(6);
    }
    return frame_count;
}

unsafe extern "C" fn get_frame_dds_index(index: UINT, info: *mut dds_info, array_index: *mut UINT, mip_level: *mut UINT, slice_index: *mut UINT) {
    let mut frame_per_texture: UINT;
    let mut depth: UINT;

    if (*info).dimension == WICDdsTextureCube {
        frame_per_texture = (*info).mip_levels;
    } else {
        frame_per_texture = (*info).frame_count / (*info).array_size;
    }

    *array_index = index / frame_per_texture;
    *slice_index = index % frame_per_texture;
    depth = (*info).depth;
    *mip_level = 0;
    while *slice_index >= depth {
        *slice_index -= depth;
        *mip_level += 1;
        if depth > 1 {
            depth /= 2;
        }
    }
}

unsafe extern "C" fn dxgi_format_to_wic_format(mut dxgi_format: DXGI_FORMAT) -> *const GUID {
    let mut i: UINT;
    i = 0;
    while (i as usize) < ARRAY_SIZE!(dds_format_table) as usize {
        if dds_format_table[i as usize].pixel_format.size == 0
            && dds_format_table[i as usize].dxgi_format == dxgi_format
        {
            return dds_format_table[i as usize].wic_format;
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::addr_of!(GUID_WICPixelFormatUndefined);
}

unsafe extern "C" fn is_compressed(format: DXGI_FORMAT) -> BOOL {
    let mut i: UINT;
    i = 0;
    while (i as usize) < ARRAY_SIZE!(compressed_formats) as usize {
        if format == compressed_formats[i as usize] {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn get_dds_info(
    mut info: *mut dds_info,
    mut header: *mut DDS_HEADER,
    mut header_dxt10: *mut DDS_HEADER_DXT10,
) {
    let mut format_info: *mut dds_format = ::core::ptr::null_mut::<dds_format>();
    (*info).width = (*header).width as UINT;
    (*info).height = (*header).height as UINT;
    (*info).depth = 1 as UINT;
    (*info).mip_levels = 1 as UINT;
    (*info).array_size = 1 as UINT;
    if (*header).depth != 0 {
        (*info).depth = (*header).depth as UINT;
    }
    if (*header).mipMapCount != 0 {
        (*info).mip_levels = (*header).mipMapCount as UINT;
    }
    if has_extended_header(header) != 0 {
        if (*header_dxt10).arraySize != 0 {
            (*info).array_size = (*header_dxt10).arraySize as UINT;
        }
        (*info).format = (*header_dxt10).dxgiFormat as DXGI_FORMAT;
        (*info).dimension = get_dimension(::core::ptr::null_mut::<DDS_HEADER>(), header_dxt10);
        (*info).alpha_mode = ((*header_dxt10).miscFlags2 & 0x00000008 as DWORD) as WICDdsAlphaMode;
        (*info).data_offset = (::core::mem::size_of::<DWORD>() as usize)
            .wrapping_add(::core::mem::size_of::<DDS_HEADER>() as usize)
            .wrapping_add(::core::mem::size_of::<DDS_HEADER_DXT10>() as usize)
            as UINT;
        if is_compressed((*info).format) != 0 {
            (*info).pixel_format = if (*info).alpha_mode as ::core::ffi::c_uint
                == WICDdsAlphaModePremultiplied as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                core::ptr::addr_of!(GUID_WICPixelFormat32bppPBGRA)
            } else {
                core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA)
            };
            (*info).pixel_format_bpp = 32 as UINT;
        } else {
            (*info).pixel_format = dxgi_format_to_wic_format((*info).format);
            (*info).pixel_format_bpp =
                get_bytes_per_block_from_format((*info).format).wrapping_mul(8 as UINT);
        }
    } else {
        format_info = get_dds_format(&raw mut (*header).ddspf);
        (*info).format = (*format_info).dxgi_format;
        (*info).dimension = get_dimension(header, ::core::ptr::null_mut::<DDS_HEADER_DXT10>());
        (*info).alpha_mode = get_alpha_mode_from_fourcc((*header).ddspf.fourCC);
        (*info).data_offset = (::core::mem::size_of::<DWORD>() as usize)
            .wrapping_add(::core::mem::size_of::<DDS_HEADER>() as usize)
            as UINT;
        (*info).pixel_format = (*format_info).wic_format;
        (*info).pixel_format_bpp = (*format_info).wic_format_bpp;
    }
    if (*header).ddspf.flags
        & (DDPF_RGB | DDPF_ALPHA | DDPF_LUMINANCE) as DWORD
        != 0
    {
        (*info).bytes_per_block =
            (*header).ddspf.rgbBitCount.wrapping_div(8 as DWORD) as UINT;
    } else {
        (*info).bytes_per_block = get_bytes_per_block_from_format((*info).format);
    }
    (*info).frame_count = get_frame_count(
        (*info).depth,
        (*info).mip_levels,
        (*info).array_size,
        (*info).dimension,
    );
}

unsafe extern "C" fn decode_block(
    block_data: *const BYTE,
    block_count: UINT,
    format: DXGI_FORMAT,
    width: UINT,
    height: UINT,
    buffer: *mut DWORD,
) {
    let mut block: *const BYTE = ::core::ptr::null::<BYTE>();
    let mut color_indices: *const BYTE = ::core::ptr::null::<BYTE>();
    let mut alpha_indices: *const BYTE = ::core::ptr::null::<BYTE>();
    let mut alpha_table: *const BYTE = ::core::ptr::null::<BYTE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut block_x: ::core::ffi::c_int = 0;
    let mut block_y: ::core::ffi::c_int = 0;
    let mut color_index: ::core::ffi::c_int = 0;
    let mut alpha_index: ::core::ffi::c_int = 0;
    let mut block_size: ::core::ffi::c_int = 0;
    let mut color_offset: ::core::ffi::c_int = 0;
    let mut color_indices_offset: ::core::ffi::c_int = 0;
    let mut color: [WORD; 4] = [0; 4];
    let mut color_value: WORD = 0 as WORD;
    let mut alpha: [BYTE; 8] = [0; 8];
    let mut alpha_value: BYTE = 0 as BYTE;

    if (format as ::core::ffi::c_uint) == (DXGI_FORMAT_BC1_UNORM as ::core::ffi::c_uint) {
        block_size = 8 as ::core::ffi::c_int;
        color_offset = 0 as ::core::ffi::c_int;
        color_indices_offset = 4 as ::core::ffi::c_int;
    } else {
        block_size = 16 as ::core::ffi::c_int;
        color_offset = 8 as ::core::ffi::c_int;
        color_indices_offset = 12 as ::core::ffi::c_int;
    }
    block_x = 0 as ::core::ffi::c_int;
    block_y = 0 as ::core::ffi::c_int;

    i = 0 as ::core::ffi::c_int;
    while (i as UINT) < block_count {
        block = block_data.offset((i * block_size) as isize);

        color[0 as usize] =
            *(block.offset(color_offset as isize) as *const WORD);
        color[1 as usize] = *(block
            .offset(color_offset as isize)
            .offset(2 as isize) as *const WORD);
        color[2 as usize] = MAKE_RGB565!(
            ((GET_RGB565_R!(color[0 as usize]) as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int
                + GET_RGB565_R!(color[1 as usize]) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int)
                / 3 as ::core::ffi::c_int) as BYTE,
            ((GET_RGB565_G!(color[0 as usize]) as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int
                + GET_RGB565_G!(color[1 as usize]) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int)
                / 3 as ::core::ffi::c_int) as BYTE,
            ((GET_RGB565_B!(color[0 as usize]) as ::core::ffi::c_int
                * 2 as ::core::ffi::c_int
                + GET_RGB565_B!(color[1 as usize]) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int)
                / 3 as ::core::ffi::c_int) as BYTE,
        ) as WORD;
        color[3 as usize] = MAKE_RGB565!(
            ((GET_RGB565_R!(color[0 as usize]) as ::core::ffi::c_int
                + GET_RGB565_R!(color[1 as usize]) as ::core::ffi::c_int
                    * 2 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int)
                / 3 as ::core::ffi::c_int) as BYTE,
            ((GET_RGB565_G!(color[0 as usize]) as ::core::ffi::c_int
                + GET_RGB565_G!(color[1 as usize]) as ::core::ffi::c_int
                    * 2 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int)
                / 3 as ::core::ffi::c_int) as BYTE,
            ((GET_RGB565_B!(color[0 as usize]) as ::core::ffi::c_int
                + GET_RGB565_B!(color[1 as usize]) as ::core::ffi::c_int
                    * 2 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int)
                / 3 as ::core::ffi::c_int) as BYTE,
        ) as WORD;

        match format as ::core::ffi::c_uint {
            DXGI_FORMAT_BC1_UNORM => {
                if color[0 as usize] <= color[1 as usize] {
                    color[2 as usize] = MAKE_RGB565!(
                        ((GET_RGB565_R!(color[0 as usize]) as ::core::ffi::c_int
                            + GET_RGB565_R!(color[1 as usize]) as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int)
                            / 2 as ::core::ffi::c_int) as BYTE,
                        ((GET_RGB565_G!(color[0 as usize]) as ::core::ffi::c_int
                            + GET_RGB565_G!(color[1 as usize]) as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int)
                            / 2 as ::core::ffi::c_int) as BYTE,
                        ((GET_RGB565_B!(color[0 as usize]) as ::core::ffi::c_int
                            + GET_RGB565_B!(color[1 as usize]) as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int)
                            / 2 as ::core::ffi::c_int) as BYTE,
                    ) as WORD;
                    color[3 as usize] = 0 as WORD;
                }
            }
            DXGI_FORMAT_BC2_UNORM => {
                alpha_table = block;
            }
            DXGI_FORMAT_BC3_UNORM => {
                alpha[0 as usize] = *block;
                alpha[1 as usize] =
                    *block.offset(1 as isize);
                if alpha[0 as usize] > alpha[1 as usize] {
                    j = 2 as ::core::ffi::c_int;
                    while j < (8 as ::core::ffi::c_int) {
                        alpha[j as usize] = ((alpha[0 as usize] as ::core::ffi::c_int
                            * (8 as ::core::ffi::c_int - j)
                            + alpha[1 as usize] as ::core::ffi::c_int
                                * (j - 1 as ::core::ffi::c_int)
                            + 3 as ::core::ffi::c_int)
                            / 7 as ::core::ffi::c_int) as BYTE;
                        j += 1;
                    }
                } else {
                    j = 2 as ::core::ffi::c_int;
                    while j < (6 as ::core::ffi::c_int) {
                        alpha[j as usize] = ((alpha[0 as usize] as ::core::ffi::c_int
                            * (6 as ::core::ffi::c_int - j)
                            + alpha[1 as usize] as ::core::ffi::c_int
                                * (j - 1 as ::core::ffi::c_int)
                            + 2 as ::core::ffi::c_int)
                            / 5 as ::core::ffi::c_int) as BYTE;
                        j += 1;
                    }
                    alpha[6 as usize] = 0 as BYTE;
                    alpha[7 as usize] = 0xFF as BYTE;
                }
                alpha_indices = block.offset(2 as isize);
            }
            _ => {}
        }

        color_indices = block.offset(color_indices_offset as isize);
        j = 0 as ::core::ffi::c_int;
        while j < (16 as ::core::ffi::c_int) {
            x = block_x + j % (4 as ::core::ffi::c_int);
            y = block_y + j / (4 as ::core::ffi::c_int);
            if !(((x as UINT) >= width) || ((y as UINT) >= height)) {
                color_index = (((*color_indices
                    .offset((j / (4 as ::core::ffi::c_int)) as isize))
                    as ::core::ffi::c_int)
                    >> ((j % (4 as ::core::ffi::c_int))
                        * (2 as ::core::ffi::c_int)))
                    & (0x3 as ::core::ffi::c_int);
                color_value = color[color_index as usize];

                match format as ::core::ffi::c_uint {
                    DXGI_FORMAT_BC1_UNORM => {
                        if (color[0 as usize] <= color[1 as usize])
                            && color_value == 0
                        {
                            color_value = 0 as WORD;
                            alpha_value = 0 as BYTE;
                        } else {
                            alpha_value = 0xFF as BYTE;
                        }
                    }
                    DXGI_FORMAT_BC2_UNORM => {
                        alpha_value = ((((*alpha_table
                            .offset((j / (2 as ::core::ffi::c_int)) as isize))
                            as ::core::ffi::c_int)
                            >> ((j % (2 as ::core::ffi::c_int))
                                * (4 as ::core::ffi::c_int)))
                            & (0xF as ::core::ffi::c_int))
                            as BYTE;
                        alpha_value = ((alpha_value as ::core::ffi::c_int
                            * (0xFF as ::core::ffi::c_int)
                            + (0x7 as ::core::ffi::c_int))
                            / (0xF as ::core::ffi::c_int))
                            as BYTE;
                    }
                    DXGI_FORMAT_BC3_UNORM => {
                        alpha_index = (((*(alpha_indices.offset(
                            ((j / (8 as ::core::ffi::c_int))
                                * (3 as ::core::ffi::c_int))
                                as isize,
                        ) as *const DWORD))
                            >> (((j % (8 as ::core::ffi::c_int))
                                * (3 as ::core::ffi::c_int))
                                as DWORD))
                            & (0x7 as DWORD))
                            as ::core::ffi::c_int;
                        alpha_value = alpha[alpha_index as usize];
                    }
                    _ => {}
                }

                *buffer.offset(
                    ((x as UINT).wrapping_add((y as UINT).wrapping_mul(width))) as isize,
                ) = rgb565_to_argb(color_value, alpha_value);
            }
            j += 1;
        }

        block_x += DDS_BLOCK_WIDTH as ::core::ffi::c_int;
        if (block_x as UINT) >= width {
            block_x = 0 as ::core::ffi::c_int;
            block_y += DDS_BLOCK_HEIGHT as ::core::ffi::c_int;
        }
        i += 1;
    }
}

unsafe extern "C" fn impl_from_IWICBitmapDecoder(
    mut iface: *mut IWICBitmapDecoder,
) -> *mut DdsDecoder {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(DdsDecoder, IWICBitmapDecoder_iface),
    ) as *mut DdsDecoder;
}

unsafe extern "C" fn impl_from_IWICDdsDecoder(iface: *mut IWICDdsDecoder) -> *mut DdsDecoder {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(DdsDecoder, IWICDdsDecoder_iface)) as *mut DdsDecoder;
}

unsafe extern "C" fn impl_from_IWICWineDecoder(iface: *mut IWICWineDecoder) -> *mut DdsDecoder {
    return (iface as *mut u8).sub(core::mem::offset_of!(DdsDecoder, IWICWineDecoder_iface)) as *mut DdsDecoder;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameDecode(
    iface: *mut IWICBitmapFrameDecode,
) -> *mut DdsFrameDecode {
    return (iface as *mut u8)
        .wrapping_sub(core::mem::offset_of!(DdsFrameDecode, IWICBitmapFrameDecode_iface))
        as *mut DdsFrameDecode;
}

unsafe extern "C" fn impl_from_IWICDdsFrameDecode(
    mut iface: *mut IWICDdsFrameDecode,
) -> *mut DdsFrameDecode {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(DdsFrameDecode, IWICDdsFrameDecode_iface),
    ) as *mut DdsFrameDecode;
}

unsafe extern "C" fn impl_from_IWICBitmapEncoder(iface: *mut IWICBitmapEncoder) -> *mut DdsEncoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(DdsEncoder, IWICBitmapEncoder_iface)) as *mut DdsEncoder;
}

unsafe extern "C" fn impl_from_IWICDdsEncoder(iface: *mut IWICDdsEncoder) -> *mut DdsEncoder {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(DdsEncoder, IWICDdsEncoder_iface)) as *mut DdsEncoder;
}

unsafe extern "C" fn impl_from_IWICBitmapFrameEncode(
    iface: *mut IWICBitmapFrameEncode,
) -> *mut DdsFrameEncode {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(DdsFrameEncode, IWICBitmapFrameEncode_iface),
    ) as *mut DdsFrameEncode;
}

unsafe extern "system" fn DdsFrameDecode_QueryInterface(iface: *mut IWICBitmapFrameDecode, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if ((IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid)) != 0)
        || ((IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid)) != 0)
        || ((IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameDecode), iid)) != 0)
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(core::ptr::addr_of!(IID_IWICDdsFrameDecode), iid) {
        *ppv = core::ptr::addr_of_mut!((*This).IWICDdsFrameDecode_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn DdsFrameDecode_AddRef(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let This: *mut DdsFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    return ref_0;
}
unsafe extern "system" fn DdsFrameDecode_Release(iface: *mut IWICBitmapFrameDecode) -> ULONG {
    let mut This: *mut DdsFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        if (*This).pixel_data != (*This).block_data {
            free((*This).pixel_data as *mut core::ffi::c_void);
        }
        free((*This).block_data as *mut core::ffi::c_void);
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn DdsFrameDecode_GetSize(iface: *mut IWICBitmapFrameDecode, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    if puiWidth.is_null() || puiHeight.is_null() { return E_INVALIDARG; }

    *puiWidth = (*This).info.width;
    *puiHeight = (*This).info.height;

    return S_OK;
}

unsafe extern "system" fn DdsFrameDecode_GetPixelFormat(
    iface: *mut IWICBitmapFrameDecode,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICBitmapFrameDecode(iface);

    if pPixelFormat.is_null() {
        return E_INVALIDARG;
    }

    *pPixelFormat = *(*This).info.pixel_format;

    return S_OK;
}
unsafe extern "system" fn DdsFrameDecode_GetResolution(
    iface: *mut IWICBitmapFrameDecode,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub.\n", iface, pDpiX, pDpiY);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameDecode_CopyPalette(
    iface: *mut IWICBitmapFrameDecode,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    // FIXME("(%p,%p): stub.\n", iface, pIPalette);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameDecode_CopyPixels(iface: *mut IWICBitmapFrameDecode, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICBitmapFrameDecode(iface);
    let mut bpp: UINT;
    let mut frame_stride: UINT;
    let mut frame_size: UINT;
    let mut x: INT;
    let mut y: INT;
    let mut width: INT;
    let mut height: INT;
    let mut hr: HRESULT;

    if pbBuffer.is_null() {
        return E_INVALIDARG;
    }

    bpp = (*This).info.pixel_format_bpp;
    if bpp == 0 {
        return WINCODEC_ERR_UNSUPPORTEDPIXELFORMAT;
    }

    frame_stride = (*This).info.width.wrapping_mul(bpp) / 8;
    frame_size = frame_stride.wrapping_mul((*This).info.height);
    if prc.is_null() {
        if cbStride < frame_stride {
            return E_INVALIDARG;
        }
        if cbBufferSize < frame_size {
            return WINCODEC_ERR_INSUFFICIENTBUFFER;
        }
    } else {
        x = (*prc).X;
        y = (*prc).Y;
        width = (*prc).Width;
        height = (*prc).Height;
        if x < 0
            || y < 0
            || width <= 0
            || height <= 0
            || (x + width) as UINT > (*This).info.width
            || (y + height) as UINT > (*This).info.height
        {
            return E_INVALIDARG;
        }
        if cbStride < (width as UINT).wrapping_mul(bpp) / 8 {
            return E_INVALIDARG;
        }
        if cbBufferSize < cbStride.wrapping_mul(height as UINT) {
            return WINCODEC_ERR_INSUFFICIENTBUFFER;
        }
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if (*This).pixel_data.is_null() {
            if is_compressed((*This).info.format) != 0 {
                (*This).pixel_data = malloc(frame_size as size_t) as *mut BYTE;
                if (*This).pixel_data.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'end;
                }
                decode_block(
                    (*This).block_data,
                    (*This).info.width_in_blocks.wrapping_mul((*This).info.height_in_blocks),
                    (*This).info.format,
                    (*This).info.width,
                    (*This).info.height,
                    (*This).pixel_data as *mut DWORD,
                );
            } else {
                (*This).pixel_data = (*This).block_data;
            }
        }

        hr = copy_pixels(
            bpp,
            (*This).pixel_data,
            (*This).info.width,
            (*This).info.height,
            frame_stride as INT,
            prc,
            cbStride,
            cbBufferSize,
            pbBuffer,
        );
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn DdsFrameDecode_GetMetadataQueryReader(
    iface: *mut IWICBitmapFrameDecode,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    // FIXME("(%p,%p): stub.\n", iface, ppIMetadataQueryReader);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameDecode_GetColorContexts(
    iface: *mut IWICBitmapFrameDecode,
    cCount: UINT,
    ppIColorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // FIXME("(%p,%u,%p,%p): stub.\n", iface, cCount, ppIColorContexts, pcActualCount);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameDecode_GetThumbnail(
    iface: *mut IWICBitmapFrameDecode,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // FIXME("(%p,%p): stub.\n", iface, ppIThumbnail);
    E_NOTIMPL
}

unsafe extern "system" fn DdsFrameDecode_Dds_QueryInterface(
    iface: *mut IWICDdsFrameDecode,
    iid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICDdsFrameDecode(iface);
    return DdsFrameDecode_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface), iid, ppv);
}
unsafe extern "system" fn DdsFrameDecode_Dds_AddRef(iface: *mut IWICDdsFrameDecode) -> ULONG {
    let mut This: *mut DdsFrameDecode = impl_from_IWICDdsFrameDecode(iface);
    return DdsFrameDecode_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface));
}

unsafe extern "system" fn DdsFrameDecode_Dds_Release(iface: *mut IWICDdsFrameDecode) -> ULONG {
    let This: *mut DdsFrameDecode = impl_from_IWICDdsFrameDecode(iface);
    return DdsFrameDecode_Release(core::ptr::addr_of_mut!((*This).IWICBitmapFrameDecode_iface));
}

unsafe extern "system" fn DdsFrameDecode_Dds_GetSizeInBlocks(iface: *mut IWICDdsFrameDecode, widthInBlocks: *mut UINT, heightInBlocks: *mut UINT) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICDdsFrameDecode(iface);

    if widthInBlocks.is_null() || heightInBlocks.is_null() {
        return E_INVALIDARG;
    }

    *widthInBlocks = (*This).info.width_in_blocks;
    *heightInBlocks = (*This).info.height_in_blocks;

    return S_OK;
}

unsafe extern "system" fn DdsFrameDecode_Dds_GetFormatInfo(
    iface: *mut IWICDdsFrameDecode,
    formatInfo: *mut WICDdsFormatInfo,
) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICDdsFrameDecode(iface);

    if formatInfo.is_null() {
        return E_INVALIDARG;
    }

    (*formatInfo).DxgiFormat = (*This).info.format;
    (*formatInfo).BytesPerBlock = (*This).info.bytes_per_block;
    (*formatInfo).BlockWidth = (*This).info.block_width;
    (*formatInfo).BlockHeight = (*This).info.block_height;

    WINE_TRACE!("(%p,%p) -> (0x%x,%d,%d,%d)\n", iface, formatInfo, (*formatInfo).DxgiFormat as core::ffi::c_uint, (*formatInfo).BytesPerBlock, (*formatInfo).BlockWidth, (*formatInfo).BlockHeight);

    return S_OK;
}

unsafe extern "system" fn DdsFrameDecode_Dds_CopyBlocks(
    iface: *mut IWICDdsFrameDecode,
    boundsInBlocks: *const WICRect,
    stride: UINT,
    bufferSize: UINT,
    buffer: *mut BYTE,
) -> HRESULT {
    let This: *mut DdsFrameDecode = impl_from_IWICDdsFrameDecode(iface);
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    let mut bytes_per_block: UINT = 0;
    let mut frame_stride: UINT = 0;
    let mut frame_size: UINT = 0;
    WINE_TRACE!("(%p,%p,%u,%u,%p)\n", iface, boundsInBlocks, stride, bufferSize, buffer);
    if buffer.is_null() {
        return E_INVALIDARG;
    }
    bytes_per_block = (*This).info.bytes_per_block;
    frame_stride = (*This).info.width_in_blocks.wrapping_mul(bytes_per_block);
    frame_size = frame_stride.wrapping_mul((*This).info.height_in_blocks);
    if boundsInBlocks.is_null() {
        if stride < frame_stride {
            return E_INVALIDARG;
        }
        if bufferSize < frame_size {
            return E_INVALIDARG;
        }
    } else {
        x = (*boundsInBlocks).X as ::core::ffi::c_int;
        y = (*boundsInBlocks).Y as ::core::ffi::c_int;
        width = (*boundsInBlocks).Width as ::core::ffi::c_int;
        height = (*boundsInBlocks).Height as ::core::ffi::c_int;
        if x < 0
            || y < 0
            || width <= 0
            || height <= 0
            || (x + width) as UINT > (*This).info.width_in_blocks
            || (y + height) as UINT > (*This).info.height_in_blocks
        {
            return E_INVALIDARG;
        }
        if stride < (width as UINT).wrapping_mul(bytes_per_block) {
            return E_INVALIDARG;
        }
        if bufferSize < stride.wrapping_mul(height as UINT) {
            return E_INVALIDARG;
        }
    }
    return copy_pixels(
        (*This).info.bytes_per_block.wrapping_mul(8),
        (*This).block_data,
        (*This).info.width_in_blocks,
        (*This).info.height_in_blocks,
        frame_stride as INT,
        boundsInBlocks,
        stride,
        bufferSize,
        buffer,
    );
}

unsafe extern "C" fn DdsFrameDecode_CreateInstance(frame_decode: *mut *mut DdsFrameDecode) -> HRESULT {
    let mut result: *mut DdsFrameDecode = core::ptr::null_mut();

    result = malloc(core::mem::size_of::<DdsFrameDecode>() as usize) as *mut DdsFrameDecode;
    if result.is_null() {
        return E_OUTOFMEMORY;
    }

    (*result).IWICBitmapFrameDecode_iface.lpVtbl = core::ptr::addr_of!(DdsFrameDecode_Vtbl);
    (*result).IWICDdsFrameDecode_iface.lpVtbl = core::ptr::addr_of!(DdsFrameDecode_Dds_Vtbl);
    (*result).ref_ = 1 as LONG;

    InitializeCriticalSection(core::ptr::addr_of_mut!((*result).lock));
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    InitializeCriticalSectionEx(
        core::ptr::addr_of_mut!((*result).lock),
        0,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO,
    );

    (*(*result).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": DdsFrameDecode.lock\0").as_ptr() as DWORD_PTR;

    *frame_decode = result;
    return S_OK;
}

unsafe extern "system" fn DdsDecoder_QueryInterface(iface: *mut IWICBitmapDecoder, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut DdsDecoder = impl_from_IWICBitmapDecoder(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapDecoder), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IWICDdsDecoder), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IWICDdsDecoder_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IWICWineDecoder), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IWICWineDecoder_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn DdsDecoder_AddRef(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut DdsDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    TRACE!("(%p) refcount=%lu\n", iface, ref_);

    return ref_;
}

unsafe extern "system" fn DdsDecoder_Release(iface: *mut IWICBitmapDecoder) -> ULONG {
    let This: *mut DdsDecoder = impl_from_IWICBitmapDecoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}
unsafe extern "system" fn DdsDecoder_QueryCapability(
    iface: *mut IWICBitmapDecoder,
    stream: *mut IStream,
    capability: *mut DWORD,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub.\n", iface, stream, capability);
    E_NOTIMPL
}

unsafe extern "system" fn DdsDecoder_Initialize(iface: *mut IWICBitmapDecoder, pIStream: *mut IStream, cacheOptions: WICDecodeOptions) -> HRESULT {
    let mut This: *mut DdsDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    hr = IWICWineDecoder_Initialize(core::ptr::addr_of_mut!((*This).IWICWineDecoder_iface), pIStream, cacheOptions);
    'end: {
        if hr < 0 {
            break 'end;
        }

        if (*This).info.dimension == WICDdsTextureCube
            || ((*This).info.format != DXGI_FORMAT_BC1_UNORM
                && (*This).info.format != DXGI_FORMAT_BC2_UNORM
                && (*This).info.format != DXGI_FORMAT_BC3_UNORM)
        {
            IStream_Release(pIStream);
            (*This).stream = core::ptr::null_mut::<IStream>();
            (*This).initialized = (FALSE as i32);
            hr = WINCODEC_ERR_BADHEADER;
        }
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}

unsafe extern "system" fn DdsDecoder_GetContainerFormat(iface: *mut IWICBitmapDecoder, pguidContainerFormat: *mut GUID) -> HRESULT {
    let _ = iface;
    memcpy(pguidContainerFormat as *mut core::ffi::c_void, &raw const GUID_ContainerFormatDds as *const core::ffi::c_void, core::mem::size_of::<GUID>());

    return S_OK;
}

unsafe extern "system" fn DdsDecoder_GetDecoderInfo(
    iface: *mut IWICBitmapDecoder,
    ppIDecoderInfo: *mut *mut IWICBitmapDecoderInfo,
) -> HRESULT {
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_TRACE as i32) != 0 {
        TRACE!("(%p,%p)\n", iface, ppIDecoderInfo);
    }
    return get_decoder_info(core::ptr::addr_of!(CLSID_WICDdsDecoder), ppIDecoderInfo);
}
unsafe extern "system" fn DdsDecoder_CopyPalette(
    iface: *mut IWICBitmapDecoder,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIPalette);
    WINCODEC_ERR_PALETTEUNAVAILABLE
}

unsafe extern "system" fn DdsDecoder_GetMetadataQueryReader(
    iface: *mut IWICBitmapDecoder,
    ppIMetadataQueryReader: *mut *mut IWICMetadataQueryReader,
) -> HRESULT {
    if ppIMetadataQueryReader.is_null() { return E_INVALIDARG; }

    return E_NOTIMPL;
}
unsafe extern "system" fn DdsDecoder_GetPreview(
    iface: *mut IWICBitmapDecoder,
    ppIBitmapSource: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIBitmapSource);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn DdsDecoder_GetColorContexts(
    iface: *mut IWICBitmapDecoder,
    cCount: UINT,
    ppDdslorContexts: *mut *mut IWICColorContext,
    pcActualCount: *mut UINT,
) -> HRESULT {
    // TRACE("(%p,%u,%p,%p)\n", iface, cCount, ppDdslorContexts, pcActualCount);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn DdsDecoder_GetThumbnail(
    iface: *mut IWICBitmapDecoder,
    ppIThumbnail: *mut *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, ppIThumbnail);
    WINCODEC_ERR_CODECNOTHUMBNAIL
}

unsafe extern "system" fn DdsDecoder_GetFrameCount(
    iface: *mut IWICBitmapDecoder,
    pCount: *mut UINT,
) -> HRESULT {
    let This: *mut DdsDecoder = impl_from_IWICBitmapDecoder(iface);

    if pCount.is_null() {
        return E_INVALIDARG;
    }
    if (*This).initialized == 0 {
        return WINCODEC_ERR_WRONGSTATE;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    *pCount = (*This).info.frame_count;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    WINE_TRACE!("(%p) -> %d\n", iface, *pCount);

    return S_OK;
}

unsafe extern "system" fn DdsDecoder_GetFrame(iface: *mut IWICBitmapDecoder, index: UINT, ppIBitmapFrame: *mut *mut IWICBitmapFrameDecode) -> HRESULT {
    let mut This: *mut DdsDecoder = impl_from_IWICBitmapDecoder(iface);
    let mut array_index: UINT = 0;
    let mut mip_level: UINT = 0;
    let mut slice_index: UINT = 0;
    WINE_TRACE!("(%p,%u,%p)\n", iface, index, ppIBitmapFrame);
    if ppIBitmapFrame.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if (*This).initialized == 0 {
        LeaveCriticalSection(&raw mut (*This).lock);
        return WINCODEC_ERR_WRONGSTATE;
    }
    get_frame_dds_index(
        index,
        &raw mut (*This).info,
        &raw mut array_index,
        &raw mut mip_level,
        &raw mut slice_index,
    );
    LeaveCriticalSection(&raw mut (*This).lock);
    return DdsDecoder_Dds_GetFrame(
        &raw mut (*This).IWICDdsDecoder_iface,
        array_index,
        mip_level,
        slice_index,
        ppIBitmapFrame,
    );
}

unsafe extern "system" fn DdsDecoder_Dds_QueryInterface(iface: *mut IWICDdsDecoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut DdsDecoder = impl_from_IWICDdsDecoder(iface);
    return DdsDecoder_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface), iid, ppv);
}
unsafe extern "system" fn DdsDecoder_Dds_AddRef(iface: *mut IWICDdsDecoder) -> ULONG {
    let mut This: *mut DdsDecoder = impl_from_IWICDdsDecoder(iface);
    return DdsDecoder_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}
unsafe extern "system" fn DdsDecoder_Dds_Release(iface: *mut IWICDdsDecoder) -> ULONG {
    let mut This: *mut DdsDecoder = impl_from_IWICDdsDecoder(iface);
    return DdsDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}

unsafe extern "system" fn DdsDecoder_Dds_GetParameters(
    iface: *mut IWICDdsDecoder,
    parameters: *mut WICDdsParameters,
) -> HRESULT {
    let This: *mut DdsDecoder = impl_from_IWICDdsDecoder(iface);
    let mut hr: HRESULT = 0;

    if parameters.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut (*This).lock);

    if (*This).initialized == 0 {
        hr = WINCODEC_ERR_WRONGSTATE;
    } else {
        (*parameters).Width = (*This).info.width;
        (*parameters).Height = (*This).info.height;
        (*parameters).Depth = (*This).info.depth;
        (*parameters).MipLevels = (*This).info.mip_levels;
        (*parameters).ArraySize = (*This).info.array_size;
        (*parameters).DxgiFormat = (*This).info.format;
        (*parameters).Dimension = (*This).info.dimension;
        (*parameters).AlphaMode = (*This).info.alpha_mode;

        WINE_TRACE!("(%p) -> (%dx%d depth=%d mipLevels=%d arraySize=%d dxgiFormat=0x%x dimension=0x%x alphaMode=0x%x)\n", iface, (*parameters).Width, (*parameters).Height, (*parameters).Depth, (*parameters).MipLevels, (*parameters).ArraySize, (*parameters).DxgiFormat as ::core::ffi::c_uint, (*parameters).Dimension as ::core::ffi::c_uint, (*parameters).AlphaMode as ::core::ffi::c_uint);

        hr = S_OK;
    }

    LeaveCriticalSection(&raw mut (*This).lock);

    return hr;
}

unsafe extern "system" fn DdsDecoder_Dds_GetFrame(
    iface: *mut IWICDdsDecoder,
    arrayIndex: UINT,
    mipLevel: UINT,
    sliceIndex: UINT,
    bitmapFrame: *mut *mut IWICBitmapFrameDecode,
) -> HRESULT {
    let This: *mut DdsDecoder = impl_from_IWICDdsDecoder(iface);
    let mut hr: HRESULT = 0;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut depth: UINT = 0;
    let mut block_width: UINT = 0;
    let mut block_height: UINT = 0;
    let mut width_in_blocks: UINT = 0;
    let mut height_in_blocks: UINT = 0;
    let mut size: UINT = 0;
    let mut frame_width: UINT = 0;
    let mut frame_height: UINT = 0;
    let mut frame_width_in_blocks: UINT = 0;
    let mut frame_height_in_blocks: UINT = 0;
    let mut frame_size: UINT = 0;
    let mut bytes_per_block: UINT = 0;
    let mut i: UINT = 0;
    let mut bytesread: DWORD = 0;
    let mut frame_decode: *mut DdsFrameDecode = core::ptr::null_mut();

    if bitmapFrame.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if (*This).initialized == 0 {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        if (arrayIndex >= (*This).info.array_size
            && (*This).info.dimension as UINT != WICDdsTextureCube as UINT)
            || (arrayIndex >= (*This).info.array_size.wrapping_mul(6))
            || (mipLevel >= (*This).info.mip_levels)
            || (sliceIndex >= (*This).info.depth)
        {
            hr = E_INVALIDARG;
            break 'end;
        }

        if is_compressed((*This).info.format) != 0 {
            block_width = DDS_BLOCK_WIDTH;
            block_height = DDS_BLOCK_HEIGHT;
        } else {
            block_width = 1;
            block_height = 1;
        }
        bytes_per_block = (*This).info.bytes_per_block;
        seek.QuadPart = (*This).info.data_offset as LONGLONG;

        width = (*This).info.width;
        height = (*This).info.height;
        depth = (*This).info.depth;
        i = 0;
        while i < (*This).info.mip_levels {
            width_in_blocks = width
                .wrapping_add(block_width)
                .wrapping_sub(1)
                .wrapping_div(block_width);
            height_in_blocks = height
                .wrapping_add(block_height)
                .wrapping_sub(1)
                .wrapping_div(block_height);
            size = width_in_blocks
                .wrapping_mul(height_in_blocks)
                .wrapping_mul(bytes_per_block);

            if i < mipLevel {
                seek.QuadPart += size.wrapping_mul(depth) as LONGLONG;
            } else if i == mipLevel {
                seek.QuadPart += size.wrapping_mul(sliceIndex) as LONGLONG;
                frame_width = width;
                frame_height = height;
                frame_width_in_blocks = width_in_blocks;
                frame_height_in_blocks = height_in_blocks;
                frame_size = frame_width_in_blocks
                    .wrapping_mul(frame_height_in_blocks)
                    .wrapping_mul(bytes_per_block);
                if arrayIndex == 0 {
                    break;
                }
            }
            seek.QuadPart += arrayIndex.wrapping_mul(size).wrapping_mul(depth) as LONGLONG;

            if width > 1 {
                width = width.wrapping_div(2);
            }
            if height > 1 {
                height = height.wrapping_div(2);
            }
            if depth > 1 {
                depth = depth.wrapping_div(2);
            }
            i = i.wrapping_add(1);
        }

        hr = DdsFrameDecode_CreateInstance(core::ptr::addr_of_mut!(frame_decode));
        if hr != S_OK {
            break 'end;
        }
        (*frame_decode).info.width = frame_width;
        (*frame_decode).info.height = frame_height;
        (*frame_decode).info.format = (*This).info.format;
        (*frame_decode).info.bytes_per_block = bytes_per_block;
        (*frame_decode).info.block_width = block_width;
        (*frame_decode).info.block_height = block_height;
        (*frame_decode).info.width_in_blocks = frame_width_in_blocks;
        (*frame_decode).info.height_in_blocks = frame_height_in_blocks;
        (*frame_decode).info.pixel_format = (*This).info.pixel_format;
        (*frame_decode).info.pixel_format_bpp = (*This).info.pixel_format_bpp;
        (*frame_decode).block_data = malloc(frame_size as usize) as *mut BYTE;
        (*frame_decode).pixel_data = core::ptr::null_mut();
        hr = IStream_Seek(
            (*This).stream,
            seek,
            SEEK_SET,
            core::ptr::null_mut(),
        );
        if hr != S_OK {
            break 'end;
        }
        hr = IStream_Read(
            (*This).stream,
            (*frame_decode).block_data as *mut core::ffi::c_void,
            frame_size as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr != S_OK || bytesread != frame_size as DWORD {
            hr = WINCODEC_ERR_STREAMREAD;
            break 'end;
        }
        *bitmapFrame = core::ptr::addr_of_mut!((*frame_decode).IWICBitmapFrameDecode_iface);

        hr = S_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    if hr != S_OK && !frame_decode.is_null() {
        DdsFrameDecode_Release(core::ptr::addr_of_mut!(
            (*frame_decode).IWICBitmapFrameDecode_iface
        ));
    }

    return hr;
}
unsafe extern "system" fn DdsDecoder_Wine_QueryInterface(iface: *mut IWICWineDecoder, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut DdsDecoder = impl_from_IWICWineDecoder(iface);
    return DdsDecoder_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface), iid, ppv);
}
unsafe extern "system" fn DdsDecoder_Wine_AddRef(iface: *mut IWICWineDecoder) -> ULONG {
    let mut This: *mut DdsDecoder = impl_from_IWICWineDecoder(iface);
    return DdsDecoder_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}
unsafe extern "system" fn DdsDecoder_Wine_Release(iface: *mut IWICWineDecoder) -> ULONG {
    let mut This: *mut DdsDecoder = impl_from_IWICWineDecoder(iface);
    return DdsDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));
}

unsafe extern "system" fn DdsDecoder_Wine_Initialize(iface: *mut IWICWineDecoder, stream: *mut IStream, options: WICDecodeOptions) -> HRESULT {
    let This: *mut DdsDecoder = impl_from_IWICWineDecoder(iface);
    let mut header_dxt10: DDS_HEADER_DXT10 = core::mem::zeroed();
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut header: DDS_HEADER = core::mem::zeroed();
    let mut bytesread: ULONG = 0;
    let mut magic: DWORD = 0;
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if (*This).initialized != 0 {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        seek.QuadPart = 0;
        hr = IStream_Seek(stream, seek, SEEK_SET as DWORD, core::ptr::null_mut());
        if hr < 0 {
            break 'end;
        }

        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(magic) as *mut core::ffi::c_void,
            core::mem::size_of::<DWORD>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 {
            break 'end;
        }
        if bytesread as usize != core::mem::size_of::<DWORD>() {
            hr = WINCODEC_ERR_STREAMREAD;
            break 'end;
        }
        if magic != DDS_MAGIC {
            hr = WINCODEC_ERR_UNKNOWNIMAGEFORMAT;
            break 'end;
        }

        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(header) as *mut core::ffi::c_void,
            core::mem::size_of::<DDS_HEADER>() as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 {
            break 'end;
        }
        if bytesread as usize != core::mem::size_of::<DDS_HEADER>() {
            hr = WINCODEC_ERR_STREAMREAD;
            break 'end;
        }
        if header.size as usize != core::mem::size_of::<DDS_HEADER>() {
            hr = WINCODEC_ERR_BADHEADER;
            break 'end;
        }

        if has_extended_header(core::ptr::addr_of_mut!(header)) != 0 {
            hr = IStream_Read(
                stream,
                core::ptr::addr_of_mut!(header_dxt10) as *mut core::ffi::c_void,
                core::mem::size_of::<DDS_HEADER_DXT10>() as ULONG,
                core::ptr::addr_of_mut!(bytesread),
            );
            if hr < 0 {
                break 'end;
            }
            if bytesread as usize != core::mem::size_of::<DDS_HEADER_DXT10>() {
                hr = WINCODEC_ERR_STREAMREAD;
                break 'end;
            }
        }

        get_dds_info(
            core::ptr::addr_of_mut!((*This).info),
            core::ptr::addr_of_mut!(header),
            core::ptr::addr_of_mut!(header_dxt10),
        );

        (*This).initialized = (TRUE as i32);
        (*This).stream = stream;
        IStream_AddRef(stream);
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn DdsFrameEncode_QueryInterface(iface: *mut IWICBitmapFrameEncode, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFrameEncode), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFrameEncode_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn DdsFrameEncode_AddRef(iface: *mut IWICBitmapFrameEncode) -> ULONG {
    let This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_)) as ULONG;

    // C source contains no statement between the declarations and the return
    // (the TRACE in the anchor is not present in the C function body).

    return ref_0;
}

unsafe extern "system" fn DdsFrameEncode_Release(iface: *mut IWICBitmapFrameEncode) -> ULONG {
    let This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut ref_0: ULONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    if ref_0 == 0 {
        IWICBitmapEncoder_Release(&raw mut (*(*This).parent).IWICBitmapEncoder_iface);
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn DdsFrameEncode_Initialize(
    iface: *mut IWICBitmapFrameEncode,
    encoderOptions: *mut IPropertyBag2,
) -> HRESULT {
    let This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    TRACE!("(%p,%p)\n", iface, encoderOptions);
    if !encoderOptions.is_null() {
        FIXME!("encoder options are not supported for DDS.\n");
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    if (*This).initialized != 0 {
        hr = WINCODEC_ERR_WRONGSTATE;
    } else {
        (*This).initialized = (TRUE as i32);
        hr = S_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}

unsafe extern "system" fn DdsFrameEncode_SetSize(
    iface: *mut IWICBitmapFrameEncode,
    width: UINT,
    height: UINT,
) -> HRESULT {
    let This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    if (*This).initialized == 0 || (*This).frame_created != 0 {
        hr = WINCODEC_ERR_WRONGSTATE;
    } else {
        (*This).width = width;
        (*This).height = height;
        hr = S_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}

unsafe extern "system" fn DdsFrameEncode_SetResolution(iface: *mut IWICBitmapFrameEncode, dpiX: f64, dpiY: f64) -> HRESULT {
    let This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    if (*This).initialized == 0 || (*This).frame_created != 0 {
        hr = WINCODEC_ERR_WRONGSTATE;
    } else {
        (*This).dpi_x = dpiX;
        (*This).dpi_y = dpiY;
        hr = S_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));

    return hr;
}
unsafe extern "system" fn DdsFrameEncode_SetPixelFormat(
    mut iface: *mut IWICBitmapFrameEncode,
    mut pixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut DdsFrameEncode = impl_from_IWICBitmapFrameEncode(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%s)\n", iface, debugstr_guid(pixelFormat));
    EnterCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));
    if (*This).initialized == 0 {
        hr = WINCODEC_ERR_NOTINITIALIZED;
    } else if (*This).frame_created != 0 {
        hr = WINCODEC_ERR_WRONGSTATE;
    } else {
        *pixelFormat = GUID_WICPixelFormat32bppBGRA as WICPixelFormatGUID;
        hr = S_OK;
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*(*This).parent).lock));
    return hr;
}
unsafe extern "system" fn DdsFrameEncode_SetColorContexts(
    iface: *mut IWICBitmapFrameEncode,
    count: UINT,
    colorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("(%p,%u,%p): stub\n", iface, count, colorContext);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameEncode_SetPalette(
    iface: *mut IWICBitmapFrameEncode,
    palette: *mut IWICPalette,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, palette);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameEncode_SetThumbnail(
    iface: *mut IWICBitmapFrameEncode,
    thumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, thumbnail);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn DdsFrameEncode_WritePixels(
    iface: *mut IWICBitmapFrameEncode,
    lineCount: UINT,
    stride: UINT,
    bufferSize: UINT,
    pixels: *mut BYTE,
) -> HRESULT {
    // FIXME("(%p,%u,%u,%u,%p): stub\n", iface, lineCount, stride, bufferSize, pixels);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameEncode_WriteSource(
    mut iface: *mut IWICBitmapFrameEncode,
    mut bitmapSource: *mut IWICBitmapSource,
    mut rc: *mut WICRect,
) -> HRESULT {
    WINE_FIXME!("(%p,%p,%s): stub\n", iface, bitmapSource, debug_wic_rect(rc));
    return E_NOTIMPL;
}
unsafe extern "system" fn DdsFrameEncode_Commit(iface: *mut IWICBitmapFrameEncode) -> HRESULT {
    // FIXME("(%p): stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn DdsFrameEncode_GetMetadataQueryWriter(
    iface: *mut IWICBitmapFrameEncode,
    metadataQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, metadataQueryWriter);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn DdsDecoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut DdsDecoder = core::ptr::null_mut();
    let mut ret: HRESULT;

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<DdsDecoder>()) as *mut DdsDecoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapDecoder_iface.lpVtbl = core::ptr::addr_of!(DdsDecoder_Vtbl);
    (*This).IWICDdsDecoder_iface.lpVtbl = core::ptr::addr_of!(DdsDecoder_Dds_Vtbl);
    (*This).IWICWineDecoder_iface.lpVtbl = core::ptr::addr_of!(DdsDecoder_Wine_Vtbl);
    (*This).ref_ = 1;
    (*This).initialized = (FALSE as i32);
    (*This).stream = core::ptr::null_mut();
    let reactos_build: bool = true;
    if reactos_build {
        InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    } else {
        InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*This).lock), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] =
        concat!(file!(), ": DdsDecoder.lock", "\0").as_ptr() as DWORD_PTR;

    ret = IWICBitmapDecoder_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface), iid, ppv);
    IWICBitmapDecoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapDecoder_iface));

    return ret;
}

unsafe extern "system" fn DdsEncoder_Dds_QueryInterface(iface: *mut IWICDdsEncoder, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut DdsEncoder = impl_from_IWICDdsEncoder(iface);
    return IWICBitmapEncoder_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmapEncoder_iface), iid, ppv);
}

unsafe extern "system" fn DdsEncoder_Dds_AddRef(iface: *mut IWICDdsEncoder) -> ULONG {
    let mut This: *mut DdsEncoder = impl_from_IWICDdsEncoder(iface);
    return IWICBitmapEncoder_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmapEncoder_iface));
}
unsafe extern "system" fn DdsEncoder_Dds_Release(iface: *mut IWICDdsEncoder) -> ULONG {
    let This: *mut DdsEncoder = impl_from_IWICDdsEncoder(iface);
    return IWICBitmapEncoder_Release(core::ptr::addr_of_mut!((*This).IWICBitmapEncoder_iface));
}

unsafe extern "system" fn DdsEncoder_Dds_SetParameters(
    iface: *mut IWICDdsEncoder,
    parameters: *mut WICDdsParameters,
) -> HRESULT {
    let mut This: *mut DdsEncoder = impl_from_IWICDdsEncoder(iface);
    let mut hr: HRESULT = 0;

    if parameters.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(&raw mut (*This).lock);

    'end: {
        if (*This).stream.is_null() {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        (*This).info.width = (*parameters).Width;
        (*This).info.height = (*parameters).Height;
        (*This).info.depth = (*parameters).Depth;
        (*This).info.mip_levels = (*parameters).MipLevels;
        (*This).info.array_size = (*parameters).ArraySize;
        (*This).info.format = (*parameters).DxgiFormat;
        (*This).info.dimension = (*parameters).Dimension;
        (*This).info.alpha_mode = (*parameters).AlphaMode;

        (*This).info.bytes_per_block = get_bytes_per_block_from_format((*This).info.format);
        (*This).info.frame_count = get_frame_count(
            (*This).info.depth,
            (*This).info.mip_levels,
            (*This).info.array_size,
            (*This).info.dimension,
        );

        hr = S_OK;
    }

    LeaveCriticalSection(&raw mut (*This).lock);
    return hr;
}
unsafe extern "system" fn DdsEncoder_Dds_GetParameters(
    mut iface: *mut IWICDdsEncoder,
    mut parameters: *mut WICDdsParameters,
) -> HRESULT {
    let mut This: *mut DdsEncoder = impl_from_IWICDdsEncoder(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%p)\n", iface, parameters);
    if parameters.is_null() {
        return E_INVALIDARG;
    }
    EnterCriticalSection(&raw mut (*This).lock);
    if (*This).stream.is_null() {
        hr = WINCODEC_ERR_WRONGSTATE;
    } else {
        (*parameters).Width = (*This).info.width;
        (*parameters).Height = (*This).info.height;
        (*parameters).Depth = (*This).info.depth;
        (*parameters).MipLevels = (*This).info.mip_levels;
        (*parameters).ArraySize = (*This).info.array_size;
        (*parameters).DxgiFormat = (*This).info.format;
        (*parameters).Dimension = (*This).info.dimension;
        (*parameters).AlphaMode = (*This).info.alpha_mode;
        WINE_TRACE!("(%p,%p) -> (%dx%d depth=%u mipLevels=%u arraySize=%u dxgiFormat=%#x dimension=%#x alphaMode=%#x)\n", iface, parameters, (*parameters).Width, (*parameters).Height, (*parameters).Depth, (*parameters).MipLevels, (*parameters).ArraySize, (*parameters).DxgiFormat as ::core::ffi::c_uint, (*parameters).Dimension as ::core::ffi::c_uint, (*parameters).AlphaMode as ::core::ffi::c_uint);
        hr = S_OK;
    }
    LeaveCriticalSection(&raw mut (*This).lock);
    return hr;
}

unsafe extern "system" fn DdsEncoder_Dds_CreateNewFrame(
    mut iface: *mut IWICDdsEncoder,
    mut frameEncode: *mut *mut IWICBitmapFrameEncode,
    mut arrayIndex: *mut UINT,
    mut mipLevel: *mut UINT,
    mut sliceIndex: *mut UINT,
) -> HRESULT {
    let mut This: *mut DdsEncoder = impl_from_IWICDdsEncoder(iface);
    let mut array_index: UINT = 0;
    let mut mip_level: UINT = 0;
    let mut slice_index: UINT = 0;
    let mut result: *mut DdsFrameEncode = ::core::ptr::null_mut::<DdsFrameEncode>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("(%p,%p,%p,%p,%p)\n", iface, frameEncode, arrayIndex, mipLevel, sliceIndex);

    EnterCriticalSection(&raw mut (*This).lock);

    'end: {
        if (*This).stream.is_null() || (*This).committed != 0 || (*This).uncommitted_frame != 0 {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        result = malloc(::core::mem::size_of::<DdsFrameEncode>() as size_t)
            as *mut DdsFrameEncode;
        if result.is_null() {
            hr = E_OUTOFMEMORY;
            break 'end;
        }

        get_frame_dds_index(
            (*This).frame_index,
            &raw mut (*This).info,
            &raw mut array_index,
            &raw mut mip_level,
            &raw mut slice_index,
        );
        if !arrayIndex.is_null() {
            *arrayIndex = array_index;
        }
        if !mipLevel.is_null() {
            *mipLevel = mip_level;
        }
        if !sliceIndex.is_null() {
            *sliceIndex = slice_index;
        }

        (*This).frame_index = (*This).frame_index.wrapping_add(1);
        (*result).IWICBitmapFrameEncode_iface.lpVtbl = &raw const DdsFrameEncode_Vtbl;
        (*result).ref_ = 1;
        (*result).parent = This;
        (*(*result).parent).uncommitted_frame = (TRUE as i32);
        (*result).initialized = (FALSE as i32);
        (*result).frame_created = (FALSE as i32);
        IWICDdsEncoder_AddRef(iface);

        *frameEncode = &raw mut (*result).IWICBitmapFrameEncode_iface;
        hr = S_OK;
    }

    LeaveCriticalSection(&raw mut (*This).lock);
    return hr;
}
unsafe extern "system" fn DdsEncoder_QueryInterface(
    iface: *mut IWICBitmapEncoder,
    iid: REFIID,
    ppv: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut DdsEncoder = impl_from_IWICBitmapEncoder(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapEncoder), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapEncoder_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IWICDdsEncoder), iid) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IWICDdsEncoder_iface) as *mut core::ffi::c_void;
    } else {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn DdsEncoder_AddRef(mut iface: *mut IWICBitmapEncoder) -> ULONG {
    let mut This: *mut DdsEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn DdsEncoder_Release(iface: *mut IWICBitmapEncoder) -> ULONG {
    let This: *mut DdsEncoder = impl_from_IWICBitmapEncoder(iface);
    let ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;

    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        if !(*This).stream.is_null() {
            IStream_Release((*This).stream);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn DdsEncoder_Initialize(iface: *mut IWICBitmapEncoder, stream: *mut IStream, cacheOption: WICBitmapEncoderCacheOption) -> HRESULT {
    let mut This: *mut DdsEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut hr: HRESULT = 0;

    if cacheOption != WICBitmapEncoderNoCache {
        FIXME!("Cache option %#x is not supported.\n", cacheOption);
    }

    if stream.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if !(*This).stream.is_null() {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        (*This).stream = stream;
        IStream_AddRef(stream);

        (*This).info.width = 1;
        (*This).info.height = 1;
        (*This).info.depth = 1;
        (*This).info.mip_levels = 1;
        (*This).info.array_size = 1;
        (*This).info.frame_count = 1;
        (*This).info.data_offset = 0;
        (*This).info.bytes_per_block = get_bytes_per_block_from_format(DXGI_FORMAT_BC3_UNORM);
        (*This).info.format = DXGI_FORMAT_BC3_UNORM;
        (*This).info.dimension = WICDdsTexture2D;
        (*This).info.alpha_mode = WICDdsAlphaModeUnknown;
        (*This).info.pixel_format = core::ptr::addr_of!(GUID_WICPixelFormatUndefined);
        (*This).info.pixel_format_bpp = 0;

        hr = S_OK;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn DdsEncoder_GetContainerFormat(
    mut iface: *mut IWICBitmapEncoder,
    mut format: *mut GUID,
) -> HRESULT {
    WINE_TRACE!("(%p,%p)\n", iface, format);
    if format.is_null() {
        return E_INVALIDARG;
    }
    memcpy(
        format as *mut ::core::ffi::c_void,
        &raw const GUID_ContainerFormatDds as *const ::core::ffi::c_void,
        ::core::mem::size_of::<GUID>() as size_t,
    );
    return S_OK;
}
unsafe extern "system" fn DdsEncoder_GetEncoderInfo(
    iface: *mut IWICBitmapEncoder,
    info: *mut *mut IWICBitmapEncoderInfo,
) -> HRESULT {
    let mut comp_info: *mut IWICComponentInfo = core::ptr::null_mut::<IWICComponentInfo>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p,%p\n", iface, info);
    if info.is_null() {
        return E_INVALIDARG;
    }
    hr = CreateComponentInfo(
        core::ptr::addr_of!(CLSID_WICDdsEncoder),
        core::ptr::addr_of_mut!(comp_info),
    );
    if hr == S_OK {
        hr = IWICComponentInfo_QueryInterface(
            comp_info,
            core::ptr::addr_of!(IID_IWICBitmapEncoderInfo),
            info as *mut *mut core::ffi::c_void,
        );
        IWICComponentInfo_Release(comp_info);
    }
    return hr;
}
unsafe extern "system" fn DdsEncoder_SetColorContexts(
    iface: *mut IWICBitmapEncoder,
    cCount: UINT,
    ppIColorContext: *mut *mut IWICColorContext,
) -> HRESULT {
    // FIXME("(%p,%u,%p): stub\n", iface, cCount, ppIColorContext);
    E_NOTIMPL
}

unsafe extern "system" fn DdsEncoder_SetPalette(iface: *mut IWICBitmapEncoder, palette: *mut IWICPalette) -> HRESULT {
    let This: *mut DdsEncoder = impl_from_IWICBitmapEncoder(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    hr = if !(*This).stream.is_null() { WINCODEC_ERR_UNSUPPORTEDOPERATION } else { WINCODEC_ERR_NOTINITIALIZED };

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
unsafe extern "system" fn DdsEncoder_SetThumbnail(
    iface: *mut IWICBitmapEncoder,
    pIThumbnail: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIThumbnail);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}
unsafe extern "system" fn DdsEncoder_SetPreview(
    iface: *mut IWICBitmapEncoder,
    pIPreview: *mut IWICBitmapSource,
) -> HRESULT {
    // TRACE("(%p,%p)\n", iface, pIPreview);
    WINCODEC_ERR_UNSUPPORTEDOPERATION
}

unsafe extern "system" fn DdsEncoder_CreateNewFrame(
    iface: *mut IWICBitmapEncoder,
    frameEncode: *mut *mut IWICBitmapFrameEncode,
    encoderOptions: *mut *mut IPropertyBag2,
) -> HRESULT {
    let This: *mut DdsEncoder = impl_from_IWICBitmapEncoder(iface);

    TRACE!("(%p,%p,%p)\n", iface, frameEncode, encoderOptions);

    return IWICDdsEncoder_CreateNewFrame(
        core::ptr::addr_of_mut!((*This).IWICDdsEncoder_iface),
        frameEncode,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    );
}
unsafe extern "system" fn DdsEncoder_Commit(iface: *mut IWICBitmapEncoder) -> HRESULT {
    // FIXME("(%p): stub\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn DdsEncoder_GetMetadataQueryWriter(
    iface: *mut IWICBitmapEncoder,
    ppIMetadataQueryWriter: *mut *mut IWICMetadataQueryWriter,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, ppIMetadataQueryWriter);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn DdsEncoder_CreateInstance(iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut This: *mut DdsEncoder = core::ptr::null_mut();
    let mut ret: HRESULT = 0;
    WINE_TRACE!("(%s,%p)\n", debugstr_guid(iid as *const GUID), ppv);

    *ppv = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<DdsEncoder>() as usize) as *mut DdsEncoder;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapEncoder_iface.lpVtbl = &raw const DdsEncoder_Vtbl;
    (*This).IWICDdsEncoder_iface.lpVtbl = &raw const DdsEncoder_Dds_Vtbl;
    (*This).ref_ = 1 as LONG;
    (*This).stream = core::ptr::null_mut::<IStream>();
    (*This).frame_count = 0 as UINT;
    (*This).frame_index = 0 as UINT;
    (*This).uncommitted_frame = FALSE as BOOL;
    (*This).committed = FALSE as BOOL;
    InitializeCriticalSection(&raw mut (*This).lock);
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    InitializeCriticalSectionEx(&raw mut (*This).lock, 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": DdsEncoder.lock").as_ptr() as DWORD_PTR;

    ret = IWICBitmapEncoder_QueryInterface(&raw mut (*This).IWICBitmapEncoder_iface, iid, ppv);
    IWICBitmapEncoder_Release(&raw mut (*This).IWICBitmapEncoder_iface);

    return ret;
}

// COM vtable tables — generated from ddsformat.c by vtbl_gen.py
/// ddsformat.c:932 `static const IWICBitmapFrameDecodeVtbl DdsFrameDecode_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsFrameDecode_Vtbl: IWICBitmapFrameDecodeVtbl = IWICBitmapFrameDecodeVtbl {
    QueryInterface: Some(DdsFrameDecode_QueryInterface),
    AddRef: Some(DdsFrameDecode_AddRef),
    Release: Some(DdsFrameDecode_Release),
    GetSize: Some(DdsFrameDecode_GetSize),
    GetPixelFormat: Some(DdsFrameDecode_GetPixelFormat),
    GetResolution: Some(DdsFrameDecode_GetResolution),
    CopyPalette: Some(DdsFrameDecode_CopyPalette),
    CopyPixels: Some(DdsFrameDecode_CopyPixels),
    GetMetadataQueryReader: Some(DdsFrameDecode_GetMetadataQueryReader),
    GetColorContexts: Some(DdsFrameDecode_GetColorContexts),
    GetThumbnail: Some(DdsFrameDecode_GetThumbnail),
};

/// ddsformat.c:1035 `static const IWICDdsFrameDecodeVtbl DdsFrameDecode_Dds_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsFrameDecode_Dds_Vtbl: IWICDdsFrameDecodeVtbl = IWICDdsFrameDecodeVtbl {
    QueryInterface: Some(DdsFrameDecode_Dds_QueryInterface),
    AddRef: Some(DdsFrameDecode_Dds_AddRef),
    Release: Some(DdsFrameDecode_Dds_Release),
    GetSizeInBlocks: Some(DdsFrameDecode_Dds_GetSizeInBlocks),
    GetFormatInfo: Some(DdsFrameDecode_Dds_GetFormatInfo),
    CopyBlocks: Some(DdsFrameDecode_Dds_CopyBlocks),
};

/// ddsformat.c:1257 `static const IWICBitmapDecoderVtbl DdsDecoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsDecoder_Vtbl: IWICBitmapDecoderVtbl = IWICBitmapDecoderVtbl {
    QueryInterface: Some(DdsDecoder_QueryInterface),
    AddRef: Some(DdsDecoder_AddRef),
    Release: Some(DdsDecoder_Release),
    QueryCapability: Some(DdsDecoder_QueryCapability),
    Initialize: Some(DdsDecoder_Initialize),
    GetContainerFormat: Some(DdsDecoder_GetContainerFormat),
    GetDecoderInfo: Some(DdsDecoder_GetDecoderInfo),
    CopyPalette: Some(DdsDecoder_CopyPalette),
    GetMetadataQueryReader: Some(DdsDecoder_GetMetadataQueryReader),
    GetPreview: Some(DdsDecoder_GetPreview),
    GetColorContexts: Some(DdsDecoder_GetColorContexts),
    GetThumbnail: Some(DdsDecoder_GetThumbnail),
    GetFrameCount: Some(DdsDecoder_GetFrameCount),
    GetFrame: Some(DdsDecoder_GetFrame),
};

/// ddsformat.c:1431 `static const IWICDdsDecoderVtbl DdsDecoder_Dds_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsDecoder_Dds_Vtbl: IWICDdsDecoderVtbl = IWICDdsDecoderVtbl {
    QueryInterface: Some(DdsDecoder_Dds_QueryInterface),
    AddRef: Some(DdsDecoder_Dds_AddRef),
    Release: Some(DdsDecoder_Dds_Release),
    GetParameters: Some(DdsDecoder_Dds_GetParameters),
    GetFrame: Some(DdsDecoder_Dds_GetFrame),
};

/// ddsformat.c:1523 `static const IWICWineDecoderVtbl DdsDecoder_Wine_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsDecoder_Wine_Vtbl: IWICWineDecoderVtbl = IWICWineDecoderVtbl {
    QueryInterface: Some(DdsDecoder_Wine_QueryInterface),
    AddRef: Some(DdsDecoder_Wine_AddRef),
    Release: Some(DdsDecoder_Wine_Release),
    Initialize: Some(DdsDecoder_Wine_Initialize),
};

/// ddsformat.c:1733 `static const IWICBitmapFrameEncodeVtbl DdsFrameEncode_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsFrameEncode_Vtbl: IWICBitmapFrameEncodeVtbl = IWICBitmapFrameEncodeVtbl {
    QueryInterface: Some(DdsFrameEncode_QueryInterface),
    AddRef: Some(DdsFrameEncode_AddRef),
    Release: Some(DdsFrameEncode_Release),
    Initialize: Some(DdsFrameEncode_Initialize),
    SetSize: Some(DdsFrameEncode_SetSize),
    SetResolution: Some(DdsFrameEncode_SetResolution),
    SetPixelFormat: Some(DdsFrameEncode_SetPixelFormat),
    SetColorContexts: Some(DdsFrameEncode_SetColorContexts),
    SetPalette: Some(DdsFrameEncode_SetPalette),
    SetThumbnail: Some(DdsFrameEncode_SetThumbnail),
    WritePixels: Some(DdsFrameEncode_WritePixels),
    WriteSource: Some(DdsFrameEncode_WriteSource),
    Commit: Some(DdsFrameEncode_Commit),
    GetMetadataQueryWriter: Some(DdsFrameEncode_GetMetadataQueryWriter),
};

/// ddsformat.c:1924 `static const IWICDdsEncoderVtbl DdsEncoder_Dds_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsEncoder_Dds_Vtbl: IWICDdsEncoderVtbl = IWICDdsEncoderVtbl {
    QueryInterface: Some(DdsEncoder_Dds_QueryInterface),
    AddRef: Some(DdsEncoder_Dds_AddRef),
    Release: Some(DdsEncoder_Dds_Release),
    SetParameters: Some(DdsEncoder_Dds_SetParameters),
    GetParameters: Some(DdsEncoder_Dds_GetParameters),
    CreateNewFrame: Some(DdsEncoder_Dds_CreateNewFrame),
};

/// ddsformat.c:2115 `static const IWICBitmapEncoderVtbl DdsEncoder_Vtbl`  (slot order: rust:types_amd64.rs)
pub static DdsEncoder_Vtbl: IWICBitmapEncoderVtbl = IWICBitmapEncoderVtbl {
    QueryInterface: Some(DdsEncoder_QueryInterface),
    AddRef: Some(DdsEncoder_AddRef),
    Release: Some(DdsEncoder_Release),
    Initialize: Some(DdsEncoder_Initialize),
    GetContainerFormat: Some(DdsEncoder_GetContainerFormat),
    GetEncoderInfo: Some(DdsEncoder_GetEncoderInfo),
    SetColorContexts: Some(DdsEncoder_SetColorContexts),
    SetPalette: Some(DdsEncoder_SetPalette),
    SetThumbnail: Some(DdsEncoder_SetThumbnail),
    SetPreview: Some(DdsEncoder_SetPreview),
    CreateNewFrame: Some(DdsEncoder_CreateNewFrame),
    Commit: Some(DdsEncoder_Commit),
    GetMetadataQueryWriter: Some(DdsEncoder_GetMetadataQueryWriter),
};
