use crate::gdiplus::graphics::GdipCreateStreamOnFile;
use crate::gdiplus::graphics::GdipDeleteGraphics;
use crate::gdiplus::graphics::GdipDrawImage;
use crate::gdiplus::graphics::GdipDrawImageRectRectI;
use crate::gdiplus::graphics::GdipGetDpiX;
use crate::gdiplus::graphics::GdipGetDpiY;
use crate::gdiplus::gdiplus::convert_32bppARGB_to_32bppPARGB;
use crate::gdiplus::graphics::graphics_from_image;
use crate::gdiplus::gdiplus::hresult_to_status;
use crate::gdiplus::gdiplus::units_to_pixels;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub vt: UINT,
    pub type_0: UINT,
}

pub static RUSTCONV_WSTR_05F3C233D307: [u16; 5] = [0x0044u16, 0x0061, 0x0074, 0x0061, 0x0000];
pub static RUSTCONV_WSTR_0C7319B93B0B: [u16; 12] = [
    0x0041u16, 0x0070, 0x0070, 0x006C, 0x0069, 0x0063, 0x0061, 0x0074, 0x0069, 0x006F,
    0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_33E3EEFC4A56: [u16; 17] = [
    0x0054u16, 0x0072, 0x0061, 0x006E, 0x0073, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E,
    0x0063, 0x0079, 0x0046, 0x006C, 0x0061, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_3FB19AA2F69F: [u16; 4] = [0x0054u16, 0x006F, 0x0070, 0x0000];
pub static RUSTCONV_WSTR_464CA43DC6A6: [u16; 5] = [0x004Cu16, 0x0065, 0x0066, 0x0074, 0x0000];
pub static RUSTCONV_WSTR_70D5A066BF47: [u16; 10] = [0x0054u16, 0x0065, 0x0078, 0x0074, 0x0045, 0x006E, 0x0074, 0x0072, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_72C153678932: [u16; 22] = [
    0x0054u16, 0x0072, 0x0061, 0x006E, 0x0073, 0x0070, 0x0061, 0x0072, 0x0065, 0x006E,
    0x0074, 0x0043, 0x006F, 0x006C, 0x006F, 0x0072, 0x0049, 0x006E, 0x0064, 0x0065,
    0x0078, 0x0000,
];
pub static RUSTCONV_WSTR_84E9672C86B7: [u16; 6] = [0x0044u16, 0x0065, 0x006C, 0x0061, 0x0079, 0x0000];
pub static RUSTCONV_WSTR_90A1B63F27E1: [u16; 21] = [
    0x0042u16, 0x0061, 0x0063, 0x006B, 0x0067, 0x0072, 0x006F, 0x0075, 0x006E, 0x0064,
    0x0043, 0x006F, 0x006C, 0x006F, 0x0072, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078,
    0x0000,
];
pub static RUSTCONV_WSTR_B6881E6A548E: [u16; 9] = [0x0044u16, 0x0069, 0x0073, 0x0070, 0x006F, 0x0073, 0x0061, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_E116A776D301: [u16; 13] = [
    0x0046u16, 0x0069, 0x006C, 0x0074, 0x0065, 0x0072, 0x004F, 0x0070, 0x0074, 0x0069,
    0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_WSTR_F0EBC1DEB5E5: [u16; 21] = [
    0x0047u16, 0x006C, 0x006F, 0x0062, 0x0061, 0x006C, 0x0043, 0x006F, 0x006C, 0x006F,
    0x0072, 0x0054, 0x0061, 0x0062, 0x006C, 0x0065, 0x0046, 0x006C, 0x0061, 0x0067,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_19 {
    pub wic_format: *const WICPixelFormatGUID,
    pub gdip_format: PixelFormat,
    pub palette_type: WICBitmapPaletteType,
}

#[no_mangle]
pub static mut GUID_WICPixelFormat1bppIndexed: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat2bppIndexed: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat4bppIndexed: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat8bppIndexed: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormatBlackWhite: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat2bppGray: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat4bppGray: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat8bppGray: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat16bppGray: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat16bppBGR555: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat24bppBGR: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat32bppBGR: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat32bppBGRA: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat32bppPBGRA: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_ContainerFormatBmp: GUID = _GUID {
    Data1: 0xaf1d87e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xfcfe as ::core::ffi::c_ushort,
    Data3: 0x4188 as ::core::ffi::c_ushort,
    Data4: [
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_ContainerFormatPng: GUID = _GUID {
    Data1: 0x1b7cfaf4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x713f as ::core::ffi::c_ushort,
    Data3: 0x473c as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_ContainerFormatIco: GUID = _GUID {
    Data1: 0xa3a860c4 as ::core::ffi::c_uint,
    Data2: 0x338f as ::core::ffi::c_ushort,
    Data3: 0x4c17 as ::core::ffi::c_ushort,
    Data4: [
        0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_ContainerFormatJpeg: GUID = _GUID {
    Data1: 0x19e4a5aa as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x5662 as ::core::ffi::c_ushort,
    Data3: 0x4fc5 as ::core::ffi::c_ushort,
    Data4: [
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_ContainerFormatTiff: GUID = _GUID {
    Data1: 0x163bcc30 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe2e9 as ::core::ffi::c_ushort,
    Data3: 0x4f0b as ::core::ffi::c_ushort,
    Data4: [
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_ContainerFormatGif: GUID = _GUID {
    Data1: 0x1f8a5601 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x7d4d as ::core::ffi::c_ushort,
    Data3: 0x4cbd as ::core::ffi::c_ushort,
    Data4: [
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ImageFormatMemoryBMP: GUID = _GUID {
    Data1: 0xb96b3caa as ::core::ffi::c_uint,
    Data2: 0x728 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ImageFormatGIF: GUID = _GUID {
    Data1: 0xb96b3cb0 as ::core::ffi::c_uint,
    Data2: 0x728 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ImageFormatIcon: GUID = _GUID {
    Data1: 0xb96b3cb5 as ::core::ffi::c_uint,
    Data2: 0x728 as ::core::ffi::c_ushort,
    Data3: 0x11d3 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut FrameDimensionTime: GUID = _GUID {
    Data1: 0x6aedbd6d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x3fb5 as ::core::ffi::c_ushort,
    Data3: 0x418a as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut FrameDimensionPage: GUID = _GUID {
    Data1: 0x7462dc86 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x6180 as ::core::ffi::c_ushort,
    Data3: 0x4c7e as ::core::ffi::c_ushort,
    Data4: [
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut FrameDimensionResolution: GUID = _GUID {
    Data1: 0x84236f7b as ::core::ffi::c_uint,
    Data2: 0x3bd3 as ::core::ffi::c_ushort,
    Data3: 0x428f as ::core::ffi::c_ushort,
    Data4: [
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut EncoderSaveFlag: GUID = _GUID {
    Data1: 0x292266fc as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xac40 as ::core::ffi::c_ushort,
    Data3: 0x47bf as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut BlurEffectGuid: GUID = _GUID {
    Data1: 0x633c80a4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1843 as ::core::ffi::c_ushort,
    Data3: 0x482b as ::core::ffi::c_ushort,
    Data4: [
        0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut SharpenEffectGuid: GUID = _GUID {
    Data1: 0x63cbf3ee as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc526 as ::core::ffi::c_ushort,
    Data3: 0x402c as ::core::ffi::c_ushort,
    Data4: [
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ColorMatrixEffectGuid: GUID = _GUID {
    Data1: 0x718f2615 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x7933 as ::core::ffi::c_ushort,
    Data3: 0x40e3 as ::core::ffi::c_ushort,
    Data4: [
        0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ColorLUTEffectGuid: GUID = _GUID {
    Data1: 0xa7ce72a9 as ::core::ffi::c_uint,
    Data2: 0xf7f as ::core::ffi::c_ushort,
    Data3: 0x40d7 as ::core::ffi::c_ushort,
    Data4: [
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut BrightnessContrastEffectGuid: GUID = _GUID {
    Data1: 0xd3a1dbe1 as ::core::ffi::c_uint,
    Data2: 0x8ec4 as ::core::ffi::c_ushort,
    Data3: 0x4c17 as ::core::ffi::c_ushort,
    Data4: [
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x97 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut HueSaturationLightnessEffectGuid: GUID = _GUID {
    Data1: 0x8b2dd6c3 as ::core::ffi::c_uint,
    Data2: 0xeb07 as ::core::ffi::c_ushort,
    Data3: 0x4d87 as ::core::ffi::c_ushort,
    Data4: [
        0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut LevelsEffectGuid: GUID = _GUID {
    Data1: 0x99c354ec as ::core::ffi::c_uint,
    Data2: 0x2a31 as ::core::ffi::c_ushort,
    Data3: 0x4f3a as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut TintEffectGuid: GUID = _GUID {
    Data1: 0x1077af00 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2848 as ::core::ffi::c_ushort,
    Data3: 0x4441 as ::core::ffi::c_ushort,
    Data4: [
        0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ColorBalanceEffectGuid: GUID = _GUID {
    Data1: 0x537e597d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x251e as ::core::ffi::c_ushort,
    Data3: 0x48da as ::core::ffi::c_ushort,
    Data4: [
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut RedEyeCorrectionEffectGuid: GUID = _GUID {
    Data1: 0x74d29d05 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x69a4 as ::core::ffi::c_ushort,
    Data3: 0x4266 as ::core::ffi::c_ushort,
    Data4: [
        0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut ColorCurveEffectGuid: GUID = _GUID {
    Data1: 0xdd6a0022 as ::core::ffi::c_uint,
    Data2: 0x58e4 as ::core::ffi::c_ushort,
    Data3: 0x4a67 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatChunkcHRM: GUID = _GUID {
    Data1: 0x9db3655b as ::core::ffi::c_uint,
    Data2: 0x2842 as ::core::ffi::c_ushort,
    Data3: 0x44b3 as ::core::ffi::c_ushort,
    Data4: [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatChunkgAMA: GUID = _GUID {
    Data1: 0xf00935a5 as ::core::ffi::c_uint,
    Data2: 0x1d5d as ::core::ffi::c_ushort,
    Data3: 0x4cd1 as ::core::ffi::c_ushort,
    Data4: [
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatChunktEXt: GUID = _GUID {
    Data1: 0x568d8936 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc0a9 as ::core::ffi::c_ushort,
    Data3: 0x4923 as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatChunktIME: GUID = _GUID {
    Data1: 0x6b00ae2d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe24b as ::core::ffi::c_ushort,
    Data3: 0x460a as ::core::ffi::c_ushort,
    Data4: [
        0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatIMD: GUID = _GUID {
    Data1: 0xbd2bb086 as ::core::ffi::c_uint,
    Data2: 0x4d52 as ::core::ffi::c_ushort,
    Data3: 0x48dd as ::core::ffi::c_ushort,
    Data4: [
        0x96 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatLSD: GUID = _GUID {
    Data1: 0xe256031e as ::core::ffi::c_uint,
    Data2: 0x6299 as ::core::ffi::c_ushort,
    Data3: 0x4929 as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatGCE: GUID = _GUID {
    Data1: 0x2a25cad8 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xdeeb as ::core::ffi::c_ushort,
    Data3: 0x4c69 as ::core::ffi::c_ushort,
    Data4: [
        0xa7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x26 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatAPE: GUID = _GUID {
    Data1: 0x2e043dc2 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc967 as ::core::ffi::c_ushort,
    Data3: 0x4e05 as ::core::ffi::c_ushort,
    Data4: [
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatGifComment: GUID = _GUID {
    Data1: 0xc4b6e0e0 as ::core::ffi::c_uint,
    Data2: 0xcfb4 as ::core::ffi::c_ushort,
    Data3: 0x4ad3 as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_MetadataFormatChunkhIST: GUID = _GUID {
    Data1: 0xc59a82da as ::core::ffi::c_uint,
    Data2: 0xdb74 as ::core::ffi::c_ushort,
    Data3: 0x48a4 as ::core::ffi::c_ushort,
    Data4: [
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IWICMetadataBlockReader: GUID = _GUID {
    Data1: 0xfeaa2a8d as ::core::ffi::c_uint,
    Data2: 0xb3f3 as ::core::ffi::c_ushort,
    Data3: 0x43e4 as ::core::ffi::c_ushort,
    Data4: [
        0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut pixel_formats: [C2RustUnnamed_19; 11] =
    [
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat1bppIndexed,
            gdip_format: PixelFormat1bppIndexed,
            palette_type: WICBitmapPaletteTypeFixedBW,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormatBlackWhite,
            gdip_format: PixelFormat1bppIndexed,
            palette_type: WICBitmapPaletteTypeFixedBW,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat4bppIndexed,
            gdip_format: PixelFormat4bppIndexed,
            palette_type: WICBitmapPaletteTypeFixedHalftone8,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat8bppIndexed,
            gdip_format: PixelFormat8bppIndexed,
            palette_type: WICBitmapPaletteTypeFixedHalftone256,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat8bppGray,
            gdip_format: PixelFormat8bppIndexed,
            palette_type: WICBitmapPaletteTypeFixedGray256,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat16bppBGR555,
            gdip_format: PixelFormat16bppRGB555,
            palette_type: WICBitmapPaletteTypeCustom,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat24bppBGR,
            gdip_format: PixelFormat24bppRGB,
            palette_type: WICBitmapPaletteTypeCustom,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat32bppBGR,
            gdip_format: PixelFormat32bppRGB,
            palette_type: WICBitmapPaletteTypeCustom,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat32bppBGRA,
            gdip_format: PixelFormat32bppARGB,
            palette_type: WICBitmapPaletteTypeCustom,
        },
        C2RustUnnamed_19 {
            wic_format: &raw const GUID_WICPixelFormat32bppPBGRA,
            gdip_format: PixelFormat32bppPARGB,
            palette_type: WICBitmapPaletteTypeCustom,
        },
        C2RustUnnamed_19 {
            wic_format: ::core::ptr::null::<WICPixelFormatGUID>(),
            gdip_format: 0,
            palette_type: WICBitmapPaletteTypeCustom,
        },
    ];

static mut image_format_dimensions: [image_format_dimension; 3] =
    [
        image_format_dimension {
            format: &raw const ImageFormatGIF,
            dimension: &raw const FrameDimensionTime,
        },
        image_format_dimension {
            format: &raw const ImageFormatIcon,
            dimension: &raw const FrameDimensionResolution,
        },
        image_format_dimension {
            format: ::core::ptr::null::<GUID>(),
            dimension: ::core::ptr::null::<GUID>(),
        },
    ];

static mut bmp_codecname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0B\0M\0P\0\0\0")
};

static mut bmp_extension: [WCHAR; 18] = unsafe {
    ::core::mem::transmute::<[u8; 36], [WCHAR; 18]>(
        *b"*\0.\0B\0M\0P\0;\0*\0.\0D\0I\0B\0;\0*\0.\0R\0L\0E\0\0\0",
    )
};

static mut bmp_mimetype: [WCHAR; 10] =
    unsafe { ::core::mem::transmute::<[u8; 20], [WCHAR; 10]>(*b"i\0m\0a\0g\0e\0/\0b\0m\0p\0\0\0") };

static mut bmp_format: [WCHAR; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"B\0M\0P\0\0\0") };

static mut bmp_sig_pattern: [BYTE; 2] = [
    0x42 as ::core::ffi::c_int as BYTE,
    0x4d as ::core::ffi::c_int as BYTE,
];

static mut bmp_sig_mask: [BYTE; 2] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut jpeg_codecname: [WCHAR; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [WCHAR; 14]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0J\0P\0E\0G\0\0\0")
};

static mut jpeg_extension: [WCHAR; 26] = unsafe {
    ::core::mem::transmute::<[u8; 52], [WCHAR; 26]>(
        *b"*\0.\0J\0P\0G\0;\0*\0.\0J\0P\0E\0G\0;\0*\0.\0J\0P\0E\0;\0*\0.\0J\0F\0I\0F\0\0\0",
    )
};

static mut jpeg_mimetype: [WCHAR; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [WCHAR; 11]>(*b"i\0m\0a\0g\0e\0/\0j\0p\0e\0g\0\0\0")
};

static mut jpeg_format: [WCHAR; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [WCHAR; 5]>(*b"J\0P\0E\0G\0\0\0") };

static mut jpeg_sig_pattern: [BYTE; 2] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xd8 as ::core::ffi::c_int as BYTE,
];

static mut jpeg_sig_mask: [BYTE; 2] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut gif_codecname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0G\0I\0F\0\0\0")
};

static mut gif_extension: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"*\0.\0G\0I\0F\0\0\0") };

static mut gif_mimetype: [WCHAR; 10] =
    unsafe { ::core::mem::transmute::<[u8; 20], [WCHAR; 10]>(*b"i\0m\0a\0g\0e\0/\0g\0i\0f\0\0\0") };

static mut gif_format: [WCHAR; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"G\0I\0F\0\0\0") };

static mut gif_sig_pattern: [BYTE; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [BYTE; 12]>(*b"GIF87aGIF89a") };

static mut gif_sig_mask: [BYTE; 12] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut tiff_codecname: [WCHAR; 14] = unsafe {
    ::core::mem::transmute::<[u8; 28], [WCHAR; 14]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0T\0I\0F\0F\0\0\0")
};

static mut tiff_extension: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"*\0.\0T\0I\0F\0F\0;\0*\0.\0T\0I\0F\0\0\0")
};

static mut tiff_mimetype: [WCHAR; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [WCHAR; 11]>(*b"i\0m\0a\0g\0e\0/\0t\0i\0f\0f\0\0\0")
};

static mut tiff_format: [WCHAR; 5] =
    unsafe { ::core::mem::transmute::<[u8; 10], [WCHAR; 5]>(*b"T\0I\0F\0F\0\0\0") };

static mut tiff_sig_pattern: [BYTE; 8] = [
    0x49 as ::core::ffi::c_int as BYTE,
    0x49 as ::core::ffi::c_int as BYTE,
    42 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x4d as ::core::ffi::c_int as BYTE,
    0x4d as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    42 as ::core::ffi::c_int as BYTE,
];

static mut tiff_sig_mask: [BYTE; 8] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut emf_codecname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0E\0M\0F\0\0\0")
};

static mut emf_extension: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"*\0.\0E\0M\0F\0\0\0") };

static mut emf_mimetype: [WCHAR; 12] = unsafe {
    ::core::mem::transmute::<[u8; 24], [WCHAR; 12]>(*b"i\0m\0a\0g\0e\0/\0x\0-\0e\0m\0f\0\0\0")
};

static mut emf_format: [WCHAR; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"E\0M\0F\0\0\0") };

static mut emf_sig_pattern: [BYTE; 4] = [
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut emf_sig_mask: [BYTE; 4] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut wmf_codecname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0W\0M\0F\0\0\0")
};

static mut wmf_extension: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"*\0.\0W\0M\0F\0\0\0") };

static mut wmf_mimetype: [WCHAR; 12] = unsafe {
    ::core::mem::transmute::<[u8; 24], [WCHAR; 12]>(*b"i\0m\0a\0g\0e\0/\0x\0-\0w\0m\0f\0\0\0")
};

static mut wmf_format: [WCHAR; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"W\0M\0F\0\0\0") };

static mut wmf_sig_pattern: [BYTE; 2] = [
    0xd7 as ::core::ffi::c_int as BYTE,
    0xcd as ::core::ffi::c_int as BYTE,
];

static mut wmf_sig_mask: [BYTE; 2] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut png_codecname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0P\0N\0G\0\0\0")
};

static mut png_extension: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"*\0.\0P\0N\0G\0\0\0") };

static mut png_mimetype: [WCHAR; 10] =
    unsafe { ::core::mem::transmute::<[u8; 20], [WCHAR; 10]>(*b"i\0m\0a\0g\0e\0/\0p\0n\0g\0\0\0") };

static mut png_format: [WCHAR; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"P\0N\0G\0\0\0") };

static mut png_sig_pattern: [BYTE; 8] = [
    137 as ::core::ffi::c_int as BYTE,
    80 as ::core::ffi::c_int as BYTE,
    78 as ::core::ffi::c_int as BYTE,
    71 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    26 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
];

static mut png_sig_mask: [BYTE; 8] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut ico_codecname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"B\0u\0i\0l\0t\0-\0i\0n\0 \0I\0C\0O\0\0\0")
};

static mut ico_extension: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"*\0.\0I\0C\0O\0\0\0") };

static mut ico_mimetype: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"i\0m\0a\0g\0e\0/\0x\0-\0i\0c\0o\0n\0\0\0")
};

static mut ico_format: [WCHAR; 4] =
    unsafe { ::core::mem::transmute::<[u8; 8], [WCHAR; 4]>(*b"I\0C\0O\0\0\0") };

static mut ico_sig_pattern: [BYTE; 4] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut ico_sig_mask: [BYTE; 4] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut codecs: [image_codec; 8] =
    [
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf400 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cab as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const bmp_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const bmp_format as *const WCHAR,
                FilenameExtension: &raw const bmp_extension as *const WCHAR,
                MimeType: &raw const bmp_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsEncoder as ::core::ffi::c_int
                    | ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportBitmap as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 1 as DWORD,
                SigSize: 2 as DWORD,
                SigPattern: &raw const bmp_sig_pattern as *const BYTE,
                SigMask: &raw const bmp_sig_mask as *const BYTE,
            },
            encode_func: Some(
                encode_image_BMP
                    as unsafe extern "C" fn(
                        *mut GpImage,
                        *mut IStream,
                        *const EncoderParameters,
                    ) -> GpStatus,
            ),
            decode_func: Some(
                decode_image_bmp
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: Some(
                select_frame_wic as unsafe extern "C" fn(*mut GpImage, UINT) -> GpStatus,
            ),
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf401 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cae as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const jpeg_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const jpeg_format as *const WCHAR,
                FilenameExtension: &raw const jpeg_extension as *const WCHAR,
                MimeType: &raw const jpeg_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsEncoder as ::core::ffi::c_int
                    | ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportBitmap as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 1 as DWORD,
                SigSize: 2 as DWORD,
                SigPattern: &raw const jpeg_sig_pattern as *const BYTE,
                SigMask: &raw const jpeg_sig_mask as *const BYTE,
            },
            encode_func: Some(
                encode_image_jpeg
                    as unsafe extern "C" fn(
                        *mut GpImage,
                        *mut IStream,
                        *const EncoderParameters,
                    ) -> GpStatus,
            ),
            decode_func: Some(
                decode_image_jpeg
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: Some(
                select_frame_wic as unsafe extern "C" fn(*mut GpImage, UINT) -> GpStatus,
            ),
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf402 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cb0 as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const gif_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const gif_format as *const WCHAR,
                FilenameExtension: &raw const gif_extension as *const WCHAR,
                MimeType: &raw const gif_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsEncoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportBitmap as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 2 as DWORD,
                SigSize: 6 as DWORD,
                SigPattern: &raw const gif_sig_pattern as *const BYTE,
                SigMask: &raw const gif_sig_mask as *const BYTE,
            },
            encode_func: Some(
                encode_image_gif
                    as unsafe extern "C" fn(
                        *mut GpImage,
                        *mut IStream,
                        *const EncoderParameters,
                    ) -> GpStatus,
            ),
            decode_func: Some(
                decode_image_gif
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: Some(
                select_frame_gif as unsafe extern "C" fn(*mut GpImage, UINT) -> GpStatus,
            ),
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf405 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cb1 as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const tiff_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const tiff_format as *const WCHAR,
                FilenameExtension: &raw const tiff_extension as *const WCHAR,
                MimeType: &raw const tiff_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsEncoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportBitmap as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 2 as DWORD,
                SigSize: 4 as DWORD,
                SigPattern: &raw const tiff_sig_pattern as *const BYTE,
                SigMask: &raw const tiff_sig_mask as *const BYTE,
            },
            encode_func: Some(
                encode_image_tiff
                    as unsafe extern "C" fn(
                        *mut GpImage,
                        *mut IStream,
                        *const EncoderParameters,
                    ) -> GpStatus,
            ),
            decode_func: Some(
                decode_image_tiff
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: Some(
                select_frame_wic as unsafe extern "C" fn(*mut GpImage, UINT) -> GpStatus,
            ),
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf403 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cac as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const emf_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const emf_format as *const WCHAR,
                FilenameExtension: &raw const emf_extension as *const WCHAR,
                MimeType: &raw const emf_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportVector as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 1 as DWORD,
                SigSize: 4 as DWORD,
                SigPattern: &raw const emf_sig_pattern as *const BYTE,
                SigMask: &raw const emf_sig_mask as *const BYTE,
            },
            encode_func: None,
            decode_func: Some(
                decode_image_emf
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: None,
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf404 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cad as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const wmf_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const wmf_format as *const WCHAR,
                FilenameExtension: &raw const wmf_extension as *const WCHAR,
                MimeType: &raw const wmf_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportVector as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 1 as DWORD,
                SigSize: 2 as DWORD,
                SigPattern: &raw const wmf_sig_pattern as *const BYTE,
                SigMask: &raw const wmf_sig_mask as *const BYTE,
            },
            encode_func: None,
            decode_func: Some(
                decode_image_wmf
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: None,
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf406 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3caf as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const png_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const png_format as *const WCHAR,
                FilenameExtension: &raw const png_extension as *const WCHAR,
                MimeType: &raw const png_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsEncoder as ::core::ffi::c_int
                    | ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportBitmap as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 1 as DWORD,
                SigSize: 8 as DWORD,
                SigPattern: &raw const png_sig_pattern as *const BYTE,
                SigMask: &raw const png_sig_mask as *const BYTE,
            },
            encode_func: Some(
                encode_image_png
                    as unsafe extern "C" fn(
                        *mut GpImage,
                        *mut IStream,
                        *const EncoderParameters,
                    ) -> GpStatus,
            ),
            decode_func: Some(
                decode_image_png
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: Some(
                select_frame_wic as unsafe extern "C" fn(*mut GpImage, UINT) -> GpStatus,
            ),
        },
        image_codec {
            info: ImageCodecInfo {
                Clsid: _GUID {
                    Data1: 0x557cf407 as ::core::ffi::c_int as ::core::ffi::c_uint,
                    Data2: 0x1a04 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                FormatID: _GUID {
                    Data1: 0xb96b3cab as ::core::ffi::c_uint,
                    Data2: 0x728 as ::core::ffi::c_ushort,
                    Data3: 0x11d3 as ::core::ffi::c_ushort,
                    Data4: [
                        0x9d as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
                        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
                    ],
                },
                CodecName: &raw const ico_codecname as *const WCHAR,
                DllName: ::core::ptr::null::<WCHAR>(),
                FormatDescription: &raw const ico_format as *const WCHAR,
                FilenameExtension: &raw const ico_extension as *const WCHAR,
                MimeType: &raw const ico_mimetype as *const WCHAR,
                Flags: (ImageCodecFlagsDecoder as ::core::ffi::c_int
                    | ImageCodecFlagsSupportBitmap as ::core::ffi::c_int
                    | ImageCodecFlagsBuiltin as ::core::ffi::c_int) as DWORD,
                Version: 1 as DWORD,
                SigCount: 1 as DWORD,
                SigSize: 4 as DWORD,
                SigPattern: &raw const ico_sig_pattern as *const BYTE,
                SigMask: &raw const ico_sig_mask as *const BYTE,
            },
            encode_func: None,
            decode_func: Some(
                decode_image_icon
                    as unsafe extern "C" fn(*mut IStream, *mut *mut GpImage) -> GpStatus,
            ),
            select_func: Some(
                select_frame_wic as unsafe extern "C" fn(*mut GpImage, UINT) -> GpStatus,
            ),
        },
    ];

pub const WMF_PLACEABLE_KEY: u32 = 0x9ac6cdd7;

pub const PropertyTagTypeSByte: u16 = 6;
pub const PropertyTagTypeSShort: u16 = 8;
pub const PropertyTagTypeFloat: u16 = 11;
pub const PropertyTagTypeDouble: u16 = 12;

#[repr(C)]
pub struct PixelFormatEntry {
    pub wic_format: *const WICPixelFormatGUID,
    pub gdip_format: PixelFormat,
    pub palette_type: WICBitmapPaletteType,
}
unsafe impl Sync for PixelFormatEntry {}

#[repr(C)]
pub struct image_format_dimension {
    pub format: *const GUID,
    pub dimension: *const GUID,
}
unsafe impl Sync for image_format_dimension {}

pub type metadata_reader_func = Option<unsafe extern "C" fn(bitmap: *mut GpBitmap, decoder: *mut IWICBitmapDecoder, frame: UINT)>;
pub type encode_image_func = Option<unsafe extern "C" fn(image: *mut GpImage, stream: *mut IStream, params: *const EncoderParameters) -> GpStatus>;
pub type decode_image_func = Option<unsafe extern "C" fn(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus>;
pub type select_image_func = Option<unsafe extern "C" fn(image: *mut GpImage, active_frame: UINT) -> GpStatus>;

const _: () = assert!(core::mem::offset_of!(WmfPlaceableFileHeader, Key) == 0);

#[repr(C)]
pub struct image_codec {
    pub info: ImageCodecInfo,
    pub encode_func: encode_image_func,
    pub decode_func: decode_image_func,
    pub select_func: select_image_func,
}

pub const BMP: i32 = 0;
pub const GIF: i32 = 2;
pub const TIFF: i32 = 3;
pub const EMF: i32 = 4;
pub const WMF: i32 = 5;
pub const ICO: i32 = 7;
pub const NUM_CODECS: i32 = 8;
pub type ImageFormat = i32;

// codecs, bmp_*/jpeg_*/gif_*/tiff_*/emf_*/wmf_*/png_*/ico_* file-scope data:
// defined exactly by c2rust's file-scope data -- intentionally not emitted here.

// GpStatus values InvalidParameter (2) and NotImplemented (3) come from the prelude.

#[inline]
unsafe extern "C" fn get_palette(frame: *mut IWICBitmapFrameDecode, palette_type: WICBitmapPaletteType) -> *mut ColorPalette {
    let mut hr: HRESULT = 0;
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut wic_palette: *mut IWICPalette = core::ptr::null_mut();
    let mut palette: *mut ColorPalette = core::ptr::null_mut();

    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION as UINT, &raw mut factory);
    if hr != S_OK {
        return core::ptr::null_mut();
    }

    hr = IWICImagingFactory_CreatePalette(factory, &raw mut wic_palette);
    if hr == S_OK {
        hr = WINCODEC_ERR_PALETTEUNAVAILABLE;
        if !frame.is_null() {
            hr = IWICBitmapFrameDecode_CopyPalette(frame, wic_palette);
        }
        if hr != S_OK && palette_type != 0 {
            WINE_TRACE!("using predefined palette %#x\n", palette_type as ::core::ffi::c_uint);
            hr = IWICPalette_InitializePredefined(wic_palette, palette_type, FALSE);
        }
        if hr == S_OK {
            let mut type_0: WICBitmapPaletteType = 0;
            let mut alpha: BOOL = 0;
            let mut count: UINT = 0;

            IWICPalette_GetColorCount(wic_palette, &raw mut count);
            palette = malloc(
                (2 as usize).wrapping_mul(core::mem::size_of::<UINT>())
                    .wrapping_add((count as usize).wrapping_mul(core::mem::size_of::<ARGB>())),
            ) as *mut ColorPalette;
            IWICPalette_GetColors(
                wic_palette,
                count,
                &raw mut (*palette).Entries as *mut ARGB as *mut WICColor,
                &raw mut (*palette).Count,
            );

            IWICPalette_GetType(wic_palette, &raw mut type_0);
            match type_0 as ::core::ffi::c_uint {
                10 | 11 | 12 => {
                    (*palette).Flags = PaletteFlagsGrayScale as ::core::ffi::c_int as UINT;
                }
                3 | 4 | 5 | 6 | 7 | 8 | 9 => {
                    (*palette).Flags = PaletteFlagsHalftone as ::core::ffi::c_int as UINT;
                }
                _ => {
                    (*palette).Flags = 0 as UINT;
                }
            }
            IWICPalette_HasAlpha(wic_palette, &raw mut alpha);
            if alpha != 0 {
                (*palette).Flags |= PaletteFlagsHasAlpha as ::core::ffi::c_int as UINT;
            }
        }
        IWICPalette_Release(wic_palette);
    }
    IWICImagingFactory_Release(factory);
    return palette;
}

unsafe extern "C" fn set_palette(frame: *mut IWICBitmapFrameEncode, palette: *mut ColorPalette) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut wic_palette: *mut IWICPalette = core::ptr::null_mut();

    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION as UINT, core::ptr::addr_of_mut!(factory));
    if hr < 0 {
        return hr;
    }

    hr = IWICImagingFactory_CreatePalette(factory, core::ptr::addr_of_mut!(wic_palette));
    IWICImagingFactory_Release(factory);
    if hr >= 0 {
        hr = IWICPalette_InitializeCustom(
            wic_palette,
            core::ptr::addr_of_mut!((*palette).Entries) as *mut UINT,
            (*palette).Count,
        );

        if hr >= 0 {
            hr = IWICBitmapFrameEncode_SetPalette(frame, wic_palette);
        }

        IWICPalette_Release(wic_palette);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapApplyEffect(
    bitmap: *mut GpBitmap,
    effect: *mut CGpEffect,
    roi: *mut RECT,
    useAuxData: BOOL,
    auxData: *mut *mut core::ffi::c_void,
    auxDataSize: *mut INT,
) -> GpStatus {
    // FIXME trace from the c2rust anchor: WINE_FIXME(...): stub
    if (*__wine_dbch___default).flags as i32 & (1i32 << __WINE_DBCL_FIXME as i32) != 0 {
        FIXME!(
            "(%p %p %p %d %p %p): stub\n",
            bitmap,
            effect,
            roi,
            useAuxData,
            auxData,
            auxDataSize
        );
    }
    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapCreateApplyEffect(
    inputBitmaps: *mut *mut GpBitmap,
    numInputs: INT,
    effect: *mut CGpEffect,
    roi: *mut RECT,
    outputRect: *mut RECT,
    outputBitmap: *mut *mut GpBitmap,
    useAuxData: BOOL,
    auxData: *mut *mut core::ffi::c_void,
    auxDataSize: *mut INT,
) -> GpStatus {
    FIXME!(
        "(%p %d %p %p %p %p %d %p %p): stub\n",
        inputBitmaps,
        numInputs,
        effect,
        roi,
        outputRect,
        outputBitmap,
        useAuxData,
        auxData,
        auxDataSize
    );
    return NotImplemented;
}

unsafe extern "C" fn getpixel_1bppIndexed(index: *mut BYTE, row: *const BYTE, x: UINT) {
    *index = ((((*row.add((x / 8) as usize)) as i32) >> (7 - (x % 8))) & 1) as BYTE;
}

unsafe extern "C" fn getpixel_4bppIndexed(index: *mut BYTE, row: *const BYTE, x: UINT) {
    if (x & 1) != 0 {
        *index = (*row.offset((x / 2) as isize) & 0xf) as BYTE;
    } else {
        *index = (*row.offset((x / 2) as isize) >> 4) as BYTE;
    }
}

unsafe extern "C" fn getpixel_8bppIndexed(index: *mut BYTE, row: *const BYTE, x: UINT) {
    *index = *row.offset(x as isize);
}

unsafe extern "C" fn getpixel_16bppGrayScale(r: *mut BYTE, g: *mut BYTE, b: *mut BYTE, a: *mut BYTE, row: *const BYTE, x: UINT) {
    *b = *row.offset(x.wrapping_mul(2 as UINT).wrapping_add(1 as UINT) as isize);
    *g = *b;
    *r = *g;
    *a = 255 as BYTE;
}

unsafe extern "C" fn getpixel_16bppRGB555(
    mut r: *mut BYTE,
    mut g: *mut BYTE,
    mut b: *mut BYTE,
    mut a: *mut BYTE,
    mut row: *const BYTE,
    mut x: UINT,
) {
    let mut pixel: WORD = *(row as *const WORD).offset(x as isize);
    *r = ((pixel as ::core::ffi::c_int >> 7 & 0xf8)
        | (pixel as ::core::ffi::c_int >> 12 & 0x7))
        as BYTE;
    *g = ((pixel as ::core::ffi::c_int >> 2 & 0xf8)
        | (pixel as ::core::ffi::c_int >> 6 & 0x7))
        as BYTE;
    *b = ((pixel as ::core::ffi::c_int) << 3 & 0xf8
        | (pixel as ::core::ffi::c_int >> 2 & 0x7))
        as BYTE;
    *a = 255 as BYTE;
}

unsafe extern "C" fn getpixel_16bppRGB565(
    mut r: *mut BYTE,
    mut g: *mut BYTE,
    mut b: *mut BYTE,
    mut a: *mut BYTE,
    mut row: *const BYTE,
    mut x: UINT,
) {
    let mut pixel: WORD = *(row as *const WORD).offset(x as isize);
    *r = ((pixel as ::core::ffi::c_int >> 8 & 0xf8)
        | (pixel as ::core::ffi::c_int >> 13 & 0x7))
        as BYTE;
    *g = ((pixel as ::core::ffi::c_int >> 3 & 0xfc)
        | (pixel as ::core::ffi::c_int >> 9 & 0x3))
        as BYTE;
    *b = (((pixel as ::core::ffi::c_int) << 3 & 0xf8)
        | (pixel as ::core::ffi::c_int >> 2 & 0x7))
        as BYTE;
    *a = 255 as BYTE;
}

unsafe extern "C" fn getpixel_16bppARGB1555(
    r: *mut BYTE,
    g: *mut BYTE,
    b: *mut BYTE,
    a: *mut BYTE,
    row: *const BYTE,
    x: UINT,
) {
    let mut pixel: WORD = *(row as *const WORD).offset(x as isize);
    *r = (((pixel as ::core::ffi::c_int) >> 7 & 0xf8)
        | ((pixel as ::core::ffi::c_int) >> 12 & 0x7))
        as BYTE;
    *g = (((pixel as ::core::ffi::c_int) >> 2 & 0xf8)
        | ((pixel as ::core::ffi::c_int) >> 6 & 0x7))
        as BYTE;
    *b = (((pixel as ::core::ffi::c_int) << 3 & 0xf8)
        | ((pixel as ::core::ffi::c_int) >> 2 & 0x7))
        as BYTE;
    if ((pixel as ::core::ffi::c_int) & 0x8000) == 0x8000 {
        *a = 255 as BYTE;
    } else {
        *a = 0 as BYTE;
    }
}

unsafe extern "C" fn getpixel_24bppRGB(
    r: *mut BYTE,
    g: *mut BYTE,
    b: *mut BYTE,
    a: *mut BYTE,
    row: *const BYTE,
    x: UINT,
) {
    *r = *row.offset((x * 3 + 2) as isize);
    *g = *row.offset((x * 3 + 1) as isize);
    *b = *row.offset((x * 3) as isize);
    *a = 255 as BYTE;
}

unsafe extern "C" fn getpixel_32bppRGB(
    r: *mut BYTE,
    g: *mut BYTE,
    b: *mut BYTE,
    a: *mut BYTE,
    row: *const BYTE,
    x: UINT,
) {
    *r = *row.offset(x.wrapping_mul(4 as UINT).wrapping_add(2 as UINT) as isize);
    *g = *row.offset(x.wrapping_mul(4 as UINT).wrapping_add(1 as UINT) as isize);
    *b = *row.offset(x.wrapping_mul(4 as UINT) as isize);
    *a = 255 as BYTE;
}

unsafe extern "C" fn getpixel_32bppARGB(
    r: *mut BYTE,
    g: *mut BYTE,
    b: *mut BYTE,
    a: *mut BYTE,
    row: *const BYTE,
    x: UINT,
) {
    *r = *row.offset(x.wrapping_mul(4 as UINT).wrapping_add(2 as UINT) as isize);
    *g = *row.offset(x.wrapping_mul(4 as UINT).wrapping_add(1 as UINT) as isize);
    *b = *row.offset(x.wrapping_mul(4 as UINT) as isize);
    *a = *row.offset(x.wrapping_mul(4 as UINT).wrapping_add(3 as UINT) as isize);
}

unsafe extern "C" fn getpixel_32bppPARGB(
    r: *mut BYTE,
    g: *mut BYTE,
    b: *mut BYTE,
    a: *mut BYTE,
    row: *const BYTE,
    x: UINT,
) {
    *a = *row.offset(x.wrapping_mul(4).wrapping_add(3) as isize);
    if *a as DWORD == 0 as DWORD {
        *r = *row.offset(x.wrapping_mul(4).wrapping_add(2) as isize);
        *g = *row.offset(x.wrapping_mul(4).wrapping_add(1) as isize);
        *b = *row.offset(x.wrapping_mul(4) as isize);
    } else {
        let scaled_q: DWORD = ((255 as DWORD) << 15) / (*a as DWORD);
        *r = (if *row.offset(x.wrapping_mul(4).wrapping_add(2) as isize) as DWORD
            > *a as DWORD
        {
            0xff as DWORD
        } else {
            (*row.offset(x.wrapping_mul(4).wrapping_add(2) as isize) as DWORD)
                .wrapping_mul(scaled_q)
                >> 15
        }) as BYTE;
        *g = (if *row.offset(x.wrapping_mul(4).wrapping_add(1) as isize) as DWORD
            > *a as DWORD
        {
            0xff as DWORD
        } else {
            (*row.offset(x.wrapping_mul(4).wrapping_add(1) as isize) as DWORD)
                .wrapping_mul(scaled_q)
                >> 15
        }) as BYTE;
        *b = (if *row.offset(x.wrapping_mul(4) as isize) as DWORD
            > *a as DWORD
        {
            0xff as DWORD
        } else {
            (*row.offset(x.wrapping_mul(4) as isize) as DWORD).wrapping_mul(scaled_q)
                >> 15
        }) as BYTE;
    }
}

unsafe extern "C" fn getpixel_48bppRGB(
    mut r: *mut BYTE,
    mut g: *mut BYTE,
    mut b: *mut BYTE,
    mut a: *mut BYTE,
    mut row: *const BYTE,
    mut x: UINT,
) {
    *r = *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(5 as UINT) as isize);
    *g = *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(3 as UINT) as isize);
    *b = *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(1 as UINT) as isize);
    *a = 255 as BYTE;
}

unsafe extern "C" fn getpixel_64bppARGB(
    r: *mut BYTE,
    g: *mut BYTE,
    b: *mut BYTE,
    a: *mut BYTE,
    row: *const BYTE,
    x: UINT,
) {
    *r = *row.offset(x.wrapping_mul(8 as UINT).wrapping_add(5 as UINT) as isize);
    *g = *row.offset(x.wrapping_mul(8 as UINT).wrapping_add(3 as UINT) as isize);
    *b = *row.offset(x.wrapping_mul(8 as UINT).wrapping_add(1 as UINT) as isize);
    *a = *row.offset(x.wrapping_mul(8 as UINT).wrapping_add(7 as UINT) as isize);
}

unsafe extern "C" fn getpixel_64bppPARGB(
    mut r: *mut BYTE,
    mut g: *mut BYTE,
    mut b: *mut BYTE,
    mut a: *mut BYTE,
    mut row: *const BYTE,
    mut x: UINT,
) {
    *a = *row.offset(x.wrapping_mul(8 as UINT).wrapping_add(7 as UINT) as isize);
    if *a as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        *b = 0 as BYTE;
        *g = *b;
        *r = *g;
    } else {
        *r = (*row.offset(x.wrapping_mul(8 as UINT).wrapping_add(5 as UINT) as isize)
            as ::core::ffi::c_int
            * 255 as ::core::ffi::c_int
            / *a as ::core::ffi::c_int) as BYTE;
        *g = (*row.offset(x.wrapping_mul(8 as UINT).wrapping_add(3 as UINT) as isize)
            as ::core::ffi::c_int
            * 255 as ::core::ffi::c_int
            / *a as ::core::ffi::c_int) as BYTE;
        *b = (*row.offset(x.wrapping_mul(8 as UINT).wrapping_add(1 as UINT) as isize)
            as ::core::ffi::c_int
            * 255 as ::core::ffi::c_int
            / *a as ::core::ffi::c_int) as BYTE;
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapGetPixel(
    bitmap: *mut GpBitmap,
    x: INT,
    y: INT,
    color: *mut ARGB,
) -> GpStatus {
    let mut r: BYTE = 0;
    let mut g: BYTE = 0;
    let mut b: BYTE = 0;
    let mut a: BYTE = 0;
    let mut index: BYTE = 0;
    let mut row: *mut BYTE = core::ptr::null_mut::<BYTE>();

    if bitmap.is_null()
        || color.is_null()
        || x < 0
        || y < 0
        || x >= (*bitmap).width
        || y >= (*bitmap).height
    {
        return InvalidParameter;
    }

    row = (*bitmap).bits.offset(((*bitmap).stride * y) as isize);

    match (*bitmap).format {
        PixelFormat1bppIndexed => {
            getpixel_1bppIndexed(&raw mut index, row, x as UINT);
        }
        PixelFormat4bppIndexed => {
            getpixel_4bppIndexed(&raw mut index, row, x as UINT);
        }
        PixelFormat8bppIndexed => {
            getpixel_8bppIndexed(&raw mut index, row, x as UINT);
        }
        PixelFormat16bppGrayScale => {
            getpixel_16bppGrayScale(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat16bppRGB555 => {
            getpixel_16bppRGB555(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat16bppRGB565 => {
            getpixel_16bppRGB565(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat16bppARGB1555 => {
            getpixel_16bppARGB1555(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat24bppRGB => {
            getpixel_24bppRGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat32bppRGB => {
            getpixel_32bppRGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat32bppARGB => {
            getpixel_32bppARGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat32bppPARGB => {
            getpixel_32bppPARGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat48bppRGB => {
            getpixel_48bppRGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat64bppARGB => {
            getpixel_64bppARGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        PixelFormat64bppPARGB => {
            getpixel_64bppPARGB(&raw mut r, &raw mut g, &raw mut b, &raw mut a, row, x as UINT);
        }
        _ => {
            FIXME!(
                "not implemented for format 0x%x\n",
                (*bitmap).format
            );
            return NotImplemented;
        }
    }

    if (*bitmap).format as INT & PixelFormatIndexed != 0 {
        *color = *(&raw mut (*(*bitmap).image.palette).Entries as *mut ARGB).offset(index as isize);
    } else {
        *color = ((a as ARGB) << 24
            | (r as ARGB) << 16
            | (g as ARGB) << 8
            | b as ARGB) as ARGB;
    }

    return Ok_0;
}

unsafe extern "C" fn absdiff(x: u32, y: u32) -> u32 {
    return if x > y { x.wrapping_sub(y) } else { y.wrapping_sub(x) };
}

unsafe extern "C" fn get_palette_index(mut r: BYTE, mut g: BYTE, mut b: BYTE, mut a: BYTE, mut palette: *mut ColorPalette) -> UINT {
    let mut index: BYTE = 0 as BYTE;
    let mut best_distance: ::core::ffi::c_int = 0x7fff as ::core::ffi::c_int;
    let mut distance: ::core::ffi::c_int;
    let mut i: UINT;

    if palette.is_null() {
        return 0 as UINT;
    }
    i = 0 as UINT;
    while i < (*palette).Count {
        let mut color: ARGB = *(core::ptr::addr_of_mut!((*palette).Entries) as *mut ARGB).offset(i as isize);
        distance = (absdiff(b as UINT, (color & 0xff) as UINT)
            .wrapping_add(absdiff(g as UINT, ((color >> 8) & 0xff) as UINT))
            .wrapping_add(absdiff(r as UINT, ((color >> 16) & 0xff) as UINT))
            .wrapping_add(absdiff(a as UINT, ((color >> 24) & 0xff) as UINT)))
            as ::core::ffi::c_int;
        if distance < best_distance {
            best_distance = distance;
            index = i as BYTE;
        }
        i = i.wrapping_add(1);
    }
    return index as UINT;
}

unsafe extern "C" fn setpixel_8bppIndexed(
    r: BYTE,
    g: BYTE,
    b: BYTE,
    a: BYTE,
    row: *mut BYTE,
    x: UINT,
    palette: *mut ColorPalette,
) {
    let index: BYTE = get_palette_index(r, g, b, a, palette) as BYTE;
    *row.offset(x as isize) = index;
}

unsafe extern "C" fn setpixel_1bppIndexed(
    mut r: BYTE,
    mut g: BYTE,
    mut b: BYTE,
    mut a: BYTE,
    mut row: *mut BYTE,
    mut x: UINT,
    mut palette: *mut ColorPalette,
) {
    *row.offset((x / 8) as isize) = ((*row.offset((x / 8) as isize) as ::core::ffi::c_int
        & !(1 << (7 - x % 8)))
        as UINT
        | get_palette_index(r, g, b, a, palette) << (7 - x % 8))
        as BYTE;
}

unsafe extern "C" fn setpixel_4bppIndexed(
    r: BYTE,
    g: BYTE,
    b: BYTE,
    a: BYTE,
    row: *mut BYTE,
    x: UINT,
    palette: *mut ColorPalette,
) {
    if (x & 1) != 0 {
        *row.offset((x / 2) as isize) = (((*row.offset((x / 2) as isize) as UINT) & 0xf0) | get_palette_index(r, g, b, a, palette) as UINT) as BYTE;
    } else {
        *row.offset((x / 2) as isize) = (((*row.offset((x / 2) as isize) as UINT) & 0x0f) | (get_palette_index(r, g, b, a, palette) as UINT) << 4) as BYTE;
    }
}

unsafe extern "C" fn setpixel_16bppGrayScale(
    mut r: BYTE,
    mut g: BYTE,
    mut b: BYTE,
    mut a: BYTE,
    mut row: *mut BYTE,
    mut x: UINT,
) {
    *(row as *mut WORD).add(x as usize) =
        ((r as i32 + g as i32 + b as i32) * 85) as WORD;
}

unsafe extern "C" fn setpixel_16bppRGB555(
    mut r: BYTE,
    mut g: BYTE,
    mut b: BYTE,
    mut a: BYTE,
    mut row: *mut BYTE,
    mut x: UINT,
) {
    *(row as *mut WORD).offset(x as isize) = ((r as ::core::ffi::c_int) << 7 & 0x7c00
        | (g as ::core::ffi::c_int) << 2 & 0x03e0
        | b as ::core::ffi::c_int >> 3 & 0x001f)
        as WORD;
}

unsafe extern "C" fn setpixel_16bppRGB565(r: BYTE, g: BYTE, b: BYTE, a: BYTE, row: *mut BYTE, x: UINT) {
    *(row as *mut WORD).offset(x as isize) = ((r as ::core::ffi::c_int) << 8 & 0xf800
        | (g as ::core::ffi::c_int) << 3 & 0x07e0
        | b as ::core::ffi::c_int >> 3 & 0x001f) as WORD;
}

unsafe extern "C" fn setpixel_16bppARGB1555(r: BYTE, g: BYTE, b: BYTE, a: BYTE, row: *mut BYTE, x: UINT) {
    *(row as *mut WORD).add(x as usize) = (((a as i32) << 8 & 0x8000)
        | ((r as i32) << 7 & 0x7c00)
        | ((g as i32) << 2 & 0x03e0)
        | ((b as i32) >> 3 & 0x001f)) as WORD;
}

unsafe extern "C" fn setpixel_24bppRGB(r: BYTE, g: BYTE, b: BYTE, a: BYTE, row: *mut BYTE, x: UINT) {
    *row.offset(x.wrapping_mul(3).wrapping_add(2) as isize) = r;
    *row.offset(x.wrapping_mul(3).wrapping_add(1) as isize) = g;
    *row.offset(x.wrapping_mul(3) as isize) = b;
}

unsafe extern "C" fn setpixel_32bppRGB(r: BYTE, g: BYTE, b: BYTE, a: BYTE, row: *mut BYTE, x: UINT) {
    *(row as *mut DWORD).add(x as usize) = ((r as DWORD) << 16) | ((g as DWORD) << 8) | (b as DWORD);
}

unsafe extern "C" fn setpixel_32bppARGB(mut r: BYTE, mut g: BYTE, mut b: BYTE, mut a: BYTE, mut row: *mut BYTE, mut x: UINT) {
    *(row as *mut DWORD).offset(x as isize) = ((a as ::core::ffi::c_int) << 24 | (r as ::core::ffi::c_int) << 16 | (g as ::core::ffi::c_int) << 8 | b as ::core::ffi::c_int) as DWORD;
}

unsafe extern "C" fn setpixel_32bppPARGB(
    mut r: BYTE,
    mut g: BYTE,
    mut b: BYTE,
    mut a: BYTE,
    mut row: *mut BYTE,
    mut x: UINT,
) {
    r = ((r as ::core::ffi::c_int * a as ::core::ffi::c_int + 127)
        / 255) as BYTE;
    g = ((g as ::core::ffi::c_int * a as ::core::ffi::c_int + 127)
        / 255) as BYTE;
    b = ((b as ::core::ffi::c_int * a as ::core::ffi::c_int + 127)
        / 255) as BYTE;
    *(row as *mut DWORD).offset(x as isize) = ((a as DWORD) << 24)
        | ((r as DWORD) << 16)
        | ((g as DWORD) << 8)
        | (b as DWORD);
}

unsafe extern "C" fn setpixel_48bppRGB(
    r: BYTE,
    g: BYTE,
    b: BYTE,
    a: BYTE,
    row: *mut BYTE,
    x: UINT,
) {
    *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(4 as UINT) as isize) = r;
    *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(5 as UINT) as isize) = r;
    *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(2 as UINT) as isize) = g;
    *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(3 as UINT) as isize) = g;
    *row.offset(x.wrapping_mul(6 as UINT) as isize) = b;
    *row.offset(x.wrapping_mul(6 as UINT).wrapping_add(1 as UINT) as isize) = b;
}

unsafe extern "C" fn setpixel_64bppARGB(r: BYTE, g: BYTE, b: BYTE, a: BYTE, row: *mut BYTE, x: UINT) {
    let mut a64: UINT64 = a as UINT64;
    let mut r64: UINT64 = r as UINT64;
    let mut g64: UINT64 = g as UINT64;
    let mut b64: UINT64 = b as UINT64;
    *(row as *mut UINT64).offset(x as isize) = (a64 << 56)
        | (a64 << 48)
        | (r64 << 40)
        | (r64 << 32)
        | (g64 << 24)
        | (g64 << 16)
        | (b64 << 8)
        | b64;
}

unsafe extern "C" fn setpixel_64bppPARGB(r: BYTE, g: BYTE, b: BYTE, a: BYTE, row: *mut BYTE, x: UINT) {
    let mut a64: UINT64 = 0;
    let mut r64: UINT64 = 0;
    let mut g64: UINT64 = 0;
    let mut b64: UINT64 = 0;
    a64 = ((a as i32) * (257 as i32)) as UINT64;
    r64 = ((r as i32) * (a as i32) / (255 as i32)) as UINT64;
    g64 = ((g as i32) * (a as i32) / (255 as i32)) as UINT64;
    b64 = ((b as i32) * (a as i32) / (255 as i32)) as UINT64;
    *(row as *mut UINT64).offset(x as isize) = (a64 << 48)
        | (r64 << 32)
        | (g64 << 16)
        | b64;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapSetPixel(
    bitmap: *mut GpBitmap,
    x: INT,
    y: INT,
    color: ARGB,
) -> GpStatus {
    let mut a: BYTE;
    let mut r: BYTE;
    let mut g: BYTE;
    let mut b: BYTE;
    let mut row: *mut BYTE;

    if bitmap.is_null() || x < 0 || y < 0 || x >= (*bitmap).width || y >= (*bitmap).height {
        return InvalidParameter;
    }

    a = (color >> 24) as BYTE;
    r = (color >> 16) as BYTE;
    g = (color >> 8) as BYTE;
    b = color as BYTE;

    row = (*bitmap).bits.offset(((*bitmap).stride * y) as isize);

    match (*bitmap).format {
        PixelFormat16bppGrayScale => {
            setpixel_16bppGrayScale(r, g, b, a, row, x as UINT);
        }
        PixelFormat16bppRGB555 => {
            setpixel_16bppRGB555(r, g, b, a, row, x as UINT);
        }
        PixelFormat16bppRGB565 => {
            setpixel_16bppRGB565(r, g, b, a, row, x as UINT);
        }
        PixelFormat16bppARGB1555 => {
            setpixel_16bppARGB1555(r, g, b, a, row, x as UINT);
        }
        PixelFormat24bppRGB => {
            setpixel_24bppRGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat32bppRGB => {
            setpixel_32bppRGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat32bppARGB => {
            setpixel_32bppARGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat32bppPARGB => {
            setpixel_32bppPARGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat48bppRGB => {
            setpixel_48bppRGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat64bppARGB => {
            setpixel_64bppARGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat64bppPARGB => {
            setpixel_64bppPARGB(r, g, b, a, row, x as UINT);
        }
        PixelFormat8bppIndexed => {
            setpixel_8bppIndexed(r, g, b, a, row, x as UINT, (*bitmap).image.palette);
        }
        PixelFormat4bppIndexed => {
            setpixel_4bppIndexed(r, g, b, a, row, x as UINT, (*bitmap).image.palette);
        }
        PixelFormat1bppIndexed => {
            setpixel_1bppIndexed(r, g, b, a, row, x as UINT, (*bitmap).image.palette);
        }
        _ => {
            FIXME!("not implemented for format 0x%x\n", (*bitmap).format);
            return NotImplemented;
        }
    }

    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn convert_pixels(
    mut width: INT,
    mut height: INT,
    mut dst_stride: INT,
    mut dst_bits: *mut BYTE,
    mut dst_format: PixelFormat,
    mut dst_palette: *mut ColorPalette,
    mut src_stride: INT,
    mut src_bits: *const BYTE,
    mut src_format: PixelFormat,
    mut src_palette: *mut ColorPalette,
) -> GpStatus {
    let mut x: INT = 0;
    let mut y: INT = 0;

    if src_format == dst_format
        || (dst_format == PixelFormat32bppRGB && PIXELFORMATBPP!(src_format) == 32)
    {
        let mut widthbytes: UINT = (PIXELFORMATBPP!(src_format) as INT * width / 8) as UINT;
        y = 0;
        while y < height {
            memcpy(
                dst_bits.offset((dst_stride * y) as isize) as *mut core::ffi::c_void,
                src_bits.offset((src_stride * y) as isize) as *const core::ffi::c_void,
                widthbytes as usize,
            );
            y += 1;
        }
        return Ok_0;
    }

    macro_rules! convert_indexed_to_rgb {
        ($get:ident, $set:ident) => {{
            y = 0;
            while y < height {
                x = 0;
                while x < width {
                    let mut index: BYTE = 0;
                    let mut argb: ARGB = 0;
                    let color: *mut BYTE = &raw mut argb as *mut BYTE;
                    $get(&raw mut index, src_bits.offset((src_stride * y) as isize), x as UINT);
                    argb = if !src_palette.is_null() && (index as UINT) < (*src_palette).Count {
                        *(&raw mut (*src_palette).Entries as *mut ARGB).offset(index as isize)
                    } else {
                        0 as ARGB
                    };
                    $set(
                        *color.offset(2),
                        *color.offset(1),
                        *color.offset(0),
                        *color.offset(3),
                        dst_bits.offset((dst_stride * y) as isize),
                        x as UINT,
                    );
                    x += 1;
                }
                y += 1;
            }
            return Ok_0;
        }};
    }

    macro_rules! convert_indexed_to_indexed {
        ($get:ident, $set:ident) => {{
            y = 0;
            while y < height {
                x = 0;
                while x < width {
                    let mut index: BYTE = 0;
                    let mut argb: ARGB = 0;
                    let color: *mut BYTE = &raw mut argb as *mut BYTE;
                    $get(&raw mut index, src_bits.offset((src_stride * y) as isize), x as UINT);
                    argb = if !src_palette.is_null() && (index as UINT) < (*src_palette).Count {
                        *(&raw mut (*src_palette).Entries as *mut ARGB).offset(index as isize)
                    } else {
                        0 as ARGB
                    };
                    $set(
                        *color.offset(2),
                        *color.offset(1),
                        *color.offset(0),
                        *color.offset(3),
                        dst_bits.offset((dst_stride * y) as isize),
                        x as UINT,
                        dst_palette,
                    );
                    x += 1;
                }
                y += 1;
            }
            return Ok_0;
        }};
    }

    macro_rules! convert_rgb_to_rgb {
        ($get:ident, $set:ident) => {{
            y = 0;
            while y < height {
                x = 0;
                while x < width {
                    let mut r: BYTE = 0;
                    let mut g: BYTE = 0;
                    let mut b: BYTE = 0;
                    let mut a: BYTE = 0;
                    $get(
                        &raw mut r,
                        &raw mut g,
                        &raw mut b,
                        &raw mut a,
                        src_bits.offset((src_stride * y) as isize),
                        x as UINT,
                    );
                    $set(r, g, b, a, dst_bits.offset((dst_stride * y) as isize), x as UINT);
                    x += 1;
                }
                y += 1;
            }
            return Ok_0;
        }};
    }

    macro_rules! convert_rgb_to_indexed {
        ($get:ident, $set:ident) => {{
            y = 0;
            while y < height {
                x = 0;
                while x < width {
                    let mut r: BYTE = 0;
                    let mut g: BYTE = 0;
                    let mut b: BYTE = 0;
                    let mut a: BYTE = 0;
                    $get(
                        &raw mut r,
                        &raw mut g,
                        &raw mut b,
                        &raw mut a,
                        src_bits.offset((src_stride * y) as isize),
                        x as UINT,
                    );
                    $set(
                        r,
                        g,
                        b,
                        a,
                        dst_bits.offset((dst_stride * y) as isize),
                        x as UINT,
                        dst_palette,
                    );
                    x += 1;
                }
                y += 1;
            }
            return Ok_0;
        }};
    }

    match src_format {
        PixelFormat1bppIndexed => match dst_format {
            PixelFormat4bppIndexed => convert_indexed_to_indexed!(getpixel_1bppIndexed, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_indexed_to_indexed!(getpixel_1bppIndexed, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_indexed_to_rgb!(getpixel_1bppIndexed, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat4bppIndexed => match dst_format {
            PixelFormat1bppIndexed => convert_indexed_to_indexed!(getpixel_4bppIndexed, setpixel_1bppIndexed),
            PixelFormat8bppIndexed => convert_indexed_to_indexed!(getpixel_4bppIndexed, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_indexed_to_rgb!(getpixel_4bppIndexed, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat8bppIndexed => match dst_format {
            PixelFormat1bppIndexed => convert_indexed_to_indexed!(getpixel_8bppIndexed, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_indexed_to_indexed!(getpixel_8bppIndexed, setpixel_4bppIndexed),
            PixelFormat16bppGrayScale => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_indexed_to_rgb!(getpixel_8bppIndexed, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat16bppGrayScale => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_16bppGrayScale, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_16bppGrayScale, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_16bppGrayScale, setpixel_8bppIndexed),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_16bppGrayScale, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat16bppRGB555 => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_16bppRGB555, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_16bppRGB555, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_16bppRGB555, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_16bppGrayScale),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_16bppRGB555, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat16bppRGB565 => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_16bppRGB565, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_16bppRGB565, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_16bppRGB565, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_16bppRGB555),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_16bppRGB565, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat16bppARGB1555 => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_16bppARGB1555, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_16bppARGB1555, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_16bppARGB1555, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_16bppRGB565),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_16bppARGB1555, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat24bppRGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_24bppRGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_24bppRGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_24bppRGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_16bppARGB1555),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_24bppRGB, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat32bppRGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_32bppRGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_32bppRGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_32bppRGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_24bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_32bppRGB, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat32bppARGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_32bppARGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_32bppARGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_32bppARGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_24bppRGB),
            PixelFormat32bppPARGB => {
                convert_32bppARGB_to_32bppPARGB(
                    width as UINT,
                    height as UINT,
                    dst_bits,
                    dst_stride,
                    src_bits,
                    src_stride,
                );
                return Ok_0;
            }
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_32bppARGB, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat32bppPARGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_32bppPARGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_32bppPARGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_32bppPARGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_32bppARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_32bppPARGB, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat48bppRGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_48bppRGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_48bppRGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_48bppRGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_32bppPARGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_48bppRGB, setpixel_64bppARGB),
            _ => {}
        },
        PixelFormat64bppARGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_64bppARGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_64bppARGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_64bppARGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_64bppARGB, setpixel_48bppRGB),
            _ => {}
        },
        PixelFormat64bppPARGB => match dst_format {
            PixelFormat1bppIndexed => convert_rgb_to_indexed!(getpixel_64bppPARGB, setpixel_1bppIndexed),
            PixelFormat4bppIndexed => convert_rgb_to_indexed!(getpixel_64bppPARGB, setpixel_4bppIndexed),
            PixelFormat8bppIndexed => convert_rgb_to_indexed!(getpixel_64bppPARGB, setpixel_8bppIndexed),
            PixelFormat16bppGrayScale => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_16bppGrayScale),
            PixelFormat16bppRGB555 => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_16bppRGB555),
            PixelFormat16bppRGB565 => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_16bppRGB565),
            PixelFormat16bppARGB1555 => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_16bppARGB1555),
            PixelFormat24bppRGB => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_24bppRGB),
            PixelFormat32bppRGB => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_32bppRGB),
            PixelFormat32bppARGB => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_32bppARGB),
            PixelFormat32bppPARGB => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_32bppPARGB),
            PixelFormat48bppRGB => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_48bppRGB),
            PixelFormat64bppARGB => convert_rgb_to_rgb!(getpixel_64bppPARGB, setpixel_64bppARGB),
            _ => {}
        },
        _ => {}
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapLockBits(
    bitmap: *mut GpBitmap,
    rect: *const GpRect,
    flags: UINT,
    format: PixelFormat,
    lockeddata: *mut BitmapData,
) -> GpStatus {
    let mut bitspp: INT = PIXELFORMATBPP!(format);
    let mut act_rect: GpRect = GpRect { X: 0, Y: 0, Width: 0, Height: 0 };
    let mut stat: GpStatus;

    if lockeddata.is_null() || bitmap.is_null() {
        return InvalidParameter;
    }
    if image_lock(&raw mut (*bitmap).image) == 0 {
        return ObjectBusy;
    }

    if !rect.is_null() {
        if (*rect).X < 0
            || (*rect).Y < 0
            || (*rect).X + (*rect).Width > (*bitmap).width
            || (*rect).Y + (*rect).Height > (*bitmap).height
            || flags == 0
        {
            image_unlock(&raw mut (*bitmap).image);
            return InvalidParameter;
        }

        act_rect = *rect;
    } else {
        act_rect.Y = 0 as INT;
        act_rect.X = act_rect.Y;
        act_rect.Width = (*bitmap).width;
        act_rect.Height = (*bitmap).height;
    }

    if (*bitmap).lockmode as u64 != 0 {
        WARN!("bitmap is already locked and cannot be locked again\n");
        image_unlock(&raw mut (*bitmap).image);
        return WrongState;
    }

    if !(*bitmap).bits.is_null()
        && (*bitmap).format == format
        && (flags & (ImageLockModeUserInputBuf as UINT)) == 0
    {
        (*lockeddata).Width = act_rect.Width as UINT;
        (*lockeddata).Height = act_rect.Height as UINT;
        (*lockeddata).PixelFormat = format;
        (*lockeddata).Reserved = flags as UINT_PTR;
        (*lockeddata).Stride = (*bitmap).stride;
        (*lockeddata).Scan0 = (*bitmap)
            .bits
            .offset(((bitspp / 8) * act_rect.X) as isize)
            .offset(((*bitmap).stride * act_rect.Y) as isize)
            as *mut core::ffi::c_void;

        (*bitmap).lockmode = (flags | ImageLockModeRead as UINT) as ImageLockMode;

        image_unlock(&raw mut (*bitmap).image);
        return Ok_0;
    }

    /* Make sure we can convert to the requested format. */
    if (flags & ImageLockModeRead as UINT) != 0 {
        stat = convert_pixels(
            0,
            0,
            0,
            core::ptr::null_mut::<BYTE>(),
            format,
            core::ptr::null_mut::<ColorPalette>(),
            0,
            core::ptr::null::<BYTE>(),
            (*bitmap).format,
            core::ptr::null_mut::<ColorPalette>(),
        );
        if stat == NotImplemented {
            image_unlock(&raw mut (*bitmap).image);
            return NotImplemented;
        }
    }

    /* If we're opening for writing, make sure we'll be able to write back in
     * the original format. */
    if (flags & ImageLockModeWrite as UINT) != 0 {
        stat = convert_pixels(
            0,
            0,
            0,
            core::ptr::null_mut::<BYTE>(),
            (*bitmap).format,
            core::ptr::null_mut::<ColorPalette>(),
            0,
            core::ptr::null::<BYTE>(),
            format,
            core::ptr::null_mut::<ColorPalette>(),
        );
        if stat == NotImplemented {
            image_unlock(&raw mut (*bitmap).image);
            return NotImplemented;
        }
    }

    (*lockeddata).Width = act_rect.Width as UINT;
    (*lockeddata).Height = act_rect.Height as UINT;
    (*lockeddata).PixelFormat = format;
    (*lockeddata).Reserved = flags as UINT_PTR;

    if (flags & (ImageLockModeUserInputBuf as UINT)) == 0 {
        (*lockeddata).Stride = ((((act_rect.Width * bitspp + 7)
            / 8)
            + 3)
            & !3) as INT;

        (*bitmap).bitmapbits = calloc(
            (*lockeddata).Stride as usize,
            act_rect.Height as usize,
        ) as *mut BYTE;

        if (*bitmap).bitmapbits.is_null() {
            image_unlock(&raw mut (*bitmap).image);
            return OutOfMemory;
        }

        (*lockeddata).Scan0 = (*bitmap).bitmapbits as *mut core::ffi::c_void;
    }

    if (flags & ImageLockModeRead as UINT) != 0 {
        static mut fixme: BOOL = FALSE;

        if fixme == 0
            && (PIXELFORMATBPP!((*bitmap).format) * act_rect.X) % 8
                != 0
        {
            FIXME!("Cannot copy rows that don't start at a whole byte.\n");
            fixme = TRUE;
        }

        stat = convert_pixels(
            act_rect.Width,
            act_rect.Height,
            (*lockeddata).Stride,
            (*lockeddata).Scan0 as *mut BYTE,
            format,
            (*bitmap).image.palette,
            (*bitmap).stride,
            (*bitmap)
                .bits
                .offset(((*bitmap).stride * act_rect.Y) as isize)
                .offset(
                    ((PIXELFORMATBPP!((*bitmap).format) * act_rect.X)
                        / 8) as isize,
                ),
            (*bitmap).format,
            (*bitmap).image.palette,
        );

        if stat != Ok_0 {
            free((*bitmap).bitmapbits as *mut core::ffi::c_void);
            (*bitmap).bitmapbits = core::ptr::null_mut::<BYTE>();
            image_unlock(&raw mut (*bitmap).image);
            return stat;
        }
    }

    (*bitmap).lockmode = (flags | ImageLockModeRead as UINT) as ImageLockMode;
    (*bitmap).lockx = act_rect.X;
    (*bitmap).locky = act_rect.Y;

    image_unlock(&raw mut (*bitmap).image);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapSetResolution(
    mut bitmap: *mut GpBitmap,
    mut xdpi: REAL,
    mut ydpi: REAL,
) -> GpStatus {
    WINE_TRACE!("(%p, %.2f, %.2f)\n", bitmap, xdpi as ::core::ffi::c_double, ydpi as ::core::ffi::c_double);
    if bitmap.is_null()
        || xdpi as ::core::ffi::c_double == 0.0f64
        || ydpi as ::core::ffi::c_double == 0.0f64
    {
        return InvalidParameter;
    }
    (*bitmap).image.xres = xdpi;
    (*bitmap).image.yres = ydpi;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapUnlockBits(
    bitmap: *mut GpBitmap,
    lockeddata: *mut BitmapData,
) -> GpStatus {
    let mut stat: GpStatus;
    static mut fixme: BOOL = FALSE;

    if bitmap.is_null() || lockeddata.is_null() {
        return InvalidParameter;
    }
    if image_lock(core::ptr::addr_of_mut!((*bitmap).image)) == 0 {
        return ObjectBusy;
    }

    if (*bitmap).lockmode as u64 == 0 {
        image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
        return WrongState;
    }

    if ((*lockeddata).Reserved & (ImageLockModeWrite as UINT_PTR)) == 0 {
        (*bitmap).lockmode = 0 as ImageLockMode;
        free((*bitmap).bitmapbits as *mut core::ffi::c_void);
        (*bitmap).bitmapbits = core::ptr::null_mut::<BYTE>();
        image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
        return Ok_0;
    }

    if (*bitmap).bitmapbits.is_null()
        && ((*lockeddata).Reserved & (ImageLockModeUserInputBuf as UINT_PTR)) == 0
    {
        (*bitmap).lockmode = 0 as ImageLockMode;
        image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
        return Ok_0;
    }

    if fixme == 0
        && ((PIXELFORMATBPP!((*bitmap).format) as INT * (*bitmap).lockx) % 8)
            != 0
    {
        fixme = TRUE;
    }

    /* FIXME: Pass src_palette generated from lockeddata->PixelFormat. */
    stat = convert_pixels(
        (*lockeddata).Width as INT,
        (*lockeddata).Height as INT,
        (*bitmap).stride,
        (*bitmap)
            .bits
            .offset(((*bitmap).stride * (*bitmap).locky) as isize)
            .offset(
                ((PIXELFORMATBPP!((*bitmap).format) as INT * (*bitmap).lockx)
                    / 8) as isize,
            ),
        (*bitmap).format,
        (*bitmap).image.palette,
        (*lockeddata).Stride,
        (*lockeddata).Scan0 as *const BYTE,
        (*lockeddata).PixelFormat,
        core::ptr::null_mut::<ColorPalette>(),
    );

    if stat != Ok_0 {
        ERR!("failed to convert pixels; this should never happen\n");
    }

    free((*bitmap).bitmapbits as *mut core::ffi::c_void);
    (*bitmap).bitmapbits = core::ptr::null_mut::<BYTE>();
    (*bitmap).lockmode = 0 as ImageLockMode;

    image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneBitmapArea(
    mut x: REAL,
    mut y: REAL,
    mut width: REAL,
    mut height: REAL,
    mut format: PixelFormat,
    mut srcBitmap: *mut GpBitmap,
    mut dstBitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut area: Rect = Rect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("(%f,%f,%f,%f,0x%x,%p,%p)\n", x as core::ffi::c_double, y as core::ffi::c_double, width as core::ffi::c_double, height as core::ffi::c_double, format, srcBitmap, dstBitmap);
    if srcBitmap.is_null()
        || dstBitmap.is_null()
        || (*srcBitmap).image.type_ as core::ffi::c_uint
            != ImageTypeBitmap as core::ffi::c_int as core::ffi::c_uint
        || x < 0.0
        || y < 0.0
        || x + width > (*srcBitmap).width as REAL
        || y + height > (*srcBitmap).height as REAL
    {
        WINE_TRACE!("<-- InvalidParameter\n");
        return InvalidParameter;
    }
    if format == PixelFormatDontCare {
        format = (*srcBitmap).format;
    }
    area.X = gdip_round(x);
    area.Y = gdip_round(y);
    area.Width = gdip_round(width);
    area.Height = gdip_round(height);

    stat = GdipCreateBitmapFromScan0(
        area.Width,
        area.Height,
        0,
        format,
        core::ptr::null_mut::<BYTE>(),
        dstBitmap,
    );
    if stat as core::ffi::c_uint == Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        memcpy(
            core::ptr::addr_of_mut!((**dstBitmap).image.format) as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*srcBitmap).image.format) as *const core::ffi::c_void,
            core::mem::size_of::<GUID>() as size_t,
        );
        stat = convert_pixels(
            area.Width,
            area.Height,
            (**dstBitmap).stride,
            (**dstBitmap).bits,
            (**dstBitmap).format,
            (**dstBitmap).image.palette,
            (*srcBitmap).stride,
            (*srcBitmap)
                .bits
                .offset(((*srcBitmap).stride * area.Y) as isize)
                .offset(
                    ((PIXELFORMATBPP!((*srcBitmap).format) as INT * area.X)
                        / 8) as isize,
                ),
            (*srcBitmap).format,
            (*srcBitmap).image.palette,
        );

        if stat as core::ffi::c_uint == Ok_0 as core::ffi::c_int as core::ffi::c_uint
            && !(*srcBitmap).image.palette.is_null()
        {
            let mut src_palette: *mut ColorPalette = core::ptr::null_mut::<ColorPalette>();
            let mut dst_palette: *mut ColorPalette = core::ptr::null_mut::<ColorPalette>();

            src_palette = (*srcBitmap).image.palette;

            dst_palette = calloc(
                1,
                core::mem::size_of::<UINT>() * 2
                    + core::mem::size_of::<ARGB>() * (*src_palette).Count as usize,
            ) as *mut ColorPalette;

            if !dst_palette.is_null() {
                (*dst_palette).Flags = (*src_palette).Flags;
                (*dst_palette).Count = (*src_palette).Count;
                memcpy(
                    core::ptr::addr_of_mut!((*dst_palette).Entries) as *mut ARGB
                        as *mut core::ffi::c_void,
                    core::ptr::addr_of_mut!((*src_palette).Entries) as *mut ARGB
                        as *const core::ffi::c_void,
                    core::mem::size_of::<ARGB>() * (*src_palette).Count as usize,
                );

                free((**dstBitmap).image.palette as *mut core::ffi::c_void);
                (**dstBitmap).image.palette = dst_palette;
            } else {
                stat = OutOfMemory;
            }
        }

        if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
            GdipDisposeImage(core::ptr::addr_of_mut!((**dstBitmap).image));
        }
    }

    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        *dstBitmap = core::ptr::null_mut::<GpBitmap>();
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneBitmapAreaI(
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    format: PixelFormat,
    srcBitmap: *mut GpBitmap,
    dstBitmap: *mut *mut GpBitmap,
) -> GpStatus {
    // TRACE("(%i,%i,%i,%i,0x%x,%p,%p)\n", x, y, width, height, format, srcBitmap, dstBitmap);
    GdipCloneBitmapArea(x as REAL, y as REAL, width as REAL, height as REAL, format, srcBitmap, dstBitmap)
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneImage(
    image: *mut GpImage,
    cloneImage: *mut *mut GpImage,
) -> GpStatus {
    if image.is_null() || cloneImage.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut bitmap: *mut GpBitmap = image as *mut GpBitmap;
        return GdipCloneBitmapAreaI(
            0 as INT,
            0 as INT,
            (*bitmap).width,
            (*bitmap).height,
            (*bitmap).format,
            bitmap,
            cloneImage as *mut *mut GpBitmap,
        );
    } else if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeMetafile as ::core::ffi::c_int as ::core::ffi::c_uint
        && !(*(image as *mut GpMetafile)).hemf.is_null()
    {
        let mut result: *mut GpMetafile = ::core::ptr::null_mut::<GpMetafile>();
        let mut metafile: *mut GpMetafile = ::core::ptr::null_mut::<GpMetafile>();
        metafile = image as *mut GpMetafile;
        result = calloc(
            1 as size_t,
            ::core::mem::size_of::<GpMetafile>() as size_t,
        ) as *mut GpMetafile;
        if result.is_null() {
            return OutOfMemory;
        }
        (*result).image.type_ = ImageTypeMetafile;
        (*result).image.format = (*image).format;
        (*result).image.flags = (*image).flags;
        (*result).image.frame_count = 1 as UINT;
        (*result).image.xres = (*image).xres;
        (*result).image.yres = (*image).yres;
        (*result).bounds = (*metafile).bounds;
        (*result).unit = (*metafile).unit;
        (*result).metafile_type = (*metafile).metafile_type;
        (*result).hemf = CopyEnhMetaFileW((*metafile).hemf, ::core::ptr::null::<WCHAR>());
        list_init(::core::ptr::addr_of_mut!((*result).containers));
        if (*result).hemf.is_null() {
            free(result as *mut ::core::ffi::c_void);
            return OutOfMemory;
        }
        *cloneImage = ::core::ptr::addr_of_mut!((*result).image);
        return Ok_0;
    } else {
        WARN!("GpImage with no image data (metafile in wrong state?)\n");
        return InvalidParameter;
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromFile(
    filename: *const WCHAR,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut stream: *mut IStream = core::ptr::null_mut(); // C: uninitialised, set via out-pointer

    if filename.is_null() || bitmap.is_null() {
        return InvalidParameter;
    }

    *bitmap = core::ptr::null_mut();

    stat = GdipCreateStreamOnFile(filename, GENERIC_READ as UINT, core::ptr::addr_of_mut!(stream));

    if stat != Ok_0 {
        return stat;
    }

    stat = GdipCreateBitmapFromStream(stream, bitmap);

    IStream_Release(stream);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromGdiDib(
    info: *const BITMAPINFO,
    bits: *mut core::ffi::c_void,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut height: DWORD = 0;
    let mut stride: DWORD = 0;
    let mut hbm: HBITMAP = core::ptr::null_mut();
    let mut bmbits: *mut core::ffi::c_void = core::ptr::null_mut();
    let status: GpStatus;

    if info.is_null() || bits.is_null() || bitmap.is_null() {
        return InvalidParameter;
    }

    hbm = CreateDIBSection(
        core::ptr::null_mut(),
        info,
        DIB_RGB_COLORS as UINT,
        core::ptr::addr_of_mut!(bmbits),
        core::ptr::null_mut(),
        0,
    );
    if hbm.is_null() {
        return InvalidParameter;
    }

    height = abs((*info).bmiHeader.biHeight as i32) as DWORD;
    stride = ((((*info).bmiHeader.biWidth as i32 * (*info).bmiHeader.biBitCount as i32
        + 31)
        >> 3)
        & !3) as DWORD;

    memcpy(bmbits, bits, height.wrapping_mul(stride) as usize);

    status = GdipCreateBitmapFromHBITMAP(hbm, core::ptr::null_mut(), bitmap);
    DeleteObject(hbm as HGDIOBJ);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromFileICM(
    filename: *const WCHAR,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    return GdipCreateBitmapFromFile(filename, bitmap);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromResource(
    mut hInstance: HINSTANCE,
    mut lpBitmapName: *const WCHAR,
    mut bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut hbm: HBITMAP = core::ptr::null_mut();
    let mut stat: GpStatus = InvalidParameter;

    TRACE!("%p (%s) %p\n", hInstance, debugstr_w(lpBitmapName), bitmap);

    if lpBitmapName.is_null() || bitmap.is_null() {
        return InvalidParameter;
    }

    /* load DIB */
    hbm = LoadImageW(
        hInstance,
        lpBitmapName as LPCWSTR,
        IMAGE_BITMAP as UINT,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        LR_CREATEDIBSECTION as UINT,
    ) as HBITMAP;

    if !hbm.is_null() {
        stat = GdipCreateBitmapFromHBITMAP(hbm, core::ptr::null_mut(), bitmap);
        DeleteObject(hbm as HGDIOBJ);
    }

    return stat;
}

unsafe extern "C" fn blend_argb_no_bkgnd_alpha(mut src: DWORD, mut bkgnd: DWORD) -> DWORD {
    let mut b: BYTE = src as BYTE;
    let mut g: BYTE = (src >> 8) as BYTE;
    let mut r: BYTE = (src >> 16) as BYTE;
    let mut alpha: DWORD = (src >> 24) as BYTE as DWORD;
    return ((b as DWORD) + (((bkgnd as BYTE) as DWORD) * (255 - alpha) + 127) / 255)
        | (((g as DWORD) + ((((bkgnd >> 8) as BYTE) as DWORD) * (255 - alpha) + 127) / 255) << 8)
        | (((r as DWORD) + ((((bkgnd >> 16) as BYTE) as DWORD) * (255 - alpha) + 127) / 255) << 16)
        | (alpha << 24);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateHBITMAPFromBitmap(
    bitmap: *mut GpBitmap,
    hbmReturn: *mut HBITMAP,
    background: ARGB,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut result: HBITMAP = core::ptr::null_mut();
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut bih: BITMAPINFOHEADER = BITMAPINFOHEADER {
        biSize: 0,
        biWidth: 0,
        biHeight: 0,
        biPlanes: 0,
        biBitCount: 0,
        biCompression: 0,
        biSizeImage: 0,
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 0,
        biClrImportant: 0,
    };
    let mut bits: LPBYTE = core::ptr::null_mut();

    if bitmap.is_null() || hbmReturn.is_null() {
        return InvalidParameter;
    }
    if image_lock(core::ptr::addr_of_mut!((*bitmap).image)) == 0 {
        return ObjectBusy;
    }

    GdipGetImageWidth(core::ptr::addr_of_mut!((*bitmap).image), core::ptr::addr_of_mut!(width));
    GdipGetImageHeight(core::ptr::addr_of_mut!((*bitmap).image), core::ptr::addr_of_mut!(height));

    bih.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bih.biWidth = width as LONG;
    bih.biHeight = height as LONG;
    bih.biPlanes = 1 as WORD;
    bih.biBitCount = 32 as WORD;
    bih.biCompression = BI_RGB as DWORD;
    bih.biSizeImage = 0 as DWORD;
    bih.biXPelsPerMeter = 0 as LONG;
    bih.biYPelsPerMeter = 0 as LONG;
    bih.biClrUsed = 0 as DWORD;
    bih.biClrImportant = 0 as DWORD;

    result = CreateDIBSection(
        0 as HDC,
        core::ptr::addr_of_mut!(bih) as *mut BITMAPINFO,
        DIB_RGB_COLORS as UINT,
        core::ptr::addr_of_mut!(bits) as *mut *mut core::ffi::c_void,
        core::ptr::null_mut(),
        0 as DWORD,
    );
    if result.is_null() {
        image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
        return GenericError;
    }

    stat = convert_pixels(
        width as INT,
        height as INT,
        width.wrapping_neg().wrapping_mul(4 as UINT) as INT,
        bits.offset(
            width
                .wrapping_mul(4 as UINT)
                .wrapping_mul(height.wrapping_sub(1 as UINT)) as isize,
        ),
        PixelFormat32bppPARGB,
        (*bitmap).image.palette,
        (*bitmap).stride,
        (*bitmap).bits,
        (*bitmap).format,
        (*bitmap).image.palette,
    );
    if stat != Ok_0 {
        DeleteObject(result as HGDIOBJ);
        image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
        return stat;
    }

    if (background & 0xffffff as ARGB) != 0 {
        let mut ptr: *mut DWORD;
        let mut i: UINT;
        ptr = bits as *mut DWORD;
        i = 0 as UINT;
        while i < width.wrapping_mul(height) {
            if !((*ptr & (0xff000000 as DWORD)) == (0xff000000 as DWORD)) {
                *ptr = blend_argb_no_bkgnd_alpha(*ptr, background as DWORD);
            }
            ptr = ptr.offset(1);
            i = i.wrapping_add(1);
        }
    }

    *hbmReturn = result;
    image_unlock(core::ptr::addr_of_mut!((*bitmap).image));
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromGraphics(
    width: INT,
    height: INT,
    target: *mut GpGraphics,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let ret: GpStatus;

    if target.is_null() || bitmap.is_null() {
        return InvalidParameter;
    }

    ret = GdipCreateBitmapFromScan0(
        width,
        height,
        0,
        PixelFormat32bppPARGB,
        core::ptr::null_mut(),
        bitmap,
    );

    if ret == Ok_0 {
        GdipGetDpiX(target, core::ptr::addr_of_mut!((**bitmap).image.xres));
        GdipGetDpiY(target, core::ptr::addr_of_mut!((**bitmap).image.yres));
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromHICON(hicon: HICON, bitmap: *mut *mut GpBitmap) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut iinfo: ICONINFO = core::mem::zeroed();
    let mut bm: BITMAP = core::mem::zeroed();
    let mut ret: i32 = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut stride: UINT = 0;
    let mut rect: GpRect = core::mem::zeroed();
    let mut lockeddata: BitmapData = core::mem::zeroed();
    let mut screendc: HDC = core::ptr::null_mut();
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut bih: BITMAPINFOHEADER = core::mem::zeroed();
    let mut src: *mut DWORD = core::ptr::null_mut();
    let mut dst_row: *mut BYTE = core::ptr::null_mut();
    let mut dst: *mut DWORD = core::ptr::null_mut();
    let mut bits: *mut BYTE = core::ptr::null_mut();
    let mut mask_scanlines: i32 = 0 as i32;
    let mut color_scanlines: i32 = 0 as i32;
    WINE_TRACE!("%p, %p\n", hicon, bitmap);

    if bitmap.is_null()
        || GetIconInfo(hicon, &raw mut iinfo) == 0
        || iinfo.hbmColor.is_null()
        || iinfo.fIcon == 0
    {
        return InvalidParameter;
    }

    /* get the size of the icon */
    ret = GetObjectA(
        iinfo.hbmColor as HANDLE,
        core::mem::size_of::<BITMAP>() as i32,
        &raw mut bm as LPVOID,
    );
    if ret == 0 as i32 {
        DeleteObject(iinfo.hbmColor as HGDIOBJ);
        DeleteObject(iinfo.hbmMask as HGDIOBJ);
        return GenericError;
    }

    width = bm.bmWidth as UINT;
    height = abs(bm.bmHeight as i32) as UINT;
    stride = width.wrapping_mul(4 as UINT);

    stat = GdipCreateBitmapFromScan0(
        width as INT,
        height as INT,
        stride as INT,
        PixelFormat32bppARGB,
        core::ptr::null_mut::<BYTE>(),
        bitmap,
    );
    if stat as u32 != Ok_0 as u32 {
        DeleteObject(iinfo.hbmColor as HGDIOBJ);
        DeleteObject(iinfo.hbmMask as HGDIOBJ);
        return stat;
    }

    rect.X = 0 as INT;
    rect.Y = 0 as INT;
    rect.Width = width as INT;
    rect.Height = height as INT;

    stat = GdipBitmapLockBits(
        *bitmap,
        &raw mut rect,
        ImageLockModeWrite as UINT,
        PixelFormat32bppARGB,
        &raw mut lockeddata,
    );
    if stat as u32 != Ok_0 as u32 {
        DeleteObject(iinfo.hbmColor as HGDIOBJ);
        DeleteObject(iinfo.hbmMask as HGDIOBJ);
        GdipDisposeImage(&raw mut (**bitmap).image);
        return stat;
    }

    bih.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bih.biWidth = width as LONG;
    bih.biHeight = height.wrapping_neg() as LONG;
    bih.biPlanes = 1 as WORD;
    bih.biBitCount = 32 as WORD;
    bih.biCompression = BI_RGB as DWORD;
    bih.biSizeImage = 0 as DWORD;
    bih.biXPelsPerMeter = 0 as LONG;
    bih.biYPelsPerMeter = 0 as LONG;
    bih.biClrUsed = 0 as DWORD;
    bih.biClrImportant = 0 as DWORD;

    bits = malloc(height.wrapping_mul(stride) as size_t) as *mut BYTE;
    if bits.is_null() {
        DeleteObject(iinfo.hbmColor as HGDIOBJ);
        DeleteObject(iinfo.hbmMask as HGDIOBJ);
        GdipBitmapUnlockBits(*bitmap, &raw mut lockeddata);
        GdipDisposeImage(&raw mut (**bitmap).image);
        return OutOfMemory;
    }

    screendc = CreateCompatibleDC(0 as HDC);
    if !screendc.is_null() {
        color_scanlines = GetDIBits(
            screendc,
            iinfo.hbmColor,
            0 as UINT,
            height,
            lockeddata.Scan0 as LPVOID,
            &raw mut bih as LPBITMAPINFO,
            DIB_RGB_COLORS as UINT,
        );
        mask_scanlines = GetDIBits(
            screendc,
            iinfo.hbmMask,
            0 as UINT,
            height,
            bits as LPVOID,
            &raw mut bih as LPBITMAPINFO,
            DIB_RGB_COLORS as UINT,
        );
        DeleteDC(screendc);
    }

    DeleteObject(iinfo.hbmColor as HGDIOBJ);
    DeleteObject(iinfo.hbmMask as HGDIOBJ);

    if screendc.is_null()
        || ((color_scanlines == 0 as i32 || mask_scanlines == 0 as i32)
            && GetLastError() == ERROR_INVALID_PARAMETER as DWORD)
    {
        free(bits as *mut core::ffi::c_void);
        GdipBitmapUnlockBits(*bitmap, &raw mut lockeddata);
        GdipDisposeImage(&raw mut (**bitmap).image);
        return GenericError;
    }

    src = bits as *mut DWORD;
    dst_row = lockeddata.Scan0 as *mut BYTE;
    y = 0 as i32;
    while (y as UINT) < height {
        dst = dst_row as *mut DWORD;
        x = 0 as i32;
        while (x as UINT) < width {
            let fresh36 = src;
            src = src.offset(1);
            let src_value: DWORD = *fresh36;
            if src_value != 0 {
                let fresh37 = dst;
                dst = dst.offset(1);
                *fresh37 = 0 as DWORD;
            } else {
                let fresh38 = dst;
                dst = dst.offset(1);
                *fresh38 |= 0xff000000 as DWORD;
            }
            x += 1;
        }
        dst_row = dst_row.offset(lockeddata.Stride as isize);
        y += 1;
    }

    free(bits as *mut core::ffi::c_void);

    GdipBitmapUnlockBits(*bitmap, &raw mut lockeddata);

    return Ok_0;
}

unsafe extern "C" fn generate_halftone_palette(entries: *mut ARGB, count: UINT) {
    static halftone_values: [BYTE; 6] = [
        0x00 as ::core::ffi::c_int as BYTE,
        0x33 as ::core::ffi::c_int as BYTE,
        0x66 as ::core::ffi::c_int as BYTE,
        0x99 as ::core::ffi::c_int as BYTE,
        0xcc as ::core::ffi::c_int as BYTE,
        0xff as ::core::ffi::c_int as BYTE,
    ];
    let mut i: UINT = 0;

    i = 0 as UINT;
    while i < 8 as UINT && i < count {
        *entries.offset(i as isize) = 0xff000000 as ::core::ffi::c_uint as ARGB;
        if (i & 1 as UINT) != 0 {
            *entries.offset(i as isize) |= 0x800000 as ::core::ffi::c_int as ARGB;
        }
        if (i & 2 as UINT) != 0 {
            *entries.offset(i as isize) |= 0x8000 as ARGB;
        }
        if (i & 4 as UINT) != 0 {
            *entries.offset(i as isize) |= 0x80 as ARGB;
        }
        i = i.wrapping_add(1);
    }
    if (8 as UINT) < count {
        *entries.offset(i as isize) = 0xffc0c0c0 as ::core::ffi::c_uint as ARGB;
    }

    i = 9 as UINT;
    while i < 16 as UINT && i < count {
        *entries.offset(i as isize) = 0xff000000 as ::core::ffi::c_uint as ARGB;
        if (i & 1 as UINT) != 0 {
            *entries.offset(i as isize) |= 0xff0000 as ARGB;
        }
        if (i & 2 as UINT) != 0 {
            *entries.offset(i as isize) |= 0xff00 as ARGB;
        }
        if (i & 4 as UINT) != 0 {
            *entries.offset(i as isize) |= 0xff as ARGB;
        }
        i = i.wrapping_add(1);
    }

    i = 16 as UINT;
    while i < 40 as UINT && i < count {
        *entries.offset(i as isize) = 0 as ARGB;
        i = i.wrapping_add(1);
    }

    i = 40 as UINT;
    while i < 256 as UINT && i < count {
        *entries.offset(i as isize) = 0xff000000 as ::core::ffi::c_uint as ARGB;
        *entries.offset(i as isize) |=
            halftone_values[i.wrapping_sub(40 as UINT).wrapping_rem(6 as UINT) as usize] as ARGB;
        *entries.offset(i as isize) |= ((halftone_values[i
            .wrapping_sub(40 as UINT)
            .wrapping_div(6 as UINT)
            .wrapping_rem(6 as UINT)
            as usize] as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as ARGB;
        *entries.offset(i as isize) |= ((halftone_values[i
            .wrapping_sub(40 as UINT)
            .wrapping_div(36 as UINT)
            .wrapping_rem(6 as UINT)
            as usize] as ::core::ffi::c_int)
            << 16 as ::core::ffi::c_int) as ARGB;
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn get_screen_resolution(xres: *mut REAL, yres: *mut REAL) -> GpStatus {
    let screendc: HDC = CreateCompatibleDC(core::ptr::null_mut());

    if screendc.is_null() {
        return GenericError;
    }

    *xres = GetDeviceCaps(screendc, LOGPIXELSX) as REAL;
    *yres = GetDeviceCaps(screendc, LOGPIXELSY) as REAL;

    DeleteDC(screendc);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromScan0(
    width: INT,
    height: INT,
    mut stride: INT,
    format: PixelFormat,
    scan0: *mut BYTE,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut row_size: INT;
    let mut bits: *mut BYTE = core::ptr::null_mut();
    let mut own_bits: *mut BYTE = core::ptr::null_mut();
    let mut xres: REAL = 0.0;
    let mut yres: REAL = 0.0;
    let mut stat: GpStatus;

    if bitmap.is_null() {
        return InvalidParameter;
    }

    if width <= 0
        || height <= 0
        || (!scan0.is_null() && (stride % 4) != 0)
    {
        *bitmap = core::ptr::null_mut();
        return InvalidParameter;
    }

    if !scan0.is_null() && stride == 0 {
        return InvalidParameter;
    }

    stat = get_screen_resolution(
        core::ptr::addr_of_mut!(xres),
        core::ptr::addr_of_mut!(yres),
    );
    if stat != Ok_0 {
        return stat;
    }

    row_size = (width * (PIXELFORMATBPP!(format) as INT) + 7)
        / 8;

    if !scan0.is_null() {
        bits = scan0;
    } else {
        stride = (row_size + 3) & !3;

        bits = calloc(
            1 as usize,
            (stride * height) as usize,
        ) as *mut BYTE;
        own_bits = bits;
        if own_bits.is_null() {
            return OutOfMemory;
        }
    }

    *bitmap = calloc(
        1 as usize,
        core::mem::size_of::<GpBitmap>(),
    ) as *mut GpBitmap;
    if (*bitmap).is_null() {
        free(own_bits as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    (**bitmap).image.type_ = ImageTypeBitmap;
    memcpy(
        core::ptr::addr_of_mut!((**bitmap).image.format) as *mut core::ffi::c_void,
        core::ptr::addr_of!(ImageFormatMemoryBMP) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );
    (**bitmap).image.flags = ImageFlagsNone;
    (**bitmap).image.frame_count = 1;
    (**bitmap).image.current_frame = 0;
    (**bitmap).image.palette = core::ptr::null_mut();
    (**bitmap).image.xres = xres;
    (**bitmap).image.yres = yres;
    (**bitmap).width = width;
    (**bitmap).height = height;
    (**bitmap).format = format;
    (**bitmap).image.decoder = core::ptr::null_mut();
    (**bitmap).image.encoder = core::ptr::null_mut();
    (**bitmap).bits = bits;
    (**bitmap).stride = stride;
    (**bitmap).own_bits = own_bits;
    (**bitmap).metadata_reader = core::ptr::null_mut();
    (**bitmap).prop_count = 0;
    (**bitmap).prop_item = core::ptr::null_mut();

    /* set format-related flags */
    if (format & (PixelFormatAlpha | PixelFormatPAlpha | PixelFormatIndexed)) != 0 {
        (**bitmap).image.flags |= ImageFlagsHasAlpha;
    }

    if format == PixelFormat1bppIndexed
        || format == PixelFormat4bppIndexed
        || format == PixelFormat8bppIndexed
    {
        (**bitmap).image.palette = calloc(
            1 as usize,
            core::mem::size_of::<UINT>() * 2
                + core::mem::size_of::<ARGB>()
                    * (1 << PIXELFORMATBPP!(format)),
        ) as *mut ColorPalette;

        if (**bitmap).image.palette.is_null() {
            GdipDisposeImage(core::ptr::addr_of_mut!((**bitmap).image));
            *bitmap = core::ptr::null_mut();
            return OutOfMemory;
        }

        (*(**bitmap).image.palette).Count = 1 << PIXELFORMATBPP!(format);

        if format == PixelFormat1bppIndexed {
            (*(**bitmap).image.palette).Flags = PaletteFlagsGrayScale;
            *(core::ptr::addr_of_mut!((*(**bitmap).image.palette).Entries) as *mut ARGB)
                .offset(0 as isize) = 0xff000000;
            *(core::ptr::addr_of_mut!((*(**bitmap).image.palette).Entries) as *mut ARGB)
                .offset(1 as isize) = 0xffffffff;
        } else {
            if format == PixelFormat8bppIndexed {
                (*(**bitmap).image.palette).Flags = PaletteFlagsHalftone;
            }

            generate_halftone_palette(
                core::ptr::addr_of_mut!((*(**bitmap).image.palette).Entries) as *mut ARGB,
                (*(**bitmap).image.palette).Count,
            );
        }
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromStream(
    stream: *mut IStream,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;

    stat = GdipLoadImageFromStream(stream, bitmap as *mut *mut GpImage);

    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }

    if (**bitmap).image.type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GdipDisposeImage(&raw mut (**bitmap).image);
        *bitmap = ::core::ptr::null_mut::<GpBitmap>();
        return GenericError;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromStreamICM(
    stream: *mut IStream,
    bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    // TRACE("%p %p\n", stream, bitmap);
    GdipCreateBitmapFromStream(stream, bitmap)
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateCachedBitmap(
    bitmap: *mut GpBitmap,
    graphics: *mut GpGraphics,
    cachedbmp: *mut *mut GpCachedBitmap,
) -> GpStatus {
    let mut stat: GpStatus;

    if bitmap.is_null() || graphics.is_null() || cachedbmp.is_null() {
        return InvalidParameter;
    }

    *cachedbmp = calloc(
        1,
        core::mem::size_of::<GpCachedBitmap>() as usize,
    ) as *mut GpCachedBitmap;
    if (*cachedbmp).is_null() {
        return OutOfMemory;
    }

    stat = GdipCloneImage(
        core::ptr::addr_of_mut!((*bitmap).image),
        core::ptr::addr_of_mut!((**cachedbmp).image),
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        free(*cachedbmp as *mut ::core::ffi::c_void);
        return stat;
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateHICONFromBitmap(
    bitmap: *mut GpBitmap,
    hicon: *mut HICON,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut lockeddata: BitmapData = BitmapData {
        Width: 0,
        Height: 0,
        Stride: 0,
        PixelFormat: 0,
        Scan0: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        Reserved: 0,
    };
    let mut andstride: ULONG = 0;
    let mut xorstride: ULONG = 0;
    let mut bitssize: ULONG = 0;
    let mut andbits: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut xorbits: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut androw: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut xorrow: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut srcrow: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut x: UINT = 0;
    let mut y: UINT = 0;

    if bitmap.is_null() || hicon.is_null() {
        return InvalidParameter;
    }

    stat = GdipBitmapLockBits(
        bitmap,
        ::core::ptr::null::<GpRect>(),
        ImageLockModeRead as ::core::ffi::c_int as UINT,
        PixelFormat32bppPARGB,
        &raw mut lockeddata,
    );
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        andstride = (lockeddata
            .Width
            .wrapping_add(31 as UINT)
            .wrapping_div(32 as UINT)
            .wrapping_mul(4 as UINT)) as ULONG;
        xorstride = (lockeddata.Width.wrapping_mul(4 as UINT)) as ULONG;
        bitssize = ((andstride as UINT)
            .wrapping_add(xorstride as UINT)
            .wrapping_mul(lockeddata.Height)) as ULONG;

        andbits = calloc(
            1 as size_t,
            bitssize as size_t,
        ) as LPBYTE;

        if !andbits.is_null() {
            xorbits = andbits.offset(
                (andstride as UINT).wrapping_mul(lockeddata.Height) as isize,
            );

            y = 0 as UINT;
            while y < lockeddata.Height {
                srcrow = (lockeddata.Scan0 as LPBYTE)
                    .offset((lockeddata.Stride as UINT).wrapping_mul(y) as isize);

                androw = andbits.offset((andstride as UINT).wrapping_mul(y) as isize);
                x = 0 as UINT;
                while x < lockeddata.Width {
                    if *srcrow.offset(
                        (3 as UINT)
                            .wrapping_add((4 as UINT).wrapping_mul(x))
                            as isize,
                    ) as ::core::ffi::c_int
                        >= 128 as ::core::ffi::c_int
                    {
                        let fresh39 = androw.offset(
                            x.wrapping_div(8 as UINT) as isize,
                        );
                        *fresh39 = (*fresh39 as ::core::ffi::c_int
                            | (1 as ::core::ffi::c_int)
                                << ((7 as UINT)
                                    .wrapping_sub(x.wrapping_rem(8 as UINT))))
                            as BYTE;
                    }
                    x = x.wrapping_add(1);
                }

                xorrow = xorbits.offset((xorstride as UINT).wrapping_mul(y) as isize);
                memcpy(
                    xorrow as *mut ::core::ffi::c_void,
                    srcrow as *const ::core::ffi::c_void,
                    xorstride as size_t,
                );
                y = y.wrapping_add(1);
            }

            *hicon = CreateIcon(
                ::core::ptr::null_mut::<HINSTANCE__>(),
                lockeddata.Width as ::core::ffi::c_int,
                lockeddata.Height as ::core::ffi::c_int,
                1 as BYTE,
                32 as BYTE,
                andbits as *const BYTE,
                xorbits as *const BYTE,
            );

            free(andbits as *mut ::core::ffi::c_void);
        } else {
            stat = OutOfMemory;
        }

        GdipBitmapUnlockBits(bitmap, &raw mut lockeddata);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteCachedBitmap(mut cachedbmp: *mut GpCachedBitmap) -> GpStatus {
    WINE_TRACE!("%p\n", cachedbmp);
    if cachedbmp.is_null() {
        return InvalidParameter;
    }
    GdipDisposeImage((*cachedbmp).image);
    free(cachedbmp as *mut core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDrawCachedBitmap(
    graphics: *mut GpGraphics,
    cachedbmp: *mut GpCachedBitmap,
    x: INT,
    y: INT,
) -> GpStatus {
    if graphics.is_null() || cachedbmp.is_null() {
        return InvalidParameter;
    }

    return GdipDrawImage(graphics, (*cachedbmp).image, x as REAL, y as REAL);
}

unsafe extern "C" fn move_bitmap(dst: *mut GpBitmap, src: *mut GpBitmap, clobber_palette: BOOL) {
    assert!((*src).image.type_ as u32 == ImageTypeBitmap as u32);
    assert!((*dst).image.type_ as u32 == ImageTypeBitmap as u32);

    free((*dst).bitmapbits as *mut core::ffi::c_void);
    free((*dst).own_bits as *mut core::ffi::c_void);

    if clobber_palette != 0 {
        free((*dst).image.palette as *mut core::ffi::c_void);
        (*dst).image.palette = (*src).image.palette;
    } else {
        free((*src).image.palette as *mut core::ffi::c_void);
    }

    (*dst).image.xres = (*src).image.xres;
    (*dst).image.yres = (*src).image.yres;
    (*dst).width = (*src).width;
    (*dst).height = (*src).height;
    (*dst).format = (*src).format;
    (*dst).bits = (*src).bits;
    (*dst).stride = (*src).stride;
    (*dst).own_bits = (*src).own_bits;
    if !(*dst).metadata_reader.is_null() {
        IWICMetadataReader_Release((*dst).metadata_reader);
    }
    (*dst).metadata_reader = (*src).metadata_reader;
    free((*dst).prop_item as *mut core::ffi::c_void);
    (*dst).prop_item = (*src).prop_item;
    (*dst).prop_count = (*src).prop_count;
    if !(*dst).image.decoder.is_null() {
        IWICBitmapDecoder_Release((*dst).image.decoder);
    }
    (*dst).image.decoder = (*src).image.decoder;
    terminate_encoder_wic(core::ptr::addr_of_mut!((*dst).image)); /* terminate active encoder before overwriting with src */
    (*dst).image.encoder = (*src).image.encoder;
    (*dst).image.frame_count = (*src).image.frame_count;
    (*dst).image.current_frame = (*src).image.current_frame;
    (*dst).image.format = (*src).image.format;

    (*src).image.type_ = (!(0)) as ImageType;
    free(src as *mut core::ffi::c_void);
}

unsafe extern "C" fn free_image_data(mut image: *mut GpImage) -> GpStatus {
    if image.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        free((*(image as *mut GpBitmap)).bitmapbits as *mut ::core::ffi::c_void);
        free((*(image as *mut GpBitmap)).own_bits as *mut ::core::ffi::c_void);
        if !(*(image as *mut GpBitmap)).metadata_reader.is_null() {
            IWICMetadataReader_Release((*(image as *mut GpBitmap)).metadata_reader);
        }
        free((*(image as *mut GpBitmap)).prop_item as *mut ::core::ffi::c_void);
    } else if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeMetafile as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        METAFILE_Free(image as *mut GpMetafile);
    } else {
        WARN!("invalid image: %p\n", image);
        return ObjectBusy;
    }
    if !(*image).decoder.is_null() {
        IWICBitmapDecoder_Release((*image).decoder);
    }
    terminate_encoder_wic(image);
    free((*image).palette as *mut ::core::ffi::c_void);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDisposeImage(mut image: *mut GpImage) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    WINE_TRACE!("%p\n", image);
    status = free_image_data(image);
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return status;
    }
    (*image).type_ = !(0) as ImageType;
    free(image as *mut ::core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipFindFirstImageItem(
    image: *mut GpImage,
    item: *mut ImageItemData,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%p)\n", image, item);

    if image.is_null() || item.is_null() {
        return InvalidParameter;
    }

    let fresh42 = calls;
    calls = calls + 1;
    if fresh42 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageItemData(image: *mut GpImage, item: *mut ImageItemData) -> GpStatus {
    static mut calls: i32 = 0;

    if !(calls != 0) {
        // C: if (!(calls++)) FIXME("not implemented\n");
    }
    let fresh45 = calls;
    calls = calls + 1;
    if fresh45 == 0 {
        FIXME!("not implemented\n");
    }

    return 6; // NotImplemented
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageBounds(
    image: *mut GpImage,
    srcRect: *mut GpRectF,
    srcUnit: *mut GpUnit,
) -> GpStatus {
    if image.is_null() || srcRect.is_null() || srcUnit.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as u32 == ImageTypeMetafile as u32 {
        *srcRect = (*(image as *mut GpMetafile)).bounds;
        *srcUnit = (*(image as *mut GpMetafile)).unit;
    } else if (*image).type_ as u32 == ImageTypeBitmap as u32 {
        (*srcRect).Y = 0.0f32;
        (*srcRect).X = (*srcRect).Y;
        (*srcRect).Width = (*(image as *mut GpBitmap)).width as REAL;
        (*srcRect).Height = (*(image as *mut GpBitmap)).height as REAL;
        *srcUnit = UnitPixel;
    } else {
        WARN!("GpImage with no image data\n");
        return InvalidParameter;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageDimension(
    mut image: *mut GpImage,
    mut width: *mut REAL,
    mut height: *mut REAL,
) -> GpStatus {
    if image.is_null() || height.is_null() || width.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeMetafile as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *height = units_to_pixels(
            (*(image as *mut GpMetafile)).bounds.Height,
            (*(image as *mut GpMetafile)).unit,
            (*image).yres,
            (*(image as *mut GpMetafile)).printer_display,
        );
        *width = units_to_pixels(
            (*(image as *mut GpMetafile)).bounds.Width,
            (*(image as *mut GpMetafile)).unit,
            (*image).xres,
            (*(image as *mut GpMetafile)).printer_display,
        );
    } else if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *height = (*(image as *mut GpBitmap)).height as REAL;
        *width = (*(image as *mut GpBitmap)).width as REAL;
    } else {
        WARN!("GpImage with no image data\n");
        return InvalidParameter;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageGraphicsContext(
    image: *mut GpImage,
    graphics: *mut *mut GpGraphics,
) -> GpStatus {
    let mut stat: GpStatus;

    if image.is_null() || graphics.is_null() {
        return InvalidParameter;
    }

    if (*image).type_ == ImageTypeMetafile {
        stat = METAFILE_GetGraphicsContext(image as *mut GpMetafile, graphics);
    } else {
        stat = graphics_from_image(image, graphics);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageHeight(image: *mut GpImage, height: *mut UINT) -> GpStatus {
    if image.is_null() || height.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeMetafile as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *height = units_to_pixels(
            (*(image as *mut GpMetafile)).bounds.Height,
            (*(image as *mut GpMetafile)).unit,
            (*image).yres,
            (*(image as *mut GpMetafile)).printer_display,
        ) as UINT;
    } else if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        *height = (*(image as *mut GpBitmap)).height as UINT;
    } else {
        WARN!("GpImage with no image data\n");
        return InvalidParameter;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageHorizontalResolution(
    mut image: *mut GpImage,
    mut res: *mut REAL,
) -> GpStatus {
    if image.is_null() || res.is_null() {
        return InvalidParameter;
    }
    *res = (*image).xres;
    TRACE!("(%p) <-- %0.2f\n", image, (*res) as f64);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImagePaletteSize(image: *mut GpImage, size: *mut INT) -> GpStatus {
    TRACE!("%p %p\n", image, size);
    if image.is_null() || size.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as core::ffi::c_uint == ImageTypeMetafile as core::ffi::c_uint {
        *size = 0;
        return GenericError;
    }
    if (*image).palette.is_null() || (*(*image).palette).Count == 0 {
        *size = core::mem::size_of::<ColorPalette>() as INT;
    } else {
        *size = (core::mem::size_of::<UINT>() as usize)
            .wrapping_mul(2)
            .wrapping_add(
                (core::mem::size_of::<ARGB>() as usize)
                    .wrapping_mul((*(*image).palette).Count as usize),
            ) as INT;
    }
    TRACE!("<-- %u\n", *size);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImagePixelFormat(image: *mut GpImage, format: *mut PixelFormat) -> GpStatus {
    WINE_TRACE!("%p %p\n", image, format);
    if image.is_null() || format.is_null() {
        return InvalidParameter;
    }
    let pixel_format: PixelFormat = if (*image).type_ as u32 != ImageTypeBitmap as i32 as u32 {
        PixelFormat24bppRGB as PixelFormat
    } else {
        (*(image as *mut GpBitmap)).format
    };
    unsafe { format.write(pixel_format) };
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageRawFormat(image: *mut GpImage, format: *mut GUID) -> GpStatus {
    if image.is_null() || format.is_null() {
        return 2; // InvalidParameter
    }
    memcpy(
        format as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*image).format) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>() as size_t,
    );
    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageType(
    mut image: *mut GpImage,
    mut type_0: *mut ImageType,
) -> GpStatus {
    // TRACE(...) debug-channel block from the anchor is elided: it only logs and does not affect the result.
    if image.is_null() || type_0.is_null() {
        return InvalidParameter;
    }
    *type_0 = (*image).type_;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageVerticalResolution(
    mut image: *mut GpImage,
    mut res: *mut REAL,
) -> GpStatus {
    if image.is_null() || res.is_null() {
        return InvalidParameter;
    }
    *res = (*image).yres;
    WINE_TRACE!("(%p) <-- %0.2f\n", image, *res as ::core::ffi::c_double);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageWidth(image: *mut GpImage, width: *mut UINT) -> GpStatus {
    if image.is_null() || width.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as core::ffi::c_uint == ImageTypeMetafile as core::ffi::c_uint {
        *width = units_to_pixels(
            (*(image as *mut GpMetafile)).bounds.Width,
            (*(image as *mut GpMetafile)).unit,
            (*image).xres,
            (*(image as *mut GpMetafile)).printer_display,
        ) as UINT;
    } else if (*image).type_ as core::ffi::c_uint == ImageTypeBitmap as core::ffi::c_uint {
        *width = (*(image as *mut GpBitmap)).width as UINT;
    } else {
        WARN!("GpImage with no image data\n");
        return InvalidParameter;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPropertyCount(image: *mut GpImage, num: *mut UINT) -> GpStatus {
    if image.is_null() || num.is_null() {
        return InvalidParameter;
    }

    *num = 0 as UINT;

    if (*image).type_ as ::core::ffi::c_uint
        == ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if !(*(image as *mut GpBitmap)).prop_item.is_null() {
            *num = (*(image as *mut GpBitmap)).prop_count;
            return Ok_0;
        }

        if !(*(image as *mut GpBitmap)).metadata_reader.is_null() {
            IWICMetadataReader_GetCount((*(image as *mut GpBitmap)).metadata_reader, num);
        }
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPropertyIdList(
    mut image: *mut GpImage,
    mut num: UINT,
    mut list: *mut PROPID,
) -> GpStatus {
    let mut hr: HRESULT = 0;
    let mut reader: *mut IWICMetadataReader = ::core::ptr::null_mut::<IWICMetadataReader>();
    let mut enumerator: *mut IWICEnumMetadataItem = ::core::ptr::null_mut::<IWICEnumMetadataItem>();
    let mut prop_count: UINT = 0;
    let mut i: UINT = 0;
    let mut items_returned: ULONG = 0;
    WINE_TRACE!("(%p, %u, %p)\n", image, num, list);
    if image.is_null() || list.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("Not implemented for type %d\n", (*image).type_ as ::core::ffi::c_uint);
        return NotImplemented;
    }
    if !(*(image as *mut GpBitmap)).prop_item.is_null() {
        if num != (*(image as *mut GpBitmap)).prop_count {
            return InvalidParameter;
        }
        i = 0 as UINT;
        while i < num {
            *list.offset(i as isize) =
                (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).id;
            i = i.wrapping_add(1);
        }
        return Ok_0;
    }
    reader = (*(image as *mut GpBitmap)).metadata_reader;
    if reader.is_null() {
        if num != 0 as UINT {
            return InvalidParameter;
        }
        return Ok_0;
    }
    hr = IWICMetadataReader_GetCount(reader, &raw mut prop_count);
    if hr < 0 as HRESULT {
        return hresult_to_status(hr);
    }
    if num != prop_count {
        return InvalidParameter;
    }
    hr = IWICMetadataReader_GetEnumerator(reader, &raw mut enumerator);
    if hr < 0 as HRESULT {
        return hresult_to_status(hr);
    }
    IWICEnumMetadataItem_Reset(enumerator);
    i = 0 as UINT;
    while i < num {
        let mut id: PROPVARIANT = tagPROPVARIANT {
            vt: 0,
            wReserved1: 0,
            wReserved2: 0,
            wReserved3: 0,
            __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
        };
        hr = IWICEnumMetadataItem_Next(
            enumerator,
            1 as ULONG,
            ::core::ptr::null_mut::<PROPVARIANT>(),
            &raw mut id,
            ::core::ptr::null_mut::<PROPVARIANT>(),
            &raw mut items_returned,
        );
        if hr != S_OK as HRESULT {
            break;
        }
        if id.vt as ::core::ffi::c_int != VT_UI2 as ::core::ffi::c_int {
            WINE_FIXME!("not supported propvariant type for id: %u\n", id.vt as ::core::ffi::c_int);
            *list.offset(i as isize) = 0 as PROPID;
            i = i.wrapping_add(1);
            continue;
        }
        *list.offset(i as isize) = id.__bindgen_anon_1.uiVal as PROPID;
        i = i.wrapping_add(1);
    }
    IWICEnumMetadataItem_Release(enumerator);
    return if hr == S_OK as HRESULT {
        Ok_0
    } else {
        hresult_to_status(hr)
    };
}

unsafe extern "C" fn propvariant_size(value: *mut PROPVARIANT) -> UINT {
    match (*value).vt as ::core::ffi::c_int & !(VT_VECTOR as ::core::ffi::c_int) {
        VT_EMPTY => return 0 as UINT,
        VT_I1 | VT_UI1 => {
            if (*value).vt as ::core::ffi::c_int & (VT_VECTOR as ::core::ffi::c_int) == 0 {
                return 1 as UINT;
            }
            return (*value).__bindgen_anon_1.caub.cElems as UINT;
        }
        VT_I2 | VT_UI2 => {
            if (*value).vt as ::core::ffi::c_int & (VT_VECTOR as ::core::ffi::c_int) == 0 {
                return 2 as UINT;
            }
            return ((*value).__bindgen_anon_1.caui.cElems as UINT).wrapping_mul(2 as UINT);
        }
        VT_I4 | VT_UI4 | VT_R4 => {
            if (*value).vt as ::core::ffi::c_int & (VT_VECTOR as ::core::ffi::c_int) == 0 {
                return 4 as UINT;
            }
            return ((*value).__bindgen_anon_1.caul.cElems as UINT).wrapping_mul(4 as UINT);
        }
        VT_I8 | VT_UI8 | VT_R8 => {
            if (*value).vt as ::core::ffi::c_int & (VT_VECTOR as ::core::ffi::c_int) == 0 {
                return 8 as UINT;
            }
            return ((*value).__bindgen_anon_1.cauh.cElems as UINT).wrapping_mul(8 as UINT);
        }
        VT_LPSTR => {
            return (if !(*value).__bindgen_anon_1.pszVal.is_null() {
                strlen((*value).__bindgen_anon_1.pszVal as *const ::core::ffi::c_char)
                    .wrapping_add(1 as size_t)
            } else {
                0 as size_t
            }) as UINT;
        }
        VT_BLOB => return (*value).__bindgen_anon_1.blob.cbSize as UINT,
        _ => {
            FIXME!("not supported variant type %d\n", (*value).vt as ::core::ffi::c_int);
            return 0 as UINT;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPropertyItemSize(
    image: *mut GpImage,
    propid: PROPID,
    size: *mut UINT,
) -> GpStatus {
    let mut hr: HRESULT = 0;
    let mut reader: *mut IWICMetadataReader = core::ptr::null_mut();
    let mut id: PROPVARIANT = core::mem::zeroed();
    let mut value: PROPVARIANT = core::mem::zeroed();

    if (*__wine_dbch___default).flags as UINT & ((1 as UINT) << __WINE_DBCL_TRACE as UINT) != 0 {
        TRACE!("(%p,%#lx,%p)\n", image, propid, size);
    }

    if size.is_null() || image.is_null() {
        return InvalidParameter;
    }

    if (*image).type_ as UINT != ImageTypeBitmap as UINT {
        if (*__wine_dbch___default).flags as UINT & ((1 as UINT) << __WINE_DBCL_FIXME as UINT) != 0 {
            FIXME!("Not implemented for type %d\n", (*image).type_ as UINT);
        }
        return NotImplemented;
    }

    if !(*(image as *mut GpBitmap)).prop_item.is_null() {
        let mut i: UINT = 0;
        i = 0 as UINT;
        while i < (*(image as *mut GpBitmap)).prop_count {
            if propid == (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).id {
                *size = (core::mem::size_of::<PropertyItem>() as usize).wrapping_add(
                    (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).length as usize,
                ) as UINT;
                return Ok_0;
            }
            i = i.wrapping_add(1);
        }
        return PropertyNotFound;
    }

    reader = (*(image as *mut GpBitmap)).metadata_reader;
    if reader.is_null() {
        return PropertyNotFound;
    }

    id.vt = VT_UI2 as VARTYPE;
    id.__bindgen_anon_1.uiVal = propid as USHORT;
    hr = IWICMetadataReader_GetValue(
        reader,
        core::ptr::null::<PROPVARIANT>(),
        core::ptr::addr_of_mut!(id),
        core::ptr::addr_of_mut!(value),
    );
    if hr < 0 as HRESULT {
        return PropertyNotFound;
    }

    *size = propvariant_size(core::ptr::addr_of_mut!(value));
    if *size != 0 {
        *size = (*size as u64).wrapping_add(core::mem::size_of::<PropertyItem>() as u64) as UINT;
    }
    PropVariantClear(core::ptr::addr_of_mut!(value));

    return Ok_0;
}

unsafe extern "C" fn vt_to_itemtype(mut vt: UINT) -> UINT {
    static vt2type: [C2RustUnnamed_20; 12] = [
        C2RustUnnamed_20 {
            vt: VT_I1 as UINT,
            type_0: PropertyTagTypeSByte as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_UI1 as UINT,
            type_0: PropertyTagTypeByte as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_I2 as UINT,
            type_0: PropertyTagTypeSShort as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_UI2 as UINT,
            type_0: PropertyTagTypeShort as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_I4 as UINT,
            type_0: PropertyTagTypeSLONG as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_UI4 as UINT,
            type_0: PropertyTagTypeLong as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_I8 as UINT,
            type_0: PropertyTagTypeSRational as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_UI8 as UINT,
            type_0: PropertyTagTypeRational as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_R4 as UINT,
            type_0: PropertyTagTypeFloat as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_R8 as UINT,
            type_0: PropertyTagTypeDouble as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_LPSTR as UINT,
            type_0: PropertyTagTypeASCII as UINT,
        },
        C2RustUnnamed_20 {
            vt: VT_BLOB as UINT,
            type_0: PropertyTagTypeUndefined as UINT,
        },
    ];
    let mut i: UINT = 0;
    i = 0;
    while (i as usize) < ARRAY_SIZE!(vt2type) as usize {
        if vt2type[i as usize].vt == vt {
            return vt2type[i as usize].type_0;
        }
        i = i.wrapping_add(1);
    }
    WINE_FIXME!("not supported variant type %u\n", vt);
    return 0;
}

unsafe extern "C" fn propvariant_to_item(
    mut value: *mut PROPVARIANT,
    mut item: *mut PropertyItem,
    mut size: UINT,
    mut id: PROPID,
) -> GpStatus {
    let mut item_size: UINT = 0;
    let mut item_type: UINT = 0;
    item_size = propvariant_size(value);
    if size as usize
        != (item_size as usize).wrapping_add(::core::mem::size_of::<PropertyItem>() as usize)
    {
        return InvalidParameter;
    }
    item_type = vt_to_itemtype(
        ((*value).vt as ::core::ffi::c_int & !(VT_VECTOR as ::core::ffi::c_int))
            as UINT,
    );
    if item_type == 0 {
        return InvalidParameter;
    }
    (*item).value = item.offset(1 as isize) as *mut ::core::ffi::c_void;
    match (*value).vt as ::core::ffi::c_int & !(VT_VECTOR as ::core::ffi::c_int) {
        VT_I1 | VT_UI1 => {
            if (*value).vt as ::core::ffi::c_int & VT_VECTOR as ::core::ffi::c_int
                == 0
            {
                *((*item).value as *mut BYTE) = (*value).__bindgen_anon_1.bVal as BYTE;
            } else {
                memcpy(
                    (*item).value,
                    (*value).__bindgen_anon_1.caub.pElems as *const ::core::ffi::c_void,
                    item_size as size_t,
                );
            }
        }
        VT_I2 | VT_UI2 => {
            if (*value).vt as ::core::ffi::c_int & VT_VECTOR as ::core::ffi::c_int
                == 0
            {
                *((*item).value as *mut USHORT) = (*value).__bindgen_anon_1.uiVal;
            } else {
                memcpy(
                    (*item).value,
                    (*value).__bindgen_anon_1.caui.pElems as *const ::core::ffi::c_void,
                    item_size as size_t,
                );
            }
        }
        VT_I4 | VT_UI4 | VT_R4 => {
            if (*value).vt as ::core::ffi::c_int & VT_VECTOR as ::core::ffi::c_int
                == 0
            {
                *((*item).value as *mut ULONG) = (*value).__bindgen_anon_1.ulVal;
            } else {
                memcpy(
                    (*item).value,
                    (*value).__bindgen_anon_1.caul.pElems as *const ::core::ffi::c_void,
                    item_size as size_t,
                );
            }
        }
        VT_I8 | VT_UI8 | VT_R8 => {
            if (*value).vt as ::core::ffi::c_int & VT_VECTOR as ::core::ffi::c_int
                == 0
            {
                *((*item).value as *mut ULONGLONG) = (*value).__bindgen_anon_1.uhVal.QuadPart;
            } else {
                memcpy(
                    (*item).value,
                    (*value).__bindgen_anon_1.cauh.pElems as *const ::core::ffi::c_void,
                    item_size as size_t,
                );
            }
        }
        VT_LPSTR => {
            memcpy(
                (*item).value,
                (*value).__bindgen_anon_1.pszVal as *const ::core::ffi::c_void,
                item_size as size_t,
            );
        }
        VT_BLOB => {
            memcpy(
                (*item).value,
                (*value).__bindgen_anon_1.blob.pBlobData as *const ::core::ffi::c_void,
                item_size as size_t,
            );
        }
        _ => {
            FIXME!(
                "not supported variant type %d\n",
                (*value).vt as ::core::ffi::c_int
            );
            return InvalidParameter;
        }
    }
    (*item).length = item_size as ULONG;
    (*item).type_ = item_type as WORD;
    (*item).id = id;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPropertyItem(
    image: *mut GpImage,
    propid: PROPID,
    size: UINT,
    buffer: *mut PropertyItem,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut hr: HRESULT = 0;
    let mut reader: *mut IWICMetadataReader = core::ptr::null_mut::<IWICMetadataReader>();
    let mut id: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    let mut value: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    WINE_TRACE!("(%p,%#lx,%u,%p)\n", image, propid, size, buffer);
    if image.is_null() || buffer.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("Not implemented for type %d\n", (*image).type_ as ::core::ffi::c_uint);
        return NotImplemented;
    }
    if !(*(image as *mut GpBitmap)).prop_item.is_null() {
        let mut i: UINT = 0 as UINT;
        while i < (*(image as *mut GpBitmap)).prop_count {
            if propid == (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).id {
                if size as usize
                    != (core::mem::size_of::<PropertyItem>() as usize).wrapping_add(
                        (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).length as usize,
                    )
                {
                    return InvalidParameter;
                }
                *buffer = *(*(image as *mut GpBitmap)).prop_item.offset(i as isize);
                (*buffer).value =
                    buffer.offset(1 as isize) as *mut ::core::ffi::c_void;
                memcpy(
                    (*buffer).value,
                    (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).value,
                    (*buffer).length as usize,
                );
                return Ok_0;
            }
            i = i.wrapping_add(1);
        }
        return PropertyNotFound;
    }
    reader = (*(image as *mut GpBitmap)).metadata_reader;
    if reader.is_null() {
        return PropertyNotFound;
    }
    id.vt = VT_UI2 as VARTYPE;
    id.__bindgen_anon_1.uiVal = propid as USHORT;
    hr = IWICMetadataReader_GetValue(
        reader,
        core::ptr::null::<PROPVARIANT>(),
        &raw mut id,
        &raw mut value,
    );
    if hr < 0 {
        return PropertyNotFound;
    }
    stat = propvariant_to_item(&raw mut value, buffer, size, propid);
    PropVariantClear(&raw mut value);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPropertySize(
    image: *mut GpImage,
    size: *mut UINT,
    count: *mut UINT,
) -> GpStatus {
    let mut hr: HRESULT = 0;
    let mut reader: *mut IWICMetadataReader = core::ptr::null_mut::<IWICMetadataReader>();
    let mut enumerator: *mut IWICEnumMetadataItem = core::ptr::null_mut::<IWICEnumMetadataItem>();
    let mut prop_count: UINT = 0;
    let mut prop_size: UINT = 0;
    let mut i: UINT = 0;
    let mut id: PROPVARIANT = core::mem::zeroed();
    let mut value: PROPVARIANT = core::mem::zeroed();

    if image.is_null() || size.is_null() || count.is_null() {
        return InvalidParameter;
    }

    if (*image).type_ as UINT != ImageTypeBitmap as UINT {
        return NotImplemented;
    }

    if !(*(image as *mut GpBitmap)).prop_item.is_null() {
        *count = (*(image as *mut GpBitmap)).prop_count;
        *size = 0;

        i = 0;
        while i < (*(image as *mut GpBitmap)).prop_count {
            *size = (*size).wrapping_add(
                (core::mem::size_of::<PropertyItem>() as UINT).wrapping_add(
                    (*(*(image as *mut GpBitmap)).prop_item.offset(i as isize)).length as UINT,
                ),
            );
            i = i.wrapping_add(1);
        }

        return Ok_0;
    }

    reader = (*(image as *mut GpBitmap)).metadata_reader;
    if reader.is_null() {
        *count = 0;
        *size = 0;
        return Ok_0;
    }

    hr = IWICMetadataReader_GetCount(reader, &raw mut prop_count);
    if hr < 0 {
        return hresult_to_status(hr);
    }

    hr = IWICMetadataReader_GetEnumerator(reader, &raw mut enumerator);
    if hr < 0 {
        return hresult_to_status(hr);
    }

    IWICEnumMetadataItem_Reset(enumerator);

    prop_size = 0;

    PropVariantInit!(&raw mut id);
    PropVariantInit!(&raw mut value);

    i = 0;
    while i < prop_count {
        let mut items_returned: ULONG = 0;
        let mut item_size: UINT = 0;

        hr = IWICEnumMetadataItem_Next(
            enumerator,
            1,
            core::ptr::null_mut::<PROPVARIANT>(),
            &raw mut id,
            &raw mut value,
            &raw mut items_returned,
        );
        if hr != S_OK {
            break;
        }

        item_size = propvariant_size(&raw mut value);
        if item_size != 0 {
            prop_size = prop_size.wrapping_add(
                (core::mem::size_of::<PropertyItem>() as UINT).wrapping_add(item_size),
            );
        }

        PropVariantClear(&raw mut id);
        PropVariantClear(&raw mut value);

        i = i.wrapping_add(1);
    }

    IWICEnumMetadataItem_Release(enumerator);

    if hr != S_OK {
        return PropertyNotFound;
    }

    *count = prop_count;
    *size = prop_size;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetAllPropertyItems(
    mut image: *mut GpImage,
    mut size: UINT,
    mut count: UINT,
    mut buf: *mut PropertyItem,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut hr: HRESULT = 0;
    let mut reader: *mut IWICMetadataReader = ::core::ptr::null_mut::<IWICMetadataReader>();
    let mut enumerator: *mut IWICEnumMetadataItem = ::core::ptr::null_mut::<IWICEnumMetadataItem>();
    let mut prop_count: UINT = 0;
    let mut prop_size: UINT = 0;
    let mut i: UINT = 0;
    let mut id: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    let mut value: PROPVARIANT = tagPROPVARIANT {
        vt: 0,
        wReserved1: 0,
        wReserved2: 0,
        wReserved3: 0,
        __bindgen_anon_1: tagPROPVARIANT__bindgen_ty_1 { cVal: 0 },
    };
    let mut item_value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    WINE_TRACE!("(%p,%u,%u,%p)\n", image, size, count, buf);
    if image.is_null() || buf.is_null() {
        return InvalidParameter;
    }
    if (*image).type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("Not implemented for type %d\n", (*image).type_ as ::core::ffi::c_uint);
        return NotImplemented;
    }
    status = GdipGetPropertySize(image, &raw mut prop_size, &raw mut prop_count);
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return status;
    }
    if prop_count != count || prop_size != size {
        return InvalidParameter;
    }
    if !(*(image as *mut GpBitmap)).prop_item.is_null() {
        memcpy(
            buf as *mut ::core::ffi::c_void,
            (*(image as *mut GpBitmap)).prop_item as *const ::core::ffi::c_void,
            prop_size as size_t,
        );
        item_value = buf.offset(prop_count as isize) as *mut ::core::ffi::c_char;
        i = 0 as UINT;
        while i < prop_count {
            let ref mut fresh43 = (*buf.offset(i as isize)).value;
            *fresh43 = item_value as *mut ::core::ffi::c_void;
            item_value = item_value.offset((*buf.offset(i as isize)).length as isize);
            i = i.wrapping_add(1);
        }
        return Ok_0;
    }
    reader = (*(image as *mut GpBitmap)).metadata_reader;
    if reader.is_null() {
        return GenericError;
    }
    hr = IWICMetadataReader_GetEnumerator(reader, &raw mut enumerator);
    if hr < 0 as HRESULT {
        return hresult_to_status(hr);
    }
    IWICEnumMetadataItem_Reset(enumerator);
    item_value = buf.offset(prop_count as isize) as *mut ::core::ffi::c_char;
    PropVariantInit!(&raw mut id);
    PropVariantInit!(&raw mut value);
    i = 0 as UINT;
    while i < prop_count {
        let mut item: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
        let mut items_returned: ULONG = 0;
        let mut item_size: UINT = 0;
        hr = IWICEnumMetadataItem_Next(
            enumerator,
            1 as ULONG,
            ::core::ptr::null_mut::<PROPVARIANT>(),
            &raw mut id,
            &raw mut value,
            &raw mut items_returned,
        );
        if hr != S_OK as HRESULT {
            break;
        }
        if id.vt as ::core::ffi::c_int != VT_UI2 as ::core::ffi::c_int {
            WINE_FIXME!("not supported propvariant type for id: %u\n", id.vt as ::core::ffi::c_int);
        } else {
            item_size = propvariant_size(&raw mut value);
            if item_size != 0 {
                item = malloc(
                    (item_size as size_t)
                        .wrapping_add(::core::mem::size_of::<PropertyItem>() as size_t),
                ) as *mut PropertyItem;
                propvariant_to_item(
                    &raw mut value,
                    item,
                    (item_size as usize)
                        .wrapping_add(::core::mem::size_of::<PropertyItem>() as usize)
                        as UINT,
                    id.__bindgen_anon_1.uiVal as PROPID,
                );
                (*buf.offset(i as isize)).id = (*item).id;
                (*buf.offset(i as isize)).type_ = (*item).type_;
                (*buf.offset(i as isize)).length = item_size as ULONG;
                let ref mut fresh44 = (*buf.offset(i as isize)).value;
                *fresh44 = item_value as *mut ::core::ffi::c_void;
                memcpy(
                    item_value as *mut ::core::ffi::c_void,
                    (*item).value,
                    item_size as size_t,
                );
                item_value = item_value.offset(item_size as isize);
                free(item as *mut ::core::ffi::c_void);
            }
            PropVariantClear(&raw mut id);
            PropVariantClear(&raw mut value);
        }
        i = i.wrapping_add(1);
    }
    IWICEnumMetadataItem_Release(enumerator);
    if hr != S_OK as HRESULT {
        return PropertyNotFound;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageGetFrameCount(
    image: *mut GpImage,
    dimensionID: *const GUID,
    count: *mut UINT,
) -> GpStatus {
    if image.is_null() || count.is_null() {
        return InvalidParameter;
    }

    if dimensionID.is_null()
        || IsEqualGUID!(dimensionID, core::ptr::addr_of!((*image).format))
        || IsEqualGUID!(dimensionID, core::ptr::addr_of!(FrameDimensionPage))
        || IsEqualGUID!(dimensionID, core::ptr::addr_of!(FrameDimensionTime))
    {
        *count = (*image).frame_count;
        return Ok_0;
    }

    return InvalidParameter;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageGetFrameDimensionsCount(
    mut image: *mut GpImage,
    mut count: *mut UINT,
) -> GpStatus {
    if image.is_null() || count.is_null() {
        return InvalidParameter;
    }

    *count = 1;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageGetFrameDimensionsList(
    image: *mut GpImage,
    dimensionIDs: *mut GUID,
    count: UINT,
) -> GpStatus {
    let mut i: ::core::ffi::c_int;
    let mut result: *const GUID = core::ptr::null::<GUID>();

    if image.is_null() || dimensionIDs.is_null() || count != 1 {
        return InvalidParameter;
    }

    i = 0;
    while !image_format_dimensions[i as usize].format.is_null() {
        if IsEqualGUID!(
            core::ptr::addr_of!((*image).format),
            image_format_dimensions[i as usize].format,
        )
        {
            result = image_format_dimensions[i as usize].dimension;
            break;
        }
        i += 1;
    }

    if result.is_null() {
        result = core::ptr::addr_of!(FrameDimensionPage);
    }

    memcpy(
        dimensionIDs as *mut ::core::ffi::c_void,
        result as *const ::core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipLoadImageFromFile(filename: *const WCHAR, image: *mut *mut GpImage) -> GpStatus {
    let mut stat: GpStatus = 0;
    let mut stream: *mut IStream = core::ptr::null_mut();

    if filename.is_null() || image.is_null() {
        return 2; // InvalidParameter
    }

    *image = core::ptr::null_mut();

    stat = GdipCreateStreamOnFile(filename, GENERIC_READ as UINT, core::ptr::addr_of_mut!(stream));

    if stat != 0 { // Ok_0
        return stat;
    }

    stat = GdipLoadImageFromStream(stream, image);

    IStream_Release(stream);

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipLoadImageFromFileICM(filename: *const WCHAR, image: *mut *mut GpImage) -> GpStatus {
    return GdipLoadImageFromFile(filename, image);
}

unsafe extern "C" fn add_property(bitmap: *mut GpBitmap, item: *mut PropertyItem) {
    let mut prop_size: UINT = 0;
    let mut prop_count: UINT = 0;
    let mut prop_item: *mut PropertyItem = core::ptr::null_mut();
    if (*bitmap).prop_item.is_null() {
        prop_count = 0 as UINT;
        prop_size = prop_count;
        prop_item = calloc(
            1 as size_t,
            ((*item).length as size_t).wrapping_add(core::mem::size_of::<PropertyItem>() as size_t),
        ) as *mut PropertyItem;
        if prop_item.is_null() {
            return;
        }
    } else {
        let mut i: UINT = 0;
        let mut item_value: *mut core::ffi::c_char = core::ptr::null_mut();

        GdipGetPropertySize(
            core::ptr::addr_of_mut!((*bitmap).image),
            core::ptr::addr_of_mut!(prop_size),
            core::ptr::addr_of_mut!(prop_count),
        );

        prop_item = calloc(
            1 as size_t,
            (prop_size as size_t)
                .wrapping_add((*item).length as size_t)
                .wrapping_add(core::mem::size_of::<PropertyItem>() as size_t),
        ) as *mut PropertyItem;
        if prop_item.is_null() {
            return;
        }
        memcpy(
            prop_item as *mut core::ffi::c_void,
            (*bitmap).prop_item as *const core::ffi::c_void,
            (core::mem::size_of::<PropertyItem>() as size_t).wrapping_mul((*bitmap).prop_count as size_t),
        );
        prop_size = (prop_size as size_t).wrapping_sub(
            (core::mem::size_of::<PropertyItem>() as size_t).wrapping_mul((*bitmap).prop_count as size_t),
        ) as UINT;
        memcpy(
            prop_item.add(prop_count as usize + 1 as usize) as *mut core::ffi::c_void,
            (*bitmap).prop_item.add(prop_count as usize) as *const core::ffi::c_void,
            prop_size as size_t,
        );

        item_value = prop_item.add(prop_count as usize + 1 as usize) as *mut core::ffi::c_char;

        i = 0 as UINT;
        while i < prop_count {
            (*prop_item.add(i as usize)).value = item_value as *mut core::ffi::c_void;
            item_value = item_value.add((*prop_item.add(i as usize)).length as usize);
            i += 1;
        }
    }

    (*prop_item.add(prop_count as usize)).id = (*item).id;
    (*prop_item.add(prop_count as usize)).type_ = (*item).type_;
    (*prop_item.add(prop_count as usize)).length = (*item).length;
    (*prop_item.add(prop_count as usize)).value = (prop_item.add(prop_count as usize + 1 as usize)
        as *mut core::ffi::c_char)
        .add(prop_size as usize) as *mut core::ffi::c_void;
    memcpy(
        (*prop_item.add(prop_count as usize)).value,
        (*item).value,
        (*item).length as size_t,
    );

    free((*bitmap).prop_item as *mut core::ffi::c_void);
    (*bitmap).prop_item = prop_item;
    (*bitmap).prop_count = (*bitmap).prop_count.wrapping_add(1);
}

unsafe extern "C" fn get_bool_property(reader: *mut IWICMetadataReader, guid: *const GUID, prop_name: *const WCHAR) -> BOOL {
    let mut hr: HRESULT;
    let mut format: GUID = core::mem::zeroed();
    let mut id: PROPVARIANT = core::mem::zeroed();
    let mut value: PROPVARIANT = core::mem::zeroed();
    let mut ret: BOOL = FALSE;

    hr = IWICMetadataReader_GetMetadataFormat(reader, core::ptr::addr_of_mut!(format));
    if hr < 0 || !IsEqualGUID!(core::ptr::addr_of_mut!(format), guid) {
        return FALSE;
    }

    PropVariantInit!(core::ptr::addr_of_mut!(id));
    PropVariantInit!(core::ptr::addr_of_mut!(value));

    id.vt = VT_LPWSTR;
    id.__bindgen_anon_1.pwszVal = CoTaskMemAlloc(
        ((lstrlenW(prop_name) + 1) as SIZE_T)
            * (core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if id.__bindgen_anon_1.pwszVal.is_null() {
        return FALSE;
    }
    lstrcpyW(id.__bindgen_anon_1.pwszVal, prop_name);
    hr = IWICMetadataReader_GetValue(
        reader,
        core::ptr::null::<PROPVARIANT>(),
        core::ptr::addr_of_mut!(id),
        core::ptr::addr_of_mut!(value),
    );
    if hr == S_OK && value.vt == VT_BOOL {
        ret = value.__bindgen_anon_1.boolVal as BOOL;
    }

    PropVariantClear(core::ptr::addr_of_mut!(id));
    PropVariantClear(core::ptr::addr_of_mut!(value));

    return ret;
}

unsafe extern "C" fn get_property(reader: *mut IWICMetadataReader, guid: *const GUID, prop_name: *const WCHAR) -> *mut PropertyItem {
    let mut hr: HRESULT;
    let mut format: GUID = core::mem::zeroed::<GUID>();
    let mut id: PROPVARIANT = core::mem::zeroed::<PROPVARIANT>();
    let mut value: PROPVARIANT = core::mem::zeroed::<PROPVARIANT>();
    let mut item: *mut PropertyItem = core::ptr::null_mut::<PropertyItem>();

    hr = IWICMetadataReader_GetMetadataFormat(reader, core::ptr::addr_of_mut!(format));
    if (hr < 0) || !IsEqualGUID!(core::ptr::addr_of!(format), guid) {
        return core::ptr::null_mut();
    }

    PropVariantInit!(core::ptr::addr_of_mut!(id));
    PropVariantInit!(core::ptr::addr_of_mut!(value));

    id.vt = VT_LPWSTR as VARTYPE;
    id.__bindgen_anon_1.pwszVal = CoTaskMemAlloc(
        ((lstrlenW(prop_name as LPCWSTR) + 1) as SIZE_T)
            .wrapping_mul(core::mem::size_of::<WCHAR>() as SIZE_T),
    ) as LPWSTR;
    if id.__bindgen_anon_1.pwszVal.is_null() {
        return core::ptr::null_mut();
    }
    lstrcpyW(id.__bindgen_anon_1.pwszVal, prop_name as LPCWSTR);
    hr = IWICMetadataReader_GetValue(
        reader,
        core::ptr::null::<PROPVARIANT>(),
        core::ptr::addr_of_mut!(id),
        core::ptr::addr_of_mut!(value),
    );
    if hr == S_OK {
        let mut item_size: UINT = propvariant_size(core::ptr::addr_of_mut!(value));
        if item_size != 0 {
            item_size = item_size.wrapping_add(core::mem::size_of::<PropertyItem>() as UINT);
            item = calloc(1 as size_t, item_size as size_t) as *mut PropertyItem;
            if propvariant_to_item(
                core::ptr::addr_of_mut!(value),
                item,
                item_size,
                0 as PROPID,
            ) != Ok_0
            {
                free(item as *mut core::ffi::c_void);
                item = core::ptr::null_mut::<PropertyItem>();
            }
        }
    }

    PropVariantClear(core::ptr::addr_of_mut!(id));
    PropVariantClear(core::ptr::addr_of_mut!(value));

    return item;
}

unsafe extern "C" fn get_gif_comment(reader: *mut IWICMetadataReader) -> *mut PropertyItem {
    let mut comment: *mut PropertyItem;
    comment = get_property(reader, core::ptr::addr_of!(GUID_MetadataFormatGifComment), RUSTCONV_WSTR_70D5A066BF47.as_ptr());
    if !comment.is_null() {
        (*comment).id = PropertyTagExifUserComment as PROPID;
    }
    return comment;
}

unsafe extern "C" fn get_gif_loopcount(reader: *mut IWICMetadataReader) -> *mut PropertyItem {
    let mut appext: *mut PropertyItem = core::ptr::null_mut::<PropertyItem>();
    let mut appdata: *mut PropertyItem = core::ptr::null_mut::<PropertyItem>();
    let mut loop_0: *mut PropertyItem = core::ptr::null_mut::<PropertyItem>();

    appext = get_property(reader, core::ptr::addr_of!(GUID_MetadataFormatAPE), RUSTCONV_WSTR_0C7319B93B0B.as_ptr());
    if !appext.is_null() {
        if (*appext).type_ as i32 == PropertyTagTypeByte
            && (*appext).length == 11
            && (memcmp(
                    (*appext).value as *const core::ffi::c_void,
                    b"NETSCAPE2.0\0".as_ptr() as *const core::ffi::c_char as *const core::ffi::c_void,
                    11 as size_t,
                ) == 0
                || memcmp(
                    (*appext).value as *const core::ffi::c_void,
                    b"ANIMEXTS1.0\0".as_ptr() as *const core::ffi::c_char as *const core::ffi::c_void,
                    11 as size_t,
                ) == 0)
        {
            appdata = get_property(reader, core::ptr::addr_of!(GUID_MetadataFormatAPE), RUSTCONV_WSTR_05F3C233D307.as_ptr());
            if !appdata.is_null() {
                if (*appdata).type_ as i32 == PropertyTagTypeByte
                    && (*appdata).length == 4
                {
                    let data: *mut BYTE = (*appdata).value as *mut BYTE;
                    if *data.offset(0 as isize) as i32 == 3
                        && *data.offset(1 as isize) as i32 == 1
                    {
                        loop_0 = calloc(
                            1 as size_t,
                            (::core::mem::size_of::<PropertyItem>() as size_t)
                                .wrapping_add(::core::mem::size_of::<SHORT>() as size_t),
                        ) as *mut PropertyItem;
                        if !loop_0.is_null() {
                            (*loop_0).type_ = PropertyTagTypeShort as WORD;
                            (*loop_0).id = PropertyTagLoopCount as PROPID;
                            (*loop_0).length = ::core::mem::size_of::<SHORT>() as ULONG;
                            (*loop_0).value = loop_0.offset(1 as isize) as *mut core::ffi::c_void;
                            *((*loop_0).value as *mut SHORT) = ((*data.offset(2 as isize) as i32)
                                | ((*data.offset(3 as isize) as i32) << 8))
                                as SHORT;
                        }
                    }
                }
            }
        }
    }

    free(appext as *mut core::ffi::c_void);
    free(appdata as *mut core::ffi::c_void);

    return loop_0;
}

unsafe extern "C" fn get_gif_background(reader: *mut IWICMetadataReader) -> *mut PropertyItem {
    let mut background: *mut PropertyItem = core::ptr::null_mut();

    if get_bool_property(reader, core::ptr::addr_of!(GUID_MetadataFormatLSD), RUSTCONV_WSTR_F0EBC1DEB5E5.as_ptr()) != 0 {
        background = get_property(reader, core::ptr::addr_of!(GUID_MetadataFormatLSD), RUSTCONV_WSTR_90A1B63F27E1.as_ptr());
        if !background.is_null() {
            (*background).id = PropertyTagIndexBackground as PROPID;
        }
    }

    return background;
}

unsafe extern "C" fn get_gif_palette(
    mut decoder: *mut IWICBitmapDecoder,
    mut reader: *mut IWICMetadataReader,
) -> *mut PropertyItem {
    let mut hr: HRESULT = 0;
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut::<IWICImagingFactory>();
    let mut palette: *mut IWICPalette = core::ptr::null_mut::<IWICPalette>();
    let mut count: UINT = 0 as UINT;
    let mut colors: [WICColor; 256] = [0; 256];

    if get_bool_property(
        reader,
        core::ptr::addr_of!(GUID_MetadataFormatLSD),
        RUSTCONV_WSTR_F0EBC1DEB5E5.as_ptr(),
    ) == 0
    {
        return core::ptr::null_mut::<PropertyItem>();
    }

    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION as UINT, core::ptr::addr_of_mut!(factory));
    if hr != S_OK {
        return core::ptr::null_mut::<PropertyItem>();
    }

    hr = IWICImagingFactory_CreatePalette(factory, core::ptr::addr_of_mut!(palette));
    if hr == S_OK {
        hr = IWICBitmapDecoder_CopyPalette(decoder, palette);
        if hr == S_OK {
            IWICPalette_GetColors(
                palette,
                256 as UINT,
                core::ptr::addr_of_mut!(colors) as *mut WICColor,
                core::ptr::addr_of_mut!(count),
            );
        }

        IWICPalette_Release(palette);
    }

    IWICImagingFactory_Release(factory);

    if count != 0 {
        let mut pal: *mut PropertyItem = core::ptr::null_mut::<PropertyItem>();
        let mut i: UINT = 0;
        let mut rgb: *mut BYTE = core::ptr::null_mut::<BYTE>();

        pal = calloc(
            1 as size_t,
            (core::mem::size_of::<PropertyItem>() as size_t).wrapping_add(
                count.wrapping_mul(3 as UINT) as size_t,
            ),
        ) as *mut PropertyItem;
        if pal.is_null() {
            return core::ptr::null_mut::<PropertyItem>();
        }
        (*pal).type_ = PropertyTagTypeByte as WORD;
        (*pal).id = PropertyTagGlobalPalette as PROPID;
        (*pal).value = pal.offset(1 as isize) as *mut core::ffi::c_void;
        (*pal).length = count.wrapping_mul(3 as UINT) as ULONG;

        rgb = (*pal).value as *mut BYTE;

        i = 0 as UINT;
        while i < count {
            *rgb.offset(i.wrapping_mul(3 as UINT) as isize) =
                ((colors[i as usize] >> 16) & 0xff) as BYTE;
            *rgb.offset(
                i.wrapping_mul(3 as UINT)
                    .wrapping_add(1 as UINT) as isize,
            ) = ((colors[i as usize] >> 8) & 0xff) as BYTE;
            *rgb.offset(
                i.wrapping_mul(3 as UINT)
                    .wrapping_add(2 as UINT) as isize,
            ) = (colors[i as usize] & 0xff) as BYTE;
            i = i.wrapping_add(1);
        }

        return pal;
    }

    return core::ptr::null_mut::<PropertyItem>();
}

unsafe extern "C" fn get_gif_transparent_idx(reader: *mut IWICMetadataReader) -> *mut PropertyItem {
    let mut index: *mut PropertyItem = core::ptr::null_mut();

    if get_bool_property(reader, core::ptr::addr_of!(GUID_MetadataFormatGCE), RUSTCONV_WSTR_33E3EEFC4A56.as_ptr()) != 0
    {
        index = get_property(reader, core::ptr::addr_of!(GUID_MetadataFormatGCE), RUSTCONV_WSTR_72C153678932.as_ptr());
        if !index.is_null() {
            (*index).id = PropertyTagIndexTransparent as PROPID;
        }
    }
    return index;
}

unsafe extern "C" fn get_gif_frame_property(
    frame: *mut IWICBitmapFrameDecode,
    format: *const GUID,
    property: *const WCHAR,
    value: *mut LONG,
) {
    let mut hr: HRESULT;
    let mut block_reader: *mut IWICMetadataBlockReader = core::ptr::null_mut();
    let mut reader: *mut IWICMetadataReader = core::ptr::null_mut();
    let mut block_count: UINT;
    let mut i: UINT;
    let mut prop: *mut PropertyItem;

    hr = IWICBitmapFrameDecode_QueryInterface(
        frame,
        &raw const IID_IWICMetadataBlockReader,
        &raw mut block_reader as *mut *mut core::ffi::c_void,
    );
    if hr == S_OK {
        block_count = 0;
        hr = IWICMetadataBlockReader_GetCount(block_reader, &raw mut block_count);
        if hr == S_OK {
            i = 0;
            while i < block_count {
                hr = IWICMetadataBlockReader_GetReaderByIndex(block_reader, i, &raw mut reader);
                if hr == S_OK {
                    prop = get_property(reader, format, property);
                    if !prop.is_null() {
                        if (*prop).type_ as core::ffi::c_int == PropertyTagTypeByte
                            && (*prop).length == 1
                        {
                            *value = *((*prop).value as *mut BYTE) as LONG;
                        } else if (*prop).type_ as core::ffi::c_int == PropertyTagTypeShort
                            && (*prop).length == 2
                        {
                            *value = *((*prop).value as *mut SHORT) as LONG;
                        }

                        free(prop as *mut core::ffi::c_void);
                    }
                    IWICMetadataReader_Release(reader);
                }
                i = i.wrapping_add(1);
            }
        }
        IWICMetadataBlockReader_Release(block_reader);
    }
}

unsafe extern "C" fn gif_metadata_reader(
    bitmap: *mut GpBitmap,
    decoder: *mut IWICBitmapDecoder,
    active_frame: UINT,
) {
    let mut hr: HRESULT = 0;
    let mut frame: *mut IWICBitmapFrameDecode = ::core::ptr::null_mut::<IWICBitmapFrameDecode>();
    let mut block_reader: *mut IWICMetadataBlockReader =
        ::core::ptr::null_mut::<IWICMetadataBlockReader>();
    let mut reader: *mut IWICMetadataReader = ::core::ptr::null_mut::<IWICMetadataReader>();
    let mut frame_count: UINT = 0;
    let mut block_count: UINT = 0;
    let mut i: UINT = 0;
    let mut delay: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
    let mut comment: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
    let mut background: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
    let mut transparent_idx: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
    let mut loop_0: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
    let mut palette: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();

    IWICBitmapDecoder_GetFrameCount(decoder, &raw mut frame_count);
    delay = calloc(
        1 as size_t,
        (::core::mem::size_of::<PropertyItem>() as size_t).wrapping_add(
            (frame_count as size_t).wrapping_mul(::core::mem::size_of::<LONG>() as size_t),
        ),
    ) as *mut PropertyItem;
    if !delay.is_null() {
        let mut value: *mut LONG = ::core::ptr::null_mut::<LONG>();
        let mut frame_delay: LONG = 0 as LONG;

        (*delay).type_ = PropertyTagTypeLong as WORD;
        (*delay).id = PropertyTagFrameDelay as PROPID;
        (*delay).length =
            (frame_count as usize).wrapping_mul(::core::mem::size_of::<LONG>() as usize) as ULONG;
        (*delay).value =
            delay.offset(1 as isize) as *mut ::core::ffi::c_void;

        value = (*delay).value as *mut LONG;

        i = 0 as UINT;
        while i < frame_count {
            hr = IWICBitmapDecoder_GetFrame(decoder, i, &raw mut frame);
            if hr == S_OK {
                get_gif_frame_property(
                    frame,
                    &raw const GUID_MetadataFormatGCE,
                    RUSTCONV_WSTR_84E9672C86B7.as_ptr(),
                    &raw mut frame_delay,
                );
                IWICBitmapFrameDecode_Release(frame);
            }
            *value.offset(i as isize) = frame_delay;
            i = i.wrapping_add(1);
        }
    }

    hr = IWICBitmapDecoder_QueryInterface(
        decoder,
        &raw const IID_IWICMetadataBlockReader,
        &raw mut block_reader as *mut *mut ::core::ffi::c_void,
    );
    if hr == S_OK {
        hr = IWICMetadataBlockReader_GetCount(block_reader, &raw mut block_count);
        if hr == S_OK {
            i = 0 as UINT;
            while i < block_count {
                hr = IWICMetadataBlockReader_GetReaderByIndex(block_reader, i, &raw mut reader);
                if hr == S_OK {
                    if comment.is_null() {
                        comment = get_gif_comment(reader);
                    }

                    if loop_0.is_null() {
                        loop_0 = get_gif_loopcount(reader);
                    }

                    if background.is_null() {
                        background = get_gif_background(reader);
                    }

                    if palette.is_null() {
                        palette = get_gif_palette(decoder, reader);
                    }

                    IWICMetadataReader_Release(reader);
                }
                i = i.wrapping_add(1);
            }
        }
        IWICMetadataBlockReader_Release(block_reader);
    }

    if loop_0.is_null() {
        loop_0 = calloc(
            1 as size_t,
            (::core::mem::size_of::<PropertyItem>() as size_t).wrapping_add(
                ::core::mem::size_of::<SHORT>() as size_t,
            ),
        ) as *mut PropertyItem;
        if !loop_0.is_null() {
            (*loop_0).type_ = PropertyTagTypeShort as WORD;
            (*loop_0).id = PropertyTagLoopCount as PROPID;
            (*loop_0).length = ::core::mem::size_of::<SHORT>() as ULONG;
            (*loop_0).value =
                loop_0.offset(1 as isize) as *mut ::core::ffi::c_void;
            *((*loop_0).value as *mut SHORT) = 1 as SHORT;
        }
    }

    if !delay.is_null() {
        add_property(bitmap, delay);
    }
    if !comment.is_null() {
        add_property(bitmap, comment);
    }
    if !loop_0.is_null() {
        add_property(bitmap, loop_0);
    }
    if !palette.is_null() {
        add_property(bitmap, palette);
    }
    if !background.is_null() {
        add_property(bitmap, background);
    }

    free(delay as *mut ::core::ffi::c_void);
    free(comment as *mut ::core::ffi::c_void);
    free(loop_0 as *mut ::core::ffi::c_void);
    free(palette as *mut ::core::ffi::c_void);
    free(background as *mut ::core::ffi::c_void);

    /* Win7 gdiplus always returns transparent color index from frame 0 */
    hr = IWICBitmapDecoder_GetFrame(decoder, 0 as UINT, &raw mut frame);
    if hr != S_OK {
        return;
    }

    hr = IWICBitmapFrameDecode_QueryInterface(
        frame,
        &raw const IID_IWICMetadataBlockReader,
        &raw mut block_reader as *mut *mut ::core::ffi::c_void,
    );
    if hr == S_OK {
        hr = IWICMetadataBlockReader_GetCount(block_reader, &raw mut block_count);
        if hr == S_OK {
            i = 0 as UINT;
            while i < block_count {
                hr = IWICMetadataBlockReader_GetReaderByIndex(block_reader, i, &raw mut reader);
                if hr == S_OK {
                    if transparent_idx.is_null() {
                        transparent_idx = get_gif_transparent_idx(reader);
                    }

                    IWICMetadataReader_Release(reader);
                }
                i = i.wrapping_add(1);
            }
        }
        IWICMetadataBlockReader_Release(block_reader);
    }

    if !transparent_idx.is_null() {
        add_property(bitmap, transparent_idx);
    }
    free(transparent_idx as *mut ::core::ffi::c_void);

    IWICBitmapFrameDecode_Release(frame);
}

unsafe extern "C" fn create_prop(propid: PROPID, value: *mut PROPVARIANT) -> *mut PropertyItem {
    let mut item: *mut PropertyItem = core::ptr::null_mut();
    let mut item_size: UINT = propvariant_size(value);

    if item_size != 0 {
        item_size += core::mem::size_of::<PropertyItem>() as UINT;
        item = calloc(1, item_size as usize) as *mut PropertyItem;
        if propvariant_to_item(value, item, item_size, propid) != Ok_0 {
            free(item as *mut core::ffi::c_void);
            item = core::ptr::null_mut();
        }
    }

    return item;
}

unsafe extern "C" fn get_ulong_by_index(reader: *mut IWICMetadataReader, index: ULONG) -> ULONG {
    let mut value: PROPVARIANT = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut result: ULONG = 0;

    hr = IWICMetadataReader_GetValueByIndex(
        reader,
        index as UINT,
        core::ptr::null_mut::<PROPVARIANT>(),
        core::ptr::null_mut::<PROPVARIANT>(),
        core::ptr::addr_of_mut!(value),
    );
    if hr >= 0 {
        match value.vt as ::core::ffi::c_int {
            VT_UI4 => {
                result = value.__bindgen_anon_1.ulVal;
            }
            _ => {
                ERR!("unhandled case %u\n", value.vt as core::ffi::c_int);
            }
        }
        PropVariantClear(core::ptr::addr_of_mut!(value));
    }
    return result;
}

unsafe extern "C" fn png_read_text(reader: *mut IWICMetadataReader, bitmap: *mut GpBitmap, seen_text: *mut *mut BOOL) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: UINT;
    let mut name: PROPVARIANT = core::mem::zeroed();
    let mut value: PROPVARIANT = core::mem::zeroed();
    let mut item: *mut PropertyItem;
    static mut keywords: [keyword_info; 7] = [
        keyword_info {
            name: b"Title\0".as_ptr() as *const i8,
            propid: PropertyTagImageTitle as PROPID,
        },
        keyword_info {
            name: b"Author\0".as_ptr() as *const i8,
            propid: PropertyTagArtist as PROPID,
        },
        keyword_info {
            name: b"Description\0".as_ptr() as *const i8,
            propid: PropertyTagImageDescription as PROPID,
        },
        keyword_info {
            name: b"Copyright\0".as_ptr() as *const i8,
            propid: PropertyTagCopyright as PROPID,
        },
        keyword_info {
            name: b"Software\0".as_ptr() as *const i8,
            propid: PropertyTagSoftwareUsed as PROPID,
        },
        keyword_info {
            name: b"Source\0".as_ptr() as *const i8,
            propid: PropertyTagEquipModel as PROPID,
        },
        keyword_info {
            name: b"Comment\0".as_ptr() as *const i8,
            propid: PropertyTagExifUserComment as PROPID,
        },
    ];

    if (*seen_text).is_null() {
        *seen_text = calloc(
            ARRAY_SIZE!(keywords) as usize,
            core::mem::size_of::<BOOL>() as usize,
        ) as *mut BOOL;
    }
    if (*seen_text).is_null() {
        return E_OUTOFMEMORY;
    }

    hr = IWICMetadataReader_GetValueByIndex(
        reader,
        0 as UINT,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(name),
        core::ptr::addr_of_mut!(value),
    );
    if hr < 0 {
        return hr;
    }

    if name.vt == VT_LPSTR as _ {
        i = 0 as UINT;
        while i < (ARRAY_SIZE!(keywords) as UINT) {
            if strcmp(
                keywords[i as usize].name,
                name.__bindgen_anon_1.pszVal as *const i8,
            ) == 0
            {
                break;
            }
            i += 1;
        }
        if i < (ARRAY_SIZE!(keywords) as UINT) && *(*seen_text).add(i as usize) == 0 {
            *(*seen_text).add(i as usize) = TRUE as BOOL;
            item = create_prop(keywords[i as usize].propid, core::ptr::addr_of_mut!(value));
            if !item.is_null() {
                add_property(bitmap, item);
            }
            free(item as *mut core::ffi::c_void);
        }
    }

    PropVariantClear(core::ptr::addr_of_mut!(name));
    PropVariantClear(core::ptr::addr_of_mut!(value));

    return S_OK;
}

unsafe extern "C" fn png_read_gamma(
    mut reader: *mut IWICMetadataReader,
    mut bitmap: *mut GpBitmap,
) -> HRESULT {
    let mut item: *mut PropertyItem = ::core::ptr::null_mut::<PropertyItem>();
    let mut rational: *mut ULONG = ::core::ptr::null_mut::<ULONG>();
    item = calloc(
        1 as size_t,
        (::core::mem::size_of::<PropertyItem>() as size_t).wrapping_add(
            (::core::mem::size_of::<ULONG>() as size_t)
                .wrapping_mul(2 as size_t),
        ),
    ) as *mut PropertyItem;
    if item.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    (*item).length = (::core::mem::size_of::<ULONG>() as usize)
        .wrapping_mul(2 as usize) as ULONG;
    (*item).type_ = PropertyTagTypeRational as WORD;
    (*item).id = PropertyTagGamma as PROPID;
    (*item).value = item.offset(1 as isize) as *mut ::core::ffi::c_void;
    rational = (*item).value as *mut ULONG;
    *rational.offset(0 as isize) = 100000 as ULONG;
    *rational.offset(1 as isize) =
        get_ulong_by_index(reader, 0 as ULONG);
    add_property(bitmap, item);
    free(item as *mut ::core::ffi::c_void);
    return S_OK as HRESULT;
}

unsafe extern "C" fn png_read_whitepoint(
    mut reader: *mut IWICMetadataReader,
    mut bitmap: *mut GpBitmap,
) -> HRESULT {
    let mut item: *mut PropertyItem;
    let mut rational: *mut ULONG;

    item = calloc(
        1 as usize,
        (core::mem::size_of::<PropertyItem>() as usize).wrapping_add(
            (core::mem::size_of::<ULONG>() as usize).wrapping_mul(4 as usize),
        ),
    ) as *mut PropertyItem;
    if item.is_null() {
        return E_OUTOFMEMORY;
    }

    (*item).length = (core::mem::size_of::<ULONG>() as usize).wrapping_mul(4 as usize) as ULONG;
    (*item).type_ = PropertyTagTypeRational as WORD;
    (*item).id = PropertyTagWhitePoint as PROPID;
    (*item).value = item.offset(1 as isize) as *mut core::ffi::c_void;
    rational = (*item).value as *mut ULONG;
    *rational.offset(0 as isize) = get_ulong_by_index(reader, 0 as ULONG);
    *rational.offset(1 as isize) = 100000 as ULONG;
    *rational.offset(2 as isize) = get_ulong_by_index(reader, 1 as ULONG);
    *rational.offset(3 as isize) = 100000 as ULONG;
    add_property(bitmap, item);
    free(item as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "C" fn png_read_chromaticity(reader: *mut IWICMetadataReader, bitmap: *mut GpBitmap) -> HRESULT {
    let mut item: *mut PropertyItem;
    let mut rational: *mut ULONG;

    item = calloc(1 as usize, (core::mem::size_of::<PropertyItem>() as usize).wrapping_add((core::mem::size_of::<ULONG>() as usize).wrapping_mul(12 as usize))) as *mut PropertyItem;
    if item.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }

    (*item).length = (core::mem::size_of::<ULONG>() as usize).wrapping_mul(12 as usize) as ULONG;
    (*item).type_ = PropertyTagTypeRational as WORD;
    (*item).id = PropertyTagPrimaryChromaticities as PROPID;
    (*item).value = item.offset(1 as isize) as *mut ::core::ffi::c_void;
    rational = (*item).value as *mut ULONG;
    *rational.offset(0 as isize) = get_ulong_by_index(reader, 2 as ULONG);
    *rational.offset(1 as isize) = 100000 as ULONG;
    *rational.offset(2 as isize) = get_ulong_by_index(reader, 3 as ULONG);
    *rational.offset(3 as isize) = 100000 as ULONG;
    *rational.offset(4 as isize) = get_ulong_by_index(reader, 4 as ULONG);
    *rational.offset(5 as isize) = 100000 as ULONG;
    *rational.offset(6 as isize) = get_ulong_by_index(reader, 5 as ULONG);
    *rational.offset(7 as isize) = 100000 as ULONG;
    *rational.offset(8 as isize) = get_ulong_by_index(reader, 6 as ULONG);
    *rational.offset(9 as isize) = 100000 as ULONG;
    *rational.offset(10 as isize) = get_ulong_by_index(reader, 7 as ULONG);
    *rational.offset(11 as isize) = 100000 as ULONG;
    add_property(bitmap, item);
    free(item as *mut ::core::ffi::c_void);

    return S_OK as HRESULT;
}

unsafe extern "C" fn png_read_time(reader: *mut IWICMetadataReader, bitmap: *mut GpBitmap) -> HRESULT {
    let mut hr: HRESULT;
    let mut item_size: UINT;
    let mut i: UINT;
    let mut item: *mut PropertyItem;
    let mut value: PROPVARIANT = core::mem::zeroed();
    let mut datetime: [USHORT; 6] = [0; 6];

    i = 0 as UINT;
    while i < 6 as UINT {
        hr = IWICMetadataReader_GetValueByIndex(
            reader,
            i,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(value),
        );
        if hr < 0 {
            return hr;
        }
        if i == 0 as UINT && value.vt as i32 == VT_UI2 as i32 {
            datetime[0 as usize] = value.__bindgen_anon_1.uiVal;
        } else if i > 0 as UINT && value.vt as i32 == VT_UI1 as i32 {
            datetime[i as usize] = value.__bindgen_anon_1.bVal as USHORT;
        } else {
            PropVariantClear(core::ptr::addr_of_mut!(value));
            return E_FAIL;
        }
        PropVariantClear(core::ptr::addr_of_mut!(value));
        i = i.wrapping_add(1);
    }

    item_size = 20 as UINT;
    item = calloc(
        1 as usize,
        core::mem::size_of::<PropertyItem>().wrapping_add(item_size as usize),
    ) as *mut PropertyItem;
    if item.is_null() {
        return E_OUTOFMEMORY;
    }

    (*item).id = PropertyTagDateTime as PROPID;
    (*item).type_ = PropertyTagTypeASCII as WORD;
    (*item).length = item_size as ULONG;
    (*item).value = item.offset(1 as isize) as *mut core::ffi::c_void;
    snprintf(
        (*item).value as *mut core::ffi::c_char,
        item_size as usize,
        b"%04u:%02u:%02u %02u:%02u:%02u\0".as_ptr() as *const core::ffi::c_char,
        datetime[0 as usize] as core::ffi::c_int,
        datetime[1 as usize] as core::ffi::c_int,
        datetime[2 as usize] as core::ffi::c_int,
        datetime[3 as usize] as core::ffi::c_int,
        datetime[4 as usize] as core::ffi::c_int,
        datetime[5 as usize] as core::ffi::c_int,
    );

    add_property(bitmap, item);
    free(item as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "C" fn png_read_histogram(reader: *mut IWICMetadataReader, bitmap: *mut GpBitmap) -> HRESULT {
    let mut hr: HRESULT;
    let mut item: *mut PropertyItem;
    let mut value: PROPVARIANT = core::mem::zeroed();

    hr = IWICMetadataReader_GetValueByIndex(reader, 0 as UINT, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(value));
    if hr < 0 {
        return hr;
    }

    item = create_prop(PropertyTagPaletteHistogram as UINT, core::ptr::addr_of_mut!(value));
    if !item.is_null() {
        add_property(bitmap, item);
    }
    free(item as *mut ::core::ffi::c_void);

    PropVariantClear(core::ptr::addr_of_mut!(value));

    return S_OK;
}

unsafe extern "C" fn png_add_unit_properties(frame: *mut IWICBitmapFrameDecode, bitmap: *mut GpBitmap) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut dpiX: f64 = 0.0;
    let mut dpiY: f64 = 0.0;
    let mut unit: *mut PropertyItem = core::ptr::null_mut();
    let mut unitX: *mut PropertyItem = core::ptr::null_mut();
    let mut unitY: *mut PropertyItem = core::ptr::null_mut();

    hr = IWICBitmapFrameDecode_GetResolution(frame, core::ptr::addr_of_mut!(dpiX), core::ptr::addr_of_mut!(dpiY));
    if hr < 0 {
        return hr;
    }

    unit = calloc(1, core::mem::size_of::<PropertyItem>() + 1) as *mut PropertyItem;
    unitX = calloc(1, core::mem::size_of::<PropertyItem>() + 4) as *mut PropertyItem;
    unitY = calloc(1, core::mem::size_of::<PropertyItem>() + 4) as *mut PropertyItem;

    if unit.is_null() || unitX.is_null() || unitY.is_null() {
        free(unit as *mut core::ffi::c_void);
        free(unitX as *mut core::ffi::c_void);
        free(unitY as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*unit).type_ = PropertyTagTypeByte as WORD;
    (*unit).id = PropertyTagPixelUnit as PROPID;
    (*unit).length = 1 as ULONG;
    (*unit).value = unit.offset(1 as isize) as *mut core::ffi::c_void;
    *((*unit).value as *mut BYTE) = 1 as BYTE;
    add_property(bitmap, unit);
    free(unit as *mut core::ffi::c_void);

    (*unitX).type_ = PropertyTagTypeLong as WORD;
    (*unitX).id = PropertyTagPixelPerUnitX as PROPID;
    (*unitX).length = 4 as ULONG;
    (*unitX).value = unitX.offset(1 as isize) as *mut core::ffi::c_void;
    *((*unitX).value as *mut ULONG) = (if dpiX == 96.0 {
        0 as core::ffi::c_int
    } else {
        gdip_round((dpiX / 0.0254) as REAL) as core::ffi::c_int
    }) as ULONG;
    add_property(bitmap, unitX);
    free(unitX as *mut core::ffi::c_void);

    (*unitY).type_ = PropertyTagTypeLong as WORD;
    (*unitY).id = PropertyTagPixelPerUnitY as PROPID;
    (*unitY).length = 4 as ULONG;
    (*unitY).value = unitY.offset(1 as isize) as *mut core::ffi::c_void;
    *((*unitY).value as *mut ULONG) = (if dpiY == 96.0 {
        0 as core::ffi::c_int
    } else {
        gdip_round((dpiY / 0.0254) as REAL) as core::ffi::c_int
    }) as ULONG;
    add_property(bitmap, unitY);
    free(unitY as *mut core::ffi::c_void);

    return S_OK;
}

unsafe extern "C" fn png_metadata_reader(bitmap: *mut GpBitmap, decoder: *mut IWICBitmapDecoder, active_frame: UINT) {
    let mut hr: HRESULT;
    let mut frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut block_reader: *mut IWICMetadataBlockReader = core::ptr::null_mut();
    let mut block_count: UINT = 0; // C: uninitialised, set via out-pointer
    let mut i: UINT;
    let mut seen_gamma: BOOL = FALSE;
    let mut seen_whitepoint: BOOL = FALSE;
    let mut seen_chrm: BOOL = FALSE;
    let mut seen_time: BOOL = FALSE;
    let mut seen_histogram: BOOL = FALSE;
    let mut seen_text: *mut BOOL = core::ptr::null_mut();

    hr = IWICBitmapDecoder_GetFrame(decoder, active_frame, &raw mut frame);
    if hr != S_OK {
        return;
    }

    hr = IWICBitmapFrameDecode_QueryInterface(
        frame,
        &raw const IID_IWICMetadataBlockReader,
        &raw mut block_reader as *mut *mut core::ffi::c_void,
    );
    if hr != S_OK {
        IWICBitmapFrameDecode_Release(frame);
        return;
    }

    hr = IWICMetadataBlockReader_GetCount(block_reader, &raw mut block_count);
    if hr != S_OK {
        IWICMetadataBlockReader_Release(block_reader);
        IWICBitmapFrameDecode_Release(frame);
        return;
    }

    i = 0;
    while i < block_count {
        let mut reader: *mut IWICMetadataReader = core::ptr::null_mut();
        let mut format: GUID = core::mem::zeroed();

        hr = IWICMetadataBlockReader_GetReaderByIndex(block_reader, i, &raw mut reader);
        if !(hr != S_OK) {
            hr = IWICMetadataReader_GetMetadataFormat(reader, &raw mut format);
            if hr < 0 {
                IWICMetadataReader_Release(reader);
            } else {
                if IsEqualGUID!(&raw const GUID_MetadataFormatChunktEXt, &raw const format) {
                    png_read_text(reader, bitmap, &raw mut seen_text);
                } else if IsEqualGUID!(&raw const GUID_MetadataFormatChunkgAMA, &raw const format) {
                    if seen_gamma == 0 {
                        hr = png_read_gamma(reader, bitmap);
                        seen_gamma = (hr >= 0) as BOOL;
                    }
                } else if IsEqualGUID!(&raw const GUID_MetadataFormatChunkcHRM, &raw const format) {
                    if seen_whitepoint == 0 {
                        hr = png_read_whitepoint(reader, bitmap);
                        seen_whitepoint = (hr >= 0) as BOOL;
                    }
                    if seen_chrm == 0 {
                        hr = png_read_chromaticity(reader, bitmap);
                        seen_chrm = (hr >= 0) as BOOL;
                    }
                } else if IsEqualGUID!(&raw const GUID_MetadataFormatChunktIME, &raw const format) {
                    if seen_time == 0 {
                        hr = png_read_time(reader, bitmap);
                        seen_time = (hr >= 0) as BOOL;
                    }
                } else if IsEqualGUID!(&raw const GUID_MetadataFormatChunkhIST, &raw const format) {
                    if seen_histogram == 0 {
                        hr = png_read_histogram(reader, bitmap);
                        seen_histogram = (hr >= 0) as BOOL;
                    }
                }

                IWICMetadataReader_Release(reader);
            }
        }
        i = i.wrapping_add(1);
    }
    free(seen_text as *mut core::ffi::c_void);

    png_add_unit_properties(frame, bitmap);

    IWICMetadataBlockReader_Release(block_reader);

    IWICBitmapFrameDecode_Release(frame);
}

unsafe extern "C" fn initialize_decoder_wic(stream: *mut IStream, container: *const GUID, decoder: *mut *mut IWICBitmapDecoder) -> GpStatus {
    let mut factory: *mut IWICImagingFactory = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION as UINT, core::ptr::addr_of_mut!(factory));
    if hr < 0 {
        return hresult_to_status(hr);
    }
    hr = IWICImagingFactory_CreateDecoder(factory, container, core::ptr::null(), decoder);
    IWICImagingFactory_Release(factory);
    if hr < 0 {
        return hresult_to_status(hr);
    }

    // WICDecodeMetadataCacheOnLoad is 1; the 0 here was CacheOnDemand, which hid a failing
    // metadata walk from the load the C reports it through.
    hr = IWICBitmapDecoder_Initialize(*decoder, stream, WICDecodeOptions_WICDecodeMetadataCacheOnLoad as _);
    if hr < 0 {
        IWICBitmapDecoder_Release(*decoder);
        return hresult_to_status(hr);
    }
    return 0; // Ok_0
}

unsafe extern "C" fn decode_frame_wic(decoder: *mut IWICBitmapDecoder, force_conversion: BOOL, active_frame: UINT, metadata_reader: metadata_reader_func, image: *mut *mut GpImage) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut bitmap: *mut GpBitmap = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut source: *mut IWICBitmapSource = core::ptr::null_mut();
    let mut block_reader: *mut IWICMetadataBlockReader = core::ptr::null_mut();
    let mut wic_format: WICPixelFormatGUID = core::mem::zeroed();
    let mut gdip_format: PixelFormat = 0;
    let mut palette: *mut ColorPalette = core::ptr::null_mut();
    let mut palette_type: WICBitmapPaletteType = WICBitmapPaletteTypeFixedHalftone256;
    let mut i: ::core::ffi::c_int = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut frame_count: UINT = 0;
    let mut lockeddata: BitmapData = core::mem::zeroed();
    let mut wrc: WICRect = core::mem::zeroed();

    IWICBitmapDecoder_GetFrameCount(decoder, core::ptr::addr_of_mut!(frame_count));
    hr = IWICBitmapDecoder_GetFrame(decoder, active_frame, core::ptr::addr_of_mut!(frame));
    if hr >= 0 {
        /* got frame */
        hr = IWICBitmapFrameDecode_GetPixelFormat(frame, core::ptr::addr_of_mut!(wic_format));

        if hr >= 0 {
            if force_conversion == 0 {
                i = 0;
                while !pixel_formats[i as usize].wic_format.is_null() {
                    if IsEqualGUID!(core::ptr::addr_of!(wic_format), pixel_formats[i as usize].wic_format) {
                        source = frame as *mut IWICBitmapSource;
                        IWICBitmapSource_AddRef(source);
                        gdip_format = pixel_formats[i as usize].gdip_format;
                        palette_type = pixel_formats[i as usize].palette_type;
                        break;
                    }
                    i += 1;
                }
            }
            if source.is_null() {
                /* unknown format; fall back on 32bppARGB */
                hr = WICConvertBitmapSource(core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA), frame as *mut IWICBitmapSource, core::ptr::addr_of_mut!(source));
                gdip_format = PixelFormat32bppARGB as PixelFormat;
            }
        }

        if hr >= 0 {
            /* got source */
            hr = IWICBitmapSource_GetSize(source, core::ptr::addr_of_mut!(width), core::ptr::addr_of_mut!(height));

            if hr >= 0 {
                status = GdipCreateBitmapFromScan0(width as INT, height as INT, 0, gdip_format, core::ptr::null_mut(), core::ptr::addr_of_mut!(bitmap));
            }

            if hr >= 0 && status == Ok_0 {
                /* created bitmap */
                status = GdipBitmapLockBits(bitmap, core::ptr::null(), ImageLockModeWrite as UINT, gdip_format, core::ptr::addr_of_mut!(lockeddata));
                if status == Ok_0 {
                    /* locked bitmap */
                    wrc.X = 0;
                    wrc.Width = width as INT;
                    wrc.Height = 1;
                    i = 0;
                    while (i as UINT) < height {
                        wrc.Y = i as INT;
                        hr = IWICBitmapSource_CopyPixels(
                            source,
                            core::ptr::addr_of_mut!(wrc),
                            abs(lockeddata.Stride as ::core::ffi::c_int) as UINT,
                            abs(lockeddata.Stride as ::core::ffi::c_int) as UINT,
                            (lockeddata.Scan0 as *mut BYTE).offset((lockeddata.Stride * i) as isize),
                        );
                        if hr < 0 {
                            break;
                        }
                        i += 1;
                    }

                    GdipBitmapUnlockBits(bitmap, core::ptr::addr_of_mut!(lockeddata));
                }

                if hr >= 0 && status == Ok_0 {
                    *image = core::ptr::addr_of_mut!((*bitmap).image);
                } else {
                    *image = core::ptr::null_mut();
                    GdipDisposeImage(core::ptr::addr_of_mut!((*bitmap).image));
                }

                if hr >= 0 && status == Ok_0 {
                    let mut dpix: f64 = 0.0;
                    let mut dpiy: f64 = 0.0;
                    hr = IWICBitmapSource_GetResolution(source, core::ptr::addr_of_mut!(dpix), core::ptr::addr_of_mut!(dpiy));
                    if hr >= 0 {
                        (*bitmap).image.xres = dpix as REAL;
                        (*bitmap).image.yres = dpiy as REAL;
                    }
                    hr = S_OK;
                }
            }

            IWICBitmapSource_Release(source);
        }

        if hr >= 0 && status == Ok_0 {
            (*bitmap).metadata_reader = core::ptr::null_mut();

            if metadata_reader.is_some() {
                (metadata_reader.unwrap_unchecked())(bitmap, decoder, active_frame);
            } else if IWICBitmapFrameDecode_QueryInterface(frame, core::ptr::addr_of!(IID_IWICMetadataBlockReader), core::ptr::addr_of_mut!(block_reader) as *mut *mut ::core::ffi::c_void) == S_OK {
                let mut block_count: UINT = 0;
                if IWICMetadataBlockReader_GetCount(block_reader, core::ptr::addr_of_mut!(block_count)) == S_OK && block_count != 0 {
                    IWICMetadataBlockReader_GetReaderByIndex(block_reader, 0, core::ptr::addr_of_mut!((*bitmap).metadata_reader));
                }
                IWICMetadataBlockReader_Release(block_reader);
            }

            palette = get_palette(frame, palette_type);
        }
        IWICBitmapFrameDecode_Release(frame);
    }

    if hr < 0 && status == Ok_0 {
        status = hresult_to_status(hr);
    }

    if status == Ok_0 {
        /* Native GDI+ used to be smarter, but since Win7 it just sets these flags. */
        (*bitmap).image.flags |= (ImageFlagsReadOnly as UINT) | (ImageFlagsHasRealPixelSize as UINT) | (ImageFlagsHasRealDPI as UINT);
        if IsEqualGUID!(core::ptr::addr_of!(wic_format), core::ptr::addr_of!(GUID_WICPixelFormat2bppGray))
            || IsEqualGUID!(core::ptr::addr_of!(wic_format), core::ptr::addr_of!(GUID_WICPixelFormat4bppGray))
            || IsEqualGUID!(core::ptr::addr_of!(wic_format), core::ptr::addr_of!(GUID_WICPixelFormat8bppGray))
            || IsEqualGUID!(core::ptr::addr_of!(wic_format), core::ptr::addr_of!(GUID_WICPixelFormat16bppGray))
        {
            (*bitmap).image.flags |= ImageFlagsColorSpaceGRAY as UINT;
        } else {
            (*bitmap).image.flags |= ImageFlagsColorSpaceRGB as UINT;
        }
        (*bitmap).image.frame_count = frame_count;
        (*bitmap).image.current_frame = active_frame;
        (*bitmap).image.decoder = decoder;
        IWICBitmapDecoder_AddRef(decoder);
        if !palette.is_null() {
            free((*bitmap).image.palette as *mut ::core::ffi::c_void);
            (*bitmap).image.palette = palette;
        } else {
            if IsEqualGUID!(core::ptr::addr_of!(wic_format), core::ptr::addr_of!(GUID_WICPixelFormatBlackWhite)) {
                (*(*bitmap).image.palette).Flags = 0;
            }
        }
    }

    return status;
}

unsafe extern "C" fn decode_image_wic(
    stream: *mut IStream,
    container: REFGUID,
    metadata_reader: metadata_reader_func,
    image: *mut *mut GpImage,
) -> GpStatus {
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut status: GpStatus;

    status = initialize_decoder_wic(stream, container, core::ptr::addr_of_mut!(decoder));
    if status != Ok_0 {
        return status;
    }

    status = decode_frame_wic(decoder, FALSE, 0, metadata_reader, image);
    IWICBitmapDecoder_Release(decoder);
    return status;
}

unsafe extern "C" fn select_frame_wic(image: *mut GpImage, active_frame: UINT) -> GpStatus {
    let mut obj_size: size_t = 0;
    let mut body_offset: size_t = 0;
    let mut new_image: *mut GpImage = core::ptr::null_mut();
    let mut status: GpStatus;

    status = decode_frame_wic(
        (*image).decoder,
        FALSE,
        active_frame,
        None,
        &raw mut new_image,
    );
    if status != Ok_0 {
        return status;
    }

    if (*image).type_ == ImageTypeBitmap {
        obj_size = core::mem::size_of::<GpBitmap>() as usize as size_t;
    } else if (*image).type_ == ImageTypeMetafile {
        obj_size = core::mem::size_of::<GpMetafile>() as usize as size_t;
    } else {
        ERR!("unknown image type: %d\n", (*image).type_ as UINT);
        GdipDisposeImage(new_image);
        return GenericError;
    }

    memcpy(
        core::ptr::addr_of_mut!((*new_image).format) as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*image).format) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>() as size_t,
    );
    (*new_image).encoder = (*image).encoder;
    (*image).encoder = core::ptr::null_mut();
    free_image_data(image);
    memcpy(
        image as *mut core::ffi::c_void,
        new_image as *const core::ffi::c_void,
        FIELD_OFFSET!(GpImage, lock) as size_t,
    );
    body_offset = RTL_SIZEOF_THROUGH_FIELD!(GpImage, lock) as size_t;
    memcpy(
        (image as *mut core::ffi::c_char).add(body_offset as usize) as *mut core::ffi::c_void,
        (new_image as *mut core::ffi::c_char).add(body_offset as usize) as *const core::ffi::c_void,
        obj_size.wrapping_sub(body_offset),
    );
    (*new_image).type_ =
        !(0 as core::ffi::c_int) as ImageType;
    free(new_image as *mut core::ffi::c_void);
    return Ok_0;
}

unsafe extern "C" fn get_gif_frame_rect(
    frame: *mut IWICBitmapFrameDecode,
    left: *mut UINT,
    top: *mut UINT,
    width: *mut UINT,
    height: *mut UINT,
) -> HRESULT {
    let mut frame_left: LONG = 0;
    let mut frame_top: LONG = 0;
    get_gif_frame_property(
        frame,
        core::ptr::addr_of!(GUID_MetadataFormatIMD),
        RUSTCONV_WSTR_464CA43DC6A6.as_ptr(),
        core::ptr::addr_of_mut!(frame_left),
    );
    get_gif_frame_property(
        frame,
        core::ptr::addr_of!(GUID_MetadataFormatIMD),
        RUSTCONV_WSTR_3FB19AA2F69F.as_ptr(),
        core::ptr::addr_of_mut!(frame_top),
    );
    *left = frame_left as UINT;
    *top = frame_top as UINT;

    return IWICBitmapFrameDecode_GetSize(frame, width, height);
}

unsafe extern "C" fn blit_gif_frame(
    mut bitmap: *mut GpBitmap,
    mut frame: *mut IWICBitmapFrameDecode,
    mut first_frame: BOOL,
) -> HRESULT {
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut left: UINT = 0;
    let mut top: UINT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut source: *mut IWICBitmapSource = core::ptr::null_mut::<IWICBitmapSource>();
    let mut new_bits: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut hr: HRESULT = 0;

    hr = get_gif_frame_rect(
        frame,
        core::ptr::addr_of_mut!(left),
        core::ptr::addr_of_mut!(top),
        core::ptr::addr_of_mut!(width),
        core::ptr::addr_of_mut!(height),
    );
    if hr < 0 {
        return hr;
    }

    hr = WICConvertBitmapSource(
        core::ptr::addr_of!(GUID_WICPixelFormat32bppBGRA),
        frame as *mut IWICBitmapSource,
        core::ptr::addr_of_mut!(source),
    );
    if hr < 0 {
        return hr;
    }

    new_bits = calloc(
        width.wrapping_mul(height) as size_t,
        4 as size_t,
    ) as *mut BYTE;
    if new_bits.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = IWICBitmapSource_CopyPixels(
        source,
        core::ptr::null::<WICRect>(),
        width.wrapping_mul(4 as UINT),
        width.wrapping_mul(height).wrapping_mul(4 as UINT),
        new_bits,
    );
    IWICBitmapSource_Release(source);
    if hr < 0 {
        free(new_bits as *mut core::ffi::c_void);
        return hr;
    }

    i = 0 as UINT;
    while i < height && i.wrapping_add(top) < (*bitmap).height as UINT {
        j = 0 as UINT;
        while j < width && j.wrapping_add(left) < (*bitmap).width as UINT {
            let mut src: *mut DWORD = new_bits
                .offset(
                    i.wrapping_mul(width)
                        .wrapping_mul(4 as UINT) as isize,
                )
                .offset(j.wrapping_mul(4 as UINT) as isize)
                as *mut DWORD;
            let mut dst: *mut DWORD = (*bitmap)
                .bits
                .offset(
                    i.wrapping_add(top)
                        .wrapping_mul((*bitmap).stride as UINT) as isize,
                )
                .offset(
                    j.wrapping_add(left)
                        .wrapping_mul(4 as UINT) as isize,
                )
                as *mut DWORD;
            if first_frame != 0
                || *src >> 24 != 0 as DWORD
            {
                *dst = *src;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    free(new_bits as *mut core::ffi::c_void);
    return hr;
}

unsafe extern "C" fn get_gif_background_color(bitmap: *mut GpBitmap) -> DWORD {
    let mut bgcolor_idx: BYTE = 0 as BYTE;
    let mut i: UINT;
    i = 0 as UINT;
    while i < (*bitmap).prop_count {
        if (*(*bitmap).prop_item.offset(i as isize)).id == PropertyTagIndexBackground as PROPID {
            bgcolor_idx = *((*(*bitmap).prop_item.offset(i as isize)).value as *mut BYTE);
        } else if (*(*bitmap).prop_item.offset(i as isize)).id == PropertyTagIndexTransparent as PROPID {
            return 0 as DWORD;
        }
        i = i.wrapping_add(1);
    }
    i = 0 as UINT;
    while i < (*bitmap).prop_count {
        if (*(*bitmap).prop_item.offset(i as isize)).id == PropertyTagGlobalPalette as PROPID {
            if (*(*bitmap).prop_item.offset(i as isize))
                .length
                .wrapping_div(3 as ULONG)
                > bgcolor_idx as ULONG
            {
                let mut color: *mut BYTE = ((*(*bitmap).prop_item.offset(i as isize)).value
                    as *mut BYTE)
                    .offset((bgcolor_idx as ::core::ffi::c_int * 3 as ::core::ffi::c_int) as isize);
                return ((*color.offset(2 as isize) as ::core::ffi::c_int
                    + ((*color.offset(1 as isize) as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int)
                    + ((*color.offset(0 as isize) as ::core::ffi::c_int)
                        << 16 as ::core::ffi::c_int)) as DWORD)
                    .wrapping_add((0xff as DWORD) << 24 as ::core::ffi::c_int);
            }
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    FIXME!("can't get gif background color\n");
    return 0xffffffff as DWORD;
}

unsafe extern "C" fn select_frame_gif(image: *mut GpImage, active_frame: UINT) -> GpStatus {
    let bitmap: *mut GpBitmap = image as *mut GpBitmap;
    let mut frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut cur_frame: c_int = 0;
    let mut disposal: LONG;
    let mut bgcolor_set: BOOL = FALSE;
    let mut bgcolor: DWORD = 0;
    let mut hr: HRESULT;

    if active_frame > (*image).current_frame {
        hr = IWICBitmapDecoder_GetFrame((*bitmap).image.decoder, (*image).current_frame, core::ptr::addr_of_mut!(frame));
        if hr < 0 {
            return hresult_to_status(hr);
        }
        disposal = 0;
        get_gif_frame_property(frame, core::ptr::addr_of!(GUID_MetadataFormatGCE), RUSTCONV_WSTR_B6881E6A548E.as_ptr(), core::ptr::addr_of_mut!(disposal));
        IWICBitmapFrameDecode_Release(frame);

        if disposal == GIF_DISPOSE_RESTORE_TO_BKGND {
            cur_frame = (*image).current_frame as c_int;
        } else if disposal != GIF_DISPOSE_RESTORE_TO_PREV {
            cur_frame = (*image).current_frame.wrapping_add(1) as c_int;
        }
    }

    while cur_frame as UINT != active_frame {
        hr = IWICBitmapDecoder_GetFrame((*bitmap).image.decoder, cur_frame as UINT, core::ptr::addr_of_mut!(frame));
        if hr < 0 {
            return hresult_to_status(hr);
        }
        disposal = 0;
        get_gif_frame_property(frame, core::ptr::addr_of!(GUID_MetadataFormatGCE), RUSTCONV_WSTR_B6881E6A548E.as_ptr(), core::ptr::addr_of_mut!(disposal));

        if disposal == GIF_DISPOSE_UNSPECIFIED || disposal == GIF_DISPOSE_DO_NOT_DISPOSE {
            hr = blit_gif_frame(bitmap, frame, (cur_frame == 0) as BOOL);
            if hr < 0 {
                return hresult_to_status(hr);
            }
        } else if disposal == GIF_DISPOSE_RESTORE_TO_BKGND {
            let mut left: UINT = 0;
            let mut top: UINT = 0;
            let mut width: UINT = 0;
            let mut height: UINT = 0;
            let mut i: UINT = 0;
            let mut j: UINT = 0;

            if bgcolor_set == 0 {
                bgcolor = get_gif_background_color(bitmap);
                bgcolor_set = TRUE;
            }

            hr = get_gif_frame_rect(
                frame,
                core::ptr::addr_of_mut!(left),
                core::ptr::addr_of_mut!(top),
                core::ptr::addr_of_mut!(width),
                core::ptr::addr_of_mut!(height),
            );
            if hr < 0 {
                return hresult_to_status(hr);
            }
            i = top;
            while i < top.wrapping_add(height) && i < (*bitmap).height as UINT {
                let bits: *mut DWORD = (*bitmap)
                    .bits
                    .offset(i.wrapping_mul((*bitmap).stride as UINT) as isize)
                    as *mut DWORD;
                j = left;
                while j < left.wrapping_add(width) && j < (*bitmap).width as UINT {
                    *bits.offset(j as isize) = bgcolor;
                    j = j.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }

        IWICBitmapFrameDecode_Release(frame);
        cur_frame += 1;
    }

    hr = IWICBitmapDecoder_GetFrame((*bitmap).image.decoder, active_frame, core::ptr::addr_of_mut!(frame));
    if hr < 0 {
        return hresult_to_status(hr);
    }

    hr = blit_gif_frame(bitmap, frame, (cur_frame == 0) as BOOL);
    IWICBitmapFrameDecode_Release(frame);
    if hr < 0 {
        return hresult_to_status(hr);
    }

    (*image).current_frame = active_frame;
    return Ok_0;
}

unsafe extern "C" fn decode_image_icon(
    stream: *mut IStream,
    image: *mut *mut GpImage,
) -> GpStatus {
    return decode_image_wic(stream, core::ptr::addr_of!(GUID_ContainerFormatIco), None, image);
}

unsafe extern "C" fn decode_image_bmp(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus {
    let mut status: GpStatus;
    let mut bitmap: *mut GpBitmap;
    status = decode_image_wic(stream, core::ptr::addr_of!(GUID_ContainerFormatBmp), None, image);
    bitmap = *image as *mut GpBitmap;
    if status as u32 == Ok_0 as u32 && (*bitmap).format == PixelFormat32bppARGB {
        /* WIC supports bmp files with alpha, but gdiplus does not */
        (*bitmap).format = PixelFormat32bppRGB as PixelFormat;
    }
    return status;
}

unsafe extern "C" fn decode_image_jpeg(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus {
    return decode_image_wic(stream, core::ptr::addr_of!(GUID_ContainerFormatJpeg), None, image);
}

unsafe extern "C" fn has_png_transparency_chunk(pIStream: *mut IStream) -> BOOL {
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut has_tRNS: BOOL = FALSE;
    let mut hr: HRESULT = 0;
    let mut header: [BYTE; 8 as usize] = [0; 8 as usize];

    seek.QuadPart = 8 as LONGLONG;
    loop {
        let mut chunk_start: ULARGE_INTEGER = core::mem::zeroed();
        let mut bytesread: ULONG = 0;
        let mut chunk_size: ULONG = 0;

        hr = IStream_Seek(pIStream, seek, STREAM_SEEK_SET as DWORD, core::ptr::addr_of_mut!(chunk_start));
        if hr < 0 {
            break;
        }

        hr = IStream_Read(
            pIStream,
            core::ptr::addr_of_mut!(header) as *mut BYTE as *mut core::ffi::c_void,
            8 as ULONG,
            core::ptr::addr_of_mut!(bytesread),
        );
        if hr < 0 || bytesread < 8 as ULONG {
            break;
        }

        chunk_size = ((header[0 as usize] as ULONG) << (24 as u32))
            | ((header[1 as usize] as ULONG) << (16 as u32))
            | ((header[2 as usize] as ULONG) << (8 as u32))
            | (header[3 as usize] as ULONG);

        if memcmp(
            (core::ptr::addr_of_mut!(header) as *mut BYTE).offset(4 as isize) as *const core::ffi::c_void,
            b"tRNS\0".as_ptr() as *const core::ffi::c_void,
            4 as usize,
        ) == 0
        {
            has_tRNS = TRUE;
            break;
        }

        seek.QuadPart = chunk_start
            .QuadPart
            .wrapping_add(chunk_size as ULONGLONG)
            .wrapping_add(12 as ULONGLONG) as LONGLONG; /* skip data and CRC */

        // do { ... } while (cond): condition evaluated after each pass, no `continue` in body
        if !(memcmp(
            (core::ptr::addr_of_mut!(header) as *mut BYTE).offset(4 as isize) as *const core::ffi::c_void,
            b"IDAT\0".as_ptr() as *const core::ffi::c_void,
            4 as usize,
        ) != 0
            && memcmp(
                (core::ptr::addr_of_mut!(header) as *mut BYTE).offset(4 as isize) as *const core::ffi::c_void,
                b"IEND\0".as_ptr() as *const core::ffi::c_void,
                4 as usize,
            ) != 0)
        {
            break;
        }
    }

    return has_tRNS;
}

unsafe extern "C" fn decode_image_png(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus {
    let mut decoder: *mut IWICBitmapDecoder = core::ptr::null_mut();
    let mut frame: *mut IWICBitmapFrameDecode = core::ptr::null_mut();
    let mut status: GpStatus;
    let mut hr: HRESULT;
    let mut format: GUID = GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut force_conversion: BOOL = FALSE;

    status = initialize_decoder_wic(stream, &raw const GUID_ContainerFormatPng, &raw mut decoder);
    if status != Ok_0 {
        return status;
    }

    hr = IWICBitmapDecoder_GetFrame(decoder, 0 as UINT, &raw mut frame);
    if hr == S_OK {
        hr = IWICBitmapFrameDecode_GetPixelFormat(frame, &raw mut format);
        if hr == S_OK {
            if IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat8bppGray) {
                force_conversion = TRUE;
            } else if (IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat8bppIndexed)
                || IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat4bppIndexed)
                || IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat2bppIndexed)
                || IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat1bppIndexed)
                || IsEqualGUID!(&raw mut format, &raw const GUID_WICPixelFormat24bppBGR))
                && has_png_transparency_chunk(stream) != 0
            {
                force_conversion = TRUE;
            }

            status = decode_frame_wic(
                decoder,
                force_conversion,
                0 as UINT,
                Some(png_metadata_reader as unsafe extern "C" fn(*mut GpBitmap, *mut IWICBitmapDecoder, UINT)),
                image,
            );
        } else {
            status = hresult_to_status(hr);
        }

        IWICBitmapFrameDecode_Release(frame);
    } else {
        status = hresult_to_status(hr);
    }

    IWICBitmapDecoder_Release(decoder);
    return status;
}

unsafe extern "C" fn decode_image_gif(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus {
    let mut decoder: *mut IWICBitmapDecoder = ::core::ptr::null_mut::<IWICBitmapDecoder>();
    let mut frame_count: UINT = 0;
    let mut status: GpStatus = Ok_0;
    let mut hr: HRESULT = 0;
    status = initialize_decoder_wic(stream, core::ptr::addr_of!(GUID_ContainerFormatGif), core::ptr::addr_of_mut!(decoder));
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return status;
    }
    hr = IWICBitmapDecoder_GetFrameCount(decoder, core::ptr::addr_of_mut!(frame_count));
    if hr < 0 {
        return hresult_to_status(hr);
    }
    status = decode_frame_wic(
        decoder,
        (frame_count > 1) as ::core::ffi::c_int,
        0,
        Some(
            gif_metadata_reader
                as unsafe extern "C" fn(*mut GpBitmap, *mut IWICBitmapDecoder, UINT) -> (),
        ),
        image,
    );
    IWICBitmapDecoder_Release(decoder);
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return status;
    }
    if frame_count > 1 {
        free((**image).palette as *mut ::core::ffi::c_void);
        (**image).palette = ::core::ptr::null_mut::<ColorPalette>();
    }
    return Ok_0;
}

unsafe extern "C" fn decode_image_tiff(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus {
    return decode_image_wic(stream, core::ptr::addr_of!(GUID_ContainerFormatTiff), None, image);
}

unsafe extern "C" fn load_wmf(mut stream: *mut IStream, mut metafile: *mut *mut GpMetafile) -> GpStatus {
    let mut pfh: WmfPlaceableFileHeader = core::mem::zeroed();
    let mut is_placeable: BOOL = FALSE;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut status: GpStatus;
    let mut mh: METAHEADER = core::mem::zeroed();
    let mut hmf: HMETAFILE;
    let mut hr: HRESULT;
    let mut size: ULONG = 0;
    let mut buf: *mut core::ffi::c_void;

    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(mh) as *mut core::ffi::c_void,
        core::mem::size_of::<METAHEADER>() as ULONG,
        core::ptr::addr_of_mut!(size),
    );
    if hr != S_OK || size as usize != core::mem::size_of::<METAHEADER>() as usize {
        return GenericError;
    }

    /* detect whether stream starts with a WmfPlaceablefileheader */
    if *(core::ptr::addr_of_mut!(mh) as *mut UINT32) == WMF_PLACEABLE_KEY {
        seek.QuadPart = 0 as LONGLONG;
        hr = IStream_Seek(
            stream,
            seek,
            STREAM_SEEK_SET as DWORD,
            core::ptr::null_mut::<ULARGE_INTEGER>(),
        );
        if hr < 0 {
            return hresult_to_status(hr);
        }

        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(pfh) as *mut core::ffi::c_void,
            core::mem::size_of::<WmfPlaceableFileHeader>() as ULONG,
            core::ptr::addr_of_mut!(size),
        );
        if hr != S_OK || size as usize != core::mem::size_of::<WmfPlaceableFileHeader>() as usize {
            return GenericError;
        }

        hr = IStream_Read(
            stream,
            core::ptr::addr_of_mut!(mh) as *mut core::ffi::c_void,
            core::mem::size_of::<METAHEADER>() as ULONG,
            core::ptr::addr_of_mut!(size),
        );
        if hr != S_OK || size as usize != core::mem::size_of::<METAHEADER>() as usize {
            return GenericError;
        }

        is_placeable = TRUE;
    }

    seek.QuadPart = (if is_placeable != 0 {
        core::mem::size_of::<WmfPlaceableFileHeader>() as usize
    } else {
        0 as usize
    }) as LONGLONG;
    hr = IStream_Seek(
        stream,
        seek,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    if hr < 0 {
        return hresult_to_status(hr);
    }

    buf = malloc(mh.mtSize.wrapping_mul(2 as DWORD) as usize);
    if buf.is_null() {
        return OutOfMemory;
    }

    hr = IStream_Read(
        stream,
        buf,
        (mh.mtSize as ULONG).wrapping_mul(2 as ULONG),
        core::ptr::addr_of_mut!(size),
    );
    if hr != S_OK || size != mh.mtSize.wrapping_mul(2 as DWORD) {
        free(buf);
        return GenericError;
    }

    hmf = SetMetaFileBitsEx(
        (mh.mtSize as UINT).wrapping_mul(2 as UINT),
        buf as *const BYTE,
    );
    free(buf);
    if hmf.is_null() {
        return GenericError;
    }

    status = GdipCreateMetafileFromWmf(
        hmf,
        TRUE,
        if is_placeable != 0 {
            core::ptr::addr_of_mut!(pfh)
        } else {
            core::ptr::null_mut::<WmfPlaceableFileHeader>()
        },
        metafile,
    );
    if status != Ok_0 {
        DeleteMetaFile(hmf);
    }
    return status;
}

unsafe extern "C" fn decode_image_wmf(
    mut stream: *mut IStream,
    mut image: *mut *mut GpImage,
) -> GpStatus {
    let mut metafile: *mut GpMetafile = ::core::ptr::null_mut::<GpMetafile>();
    let mut status: GpStatus = Ok_0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int // __WINE_DBCL_TRACE
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 3 as __wine_debug_class; // __WINE_DBCL_TRACE
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/gdiplus/image.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"decode_image_wmf\0" as *const u8 as *const ::core::ffi::c_char,
            4301 as ::core::ffi::c_int,
            b"%p %p\n\0" as *const u8 as *const ::core::ffi::c_char,
            stream,
            image,
        );
    }
    if stream.is_null() || image.is_null() {
        return InvalidParameter;
    }
    status = load_wmf(stream, &raw mut metafile);
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int // __WINE_DBCL_TRACE
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = 3 as __wine_debug_class; // __WINE_DBCL_TRACE
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/win32/gdiplus/image.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"decode_image_wmf\0" as *const u8 as *const ::core::ffi::c_char,
                4309 as ::core::ffi::c_int,
                b"Could not load metafile\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        return status;
    }
    *image = metafile as *mut GpImage;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << 3 as ::core::ffi::c_int // __WINE_DBCL_TRACE
        != 0
    {
        let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl_1: __wine_debug_class = 3 as __wine_debug_class; // __WINE_DBCL_TRACE
        ros_dbg_log(
            __dbcl_1,
            __dbch_1,
            b"dll/win32/gdiplus/image.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"decode_image_wmf\0" as *const u8 as *const ::core::ffi::c_char,
            4314 as ::core::ffi::c_int,
            b"<-- %p\n\0" as *const u8 as *const ::core::ffi::c_char,
            *image,
        );
    }
    return Ok_0;
}

unsafe extern "C" fn load_emf(
    mut stream: *mut IStream,
    mut metafile: *mut *mut GpMetafile,
) -> GpStatus {
    let mut seek: LARGE_INTEGER = _LARGE_INTEGER {
        __bindgen_anon_1: _LARGE_INTEGER__bindgen_ty_1 { LowPart: 0,
            HighPart: 0,
        },
    };
    let mut emh: ENHMETAHEADER = tagENHMETAHEADER {
        iType: 0,
        nSize: 0,
        rclBounds: _RECTL {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rclFrame: _RECTL {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dSignature: 0,
        nVersion: 0,
        nBytes: 0,
        nRecords: 0,
        nHandles: 0,
        sReserved: 0,
        nDescription: 0,
        offDescription: 0,
        nPalEntries: 0,
        szlDevice: tagSIZE { cx: 0, cy: 0 },
        szlMillimeters: tagSIZE { cx: 0, cy: 0 },
        cbPixelFormat: 0,
        offPixelFormat: 0,
        bOpenGL: 0,
        szlMicrometers: tagSIZE { cx: 0, cy: 0 },
    };
    let mut hemf: HENHMETAFILE = ::core::ptr::null_mut::<HENHMETAFILE__>();
    let mut status: GpStatus = Ok_0;
    let mut hr: HRESULT = 0;
    let mut size: ULONG = 0;
    let mut buf: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    hr = IStream_Read(
        stream,
        core::ptr::addr_of_mut!(emh) as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<ENHMETAHEADER>() as ULONG,
        core::ptr::addr_of_mut!(size),
    );
    if hr != S_OK as HRESULT
        || size as usize != ::core::mem::size_of::<ENHMETAHEADER>() as usize
        || emh.dSignature != ENHMETA_SIGNATURE as DWORD
    {
        return GenericError;
    }
    seek.QuadPart = 0 as LONGLONG;
    hr = IStream_Seek(
        stream,
        seek,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut::<ULARGE_INTEGER>(),
    );
    if hr < 0 as HRESULT {
        return hresult_to_status(hr);
    }
    buf = malloc(emh.nBytes as size_t);
    if buf.is_null() {
        return OutOfMemory;
    }
    hr = IStream_Read(
        stream,
        buf,
        emh.nBytes as ULONG,
        core::ptr::addr_of_mut!(size),
    );
    if hr != S_OK as HRESULT || size != emh.nBytes {
        free(buf);
        return GenericError;
    }
    hemf = SetEnhMetaFileBits(emh.nBytes as UINT, buf as *const BYTE);
    free(buf);
    if hemf.is_null() {
        return GenericError;
    }
    status = GdipCreateMetafileFromEmf(hemf, TRUE as BOOL, metafile);
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        DeleteEnhMetaFile(hemf);
    }
    return status;
}

unsafe extern "C" fn decode_image_emf(stream: *mut IStream, image: *mut *mut GpImage) -> GpStatus {
    let mut metafile: *mut GpMetafile = core::ptr::null_mut();
    let mut status: GpStatus;

    if stream.is_null() || image.is_null() {
        return InvalidParameter;
    }

    status = load_emf(stream, core::ptr::addr_of_mut!(metafile));
    if status != Ok_0 {
        return status;
    }

    *image = metafile as *mut GpImage;

    return Ok_0;
}

unsafe extern "C" fn get_decoder_info(
    stream: *mut IStream,
    result: *mut *const image_codec,
) -> GpStatus {
    let mut signature: [BYTE; 8] = [0; 8];
    let mut pattern: *const BYTE = core::ptr::null();
    let mut mask: *const BYTE = core::ptr::null();
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut bytesread: ULONG = 0;
    let mut i: i32 = 0;
    let mut j: DWORD = 0;
    let mut sig: DWORD = 0;

    /* seek to the start of the stream */
    seek.QuadPart = 0;
    hr = IStream_Seek(
        stream,
        seek,
        STREAM_SEEK_SET as DWORD,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hresult_to_status(hr);
    }

    /* read the first 8 bytes */
    /* FIXME: This assumes all codecs have signatures <= 8 bytes in length */
    hr = IStream_Read(
        stream,
        signature.as_mut_ptr() as *mut core::ffi::c_void,
        8 as ULONG,
        core::ptr::addr_of_mut!(bytesread),
    );
    if hr < 0 {
        return hresult_to_status(hr);
    }
    if hr == S_FALSE || bytesread == 0 {
        return GenericError;
    }

    while i < NUM_CODECS {
        if (codecs[i as usize].info.Flags & 2 /* ImageCodecFlagsDecoder */) != 0
            && bytesread >= codecs[i as usize].info.SigSize
        {
            sig = 0;
            while sig < codecs[i as usize].info.SigCount {
                pattern = (*(core::ptr::addr_of!(codecs) as *const image_codec).offset(i as isize))
                    .info
                    .SigPattern
                    .offset(
                        (*(core::ptr::addr_of!(codecs) as *const image_codec).offset(i as isize))
                            .info
                            .SigSize
                            .wrapping_mul(sig) as isize,
                    ) as *const BYTE;
                mask = (*(core::ptr::addr_of!(codecs) as *const image_codec).offset(i as isize))
                    .info
                    .SigMask
                    .offset(
                        (*(core::ptr::addr_of!(codecs) as *const image_codec).offset(i as isize))
                            .info
                            .SigSize
                            .wrapping_mul(sig) as isize,
                    ) as *const BYTE;
                j = 0;
                while j < codecs[i as usize].info.SigSize {
                    if (signature[j as usize] as i32 & *mask.offset(j as isize) as i32)
                        != *pattern.offset(j as isize) as i32
                    {
                        break;
                    }
                    j = j.wrapping_add(1);
                }
                if j == codecs[i as usize].info.SigSize {
                    *result = (core::ptr::addr_of!(codecs) as *const image_codec)
                        .offset(i as isize) as *const image_codec;
                    return Ok_0;
                }
                sig = sig.wrapping_add(1);
            }
        }
        i += 1;
    }
    WINE_TRACE!("no match for %lu byte signature %x %x %x %x %x %x %x %x\n", bytesread, signature[0] as i32, signature[1] as i32, signature[2] as i32, signature[3] as i32, signature[4] as i32, signature[5] as i32, signature[6] as i32, signature[7] as i32);
    return GenericError;
}

unsafe extern "C" fn get_decoder_info_from_image(
    image: *mut GpImage,
    result: *mut *const image_codec,
) -> GpStatus {
    let mut i: ::core::ffi::c_int;

    i = 0;
    while i < NUM_CODECS {
        if (codecs[i as usize].info.Flags & ImageCodecFlagsDecoder as DWORD) != 0
            && IsEqualIID!(
                core::ptr::addr_of!(codecs[i as usize].info.FormatID) as *const GUID,
                core::ptr::addr_of!((*image).format) as *const GUID,
            ) != 0
        {
            *result = core::ptr::addr_of!(codecs[i as usize]) as *const image_codec;
            return Ok_0;
        }
        i += 1;
    }

    WINE_TRACE!("no match for format: %s\n", wine_dbgstr_guid(core::ptr::addr_of!((*image).format) as *const GUID));
    return GenericError;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageSelectActiveFrame(image: *mut GpImage, dimensionID: *const GUID, frame: UINT) -> GpStatus {
    let mut stat: GpStatus;
    let mut codec: *const image_codec = core::ptr::null();

    if image.is_null() || dimensionID.is_null() {
        return InvalidParameter;
    }
    if image_lock(image) == 0 {
        return ObjectBusy;
    }

    if frame >= (*image).frame_count {
        WARN!("requested frame %u, but image has only %u\n", frame, (*image).frame_count);
    }

    if (*image).type_ as core::ffi::c_uint != ImageTypeBitmap as core::ffi::c_uint
        && (*image).type_ as core::ffi::c_uint != ImageTypeMetafile as core::ffi::c_uint
    {
        WARN!("invalid image type %d\n", (*image).type_ as core::ffi::c_uint);
        image_unlock(image);
        return InvalidParameter;
    }

    if (*image).current_frame == frame {
        image_unlock(image);
        return Ok_0;
    }

    if (*image).decoder.is_null() {
        image_unlock(image);
        return Ok_0;
    }

    stat = get_decoder_info_from_image(image, core::ptr::addr_of_mut!(codec));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_uint {
        WARN!("can't find decoder info\n");
        image_unlock(image);
        return stat;
    }

    stat = ((*codec).select_func.unwrap_unchecked())(image, frame);
    image_unlock(image);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipLoadImageFromStream(
    stream: *mut IStream,
    image: *mut *mut GpImage,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut seek: LARGE_INTEGER = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut codec: *const image_codec = core::ptr::null();

    if stream.is_null() || image.is_null() {
        return InvalidParameter;
    }

    /* choose an appropriate image decoder */
    stat = get_decoder_info(stream, core::ptr::addr_of_mut!(codec));
    if stat != Ok_0 {
        return stat;
    }

    /* seek to the start of the stream */
    seek.QuadPart = 0;
    hr = IStream_Seek(
        stream,
        seek,
        STREAM_SEEK_SET,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        return hresult_to_status(hr);
    }

    /* call on the image decoder to do the real work */
    stat = (*codec).decode_func.unwrap_unchecked()(stream, image);

    /* take note of the original data format */
    if stat == Ok_0 {
        memcpy(
            core::ptr::addr_of_mut!((**image).format) as *mut core::ffi::c_void,
            core::ptr::addr_of!((*codec).info.FormatID) as *const core::ffi::c_void,
            core::mem::size_of::<GUID>(),
        );
        return Ok_0;
    }

    stat
}

#[no_mangle]
pub unsafe extern "system" fn GdipLoadImageFromStreamICM(
    stream: *mut IStream,
    image: *mut *mut GpImage,
) -> GpStatus {
    // TRACE("%p %p\n", stream, image);
    GdipLoadImageFromStream(stream, image)
}

#[no_mangle]
pub unsafe extern "system" fn GdipRemovePropertyItem(image: *mut GpImage, propId: PROPID) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%lu)\n", image, propId);

    if image.is_null() {
        return InvalidParameter;
    }

    let fresh46 = calls;
    calls = calls + 1;
    if fresh46 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPropertyItem(image: *mut GpImage, item: *const PropertyItem) -> GpStatus {
    static mut calls: i32 = 0;

    if image.is_null() || item.is_null() {
        return InvalidParameter;
    }

    TRACE!(
        "(%p,%p:%#lx,%u,%lu,%p)\n",
        image,
        item,
        (*item).id,
        (*item).type_ as u32,
        (*item).length,
        (*item).value
    );

    let fresh47 = calls;
    calls = calls + 1;
    if fresh47 == 0 {
        FIXME!("not implemented\n");
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSaveImageToFile(
    image: *mut GpImage,
    filename: *const WCHAR,
    clsidEncoder: *const CLSID,
    encoderParams: *const EncoderParameters,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut stream: *mut IStream = core::ptr::null_mut();

    WINE_TRACE!("%p (%s) %p %p\n", image, debugstr_w(filename), clsidEncoder, encoderParams);

    if image.is_null() || filename.is_null() || clsidEncoder.is_null() {
        return InvalidParameter;
    }

    /* this might release an old file stream held by the encoder so we can re-create it below */
    terminate_encoder_wic(image);

    stat = GdipCreateStreamOnFile(filename, GENERIC_WRITE as UINT, core::ptr::addr_of_mut!(stream));
    if stat as core::ffi::c_uint != Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        return GenericError;
    }

    stat = GdipSaveImageToStream(image, stream, clsidEncoder, encoderParams);

    IStream_Release(stream);
    return stat;
}

unsafe extern "C" fn initialize_encoder_wic(
    mut stream: *mut IStream,
    container: *const GUID,
    mut image: *mut GpImage,
) -> GpStatus {
    let mut factory: *mut IWICImagingFactory = ::core::ptr::null_mut::<IWICImagingFactory>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p,%s\n", stream, wine_dbgstr_guid(container));
    terminate_encoder_wic(image);
    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION as UINT, core::ptr::addr_of_mut!(factory));
    if hr < 0 {
        return hresult_to_status(hr);
    }
    hr = IWICImagingFactory_CreateEncoder(
        factory,
        container,
        ::core::ptr::null::<GUID>(),
        &raw mut (*image).encoder,
    );
    IWICImagingFactory_Release(factory);
    if hr < 0 {
        (*image).encoder = ::core::ptr::null_mut::<IWICBitmapEncoder>();
        return hresult_to_status(hr);
    }
    hr = IWICBitmapEncoder_Initialize((*image).encoder, stream, WICBitmapEncoderNoCache);
    if hr < 0 {
        IWICBitmapEncoder_Release((*image).encoder);
        (*image).encoder = ::core::ptr::null_mut::<IWICBitmapEncoder>();
        return hresult_to_status(hr);
    }
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn terminate_encoder_wic(image: *mut GpImage) -> GpStatus {
    if (*image).encoder.is_null() {
        return Ok_0;
    } else {
        let mut hr: HRESULT = IWICBitmapEncoder_Commit((*image).encoder);
        IWICBitmapEncoder_Release((*image).encoder);
        (*image).encoder = core::ptr::null_mut();
        return hresult_to_status(hr);
    }
}

/// Gives `frame` the table of 252 colours and the picture in them (halftone.rs). Not in the C.
unsafe fn write_halftone(
    frame: *mut IWICBitmapFrameEncode,
    bitmap: *mut GpBitmap,
    rc: &mut GpRect,
) -> HRESULT {
    // As Windows fills it: the table, a transparent entry, and black to the end.
    #[repr(C)]
    struct Palette {
        flags: UINT,
        count: UINT,
        entries: [ARGB; 256],
    }
    let mut palette = Palette {
        flags: 0,
        count: 256,
        entries: [0xff00_0000; 256],
    };
    let colors = (&raw mut palette).cast::<ColorPalette>();
    if GdipInitializePalette(
        colors,
        PaletteTypeFixedHalftone252 as PaletteType,
        0,
        FALSE as BOOL,
        core::ptr::null_mut(),
    ) != Ok_0
    {
        return E_FAIL;
    }
    palette.flags = 0;
    palette.count = 256;
    palette.entries[252] = 0;
    let mut hr = set_palette(frame, (&raw mut palette).cast());
    if hr < 0 {
        return hr;
    }

    let mut locked: BitmapData = core::mem::zeroed();
    if GdipBitmapLockBits(
        bitmap,
        rc,
        ImageLockModeRead as UINT,
        PixelFormat24bppRGB,
        &raw mut locked,
    ) != Ok_0
    {
        return E_FAIL;
    }
    let width = locked.Width as usize;
    let left = calloc(width + 2, core::mem::size_of::<super::halftone::Left>())
        .cast::<super::halftone::Left>();
    let indices = calloc(width, 1).cast::<u8>();
    if left.is_null() || indices.is_null() {
        hr = E_OUTOFMEMORY;
    } else {
        let left = core::slice::from_raw_parts_mut(left, width + 2);
        let indices = core::slice::from_raw_parts_mut(indices, width);
        // The stride may be negative.
        let mut pixels = locked.Scan0.cast::<u8>().cast_const();
        for _ in 0..locked.Height {
            super::halftone::row(
                core::slice::from_raw_parts(pixels, width * 3),
                left,
                indices,
            );
            hr = IWICBitmapFrameEncode_WritePixels(
                frame,
                1,
                locked.Width,
                locked.Width,
                indices.as_mut_ptr(),
            );
            if hr < 0 {
                break;
            }
            pixels = pixels.wrapping_offset(locked.Stride as isize);
        }
    }
    free(left.cast());
    free(indices.cast());
    GdipBitmapUnlockBits(bitmap, &raw mut locked);
    hr
}

unsafe extern "C" fn encode_frame_wic(encoder: *mut IWICBitmapEncoder, image: *mut GpImage) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut bitmap: *mut GpBitmap = core::ptr::null_mut::<GpBitmap>();
    let mut frameencode: *mut IWICBitmapFrameEncode = core::ptr::null_mut::<IWICBitmapFrameEncode>();
    let mut encoderoptions: *mut IPropertyBag2 = core::ptr::null_mut::<IPropertyBag2>();
    let mut container_format: GUID = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut gdipformat: PixelFormat = 0;
    let mut desired_wicformat: *const WICPixelFormatGUID = core::ptr::null::<WICPixelFormatGUID>();
    let mut wicformat: WICPixelFormatGUID = core::mem::zeroed();
    let mut rc: GpRect = core::mem::zeroed();
    let mut lockeddata: BitmapData = core::mem::zeroed();
    let mut i: UINT = 0;

    if (*image).type_ != ImageTypeBitmap {
        return GenericError;
    }

    bitmap = image as *mut GpBitmap;

    GdipGetImageWidth(image, &raw mut width);
    GdipGetImageHeight(image, &raw mut height);

    rc.X = 0;
    rc.Y = 0;
    rc.Width = width as INT;
    rc.Height = height as INT;

    hr = IWICBitmapEncoder_CreateNewFrame(encoder, &raw mut frameencode, &raw mut encoderoptions);

    if hr >= 0 {
        /* created frame */
        hr = IWICBitmapEncoder_GetContainerFormat(encoder, &raw mut container_format);
        if hr >= 0
            && IsEqualGUID!(&raw const container_format, &raw const GUID_ContainerFormatPng)
        {
            /* disable PNG filters for faster encoding */
            let mut filter_option: PROPBAG2 = core::mem::zeroed();
            filter_option.pstrName = RUSTCONV_WSTR_E116A776D301.as_ptr() as LPOLESTR;
            let mut filter_value: VARIANT = core::mem::zeroed();
            VariantInit(&raw mut filter_value);
            filter_value.n1.n2.vt = VT_UI1 as VARTYPE;
            filter_value.n1.n2.n3.bVal = WICPngFilterNone as BYTE;
            hr = IPropertyBag2_Write(
                encoderoptions,
                1,
                &raw mut filter_option,
                &raw mut filter_value,
            );
        }

        if hr >= 0 {
            hr = IWICBitmapFrameEncode_Initialize(frameencode, encoderoptions);
        }

        if hr >= 0 {
            hr = IWICBitmapFrameEncode_SetSize(frameencode, width, height);
        }

        if hr >= 0 {
            hr = IWICBitmapFrameEncode_SetResolution(frameencode, (*image).xres as f64, (*image).yres as f64);
        }

        if hr >= 0 {
            i = 0;
            while !pixel_formats[i as usize].wic_format.is_null() {
                if pixel_formats[i as usize].gdip_format == (*bitmap).format {
                    desired_wicformat = pixel_formats[i as usize].wic_format;
                    gdipformat = (*bitmap).format;
                    break;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            if gdipformat == 0 {
                desired_wicformat = &raw const GUID_WICPixelFormat32bppBGRA as *const WICPixelFormatGUID;
                gdipformat = PixelFormat32bppARGB as PixelFormat;
            }

            memcpy(
                &raw mut wicformat as *mut core::ffi::c_void,
                desired_wicformat as *const core::ffi::c_void,
                core::mem::size_of::<GUID>() as size_t,
            );
            hr = IWICBitmapFrameEncode_SetPixelFormat(frameencode, &raw mut wicformat);
        }

        if hr >= 0
            && !IsEqualGUID!(desired_wicformat, &raw const wicformat)
        {
            /* Encoder doesn't support this bitmap's format. */
            gdipformat = 0;
            i = 0;
            while !pixel_formats[i as usize].wic_format.is_null() {
                if IsEqualGUID!(&raw const wicformat, pixel_formats[i as usize].wic_format) {
                    gdipformat = pixel_formats[i as usize].gdip_format;
                    break;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            if gdipformat == 0 {
                ERR!("Cannot support encoder format %s\n", debugstr_guid(&raw mut wicformat));
                hr = E_FAIL;
            }
        }

        if hr >= 0
            && IsIndexedPixelFormat(gdipformat) != 0
            && !(*image).palette.is_null()
        {
            hr = set_palette(frameencode, (*image).palette);
        }

        if hr >= 0 && gdipformat == PixelFormat8bppIndexed && (*image).palette.is_null() {
            hr = write_halftone(frameencode, bitmap, &mut rc);
        } else if hr >= 0 {
            stat = GdipBitmapLockBits(
                bitmap,
                &raw mut rc,
                ImageLockModeRead as UINT,
                gdipformat,
                &raw mut lockeddata,
            );

            if stat == Ok_0 {
                let mut row_size: UINT = lockeddata
                    .Width
                    .wrapping_mul(PIXELFORMATBPP!(gdipformat) as UINT)
                    .wrapping_add(7)
                    .wrapping_div(8);
                let mut row: *mut BYTE = core::ptr::null_mut::<BYTE>();

                /* write one row at a time in case stride is negative */
                row = lockeddata.Scan0 as *mut BYTE;
                i = 0;
                while i < lockeddata.Height {
                    hr = IWICBitmapFrameEncode_WritePixels(
                        frameencode,
                        1,
                        row_size,
                        row_size,
                        row,
                    );
                    if hr < 0 {
                        break;
                    }
                    row = row.offset(lockeddata.Stride as isize);
                    i = i.wrapping_add(1);
                }

                GdipBitmapUnlockBits(bitmap, &raw mut lockeddata);
            } else {
                hr = E_FAIL;
            }
        }

        if hr >= 0 {
            hr = IWICBitmapFrameEncode_Commit(frameencode);
        }

        IWICBitmapFrameEncode_Release(frameencode);
        IPropertyBag2_Release(encoderoptions);
    }

    return hresult_to_status(hr);
}

unsafe extern "C" fn has_encoder_param_long(
    params: *const EncoderParameters,
    param_guid: GUID,
    val: ULONG,
) -> BOOL {
    let mut param_guid = param_guid;
    let mut param_idx: ::core::ffi::c_int = 0;
    let mut value_idx: ::core::ffi::c_int = 0;

    if params.is_null() {
        return FALSE;
    }

    param_idx = 0 as ::core::ffi::c_int;
    while (param_idx as UINT) < (*params).Count {
        let mut param: EncoderParameter =
            *(&raw const (*params).Parameter as *const EncoderParameter).offset(param_idx as isize);
        if param.Type == EncoderParameterValueTypeLong as ::core::ffi::c_int as ULONG
            && IsEqualCLSID!(
                core::ptr::addr_of_mut!(param.Guid),
                core::ptr::addr_of_mut!(param_guid),
            ) != 0
        {
            let value_array: *mut ULONG = param.Value as *mut ULONG;
            value_idx = 0 as ::core::ffi::c_int;
            while (value_idx as ULONG) < param.NumberOfValues {
                if *value_array.offset(value_idx as isize) == val {
                    return TRUE;
                }
                value_idx += 1;
            }
        }
        param_idx += 1;
    }
    return FALSE;
}

unsafe extern "C" fn encode_image_wic(
    mut image: *mut GpImage,
    mut stream: *mut IStream,
    container: *const GUID,
    mut params: *const EncoderParameters,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut terminate_status: GpStatus = Ok_0;
    if (*image).type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return GenericError;
    }
    status = initialize_encoder_wic(stream, container, image);
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        status = encode_frame_wic((*image).encoder, image);
    }
    if has_encoder_param_long(
        params,
        EncoderSaveFlag,
        EncoderValueMultiFrame as ::core::ffi::c_int as ULONG,
    ) == 0
    {
        terminate_status = terminate_encoder_wic(image);
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            status = terminate_status;
        }
    }
    return status;
}

unsafe extern "C" fn encode_image_BMP(image: *mut GpImage, stream: *mut IStream, params: *const EncoderParameters) -> GpStatus {
    return encode_image_wic(image, stream, core::ptr::addr_of!(GUID_ContainerFormatBmp), params);
}

unsafe extern "C" fn encode_image_tiff(
    image: *mut GpImage,
    stream: *mut IStream,
    params: *const EncoderParameters,
) -> GpStatus {
    return encode_image_wic(image, stream, core::ptr::addr_of!(GUID_ContainerFormatTiff), params);
}
#[no_mangle]
pub unsafe extern "C" fn encode_image_png(mut image: *mut GpImage, mut stream: *mut IStream, mut params: *const EncoderParameters) -> GpStatus {
    return encode_image_wic(image, stream, core::ptr::addr_of!(GUID_ContainerFormatPng), params);
}

unsafe extern "C" fn encode_image_jpeg(image: *mut GpImage, stream: *mut IStream, params: *const EncoderParameters) -> GpStatus {
    return encode_image_wic(image, stream, core::ptr::addr_of!(GUID_ContainerFormatJpeg), params);
}

unsafe extern "C" fn encode_image_gif(image: *mut GpImage, stream: *mut IStream, params: *const EncoderParameters) -> GpStatus {
    return encode_image_wic(image, stream, core::ptr::addr_of!(GUID_ContainerFormatGif), params);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSaveImageToStream(
    mut image: *mut GpImage,
    mut stream: *mut IStream,
    mut clsid: *const CLSID,
    mut params: *const EncoderParameters,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut encode_image: encode_image_func = None;
    let mut i: ::core::ffi::c_int = 0;
    WINE_TRACE!("%p, %p, %s, %p\n", image, stream, wine_dbgstr_guid(clsid as *const GUID), params);
    if image.is_null() || stream.is_null() {
        return InvalidParameter;
    }
    encode_image = None;
    i = 0 as ::core::ffi::c_int;
    while i < NUM_CODECS as ::core::ffi::c_int {
        if codecs[i as usize].info.Flags & ImageCodecFlagsEncoder as DWORD != 0
            && IsEqualCLSID!(
                clsid,
                core::ptr::addr_of!(codecs[i as usize].info.Clsid),
            ) != 0
        {
            encode_image = codecs[i as usize].encode_func;
        }
        i += 1;
    }
    if encode_image.is_none() {
        return UnknownImageFormat;
    }
    stat = (encode_image.unwrap_unchecked())(image, stream, params);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSaveAdd(image: *mut GpImage, params: *const EncoderParameters) -> GpStatus {
    return GdipSaveAddImage(image, image, params);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSaveAddImage(
    image: *mut GpImage,
    additional_image: *mut GpImage,
    params: *const EncoderParameters,
) -> GpStatus {
    if image.is_null() || additional_image.is_null() || params.is_null() {
        return InvalidParameter;
    }

    if (*image).encoder.is_null() {
        return Win32Error;
    }

    if has_encoder_param_long(
        params,
        EncoderSaveFlag,
        EncoderValueFlush as ::core::ffi::c_int as ULONG,
    ) != 0
    {
        return terminate_encoder_wic(image);
    } else if has_encoder_param_long(
        params,
        EncoderSaveFlag,
        EncoderValueFrameDimensionPage as ::core::ffi::c_int as ULONG,
    ) != 0
    {
        return encode_frame_wic((*image).encoder, additional_image);
    } else {
        return InvalidParameter;
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImagePalette(
    mut image: *mut GpImage,
    mut palette: *mut ColorPalette,
    mut size: INT,
) -> GpStatus {
    let mut count: INT = 0;
    WINE_TRACE!("(%p,%p,%i)\n", image, palette, size);
    if image.is_null() || palette.is_null() {
        return InvalidParameter;
    }
    count = (if !(*image).palette.is_null() {
        (*(*image).palette).Count
    } else {
        0 as UINT
    }) as INT;
    if (size as usize)
        < (::core::mem::size_of::<UINT>() as usize)
            .wrapping_mul(2 as usize)
            .wrapping_add((::core::mem::size_of::<ARGB>() as usize).wrapping_mul(count as usize))
    {
        WINE_TRACE!("<-- InsufficientBuffer\n");
        return InsufficientBuffer;
    }
    if !(*image).palette.is_null() {
        (*palette).Flags = (*(*image).palette).Flags;
        (*palette).Count = (*(*image).palette).Count;
        memcpy(
            &raw mut (*palette).Entries as *mut ARGB as *mut ::core::ffi::c_void,
            &raw mut (*(*image).palette).Entries as *mut ARGB as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ARGB>() as size_t)
                .wrapping_mul((*(*image).palette).Count as size_t),
        );
    } else {
        (*palette).Flags = 0 as UINT;
        (*palette).Count = 0 as UINT;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetImagePalette(
    image: *mut GpImage,
    palette: *const ColorPalette,
) -> GpStatus {
    let mut new_palette: *mut ColorPalette = core::ptr::null_mut();

    if image.is_null() || palette.is_null() || (*palette).Count > 256 as UINT {
        return InvalidParameter;
    }

    new_palette = calloc(
        1 as size_t,
        (2 as size_t).wrapping_mul(core::mem::size_of::<UINT>() as size_t)
            .wrapping_add(
                ((*palette).Count as size_t)
                    .wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
            ),
    ) as *mut ColorPalette;
    if new_palette.is_null() {
        return OutOfMemory;
    }

    free((*image).palette as *mut core::ffi::c_void);
    (*image).palette = new_palette;
    (*(*image).palette).Flags = (*palette).Flags;
    (*(*image).palette).Count = (*palette).Count;
    memcpy(
        core::ptr::addr_of_mut!((*(*image).palette).Entries) as *mut core::ffi::c_void,
        core::ptr::addr_of!((*palette).Entries) as *const core::ffi::c_void,
        (core::mem::size_of::<ARGB>() as size_t).wrapping_mul((*palette).Count as size_t),
    );

    Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageDecodersSize(numDecoders: *mut UINT, size: *mut UINT) -> GpStatus {
    let mut decoder_count: core::ffi::c_int = 0;
    let mut i: core::ffi::c_int = 0;
    WINE_TRACE!("%p %p\n", numDecoders, size);
    if numDecoders.is_null() || size.is_null() {
        return InvalidParameter;
    }
    i = 0;
    while i < NUM_CODECS {
        if codecs[i as usize].info.Flags & (ImageCodecFlagsDecoder as core::ffi::c_int as DWORD) != 0 {
            decoder_count += 1;
        }
        i += 1;
    }
    *numDecoders = decoder_count as UINT;
    *size = (decoder_count as usize).wrapping_mul(core::mem::size_of::<ImageCodecInfo>()) as UINT;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageDecoders(
    mut numDecoders: UINT,
    mut size: UINT,
    mut decoders: *mut ImageCodecInfo,
) -> GpStatus {
    let mut i: ::core::ffi::c_int = 0;
    let mut decoder_count: ::core::ffi::c_int = 0;
    if decoders.is_null()
        || size as usize
            != (numDecoders as usize)
                .wrapping_mul(::core::mem::size_of::<ImageCodecInfo>() as usize)
    {
        return GenericError;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUM_CODECS as ::core::ffi::c_int {
        if codecs[i as usize].info.Flags & ImageCodecFlagsDecoder as ::core::ffi::c_int as DWORD
            != 0
        {
            if decoder_count as UINT == numDecoders {
                return GenericError;
            }
            memcpy(
                decoders.offset(decoder_count as isize) as *mut ::core::ffi::c_void,
                core::ptr::addr_of!(codecs[i as usize].info) as *const ::core::ffi::c_void,
                ::core::mem::size_of::<ImageCodecInfo>() as size_t,
            );
            decoder_count += 1;
        }
        i += 1;
    }
    if (decoder_count as UINT) < numDecoders {
        return GenericError;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageEncodersSize(numEncoders: *mut UINT, size: *mut UINT) -> GpStatus {
    let mut encoder_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int;

    if numEncoders.is_null() || size.is_null() {
        return InvalidParameter;
    }

    i = 0 as ::core::ffi::c_int;
    while i < NUM_CODECS as ::core::ffi::c_int {
        if codecs[i as usize].info.Flags & ImageCodecFlagsEncoder as ::core::ffi::c_int as DWORD != 0 {
            encoder_count += 1;
        }
        i += 1;
    }

    *numEncoders = encoder_count as UINT;
    *size = (encoder_count as usize).wrapping_mul(::core::mem::size_of::<ImageCodecInfo>() as usize) as UINT;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageEncoders(
    mut numEncoders: UINT,
    mut size: UINT,
    mut encoders: *mut ImageCodecInfo,
) -> GpStatus {
    let mut i: ::core::ffi::c_int = 0;
    let mut encoder_count: ::core::ffi::c_int = 0;
    if encoders.is_null()
        || size as usize
            != (numEncoders as usize)
                .wrapping_mul(::core::mem::size_of::<ImageCodecInfo>() as usize)
    {
        return GenericError;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUM_CODECS as ::core::ffi::c_int {
        if codecs[i as usize].info.Flags & ImageCodecFlagsEncoder as ::core::ffi::c_int as DWORD
            != 0
        {
            if encoder_count as UINT == numEncoders {
                return GenericError;
            }
            memcpy(
                encoders.offset(encoder_count as isize) as *mut ImageCodecInfo
                    as *mut ::core::ffi::c_void,
                &raw const (*(&raw const codecs as *const image_codec).offset(i as isize)).info
                    as *const ::core::ffi::c_void,
                ::core::mem::size_of::<ImageCodecInfo>() as size_t,
            );
            encoder_count += 1;
        }
        i += 1;
    }
    if (encoder_count as UINT) < numEncoders {
        return GenericError;
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetEncoderParameterListSize(
    image: *mut GpImage,
    clsidEncoder: *const CLSID,
    size: *mut UINT,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%s,%p)\n", image, debugstr_guid(clsidEncoder), size);

    let fresh41 = calls;
    calls = calls + 1;
    if fresh41 == 0 {
        FIXME!("not implemented\n");
    }

    *size = 0;

    return NotImplemented;
}

unsafe extern "C" fn get_16bpp_format(hbm: HBITMAP) -> PixelFormat {
    let mut bmh: BITMAPV4HEADER = core::mem::zeroed();
    let mut hdc: HDC;
    let mut result: PixelFormat;

    hdc = CreateCompatibleDC(core::ptr::null_mut());

    memset(core::ptr::addr_of_mut!(bmh) as *mut core::ffi::c_void, 0, core::mem::size_of::<BITMAPV4HEADER>());
    bmh.bV4Size = core::mem::size_of::<BITMAPV4HEADER>() as DWORD;
    bmh.bV4Width = 1;
    bmh.bV4Height = 1;
    bmh.bV4V4Compression = BI_BITFIELDS as DWORD;
    bmh.bV4BitCount = 16;

    GetDIBits(hdc, hbm, 0, 0, core::ptr::null_mut(), core::ptr::addr_of_mut!(bmh) as *mut BITMAPINFO, DIB_RGB_COLORS as UINT);

    if bmh.bV4RedMask == 0x7c00
        && bmh.bV4GreenMask == 0x3e0
        && bmh.bV4BlueMask == 0x1f
    {
        result = PixelFormat16bppRGB555 as PixelFormat;
    } else if bmh.bV4RedMask == 0xf800
        && bmh.bV4GreenMask == 0x7e0
        && bmh.bV4BlueMask == 0x1f
    {
        result = PixelFormat16bppRGB565 as PixelFormat;
    } else {
        result = PixelFormatUndefined;
    }

    DeleteDC(hdc);

    return result;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateBitmapFromHBITMAP(
    mut hbm: HBITMAP,
    mut hpal: HPALETTE,
    mut bitmap: *mut *mut GpBitmap,
) -> GpStatus {
    let mut bm: BITMAP = core::mem::zeroed();
    let mut retval: GpStatus = Ok_0;
    let mut format: PixelFormat = 0;
    let mut lockeddata: BitmapData = core::mem::zeroed();
    let mut bmibuf: [::core::ffi::c_char; FIELD_OFFSET!(BITMAPINFO, bmiColors) as usize + 256 * ::core::mem::size_of::<RGBQUAD>()] =
        [0; FIELD_OFFSET!(BITMAPINFO, bmiColors) as usize + 256 * ::core::mem::size_of::<RGBQUAD>()];
    let _bmibuf_alt_len: usize = FIELD_OFFSET!(BITMAPINFO, bmiColors[256]) as usize;
    let mut pbmi: *mut BITMAPINFO = &raw mut bmibuf as *mut ::core::ffi::c_char as *mut BITMAPINFO;
    WINE_TRACE!("%p %p %p\n", hbm, hpal, bitmap);
    if hbm.is_null() || bitmap.is_null() {
        return InvalidParameter;
    }
    if GetObjectA(
        hbm as HANDLE,
        ::core::mem::size_of::<BITMAP>() as ::core::ffi::c_int,
        &raw mut bm as LPVOID,
    ) as usize
        != ::core::mem::size_of::<BITMAP>() as usize
    {
        return InvalidParameter;
    }
    match bm.bmBitsPixel as ::core::ffi::c_int {
        1 => {
            format = PixelFormat1bppIndexed as PixelFormat;
        }
        4 => {
            format = PixelFormat4bppIndexed as PixelFormat;
        }
        8 => {
            format = PixelFormat8bppIndexed as PixelFormat;
        }
        16 => {
            format = get_16bpp_format(hbm);
            if format == PixelFormatUndefined {
                return InvalidParameter;
            }
        }
        24 => {
            format = PixelFormat24bppRGB as PixelFormat;
        }
        32 => {
            format = PixelFormat32bppRGB as PixelFormat;
        }
        48 => {
            format = PixelFormat48bppRGB as PixelFormat;
        }
        _ => {
            WINE_FIXME!("don't know how to handle %d bpp\n", bm.bmBitsPixel as ::core::ffi::c_int);
            return InvalidParameter;
        }
    }
    retval = GdipCreateBitmapFromScan0(
        bm.bmWidth as INT,
        bm.bmHeight as INT,
        0 as INT,
        format,
        ::core::ptr::null_mut::<BYTE>(),
        bitmap,
    );
    if retval as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        retval = GdipBitmapLockBits(
            *bitmap,
            ::core::ptr::null::<GpRect>(),
            ImageLockModeWrite as ::core::ffi::c_int as UINT,
            format,
            &raw mut lockeddata,
        );
        if retval as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            let mut hdc: HDC = ::core::ptr::null_mut::<HDC__>();
            let mut src_height: INT = 0;
            hdc = CreateCompatibleDC(::core::ptr::null_mut::<HDC__>());
            (*pbmi).bmiHeader.biSize = ::core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
            (*pbmi).bmiHeader.biBitCount = 0 as WORD;
            GetDIBits(
                hdc,
                hbm,
                0 as UINT,
                0 as UINT,
                ::core::ptr::null_mut(),
                pbmi as LPBITMAPINFO,
                DIB_RGB_COLORS as UINT,
            );
            src_height = abs((*pbmi).bmiHeader.biHeight as ::core::ffi::c_int) as INT;
            (*pbmi).bmiHeader.biHeight = -src_height as LONG;
            GetDIBits(
                hdc,
                hbm,
                0 as UINT,
                src_height as UINT,
                lockeddata.Scan0 as LPVOID,
                pbmi as LPBITMAPINFO,
                DIB_RGB_COLORS as UINT,
            );
            DeleteDC(hdc);
            GdipBitmapUnlockBits(*bitmap, &raw mut lockeddata);
        }
        if retval as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*pbmi).bmiHeader.biBitCount as ::core::ffi::c_int <= 8
        {
            let mut palette: *mut ColorPalette = ::core::ptr::null_mut::<ColorPalette>();
            let mut i: ::core::ffi::c_int = 0;
            let mut num_palette_entries: ::core::ffi::c_int = 0;
            num_palette_entries = (*pbmi).bmiHeader.biClrUsed as ::core::ffi::c_int;
            if num_palette_entries == 0 {
                num_palette_entries =
                    1 << (*pbmi).bmiHeader.biBitCount as ::core::ffi::c_int;
            }
            palette = calloc(
                1 as size_t,
                (::core::mem::size_of::<ColorPalette>() as size_t).wrapping_add(
                    (::core::mem::size_of::<ARGB>() as size_t).wrapping_mul(
                        (num_palette_entries - 1) as size_t,
                    ),
                ),
            ) as *mut ColorPalette;
            if palette.is_null() {
                retval = OutOfMemory;
            } else {
                (*palette).Flags = 0 as UINT;
                (*palette).Count = num_palette_entries as UINT;
                i = 0 as ::core::ffi::c_int;
                while i < num_palette_entries {
                    *(&raw mut (*palette).Entries as *mut ARGB).offset(i as isize) =
                        (0xff000000 as ::core::ffi::c_uint
                            | (((*(&raw mut (*pbmi).bmiColors as *mut RGBQUAD).offset(i as isize))
                                .rgbRed as ::core::ffi::c_int)
                                << 16)
                                as ::core::ffi::c_uint
                            | (((*(&raw mut (*pbmi).bmiColors as *mut RGBQUAD).offset(i as isize))
                                .rgbGreen as ::core::ffi::c_int)
                                << 8)
                                as ::core::ffi::c_uint
                            | (*(&raw mut (*pbmi).bmiColors as *mut RGBQUAD).offset(i as isize))
                                .rgbBlue as ::core::ffi::c_uint) as ARGB;
                    i += 1;
                }
                retval = GdipSetImagePalette(&raw mut (**bitmap).image, palette);
            }
            free(palette as *mut ::core::ffi::c_void);
        }
        if retval as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            GdipDisposeImage(&raw mut (**bitmap).image);
            *bitmap = ::core::ptr::null_mut::<GpBitmap>();
        }
    }
    return retval;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateEffect(guid: GUID, effect: *mut *mut CGpEffect) -> GpStatus {
    let mut ef: *mut CGpEffect = core::ptr::null_mut();
    let mut type_0: EffectType = NoneEffect;

    if effect.is_null() {
        return InvalidParameter;
    }

    if IsEqualGUID!(&raw const guid, &raw const BlurEffectGuid) {
        type_0 = BlurEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const SharpenEffectGuid) {
        type_0 = SharpenEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const TintEffectGuid) {
        type_0 = TintEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const RedEyeCorrectionEffectGuid) {
        type_0 = RedEyeCorrectionEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const ColorMatrixEffectGuid) {
        type_0 = ColorMatrixEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const ColorLUTEffectGuid) {
        type_0 = ColorLUTEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const BrightnessContrastEffectGuid) {
        type_0 = BrightnessContrastEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const HueSaturationLightnessEffectGuid) {
        type_0 = HueSaturationLightnessEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const ColorBalanceEffectGuid) {
        type_0 = ColorBalanceEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const LevelsEffectGuid) {
        type_0 = LevelsEffect;
    } else if IsEqualGUID!(&raw const guid, &raw const ColorCurveEffectGuid) {
        type_0 = ColorCurveEffect;
    } else {
        *effect = core::ptr::null_mut();
        return Win32Error;
    }

    ef = malloc(core::mem::size_of::<CGpEffect>() as usize) as *mut CGpEffect;
    (*ef).type_ = type_0;
    *effect = ef;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteEffect(effect: *mut CGpEffect) -> GpStatus {
    if effect.is_null() {
        return InvalidParameter;
    }

    free(effect as *mut ::core::ffi::c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetEffectParameterSize(
    mut effect: *mut CGpEffect,
    mut size: *mut UINT,
) -> GpStatus {
    let mut sz: UINT = 0;
    let mut status: GpStatus = Ok_0;
    WINE_TRACE!("(%p,%p)\n", effect, size);
    if effect.is_null() || size.is_null() {
        return InvalidParameter;
    }
    match (*effect).type_ as ::core::ffi::c_uint {
        1 => {
            // BlurEffect
            sz = ::core::mem::size_of::<BlurParams>() as UINT;
        }
        2 => {
            // SharpenEffect
            sz = ::core::mem::size_of::<SharpenParams>() as UINT;
        }
        3 => {
            // TintEffect
            sz = ::core::mem::size_of::<TintParams>() as UINT;
        }
        4 => {
            // RedEyeCorrectionEffect
            sz = ::core::mem::size_of::<RedEyeCorrectionParams>() as UINT;
        }
        5 => {
            // ColorMatrixEffect
            sz = ::core::mem::size_of::<ColorMatrix>() as UINT;
        }
        6 => {
            // ColorLUTEffect
            sz = ::core::mem::size_of::<ColorLUTParams>() as UINT;
        }
        7 => {
            // BrightnessContrastEffect
            sz = ::core::mem::size_of::<BrightnessContrastParams>() as UINT;
        }
        8 => {
            // HueSaturationLightnessEffect
            sz = ::core::mem::size_of::<HueSaturationLightnessParams>() as UINT;
        }
        9 => {
            // ColorBalanceEffect
            sz = ::core::mem::size_of::<ColorBalanceParams>() as UINT;
        }
        10 => {
            // LevelsEffect
            sz = ::core::mem::size_of::<LevelsParams>() as UINT;
        }
        11 => {
            // ColorCurveEffect
            sz = ::core::mem::size_of::<ColorCurveParams>() as UINT;
        }
        _ => {
            status = InvalidParameter;
        }
    }
    *size = sz;
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetEffectParameters(
    effect: *mut CGpEffect,
    params: *const core::ffi::c_void,
    size: UINT,
) -> GpStatus {
    static mut calls: i32 = 0;

    TRACE!("(%p,%p,%u)\n", effect, params, size);

    let fresh40 = calls;
    calls = calls + 1;
    if fresh40 == 0 {
        FIXME!("not implemented\n");
    }

    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageFlags(mut image: *mut GpImage, mut flags: *mut UINT) -> GpStatus {
    if image.is_null() || flags.is_null() {
        return InvalidParameter;
    }
    *flags = (*image).flags;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipTestControl(control: GpTestControlEnum, param: *mut core::ffi::c_void) -> GpStatus {
    match control as u32 {
        0 => {
            if !param.is_null() {
                FIXME!("TestControlForceBilinear not handled\n");
            }
        }
        1 => {
            if !param.is_null() {
                FIXME!("TestControlNoICM not handled\n");
            }
        }
        2 => {
            *(param as *mut DWORD) = 3102;
        }
        _ => {}
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageForceValidation(image: *mut GpImage) -> GpStatus {
    TRACE!("%p\n", image);
    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetImageThumbnail(
    mut image: *mut GpImage,
    mut width: UINT,
    mut height: UINT,
    mut ret_image: *mut *mut GpImage,
    mut cb: GetThumbnailImageAbort,
    mut cb_data: *mut ::core::ffi::c_void,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut graphics: *mut GpGraphics = ::core::ptr::null_mut::<GpGraphics>();
    let mut srcwidth: UINT = 0;
    let mut srcheight: UINT = 0;
    WINE_TRACE!("(%p %u %u %p %p %p)\n", image, width, height, ret_image, cb, cb_data);
    if image.is_null() || ret_image.is_null() {
        return InvalidParameter;
    }
    if width == 0 {
        width = 120 as UINT;
    }
    if height == 0 {
        height = 120 as UINT;
    }
    GdipGetImageWidth(image, &raw mut srcwidth);
    GdipGetImageHeight(image, &raw mut srcheight);
    stat = GdipCreateBitmapFromScan0(
        width as INT,
        height as INT,
        0 as INT,
        PixelFormat32bppPARGB,
        ::core::ptr::null_mut::<BYTE>(),
        ret_image as *mut *mut GpBitmap,
    );
    if stat == Ok_0 {
        stat = GdipGetImageGraphicsContext(*ret_image, &raw mut graphics);
        if stat == Ok_0 {
            stat = GdipDrawImageRectRectI(
                graphics,
                image,
                0 as INT,
                0 as INT,
                width as INT,
                height as INT,
                0 as INT,
                0 as INT,
                srcwidth as INT,
                srcheight as INT,
                UnitPixel,
                ::core::ptr::null::<GpImageAttributes>(),
                None,
                ::core::ptr::null_mut(),
            );
            GdipDeleteGraphics(graphics);
        }
        if stat != Ok_0 {
            GdipDisposeImage(*ret_image);
            *ret_image = ::core::ptr::null_mut::<GpImage>();
        }
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageRotateFlip(mut image: *mut GpImage, mut type_0: RotateFlipType) -> GpStatus {
    let mut new_bitmap: *mut GpBitmap = ::core::ptr::null_mut::<GpBitmap>();
    let mut bitmap: *mut GpBitmap = ::core::ptr::null_mut::<GpBitmap>();
    let mut bpp: ::core::ffi::c_int = 0;
    let mut bytesperpixel: ::core::ffi::c_int = 0;
    let mut rotate_90: BOOL = 0;
    let mut flip_x: BOOL = 0;
    let mut flip_y: BOOL = 0;
    let mut src_x_offset: ::core::ffi::c_int = 0;
    let mut src_y_offset: ::core::ffi::c_int = 0;
    let mut src_origin: LPBYTE = ::core::ptr::null_mut::<BYTE>();
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut dst_lock: BitmapData = BitmapData {
        Width: 0,
        Height: 0,
        Stride: 0,
        PixelFormat: 0,
        Scan0: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        Reserved: 0,
    };
    let mut stat: GpStatus = Ok_0;

    if image.is_null() {
        return InvalidParameter;
    }
    if image_lock(image) == 0 {
        return ObjectBusy;
    }

    rotate_90 = (type_0 as ::core::ffi::c_uint & 1) as BOOL;
    flip_x = (((type_0 as ::core::ffi::c_uint) & 6) == 2
        || ((type_0 as ::core::ffi::c_uint) & 6) == 4)
        as ::core::ffi::c_int as BOOL;
    flip_y = (((type_0 as ::core::ffi::c_uint) & 3) == 1
        || ((type_0 as ::core::ffi::c_uint) & 3) == 2)
        as ::core::ffi::c_int as BOOL;

    if (*image).type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        image_unlock(image);
        return NotImplemented;
    }

    bitmap = image as *mut GpBitmap;
    bpp = PIXELFORMATBPP!((*bitmap).format) as ::core::ffi::c_int;

    if bpp < 8 {
        image_unlock(image);
        return NotImplemented;
    }

    if rotate_90 != 0 {
        width = (*bitmap).height as UINT;
        height = (*bitmap).width as UINT;
    } else {
        width = (*bitmap).width as UINT;
        height = (*bitmap).height as UINT;
    }

    bytesperpixel = bpp / 8;

    stat = GdipCreateBitmapFromScan0(
        width as INT,
        height as INT,
        0 as INT,
        (*bitmap).format,
        ::core::ptr::null_mut::<BYTE>(),
        &raw mut new_bitmap,
    );

    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = GdipBitmapLockBits(
            new_bitmap,
            ::core::ptr::null::<GpRect>(),
            ImageLockModeWrite as ::core::ffi::c_int as UINT,
            (*bitmap).format,
            &raw mut dst_lock,
        );

        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            let mut src_row: LPBYTE = ::core::ptr::null_mut::<BYTE>();
            let mut src_pixel: LPBYTE = ::core::ptr::null_mut::<BYTE>();
            let mut dst_row: LPBYTE = ::core::ptr::null_mut::<BYTE>();
            let mut dst_pixel: LPBYTE = ::core::ptr::null_mut::<BYTE>();

            src_origin = (*bitmap).bits as LPBYTE;
            if flip_x != 0 {
                src_origin = src_origin.offset(
                    (bytesperpixel
                        * ((*bitmap).width as ::core::ffi::c_int - 1))
                        as isize,
                );
            }
            if flip_y != 0 {
                src_origin = src_origin.offset(
                    ((*bitmap).stride as ::core::ffi::c_int
                        * ((*bitmap).height as ::core::ffi::c_int - 1))
                        as isize,
                );
            }

            if rotate_90 != 0 {
                if flip_y != 0 {
                    src_x_offset = -((*bitmap).stride as ::core::ffi::c_int);
                } else {
                    src_x_offset = (*bitmap).stride as ::core::ffi::c_int;
                }
                if flip_x != 0 {
                    src_y_offset = -bytesperpixel;
                } else {
                    src_y_offset = bytesperpixel;
                }
            } else {
                if flip_x != 0 {
                    src_x_offset = -bytesperpixel;
                } else {
                    src_x_offset = bytesperpixel;
                }
                if flip_y != 0 {
                    src_y_offset = -((*bitmap).stride as ::core::ffi::c_int);
                } else {
                    src_y_offset = (*bitmap).stride as ::core::ffi::c_int;
                }
            }

            src_row = src_origin;
            dst_row = dst_lock.Scan0 as LPBYTE;
            y = 0 as UINT;
            while y < height {
                src_pixel = src_row;
                dst_pixel = dst_row;
                x = 0 as UINT;
                while x < width {
                    /* FIXME: This could probably be faster without memcpy. */
                    memcpy(
                        dst_pixel as *mut ::core::ffi::c_void,
                        src_pixel as *const ::core::ffi::c_void,
                        bytesperpixel as usize,
                    );
                    dst_pixel = dst_pixel.offset(bytesperpixel as isize);
                    src_pixel = src_pixel.offset(src_x_offset as isize);
                    x = x.wrapping_add(1);
                }
                src_row = src_row.offset(src_y_offset as isize);
                dst_row = dst_row.offset(dst_lock.Stride as isize);
                y = y.wrapping_add(1);
            }

            GdipBitmapUnlockBits(new_bitmap, &raw mut dst_lock);
            move_bitmap(bitmap, new_bitmap, FALSE);
        } else {
            GdipDisposeImage(&raw mut (*new_bitmap).image);
        }
    }

    image_unlock(image);
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipImageSetAbort(image: *mut GpImage, pabort: *mut GdiplusAbort) -> GpStatus {
    TRACE!("(%p, %p)\n", image, pabort);

    if image.is_null() {
        return 2; // InvalidParameter
    }

    if !pabort.is_null() {
        FIXME!("Abort callback is not supported.\n");
    }

    return 0; // Ok_0
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapConvertFormat(
    bitmap: *mut GpBitmap,
    format: PixelFormat,
    dithertype: DitherType,
    palettetype: PaletteType,
    palette: *mut ColorPalette,
    alphathreshold: REAL,
) -> GpStatus {
    FIXME!(
        "(%p, 0x%08x, %d, %d, %p, %f): stub\n",
        bitmap,
        format,
        dithertype as u32,
        palettetype as u32,
        palette,
        alphathreshold as f64
    );
    return 6; // NotImplemented
}

unsafe extern "C" fn set_histogram_point_argb(
    color: ARGB,
    ch0: *mut UINT,
    ch1: *mut UINT,
    ch2: *mut UINT,
    ch3: *mut UINT,
) {
    let p0 = ch0.offset((color >> 24) as isize);
    *p0 = (*p0).wrapping_add(1);
    let p1 = ch1.offset(((color >> 16) & 0xff) as isize);
    *p1 = (*p1).wrapping_add(1);
    let p2 = ch2.offset(((color >> 8) & 0xff) as isize);
    *p2 = (*p2).wrapping_add(1);
    let p3 = ch3.offset((color & 0xff) as isize);
    *p3 = (*p3).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_pargb(
    mut color: ARGB,
    mut ch0: *mut UINT,
    mut ch1: *mut UINT,
    mut ch2: *mut UINT,
    mut ch3: *mut UINT,
) {
    let mut alpha: BYTE = (color >> 24) as BYTE;

    let ref mut fresh0 = *ch0.offset(alpha as isize);
    *fresh0 = (*fresh0).wrapping_add(1);
    let ref mut fresh1 = *ch1.offset(
        ((color >> 16) & 0xff)
            .wrapping_mul(alpha as ARGB)
            .wrapping_div(0xff) as isize,
    );
    *fresh1 = (*fresh1).wrapping_add(1);
    let ref mut fresh2 = *ch2.offset(
        ((color >> 8) & 0xff)
            .wrapping_mul(alpha as ARGB)
            .wrapping_div(0xff) as isize,
    );
    *fresh2 = (*fresh2).wrapping_add(1);
    let ref mut fresh3 = *ch3.offset(
        (color & 0xff)
            .wrapping_mul(alpha as ARGB)
            .wrapping_div(0xff) as isize,
    );
    *fresh3 = (*fresh3).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_rgb(
    color: ARGB,
    ch0: *mut UINT,
    ch1: *mut UINT,
    ch2: *mut UINT,
    ch3: *mut UINT,
) {
    let _ = ch3;
    let idx0 = ((color >> 16) & 0xff) as isize;
    *ch0.offset(idx0) = (*ch0.offset(idx0)).wrapping_add(1);
    let idx1 = ((color >> 8) & 0xff) as isize;
    *ch1.offset(idx1) = (*ch1.offset(idx1)).wrapping_add(1);
    let idx2 = (color & 0xff) as isize;
    *ch2.offset(idx2) = (*ch2.offset(idx2)).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_gray(
    mut color: ARGB,
    mut ch0: *mut UINT,
    mut ch1: *mut UINT,
    mut ch2: *mut UINT,
    mut ch3: *mut UINT,
) {
    let idx: ARGB = (76 as ARGB)
        .wrapping_mul((color >> 16) & 0xff as ARGB)
        .wrapping_add(
            (150 as ARGB)
                .wrapping_mul((color >> 8) & 0xff as ARGB),
        )
        .wrapping_add(
            (29 as ARGB).wrapping_mul(color & 0xff as ARGB),
        )
        .wrapping_div(0xff as ARGB);
    let fresh19 = &mut *ch0.offset(idx as isize);
    *fresh19 = (*fresh19).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_b(color: ARGB, ch0: *mut UINT, ch1: *mut UINT, ch2: *mut UINT, ch3: *mut UINT) {
    let p = ch0.offset((color & 0xff) as isize);
    *p = (*p).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_g(color: ARGB, ch0: *mut UINT, ch1: *mut UINT, ch2: *mut UINT, ch3: *mut UINT) {
    let idx = ((color >> 8) & 0xff) as isize;
    *ch0.offset(idx) = (*ch0.offset(idx)).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_r(color: ARGB, ch0: *mut UINT, ch1: *mut UINT, ch2: *mut UINT, ch3: *mut UINT) {
    let idx = ((color >> 16) & 0xff) as isize;
    *ch0.offset(idx) = (*ch0.offset(idx)).wrapping_add(1);
}

unsafe extern "C" fn set_histogram_point_a(color: ARGB, ch0: *mut UINT, ch1: *mut UINT, ch2: *mut UINT, ch3: *mut UINT) {
    let fresh15 = ch0.offset(((color >> 24) & 0xff) as isize);
    *fresh15 = (*fresh15).wrapping_add(1);
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapGetHistogram(
    bitmap: *mut GpBitmap,
    format: HistogramFormat,
    num_of_entries: UINT,
    ch0: *mut UINT,
    ch1: *mut UINT,
    ch2: *mut UINT,
    ch3: *mut UINT,
) -> GpStatus {
    let set_histogram_point: [unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT); 8] = [
        set_histogram_point_argb as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_pargb as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_rgb as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_gray as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_b as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_g as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_r as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
        set_histogram_point_a as unsafe extern "C" fn(ARGB, *mut UINT, *mut UINT, *mut UINT, *mut UINT),
    ];
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut x: UINT = 0;
    let mut y: UINT = 0;

    TRACE!(
        "(%p, %d, %u, %p, %p, %p, %p)\n",
        bitmap,
        format as UINT,
        num_of_entries,
        ch0,
        ch1,
        ch2,
        ch3
    );

    if bitmap.is_null() || num_of_entries != 256 {
        return InvalidParameter;
    }

    /* Make sure passed channel pointers match requested format */
    match format as UINT {
        0 | 1 => {
            if ch0.is_null() || ch1.is_null() || ch2.is_null() || ch3.is_null() {
                return InvalidParameter;
            }
            memset(
                ch0 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
            memset(
                ch1 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
            memset(
                ch2 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
            memset(
                ch3 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
        }
        2 => {
            if ch0.is_null() || ch1.is_null() || ch2.is_null() || !ch3.is_null() {
                return InvalidParameter;
            }
            memset(
                ch0 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
            memset(
                ch1 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
            memset(
                ch2 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
        }
        3 | 4 | 5 | 6 | 7 => {
            if ch0.is_null() || !ch1.is_null() || !ch2.is_null() || !ch3.is_null() {
                return InvalidParameter;
            }
            memset(
                ch0 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                num_of_entries as usize * ::core::mem::size_of::<UINT>(),
            );
        }
        _ => {
            WARN!(
                "Invalid histogram format requested, %d\n",
                format as UINT
            );
            return InvalidParameter;
        }
    }

    GdipGetImageWidth(
        core::ptr::addr_of_mut!((*bitmap).image),
        core::ptr::addr_of_mut!(width),
    );
    GdipGetImageHeight(
        core::ptr::addr_of_mut!((*bitmap).image),
        core::ptr::addr_of_mut!(height),
    );

    y = 0;
    while y < height {
        x = 0;
        while x < width {
            let mut color: ARGB = 0;

            GdipBitmapGetPixel(
                bitmap,
                x as INT,
                y as INT,
                core::ptr::addr_of_mut!(color),
            );
            set_histogram_point[format as usize](color, ch0, ch1, ch2, ch3);
            x = x.wrapping_add(1);
        }
        y = y.wrapping_add(1);
    }

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipBitmapGetHistogramSize(
    mut format: HistogramFormat,
    mut num_of_entries: *mut UINT,
) -> GpStatus {
    if num_of_entries.is_null() {
        return InvalidParameter;
    }
    *num_of_entries = 256;
    return Ok_0;
}

unsafe extern "C" fn create_optimal_palette(
    mut palette: *mut ColorPalette,
    mut desired: INT,
    mut transparent: BOOL,
    mut bitmap: *mut GpBitmap,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut data: BitmapData = BitmapData {
        Width: 0,
        Height: 0,
        Stride: 0,
        PixelFormat: 0,
        Scan0: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        Reserved: 0,
    };
    let mut hr: HRESULT = 0;
    let mut factory: *mut IWICImagingFactory = ::core::ptr::null_mut::<IWICImagingFactory>();
    let mut wic_palette: *mut IWICPalette = ::core::ptr::null_mut::<IWICPalette>();
    if bitmap.is_null() {
        return InvalidParameter;
    }
    if (*palette).Count < desired as UINT {
        return GenericError;
    }
    status = GdipBitmapLockBits(
        bitmap,
        ::core::ptr::null::<GpRect>(),
        ImageLockModeRead as UINT,
        PixelFormat24bppRGB,
        &raw mut data,
    );
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_uint {
        return status;
    }
    hr = WICCreateImagingFactory_Proxy(WINCODEC_SDK_VERSION as UINT, &raw mut factory);
    if hr != S_OK {
        GdipBitmapUnlockBits(bitmap, &raw mut data);
        return hresult_to_status(hr);
    }
    hr = IWICImagingFactory_CreatePalette(factory, &raw mut wic_palette);
    if hr == S_OK {
        let mut bitmap_0: *mut IWICBitmap = ::core::ptr::null_mut::<IWICBitmap>();
        hr = IWICImagingFactory_CreateBitmapFromMemory(
            factory,
            data.Width,
            data.Height,
            &raw const GUID_WICPixelFormat24bppBGR,
            data.Stride as UINT,
            // The C multiplies by the width.
            (data.Stride as UINT).wrapping_mul(data.Height),
            data.Scan0 as *mut BYTE,
            &raw mut bitmap_0,
        );
        if hr == S_OK {
            hr = IWICPalette_InitializeFromBitmap(
                wic_palette,
                bitmap_0 as *mut IWICBitmapSource,
                desired as UINT,
                transparent,
            );
            if hr == S_OK {
                (*palette).Flags = 0;
                IWICPalette_GetColorCount(wic_palette, &raw mut (*palette).Count);
                IWICPalette_GetColors(
                    wic_palette,
                    (*palette).Count,
                    &raw mut (*palette).Entries as *mut ARGB as *mut WICColor,
                    &raw mut (*palette).Count,
                );
            }
            IWICBitmap_Release(bitmap_0);
        }
        IWICPalette_Release(wic_palette);
    }
    IWICImagingFactory_Release(factory);
    GdipBitmapUnlockBits(bitmap, &raw mut data);
    return hresult_to_status(hr);
}

#[no_mangle]
pub unsafe extern "system" fn GdipInitializePalette(
    palette: *mut ColorPalette,
    type_: PaletteType,
    desired: INT,
    transparent: BOOL,
    bitmap: *mut GpBitmap,
) -> GpStatus {
    if palette.is_null() {
        return InvalidParameter;
    }

    let t = type_ as u32;

    if t == PaletteTypeCustom {
        return Ok_0;
    }

    if t == PaletteTypeOptimal {
        return create_optimal_palette(palette, desired, transparent, bitmap);
    }

    if t == PaletteTypeFixedBW
        || t == PaletteTypeFixedHalftone8
        || t == PaletteTypeFixedHalftone27
        || t == PaletteTypeFixedHalftone64
        || t == PaletteTypeFixedHalftone125
        || t == PaletteTypeFixedHalftone216
        || t == PaletteTypeFixedHalftone252
        || t == PaletteTypeFixedHalftone256
    {
        let mut wic_palette: *mut ColorPalette = core::ptr::null_mut::<ColorPalette>();
        let mut status: GpStatus = Ok_0;

        wic_palette = get_palette(
            core::ptr::null_mut::<IWICBitmapFrameDecode>(),
            type_ as WICBitmapPaletteType,
        );
        if wic_palette.is_null() {
            return OutOfMemory;
        }

        if (*palette).Count >= (*wic_palette).Count {
            (*palette).Flags = (*wic_palette).Flags;
            (*palette).Count = (*wic_palette).Count;
            memcpy(
                core::ptr::addr_of_mut!((*palette).Entries) as *mut ARGB as *mut core::ffi::c_void,
                core::ptr::addr_of_mut!((*wic_palette).Entries) as *mut ARGB as *const core::ffi::c_void,
                ((*wic_palette).Count as usize)
                    .wrapping_mul(core::mem::size_of::<u32>()),
            );
        } else {
            status = GenericError;
        }

        free(wic_palette as *mut core::ffi::c_void);

        return status;
    }

    FIXME!("unknown palette type %d\n", type_ as u32);

    InvalidParameter
}
