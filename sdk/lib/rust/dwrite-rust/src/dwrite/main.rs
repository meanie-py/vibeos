use crate::dwrite::font::create_colorglyphenum;
use crate::dwrite::font::create_font_collection;
use crate::dwrite::font::create_font_collection_from_set;
use crate::dwrite::font::create_font_file;
use crate::dwrite::font::create_font_resource;
use crate::dwrite::font::create_fontface;
use crate::dwrite::font::create_fontfacereference;
use crate::dwrite::analyzer::create_fontfallback_builder;
use crate::dwrite::font::create_fontset_builder;
use crate::dwrite::gdiinterop::create_gdiinterop;
use crate::dwrite::font::create_glyphrunanalysis;
use crate::dwrite::font::create_inmemory_fileloader;
use crate::dwrite::analyzer::create_numbersubstitution;
use crate::dwrite::analyzer::create_system_fontfallback;
use crate::dwrite::format::create_text_format;
use crate::dwrite::layout::create_textlayout;
use crate::dwrite::format::create_trimmingsign;
use crate::dwrite::layout::create_typography;
use crate::dwrite::font::fontface_detach_from_cache;
use crate::dwrite::font::fontface_get_scaled_design_advance;
use crate::dwrite::font::fontset_builder_get_entries;
use crate::dwrite::font::fontset_create_from_set;
use crate::dwrite::gdiinterop::gdiinterop;
use crate::dwrite::font::get_eudc_fontcollection;
use crate::dwrite::font::get_filestream_from_file;
use crate::dwrite::font::get_local_fontfile_loader;
use crate::dwrite::font::get_local_refkey;
use crate::dwrite::font::get_system_fontcollection;
use crate::dwrite::analyzer::get_text_analyzer;
use crate::dwrite::font::init_local_fontfile_loader;
use crate::dwrite::font::release_fontset_entry;
use crate::dwrite::analyzer::release_system_fallback_data;
use crate::dwrite::analyzer::release_system_fontfallback;
use crate::dwrite::font::unsafe_impl_from_IDWriteFontFace;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_614592BB8969: [u16; 51] = [
    0x0053u16, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D,
    0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057,
    0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x0020, 0x004E, 0x0054, 0x005C,
    0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072,
    0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0046, 0x006F, 0x006E, 0x0074, 0x0073,
    0x0000,
];
pub static RUSTCONV_WSTR_6FD0330EB8EC: [u16; 6] = [0x0065u16, 0x006E, 0x002D, 0x0055, 0x0053, 0x0000];
pub static RUSTCONV_WSTR_D0DEE89FB5F4: [u16; 8] = [0x005Cu16, 0x0066, 0x006F, 0x006E, 0x0074, 0x0073, 0x005C, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_IDWriteLocalizedStrings: GUID = _GUID {
    Data1: 0x8256209 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x99a as ::core::ffi::c_ushort,
    Data3: 0x4b34 as ::core::ffi::c_ushort,
    Data4: [
        0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteRenderingParams: GUID = _GUID {
    Data1: 0x2f0da53a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2add as ::core::ffi::c_ushort,
    Data3: 0x47cd as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontFace: GUID = _GUID {
    Data1: 0x5f49804d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x7024 as ::core::ffi::c_ushort,
    Data3: 0x4d43 as ::core::ffi::c_ushort,
    Data4: [
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontCollection: GUID = _GUID {
    Data1: 0xa84cee02 as ::core::ffi::c_uint,
    Data2: 0x3eea as ::core::ffi::c_ushort,
    Data3: 0x4eee as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteTextFormat: GUID = _GUID {
    Data1: 0x9c906818 as ::core::ffi::c_uint,
    Data2: 0x31d7 as ::core::ffi::c_ushort,
    Data3: 0x4fd3 as ::core::ffi::c_ushort,
    Data4: [
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory: GUID = _GUID {
    Data1: 0xb859ee5a as ::core::ffi::c_uint,
    Data2: 0xd838 as ::core::ffi::c_ushort,
    Data3: 0x4b5b as ::core::ffi::c_ushort,
    Data4: [
        0xa2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory1: GUID = _GUID {
    Data1: 0x30572f99 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xdac6 as ::core::ffi::c_ushort,
    Data3: 0x41db as ::core::ffi::c_ushort,
    Data4: [
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteRenderingParams1: GUID = _GUID {
    Data1: 0x94413cf4 as ::core::ffi::c_uint,
    Data2: 0xa6fc as ::core::ffi::c_ushort,
    Data3: 0x4248 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteRenderingParams2: GUID = _GUID {
    Data1: 0xf9d711c3 as ::core::ffi::c_uint,
    Data2: 0x9777 as ::core::ffi::c_ushort,
    Data3: 0x40ae as ::core::ffi::c_ushort,
    Data4: [
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory2: GUID = _GUID {
    Data1: 0x439fc60 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xca44 as ::core::ffi::c_ushort,
    Data3: 0x4994 as ::core::ffi::c_ushort,
    Data4: [
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontDownloadQueue: GUID = _GUID {
    Data1: 0xb71e6052 as ::core::ffi::c_uint,
    Data2: 0x5aea as ::core::ffi::c_ushort,
    Data3: 0x4fa3 as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteRenderingParams3: GUID = _GUID {
    Data1: 0xb7924baa as ::core::ffi::c_uint,
    Data2: 0x391b as ::core::ffi::c_ushort,
    Data3: 0x412a as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontSet: GUID = _GUID {
    Data1: 0x53585141 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xd9f8 as ::core::ffi::c_ushort,
    Data3: 0x4095 as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontSet1: GUID = _GUID {
    Data1: 0x7e9fda85 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x6c92 as ::core::ffi::c_ushort,
    Data3: 0x4053 as ::core::ffi::c_ushort,
    Data4: [
        0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontCollection1: GUID = _GUID {
    Data1: 0x53585141 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xd9f8 as ::core::ffi::c_ushort,
    Data3: 0x4095 as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontCollection2: GUID = _GUID {
    Data1: 0x514039c6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4617 as ::core::ffi::c_ushort,
    Data3: 0x4064 as ::core::ffi::c_ushort,
    Data4: [
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontCollection3: GUID = _GUID {
    Data1: 0xa4d055a6 as ::core::ffi::c_uint,
    Data2: 0xf9e3 as ::core::ffi::c_ushort,
    Data3: 0x4e25 as ::core::ffi::c_ushort,
    Data4: [
        0x93 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFontSet2: GUID = _GUID {
    Data1: 0xdc7ead19 as ::core::ffi::c_uint,
    Data2: 0xe54c as ::core::ffi::c_ushort,
    Data3: 0x43af as ::core::ffi::c_ushort,
    Data4: [
        0xb2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteTextFormat3: GUID = _GUID {
    Data1: 0x6d3b5641 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe550 as ::core::ffi::c_ushort,
    Data3: 0x430d as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory3: GUID = _GUID {
    Data1: 0x9a1b41c3 as ::core::ffi::c_uint,
    Data2: 0xd3bb as ::core::ffi::c_ushort,
    Data3: 0x466a as ::core::ffi::c_ushort,
    Data4: [
        0x87 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory4: GUID = _GUID {
    Data1: 0x4b0b5bd3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x797 as ::core::ffi::c_ushort,
    Data3: 0x4549 as ::core::ffi::c_ushort,
    Data4: [
        0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory5: GUID = _GUID {
    Data1: 0x958db99a as ::core::ffi::c_uint,
    Data2: 0xbe2a as ::core::ffi::c_ushort,
    Data3: 0x4f09 as ::core::ffi::c_ushort,
    Data4: [
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory6: GUID = _GUID {
    Data1: 0xf3744d80 as ::core::ffi::c_uint,
    Data2: 0x21f7 as ::core::ffi::c_ushort,
    Data3: 0x42eb as ::core::ffi::c_ushort,
    Data4: [
        0xb3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDWriteFactory7: GUID = _GUID {
    Data1: 0x35d0e0b3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9076 as ::core::ffi::c_ushort,
    Data3: 0x4d2e as ::core::ffi::c_ushort,
    Data4: [
        0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut identity: DWRITE_MATRIX = DWRITE_MATRIX {
    m11: 1.0f32,
    m12: 0.0f32,
    m21: 0.0f32,
    m22: 1.0f32,
    dx: 0.0f32,
    dy: 0.0f32,
};

#[no_mangle]
pub static mut dwrite_module: HMODULE = ::core::ptr::null::<HINSTANCE__>() as *mut HINSTANCE__;

static mut shared_factory: *mut IDWriteFactory7 =
    ::core::ptr::null::<IDWriteFactory7>() as *mut IDWriteFactory7;

// WINE_DEFAULT_DEBUG_CHANNEL(dwrite): function-like macro, not emitted here.
// release_shared_factory: prototype only, emitted with the functions.

#[repr(C)]
#[derive(Copy, Clone)]
pub struct renderingparams {
    pub IDWriteRenderingParams3_iface: IDWriteRenderingParams3,
    pub refcount: LONG,
    pub gamma: f32,
    pub contrast: f32,
    pub grayscalecontrast: f32,
    pub cleartype_level: f32,
    pub geometry: DWRITE_PIXEL_GEOMETRY,
    pub mode: DWRITE_RENDERING_MODE1,
    pub gridfit: DWRITE_GRID_FIT_MODE,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct localizedpair {
    pub locale: *mut WCHAR,
    pub string: *mut WCHAR,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct localizedstrings {
    pub IDWriteLocalizedStrings_iface: IDWriteLocalizedStrings,
    pub refcount: LONG,
    pub data: *mut localizedpair,
    pub size: usize,
    pub count: usize,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct collectionloader {
    pub entry: list,
    pub loader: *mut IDWriteFontCollectionLoader,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fileloader {
    pub entry: list,
    pub fontfaces: list,
    pub loader: *mut IDWriteFontFileLoader,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwritefactory_system_set {
    pub timestamp: FILETIME,
    pub entries: *mut *mut dwrite_fontset_entry,
    pub count: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dwritefactory {
    pub IDWriteFactory7_iface: IDWriteFactory7,
    pub IDWriteFontDownloadQueue_iface: IDWriteFontDownloadQueue,
    pub refcount: LONG,
    // [IDWriteFontCollection *; DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE + 1]
    // where DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE == 1
    pub system_collections: [*mut IDWriteFontCollection; 2],
    pub eudc_collection: *mut IDWriteFontCollection1,
    pub gdiinterop: *mut IDWriteGdiInterop1,
    pub fallback: *mut IDWriteFontFallback1,
    pub system_set: dwritefactory_system_set,
    pub localfontfileloader: *mut IDWriteFontFileLoader,
    pub localfontfaces: list,
    pub collection_loaders: list,
    pub file_loaders: list,
    pub cs: CRITICAL_SECTION,
}

const __WINE_DBCL_TRACE: __wine_debug_class = 3;
#[no_mangle]
pub unsafe extern "system" fn DllMain(hinstDLL: HINSTANCE, reason: DWORD, reserved: LPVOID) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            dwrite_module = hinstDLL as HMODULE;
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            if __wine_init_unix_call!() == 0 {
                __reactos_call_unix_process_attach(core::ptr::null_mut());
            }
            init_local_fontfile_loader();
        }
        DLL_PROCESS_DETACH => {
            if !reserved.is_null() {
                // C: break;
            } else {
                release_shared_factory(shared_factory);
                release_system_fallback_data();
                __reactos_call_unix_process_detach(core::ptr::null_mut());
            }
        }
        _ => {}
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IDWriteRenderingParams3(
    mut iface: *mut IDWriteRenderingParams3,
) -> *mut renderingparams {
    return ((iface as usize).wrapping_sub(
        core::mem::offset_of!(renderingparams, IDWriteRenderingParams3_iface),
    )) as *mut renderingparams;
}

unsafe extern "system" fn renderingparams_QueryInterface(iface: *mut IDWriteRenderingParams3, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteRenderingParams3)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteRenderingParams2)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteRenderingParams1)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteRenderingParams)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDWriteRenderingParams3_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}

unsafe extern "system" fn renderingparams_AddRef(iface: *mut IDWriteRenderingParams3) -> ULONG {
    let params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*params).refcount) as *mut i32) as ULONG;

    return refcount;
}

unsafe extern "system" fn renderingparams_Release(iface: *mut IDWriteRenderingParams3) -> ULONG {
    let params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*params).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);

    if refcount == 0 {
        free(params as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn renderingparams_GetGamma(iface: *mut IDWriteRenderingParams3) -> f32 {
    let params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);

    return (*params).gamma;
}

unsafe extern "system" fn renderingparams_GetEnhancedContrast(
    mut iface: *mut IDWriteRenderingParams3,
) -> f32 {
    let mut params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*params).contrast;
}
unsafe extern "system" fn renderingparams_GetClearTypeLevel(
    iface: *mut IDWriteRenderingParams3,
) -> f32 {
    let mut params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*params).cleartype_level;
}
unsafe extern "system" fn renderingparams_GetPixelGeometry(iface: *mut IDWriteRenderingParams3) -> DWRITE_PIXEL_GEOMETRY {
    let params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);

    // TRACE("%p.\n", iface); (trace line is blank in the C source; logging only, no behavior)

    return (*params).geometry;
}

unsafe extern "C" fn rendering_mode_from_mode1(mode: DWRITE_RENDERING_MODE1) -> DWRITE_RENDERING_MODE {
    static rendering_modes: [DWRITE_RENDERING_MODE; 8] = [
        DWRITE_RENDERING_MODE_DEFAULT, /* DWRITE_RENDERING_MODE1_DEFAULT */
        DWRITE_RENDERING_MODE_ALIASED, /* DWRITE_RENDERING_MODE1_ALIASED */
        DWRITE_RENDERING_MODE_GDI_CLASSIC, /* DWRITE_RENDERING_MODE1_GDI_CLASSIC */
        DWRITE_RENDERING_MODE_GDI_NATURAL, /* DWRITE_RENDERING_MODE1_GDI_NATURAL */
        DWRITE_RENDERING_MODE_NATURAL, /* DWRITE_RENDERING_MODE1_NATURAL */
        DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, /* DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC */
        DWRITE_RENDERING_MODE_OUTLINE, /* DWRITE_RENDERING_MODE1_OUTLINE */
        DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, /* DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC_DOWNSAMPLED */
    ];

    return rendering_modes[mode as usize];
}

unsafe extern "system" fn renderingparams_GetRenderingMode(iface: *mut IDWriteRenderingParams3) -> DWRITE_RENDERING_MODE {
    let params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);

    return rendering_mode_from_mode1((*params).mode);
}

unsafe extern "system" fn renderingparams1_GetGrayscaleEnhancedContrast(iface: *mut IDWriteRenderingParams3) -> f32 {
    let mut params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);

    return (*params).grayscalecontrast;
}
unsafe extern "system" fn renderingparams2_GetGridFitMode(
    mut iface: *mut IDWriteRenderingParams3,
) -> DWRITE_GRID_FIT_MODE {
    let mut params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);
    WINE_TRACE!("%p.\n", iface);
    return (*params).gridfit;
}

unsafe extern "system" fn renderingparams3_GetRenderingMode1(iface: *mut IDWriteRenderingParams3) -> DWRITE_RENDERING_MODE1 {
    let params: *mut renderingparams = impl_from_IDWriteRenderingParams3(iface);

    return (*params).mode;
}

unsafe extern "C" fn create_renderingparams(
    mut gamma: ::core::ffi::c_float,
    mut contrast: ::core::ffi::c_float,
    mut grayscalecontrast: ::core::ffi::c_float,
    mut cleartype_level: ::core::ffi::c_float,
    mut geometry: DWRITE_PIXEL_GEOMETRY,
    mut mode: DWRITE_RENDERING_MODE1,
    mut gridfit: DWRITE_GRID_FIT_MODE,
    mut params: *mut *mut IDWriteRenderingParams3,
) -> HRESULT {
    let mut object: *mut renderingparams = ::core::ptr::null_mut::<renderingparams>();
    *params = ::core::ptr::null_mut::<IDWriteRenderingParams3>();
    if gamma <= 0.0f32
        || contrast < 0.0f32
        || grayscalecontrast < 0.0f32
        || cleartype_level < 0.0f32
    {
        return E_INVALIDARG;
    }
    if gridfit as UINT32 > DWRITE_GRID_FIT_MODE_ENABLED as UINT32
        || geometry as UINT32 > DWRITE_PIXEL_GEOMETRY_BGR as UINT32
    {
        return E_INVALIDARG;
    }
    object = malloc(::core::mem::size_of::<renderingparams>() as size_t) as *mut renderingparams;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IDWriteRenderingParams3_iface.lpVtbl = &raw const renderingparamsvtbl;
    (*object).refcount = 1;
    (*object).gamma = gamma;
    (*object).contrast = contrast;
    (*object).grayscalecontrast = grayscalecontrast;
    (*object).cleartype_level = cleartype_level;
    (*object).geometry = geometry;
    (*object).mode = mode;
    (*object).gridfit = gridfit;
    *params = &raw mut (*object).IDWriteRenderingParams3_iface;
    return S_OK;
}

unsafe extern "C" fn impl_from_IDWriteLocalizedStrings(
    iface: *mut IDWriteLocalizedStrings,
) -> *mut localizedstrings {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(localizedstrings, IDWriteLocalizedStrings_iface),
    ) as *mut localizedstrings;
}
unsafe extern "system" fn localizedstrings_QueryInterface(
    mut iface: *mut IDWriteLocalizedStrings,
    riid: *const IID,
    mut obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("%p, %s, %p.\n", iface, debugstr_guid(riid as *const _GUID), obj);
    if (IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0)
        || (IsEqualIID!(riid, core::ptr::addr_of!(IID_IDWriteLocalizedStrings)) != 0)
    {
        *obj = iface as *mut ::core::ffi::c_void;
        IDWriteLocalizedStrings_AddRef(iface);
        return S_OK;
    }
    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn localizedstrings_AddRef(iface: *mut IDWriteLocalizedStrings) -> ULONG {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*strings).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %ld.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn localizedstrings_Release(iface: *mut IDWriteLocalizedStrings) -> ULONG {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*strings).refcount) as *mut LONG) as ULONG;
    let mut i: usize;

    if refcount == 0 {
        i = 0;
        while i < (*strings).count {
            free((*(*strings).data.add(i)).locale as *mut core::ffi::c_void);
            free((*(*strings).data.add(i)).string as *mut core::ffi::c_void);
            i = i.wrapping_add(1);
        }

        free((*strings).data as *mut core::ffi::c_void);
        free(strings as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn localizedstrings_GetCount(
    iface: *mut IDWriteLocalizedStrings,
) -> UINT32 {
    // TRACE("%p.\n", iface);
    get_localizedstrings_count(iface)
}

unsafe extern "system" fn localizedstrings_FindLocaleName(
    iface: *mut IDWriteLocalizedStrings,
    locale_name: *const WCHAR,
    index: *mut UINT32,
    exists: *mut BOOL,
) -> HRESULT {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    let mut i: size_t;

    *exists = (FALSE as i32);
    *index = !0;

    i = 0;
    while i < (*strings).count {
        if wcsicmp((*(*strings).data.add(i)).locale, locale_name) == 0 {
            *exists = (TRUE as i32);
            *index = i as UINT32;
            break;
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn localizedstrings_GetLocaleNameLength(iface: *mut IDWriteLocalizedStrings, index: UINT32, length: *mut UINT32) -> HRESULT {
    let mut strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);

    TRACE!("%p, %u, %p.\n", iface, index, length);

    if index as usize >= (*strings).count {
        *length = (-(1 as i32)) as UINT32;
        return E_FAIL;
    }

    *length = wcslen((*(*strings).data.add(index as usize)).locale) as UINT32;
    return S_OK;
}

unsafe extern "system" fn localizedstrings_GetLocaleName(iface: *mut IDWriteLocalizedStrings, index: UINT32, buffer: *mut WCHAR, size: UINT32) -> HRESULT {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);

    if index as usize >= (*strings).count {
        if !buffer.is_null() {
            *buffer = 0;
        }
        return E_FAIL;
    }

    if (size as usize) < wcslen((*(*strings).data.offset(index as isize)).locale) + 1 {
        if !buffer.is_null() {
            *buffer = 0;
        }
        return E_NOT_SUFFICIENT_BUFFER;
    }

    wcscpy(buffer, (*(*strings).data.offset(index as isize)).locale);
    return S_OK;
}
unsafe extern "system" fn localizedstrings_GetStringLength(mut iface: *mut IDWriteLocalizedStrings, mut index: UINT32, mut length: *mut UINT32) -> HRESULT {
    let mut strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    WINE_TRACE!("%p, %u, %p.\n", iface, index, length);
    if index as size_t >= (*strings).count {
        *length = !0;
        return E_FAIL;
    }
    *length = wcslen((*(*strings).data.offset(index as isize)).string) as UINT32;
    return S_OK;
}

unsafe extern "system" fn localizedstrings_GetString(iface: *mut IDWriteLocalizedStrings, index: UINT32, buffer: *mut WCHAR, size: UINT32) -> HRESULT {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    TRACE!("%p, %u, %p, %u.\n", iface, index, buffer, size);
    if index as usize >= (*strings).count {
        if !buffer.is_null() {
            *buffer = 0;
        }
        return E_FAIL;
    }
    if (size as usize) < wcslen((*(*strings).data.offset(index as isize)).string).wrapping_add(1) {
        if !buffer.is_null() {
            *buffer = 0;
        }
        return E_NOT_SUFFICIENT_BUFFER;
    }
    wcscpy(buffer, (*(*strings).data.offset(index as isize)).string);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn create_localizedstrings(strings: *mut *mut IDWriteLocalizedStrings) -> HRESULT {
    let mut object: *mut localizedstrings = core::ptr::null_mut();

    *strings = core::ptr::null_mut();

    object = calloc(
        1 as size_t,
        core::mem::size_of::<localizedstrings>() as size_t,
    ) as *mut localizedstrings;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDWriteLocalizedStrings_iface.lpVtbl = core::ptr::addr_of!(localizedstringsvtbl);
    (*object).refcount = 1 as LONG;

    *strings = core::ptr::addr_of_mut!((*object).IDWriteLocalizedStrings_iface);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn add_localizedstring(mut iface: *mut IDWriteLocalizedStrings, mut locale: *const WCHAR, mut string: *const WCHAR) -> HRESULT {
    let mut strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    let mut i: size_t = 0;
    let mut count: size_t = (*strings).count;

    /* Make sure there's no duplicates, unless it's empty. This is used by dlng/slng entries of 'meta' table. */
    if *locale != 0 {
        i = 0;
        while i < count {
            if wcsicmp((*(*strings).data.add(i)).locale, locale) == 0 {
                return S_OK;
            }
            i += 1;
        }
    }

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*strings).data) as *mut *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*strings).size),
        (*strings).count.wrapping_add(1),
        core::mem::size_of::<localizedpair>() as size_t,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    (*(*strings).data.add(count)).locale = wcsdup(locale as *const WCHAR) as *mut WCHAR;
    (*(*strings).data.add(count)).string = wcsdup(string as *const WCHAR) as *mut WCHAR;
    if (*(*strings).data.add(count)).locale.is_null() || (*(*strings).data.add(count)).string.is_null() {
        free((*(*strings).data.add(count)).locale as *mut core::ffi::c_void);
        free((*(*strings).data.add(count)).string as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    wcslwr((*(*strings).data.add(count)).locale);

    (*strings).count = (*strings).count.wrapping_add(1);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn clone_localizedstrings(iface: *mut IDWriteLocalizedStrings, ret: *mut *mut IDWriteLocalizedStrings) -> HRESULT {
    let mut strings: *mut localizedstrings;
    let mut strings_clone: *mut localizedstrings;
    let mut i: size_t;

    *ret = core::ptr::null_mut();

    if iface.is_null() {
        return S_FALSE;
    }

    strings = impl_from_IDWriteLocalizedStrings(iface);
    strings_clone = calloc(1, core::mem::size_of::<localizedstrings>() as size_t) as *mut localizedstrings;
    if strings_clone.is_null() {
        return E_OUTOFMEMORY;
    }

    if dwrite_array_reserve(
        core::ptr::addr_of_mut!((*strings_clone).data) as *mut *mut ::core::ffi::c_void,
        core::ptr::addr_of_mut!((*strings_clone).size),
        (*strings).count,
        core::mem::size_of::<localizedpair>() as size_t,
    ) == 0
    {
        free(strings_clone as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*strings_clone).IDWriteLocalizedStrings_iface.lpVtbl = core::ptr::addr_of!(localizedstringsvtbl) as *mut _;
    (*strings_clone).refcount = 1;
    (*strings_clone).count = (*strings).count;

    i = 0;
    while i < (*strings_clone).count {
        (*(*strings_clone).data.add(i)).locale = wcsdup((*(*strings).data.add(i)).locale) as *mut WCHAR;
        (*(*strings_clone).data.add(i)).string = wcsdup((*(*strings).data.add(i)).string) as *mut WCHAR;
        i = i.wrapping_add(1);
    }

    *ret = core::ptr::addr_of_mut!((*strings_clone).IDWriteLocalizedStrings_iface);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn set_en_localizedstring(iface: *mut IDWriteLocalizedStrings, string: *const WCHAR) {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    let mut i: UINT32 = 0;

    while (i as size_t) < (*strings).count {
        if wcsicmp((*(*strings).data.offset(i as isize)).locale, RUSTCONV_WSTR_6FD0330EB8EC.as_ptr()) == 0 {
            free((*(*strings).data.offset(i as isize)).string as *mut core::ffi::c_void);
            (*(*strings).data.offset(i as isize)).string = wcsdup(string) as *mut WCHAR;
            break;
        }
        i += 1;
    }
}

unsafe extern "C" fn localizedstrings_sorting_compare(left: *const core::ffi::c_void, right: *const core::ffi::c_void) -> core::ffi::c_int {
    let mut _l: *const localizedpair = left as *const localizedpair;
    let mut _r: *const localizedpair = right as *const localizedpair;

    return wcscmp((*_l).locale, (*_r).locale);
}
#[no_mangle]
pub unsafe extern "C" fn sort_localizedstrings(iface: *mut IDWriteLocalizedStrings) {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);

    qsort(
        (*strings).data as *mut ::core::ffi::c_void,
        (*strings).count,
        ::core::mem::size_of::<localizedpair>(),
        Some(
            localizedstrings_sorting_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
}
#[no_mangle]
pub unsafe extern "C" fn get_localizedstrings_count(iface: *mut IDWriteLocalizedStrings) -> ::core::ffi::c_uint {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    return (*strings).count as core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn localizedstrings_contains(iface: *mut IDWriteLocalizedStrings, str: *const WCHAR) -> BOOL {
    let strings: *mut localizedstrings = impl_from_IDWriteLocalizedStrings(iface);
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*strings).count {
        if wcsicmp((*(*strings).data.offset(i as isize)).string, str) == 0 {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }
    return (FALSE) as BOOL;
}

unsafe extern "C" fn impl_from_IDWriteFactory7(iface: *mut IDWriteFactory7) -> *mut dwritefactory {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dwritefactory, IDWriteFactory7_iface))
        as *mut dwritefactory;
}

unsafe extern "C" fn release_fontface_cache(fontfaces: *mut list) {
    let mut fontface: *mut fontfacecached = core::ptr::null_mut();
    let mut fontface2: *mut fontfacecached = core::ptr::null_mut();
    fontface = ((*fontfaces).next as *mut u8)
        .sub(core::mem::offset_of!(fontfacecached, entry)) as *mut fontfacecached;
    fontface2 = ((*fontface).entry.next as *mut u8)
        .sub(core::mem::offset_of!(fontfacecached, entry)) as *mut fontfacecached;
    while core::ptr::addr_of_mut!((*fontface).entry) != fontfaces {
        list_remove(core::ptr::addr_of_mut!((*fontface).entry));
        fontface_detach_from_cache((*fontface).fontface);
        free(fontface as *mut core::ffi::c_void);
        fontface = fontface2;
        fontface2 = ((*fontface).entry.next as *mut u8)
            .sub(core::mem::offset_of!(fontfacecached, entry)) as *mut fontfacecached;
    }
}

unsafe extern "C" fn release_fileloader(fileloader: *mut fileloader) {
    list_remove(core::ptr::addr_of_mut!((*fileloader).entry));
    release_fontface_cache(core::ptr::addr_of_mut!((*fileloader).fontfaces));
    IDWriteFontFileLoader_Release((*fileloader).loader);
    free(fileloader as *mut core::ffi::c_void);
}

unsafe extern "C" fn factory_cleanup_fontset(mut factory: *mut dwritefactory) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*factory).system_set.count {
        release_fontset_entry(*(*factory).system_set.entries.offset(i as isize));
        i = i.wrapping_add(1);
    }
    memset(
        core::ptr::addr_of_mut!((*factory).system_set) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of_val(&(*factory).system_set) as usize,
    );
}

unsafe extern "C" fn release_dwritefactory(mut factory: *mut dwritefactory) {
    let mut fileloader: *mut fileloader = ::core::ptr::null_mut::<fileloader>();
    let mut fileloader2: *mut fileloader = ::core::ptr::null_mut::<fileloader>();
    let mut loader: *mut collectionloader = ::core::ptr::null_mut::<collectionloader>();
    let mut loader2: *mut collectionloader = ::core::ptr::null_mut::<collectionloader>();
    let mut i: ::core::ffi::c_uint = 0;
    EnterCriticalSection(&raw mut (*factory).cs);
    release_fontface_cache(&raw mut (*factory).localfontfaces);
    LeaveCriticalSection(&raw mut (*factory).cs);
    loader = ((*factory).collection_loaders.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(collectionloader, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut collectionloader;
    loader2 = ((*loader).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(collectionloader, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut collectionloader;
    while &raw mut (*loader).entry != &raw mut (*factory).collection_loaders {
        list_remove(&raw mut (*loader).entry);
        IDWriteFontCollectionLoader_Release((*loader).loader);
        free(loader as *mut ::core::ffi::c_void);
        loader = loader2;
        loader2 = ((*loader).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(collectionloader, entry)
                as ::core::ffi::c_ulonglong as isize),
        ) as *mut collectionloader;
    }
    fileloader = ((*factory).file_loaders.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(fileloader, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut fileloader;
    fileloader2 = ((*fileloader).entry.next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(fileloader, entry) as ::core::ffi::c_ulonglong
            as isize),
    ) as *mut fileloader;
    while &raw mut (*fileloader).entry != &raw mut (*factory).file_loaders {
        release_fileloader(fileloader);
        fileloader = fileloader2;
        fileloader2 = ((*fileloader).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(fileloader, entry) as ::core::ffi::c_ulonglong
                as isize),
        ) as *mut fileloader;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < (::core::mem::size_of::<[*mut IDWriteFontCollection; 2]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut IDWriteFontCollection>() as usize)
    {
        if !(*factory).system_collections[i as usize].is_null() {
            IDWriteFontCollection_Release((*factory).system_collections[i as usize]);
        }
        i = i.wrapping_add(1);
    }
    factory_cleanup_fontset(factory);
    if !(*factory).eudc_collection.is_null() {
        IDWriteFontCollection1_Release((*factory).eudc_collection);
    }
    if !(*factory).fallback.is_null() {
        release_system_fontfallback((*factory).fallback);
    }
    (*(*factory).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        0 as DWORD_PTR;
    DeleteCriticalSection(&raw mut (*factory).cs);
    free(factory as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn release_shared_factory(mut iface: *mut IDWriteFactory7) {
    let mut factory: *mut dwritefactory = core::ptr::null_mut::<dwritefactory>();
    if iface.is_null() {
        return;
    }
    factory = impl_from_IDWriteFactory7(iface);
    release_dwritefactory(factory);
}

unsafe extern "C" fn factory_get_file_loader(
    factory: *mut dwritefactory,
    loader: *mut IDWriteFontFileLoader,
) -> *mut fileloader {
    let mut entry: *mut fileloader = core::ptr::null_mut();
    let mut found: *mut fileloader = core::ptr::null_mut();
    entry = ((*factory).file_loaders.next as *mut u8)
        .sub(core::mem::offset_of!(fileloader, entry)) as *mut fileloader;
    while core::ptr::addr_of_mut!((*entry).entry) != core::ptr::addr_of_mut!((*factory).file_loaders) {
        if (*entry).loader == loader {
            found = entry;
            break;
        } else {
            entry = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(fileloader, entry)) as *mut fileloader;
        }
    }
    return found;
}

unsafe extern "C" fn factory_get_collection_loader(
    factory: *mut dwritefactory,
    loader: *mut IDWriteFontCollectionLoader,
) -> *mut collectionloader {
    let mut entry: *mut collectionloader = core::ptr::null_mut();
    let mut found: *mut collectionloader = core::ptr::null_mut();
    entry = ((*factory).collection_loaders.next as *mut u8)
        .sub(core::mem::offset_of!(collectionloader, entry)) as *mut collectionloader;
    while core::ptr::addr_of_mut!((*entry).entry)
        != core::ptr::addr_of_mut!((*factory).collection_loaders)
    {
        if (*entry).loader == loader {
            found = entry;
            break;
        } else {
            entry = ((*entry).entry.next as *mut u8)
                .sub(core::mem::offset_of!(collectionloader, entry)) as *mut collectionloader;
        }
    }
    return found;
}

unsafe extern "C" fn factory_get_system_collection(
    mut factory: *mut dwritefactory,
    mut family_model: DWRITE_FONT_FAMILY_MODEL,
    riid: *const IID,
    mut out: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut collection: *mut IDWriteFontCollection = core::ptr::null_mut::<IDWriteFontCollection>();
    let mut hr: HRESULT = 0;

    *out = core::ptr::null_mut();

    if family_model != DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC &&
            family_model != DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE
    {
        return E_INVALIDARG;
    }

    if !(*factory).system_collections[family_model as usize].is_null() {
        return IDWriteFontCollection_QueryInterface(
            (*factory).system_collections[family_model as usize],
            riid,
            out,
        );
    }

    hr = get_system_fontcollection(
        core::ptr::addr_of_mut!((*factory).IDWriteFactory7_iface),
        family_model,
        core::ptr::addr_of_mut!(collection),
    );
    if hr < 0 {
        WARN!("Failed to create system font collection, hr %#lx.\n", hr);
        return hr;
    }

    if !InterlockedCompareExchangePointer(
        (core::ptr::addr_of_mut!((*factory).system_collections) as *mut *mut IDWriteFontCollection)
            .offset(family_model as isize) as *mut *mut ::core::ffi::c_void,
        collection as *mut ::core::ffi::c_void,
        core::ptr::null_mut(),
    )
    .is_null()
    {
        IDWriteFontCollection_Release(collection);
    }

    hr = IDWriteFontCollection_QueryInterface(
        (*factory).system_collections[family_model as usize],
        riid,
        out,
    );
    IDWriteFontCollection_Release((*factory).system_collections[family_model as usize]);
    return hr;
}
unsafe extern "system" fn dwritefactory_QueryInterface(
    mut iface: *mut IDWriteFactory7,
    riid: *const IID,
    mut obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    WINE_TRACE!("%p, %s, %p.\n", iface, debugstr_guid(riid as *const _GUID), obj);
    if (IsEqualIID!(riid, &raw const IID_IDWriteFactory7) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory6) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory5) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory4) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory3) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory2) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory1) != 0)
        || (IsEqualIID!(riid, &raw const IID_IDWriteFactory) != 0)
        || (IsEqualIID!(riid, &raw const IID_IUnknown) != 0)
    {
        *obj = iface as *mut ::core::ffi::c_void;
        IDWriteFactory7_AddRef(iface);
        return S_OK;
    }
    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritefactory_AddRef(iface: *mut IDWriteFactory7) -> ULONG {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*factory).refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn dwritefactory_Release(mut iface: *mut IDWriteFactory7) -> ULONG {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*factory).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);
    if refcount == 0 {
        release_dwritefactory(factory);
    }
    return refcount;
}

unsafe extern "system" fn dwritefactory_GetSystemFontCollection(
    iface: *mut IDWriteFactory7,
    collection: *mut *mut IDWriteFontCollection,
    check_for_updates: BOOL,
) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    TRACE!("%p, %p, %d.\n", iface, collection, check_for_updates);

    if check_for_updates != 0 {
        FIXME!("checking for system font updates not implemented\n");
    }

    return factory_get_system_collection(
        factory,
        DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE,
        core::ptr::addr_of!(IID_IDWriteFontCollection),
        collection as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn dwritefactory_CreateCustomFontCollection(
    iface: *mut IDWriteFactory7,
    loader: *mut IDWriteFontCollectionLoader,
    key: *const core::ffi::c_void,
    key_size: UINT32,
    collection: *mut *mut IDWriteFontCollection,
) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut enumerator: *mut IDWriteFontFileEnumerator = core::ptr::null_mut();
    let mut found: *mut collectionloader = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "%p, %p, %p, %u, %p.\n",
        iface,
        loader,
        key,
        key_size,
        collection
    );

    *collection = core::ptr::null_mut();

    if loader.is_null() {
        return E_INVALIDARG;
    }

    found = factory_get_collection_loader(factory, loader);
    if found.is_null() {
        return E_INVALIDARG;
    }

    hr = IDWriteFontCollectionLoader_CreateEnumeratorFromKey(
        (*found).loader,
        iface as *mut IDWriteFactory,
        key,
        key_size,
        core::ptr::addr_of_mut!(enumerator),
    );
    if hr < 0 {
        return hr;
    }

    hr = create_font_collection(
        iface,
        enumerator,
        collection as *mut *mut IDWriteFontCollection3,
    );
    IDWriteFontFileEnumerator_Release(enumerator);
    return hr;
}

unsafe extern "system" fn dwritefactory_RegisterFontCollectionLoader(
    iface: *mut IDWriteFactory7,
    loader: *mut IDWriteFontCollectionLoader,
) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut entry: *mut collectionloader;

    TRACE!("%p, %p.\n", iface, loader);

    if loader.is_null() {
        return E_INVALIDARG;
    }

    if !factory_get_collection_loader(factory, loader).is_null() {
        return DWRITE_E_ALREADYREGISTERED;
    }

    entry = malloc(core::mem::size_of::<collectionloader>() as size_t) as *mut collectionloader;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }

    (*entry).loader = loader;
    IDWriteFontCollectionLoader_AddRef(loader);
    list_add_tail(
        core::ptr::addr_of_mut!((*factory).collection_loaders),
        core::ptr::addr_of_mut!((*entry).entry),
    );

    return S_OK;
}

unsafe extern "system" fn dwritefactory_UnregisterFontCollectionLoader(
    iface: *mut IDWriteFactory7,
    loader: *mut IDWriteFontCollectionLoader,
) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut found: *mut collectionloader;

    WINE_TRACE!("%p, %p.\n", iface, loader);

    if loader.is_null() {
        return E_INVALIDARG;
    }

    found = factory_get_collection_loader(factory, loader);
    if found.is_null() {
        return E_INVALIDARG;
    }

    IDWriteFontCollectionLoader_Release((*found).loader);
    list_remove(core::ptr::addr_of_mut!((*found).entry));
    free(found as *mut ::core::ffi::c_void);

    return S_OK;
}

unsafe extern "system" fn dwritefactory_CreateFontFileReference(
    iface: *mut IDWriteFactory7,
    path: *const WCHAR,
    writetime: *const FILETIME,
    font_file: *mut *mut IDWriteFontFile,
) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut key_size: UINT32 = 0;
    let mut hr: HRESULT = 0;
    let mut key: *mut core::ffi::c_void = core::ptr::null_mut();

    TRACE!(
        "%p, %s, %p, %p.\n",
        iface,
        debugstr_w(path),
        writetime,
        font_file
    );

    *font_file = core::ptr::null_mut();

    /* Get a reference key in local file loader format. */
    hr = get_local_refkey(
        path,
        writetime,
        core::ptr::addr_of_mut!(key),
        core::ptr::addr_of_mut!(key_size),
    );
    if hr < 0 {
        return hr;
    }

    hr = create_font_file((*factory).localfontfileloader, key, key_size, font_file);
    free(key);

    return hr;
}

unsafe extern "system" fn dwritefactory_CreateCustomFontFileReference(
    iface: *mut IDWriteFactory7,
    reference_key: *const core::ffi::c_void,
    key_size: UINT32,
    loader: *mut IDWriteFontFileLoader,
    font_file: *mut *mut IDWriteFontFile,
) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    *font_file = core::ptr::null_mut();

    if loader.is_null() || !(!factory_get_file_loader(factory, loader).is_null() || (*factory).localfontfileloader == loader) {
        return E_INVALIDARG;
    }

    return create_font_file(loader, reference_key, key_size, font_file);
}
#[no_mangle]
pub unsafe extern "C" fn factory_lock(iface: *mut IDWriteFactory7) {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    EnterCriticalSection(core::ptr::addr_of_mut!((*factory).cs));
}
#[no_mangle]
pub unsafe extern "C" fn factory_unlock(iface: *mut IDWriteFactory7) {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*factory).cs));
}
#[no_mangle]
pub unsafe extern "C" fn factory_get_cached_fontface(
    iface: *mut IDWriteFactory7,
    font_files: *const *mut IDWriteFontFile,
    index: UINT32,
    simulations: DWRITE_FONT_SIMULATIONS,
    cached_list: *mut *mut list,
    riid: *const IID,
    obj: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut cached: *mut fontfacecached = core::ptr::null_mut();
    let mut loader: *mut IDWriteFontFileLoader = core::ptr::null_mut();
    let mut fontfaces: *mut list = core::ptr::null_mut();
    let mut key_size: UINT32 = 0;
    let mut key: *const ::core::ffi::c_void = core::ptr::null();
    let mut hr: HRESULT;

    *obj = core::ptr::null_mut();
    *cached_list = core::ptr::null_mut();

    hr = IDWriteFontFile_GetReferenceKey(*font_files, &raw mut key, &raw mut key_size);
    if hr < 0 {
        return hr;
    }

    hr = IDWriteFontFile_GetLoader(*font_files, &raw mut loader);
    if hr < 0 {
        return hr;
    }

    if loader == (*factory).localfontfileloader {
        fontfaces = &raw mut (*factory).localfontfaces;
        IDWriteFontFileLoader_Release(loader);
    } else {
        let fileloader: *mut fileloader = factory_get_file_loader(factory, loader);
        IDWriteFontFileLoader_Release(loader);
        if fileloader.is_null() {
            return E_INVALIDARG;
        }
        fontfaces = &raw mut (*fileloader).fontfaces;
    }

    *cached_list = fontfaces;

    EnterCriticalSection(&raw mut (*factory).cs);

    /* search through cache list */
    cached = ((*fontfaces).next as *mut ::core::ffi::c_char).offset(
        -(core::mem::offset_of!(fontfacecached, entry) as isize),
    ) as *mut fontfacecached;
    'search: while &raw mut (*cached).entry != fontfaces {
        'body: {
            let mut cached_key_size: UINT32 = 0;
            let mut count: UINT32 = 1;
            let mut cached_face_index: UINT32;
            let mut cached_simulations: DWRITE_FONT_SIMULATIONS;
            let mut cached_key: *const ::core::ffi::c_void = core::ptr::null();
            let mut file: *mut IDWriteFontFile = core::ptr::null_mut();

            cached_face_index = IDWriteFontFace5_GetIndex((*cached).fontface);
            cached_simulations = IDWriteFontFace5_GetSimulations((*cached).fontface);

            /* skip earlier */
            if cached_face_index != index
                || cached_simulations as ::core::ffi::c_uint != simulations as ::core::ffi::c_uint
            {
                break 'body;
            }

            hr = IDWriteFontFace5_GetFiles((*cached).fontface, &raw mut count, &raw mut file);
            if hr < 0 {
                break 'search;
            }

            hr = IDWriteFontFile_GetReferenceKey(file, &raw mut cached_key, &raw mut cached_key_size);
            IDWriteFontFile_Release(file);
            if hr < 0 {
                break 'search;
            }

            if cached_key_size == key_size
                && memcmp(cached_key, key, key_size as usize) == 0
            {
                hr = IDWriteFontFace5_QueryInterface((*cached).fontface, riid, obj);
                if hr < 0 {
                    WARN!(
                        "Failed to get %s from fontface, hr %#lx.\n",
                        debugstr_guid(riid),
                        hr
                    );
                }
                TRACE!("returning cached fontface %p\n", (*cached).fontface);
                break 'search;
            }
        }
        cached = ((*cached).entry.next as *mut ::core::ffi::c_char).offset(
            -(core::mem::offset_of!(fontfacecached, entry) as isize),
        ) as *mut fontfacecached;
    }

    LeaveCriticalSection(&raw mut (*factory).cs);

    return if !(*obj).is_null() {
        S_OK
    } else {
        S_FALSE
    };
}
#[no_mangle]
pub unsafe extern "C" fn factory_cache_fontface(iface: *mut IDWriteFactory7, fontfaces: *mut list, fontface: *mut IDWriteFontFace5) -> *mut fontfacecached {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut cached: *mut fontfacecached;

    /* new cache entry */
    cached = malloc(core::mem::size_of::<fontfacecached>()) as *mut fontfacecached;
    if cached.is_null() {
        return core::ptr::null_mut();
    }

    (*cached).fontface = fontface;
    EnterCriticalSection(core::ptr::addr_of_mut!((*factory).cs));
    list_add_tail(fontfaces, core::ptr::addr_of_mut!((*cached).entry));
    LeaveCriticalSection(core::ptr::addr_of_mut!((*factory).cs));

    return cached;
}

unsafe extern "system" fn dwritefactory_CreateFontFace(
    iface: *mut IDWriteFactory7,
    req_facetype: DWRITE_FONT_FACE_TYPE,
    files_number: UINT32,
    font_files: *const *mut IDWriteFontFile,
    index: UINT32,
    simulations: DWRITE_FONT_SIMULATIONS,
    fontface: *mut *mut IDWriteFontFace,
) -> HRESULT {
    let mut file_type: DWRITE_FONT_FILE_TYPE = DWRITE_FONT_FILE_TYPE_UNKNOWN;
    let mut face_type: DWRITE_FONT_FACE_TYPE = DWRITE_FONT_FACE_TYPE_CFF;
    let mut stream: *mut IDWriteFontFileStream = core::ptr::null_mut();
    let mut desc: fontface_desc = fontface_desc {
        factory: core::ptr::null_mut(),
        face_type: DWRITE_FONT_FACE_TYPE_CFF,
        file: core::ptr::null_mut(),
        stream: core::ptr::null_mut(),
        index: 0,
        simulations: DWRITE_FONT_SIMULATIONS_NONE,
        font_data: core::ptr::null_mut(),
    };
    let mut fontfaces: *mut list = core::ptr::null_mut();
    let mut is_supported: BOOL = 0;
    let mut face_count: UINT32 = 0;
    let mut hr: HRESULT = 0;

    WINE_TRACE!("%p, %d, %u, %p, %u, %#x, %p.\n", iface, req_facetype as ::core::ffi::c_uint, files_number, font_files, index, simulations as ::core::ffi::c_uint, fontface);

    *fontface = core::ptr::null_mut();

    if is_face_type_supported(req_facetype) == 0 {
        return E_INVALIDARG;
    }

    if req_facetype != DWRITE_FONT_FACE_TYPE_OPENTYPE_COLLECTION && index != 0 {
        return E_INVALIDARG;
    }

    if is_simulation_valid(simulations) == 0 {
        return E_INVALIDARG;
    }

    hr = get_filestream_from_file(*font_files, core::ptr::addr_of_mut!(stream));
    if hr < 0 {
        return hr;
    }

    /* check actual file/face type */
    is_supported = (FALSE) as BOOL;
    face_type = DWRITE_FONT_FACE_TYPE_UNKNOWN;
    hr = opentype_analyze_font(
        stream,
        core::ptr::addr_of_mut!(is_supported),
        core::ptr::addr_of_mut!(file_type),
        core::ptr::addr_of_mut!(face_type),
        core::ptr::addr_of_mut!(face_count),
    );

    'failed: {
        if hr < 0 {
            break 'failed;
        }

        if is_supported == 0 {
            hr = E_FAIL;
            break 'failed;
        }

        if face_type != req_facetype {
            hr = DWRITE_E_FILEFORMAT;
            break 'failed;
        }

        hr = factory_get_cached_fontface(
            iface,
            font_files,
            index,
            simulations,
            core::ptr::addr_of_mut!(fontfaces),
            core::ptr::addr_of!(IID_IDWriteFontFace),
            fontface as *mut *mut ::core::ffi::c_void,
        );
        if hr != S_FALSE {
            break 'failed;
        }

        desc.factory = iface;
        desc.face_type = req_facetype;
        desc.file = *font_files;
        desc.stream = stream;
        desc.index = index;
        desc.simulations = simulations;
        desc.font_data = core::ptr::null_mut();
        hr = create_fontface(
            core::ptr::addr_of_mut!(desc),
            fontfaces,
            fontface as *mut *mut IDWriteFontFace5,
        );
    }

    IDWriteFontFileStream_Release(stream);
    return hr;
}

unsafe extern "system" fn dwritefactory_CreateRenderingParams(iface: *mut IDWriteFactory7, params: *mut *mut IDWriteRenderingParams) -> HRESULT {
    let mut monitor: HMONITOR;
    let mut pt: POINT = core::mem::zeroed();

    pt.y = 0;
    pt.x = pt.y;
    monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY);
    return IDWriteFactory7_CreateMonitorRenderingParams(iface, monitor, params);
}

unsafe extern "system" fn dwritefactory_CreateMonitorRenderingParams(iface: *mut IDWriteFactory7, monitor: HMONITOR, params: *mut *mut IDWriteRenderingParams) -> HRESULT {
    let mut params3: *mut IDWriteRenderingParams3 = core::ptr::null_mut();
    static mut fixme_once: i32 = 0;
    let mut hr: HRESULT;

    let fresh = fixme_once;
    fixme_once = fixme_once + 1;
    if fresh == 0 {
        FIXME!("(%p): monitor setting ignored\n", monitor);
    }

    /* FIXME: use actual per-monitor gamma factor */
    hr = IDWriteFactory7_CreateCustomRenderingParams(iface, 2.0f32, 0.0f32, 1.0f32, 0.0f32, DWRITE_PIXEL_GEOMETRY_FLAT,
        DWRITE_RENDERING_MODE1_DEFAULT, DWRITE_GRID_FIT_MODE_DEFAULT, core::ptr::addr_of_mut!(params3));
    *params = params3 as *mut IDWriteRenderingParams;
    return hr;
}

unsafe extern "system" fn dwritefactory_CreateCustomRenderingParams(
    iface: *mut IDWriteFactory7,
    gamma: FLOAT,
    enhancedContrast: FLOAT,
    cleartype_level: FLOAT,
    geometry: DWRITE_PIXEL_GEOMETRY,
    mode: DWRITE_RENDERING_MODE,
    params: *mut *mut IDWriteRenderingParams,
) -> HRESULT {
    let mut params3: *mut IDWriteRenderingParams3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "{:p}, {:.8e}, {:.8e}, {:.8e}, {}, {}, {:p}.\n",
        iface,
        gamma as core::ffi::c_double,
        enhancedContrast as core::ffi::c_double,
        cleartype_level as core::ffi::c_double,
        geometry as u32,
        mode as u32,
        params
    );

    if (mode as UINT32) > DWRITE_RENDERING_MODE_OUTLINE {
        *params = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    hr = IDWriteFactory7_CreateCustomRenderingParams(
        iface,
        gamma,
        enhancedContrast,
        1.0f32,
        cleartype_level,
        geometry,
        mode as DWRITE_RENDERING_MODE1,
        DWRITE_GRID_FIT_MODE_DEFAULT,
        &raw mut params3,
    );
    *params = params3 as *mut IDWriteRenderingParams;
    return hr;
}
unsafe extern "system" fn dwritefactory_RegisterFontFileLoader(
    mut iface: *mut IDWriteFactory7,
    mut loader: *mut IDWriteFontFileLoader,
) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut entry: *mut fileloader = ::core::ptr::null_mut::<fileloader>();
    WINE_TRACE!("%p, %p.\n", iface, loader);
    if loader.is_null() {
        return E_INVALIDARG;
    }
    if !factory_get_file_loader(factory, loader).is_null() {
        return DWRITE_E_ALREADYREGISTERED;
    }
    entry = malloc(::core::mem::size_of::<fileloader>() as size_t) as *mut fileloader;
    if entry.is_null() {
        return E_OUTOFMEMORY;
    }
    (*entry).loader = loader;
    list_init(&raw mut (*entry).fontfaces);
    IDWriteFontFileLoader_AddRef(loader);
    list_add_tail(&raw mut (*factory).file_loaders, &raw mut (*entry).entry);
    return S_OK;
}

unsafe extern "system" fn dwritefactory_UnregisterFontFileLoader(iface: *mut IDWriteFactory7, loader: *mut IDWriteFontFileLoader) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut found: *mut fileloader = core::ptr::null_mut();

    TRACE!("%p, %p.\n", iface, loader);

    if loader.is_null() {
        return E_INVALIDARG;
    }

    found = factory_get_file_loader(factory, loader);
    if found.is_null() {
        return E_INVALIDARG;
    }

    release_fileloader(found);
    return S_OK;
}
unsafe extern "system" fn dwritefactory_CreateTextFormat(
    mut iface: *mut IDWriteFactory7,
    mut family_name: *const WCHAR,
    mut collection: *mut IDWriteFontCollection,
    mut weight: DWRITE_FONT_WEIGHT,
    mut style: DWRITE_FONT_STYLE,
    mut stretch: DWRITE_FONT_STRETCH,
    mut size: FLOAT,
    mut locale: *const WCHAR,
    mut format: *mut *mut IDWriteTextFormat,
) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %d, %d, %d, %.8e, %s, %p.\n", iface, debugstr_w(family_name), collection, weight as ::core::ffi::c_uint, style as ::core::ffi::c_uint, stretch as ::core::ffi::c_uint, size as ::core::ffi::c_double, debugstr_w(locale), format);
    *format = ::core::ptr::null_mut::<IDWriteTextFormat>();
    if !collection.is_null() {
        IDWriteFontCollection_AddRef(collection);
    } else {
        hr = factory_get_system_collection(
            factory,
            DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE,
            &raw const IID_IDWriteFontCollection,
            &raw mut collection as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            return hr;
        }
    }
    hr = create_text_format(
        family_name,
        collection,
        weight,
        style,
        stretch,
        size as ::core::ffi::c_float,
        locale,
        &raw const IID_IDWriteTextFormat,
        format as *mut *mut ::core::ffi::c_void,
    );
    IDWriteFontCollection_Release(collection);
    return hr;
}

unsafe extern "system" fn dwritefactory_CreateTypography(iface: *mut IDWriteFactory7, typography: *mut *mut IDWriteTypography) -> HRESULT {
    let _ = iface;
    return create_typography(typography);
}

unsafe extern "system" fn dwritefactory_GetGdiInterop(iface: *mut IDWriteFactory7, gdi_interop: *mut *mut IDWriteGdiInterop) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut hr: HRESULT = S_OK;

    if !(*factory).gdiinterop.is_null() {
        IDWriteGdiInterop1_AddRef((*factory).gdiinterop);
    } else {
        hr = create_gdiinterop(iface, core::ptr::addr_of_mut!((*factory).gdiinterop));
    }

    *gdi_interop = (*factory).gdiinterop as *mut IDWriteGdiInterop;

    return hr;
}

unsafe extern "system" fn dwritefactory_CreateTextLayout(
    iface: *mut IDWriteFactory7,
    string: *const WCHAR,
    length: UINT32,
    format: *mut IDWriteTextFormat,
    max_width: FLOAT,
    max_height: FLOAT,
    layout: *mut *mut IDWriteTextLayout,
) -> HRESULT {
    let mut desc: textlayout_desc = textlayout_desc {
        factory: core::ptr::null_mut::<IDWriteFactory7>(),
        string: core::ptr::null::<WCHAR>(),
        length: 0,
        format: core::ptr::null_mut::<IDWriteTextFormat>(),
        max_width: 0.,
        max_height: 0.,
        is_gdi_compatible: 0,
        ppdip: 0.,
        transform: core::ptr::null::<DWRITE_MATRIX>(),
        use_gdi_natural: 0,
    };
    WINE_TRACE!("%p, %s:%u, %p, %.8e, %.8e, %p.\n", iface, debugstr_wn(string, length as core::ffi::c_int), length, format, max_width as core::ffi::c_double, max_height as core::ffi::c_double, layout);
    desc.factory = iface;
    desc.string = string;
    desc.length = length;
    desc.format = format;
    desc.max_width = max_width;
    desc.max_height = max_height;
    desc.is_gdi_compatible = (FALSE as i32);
    desc.ppdip = 1.0f32 as FLOAT;
    desc.transform = core::ptr::null::<DWRITE_MATRIX>();
    desc.use_gdi_natural = (FALSE as i32);
    return create_textlayout(core::ptr::addr_of_mut!(desc), layout);
}
unsafe extern "system" fn dwritefactory_CreateGdiCompatibleTextLayout(
    mut iface: *mut IDWriteFactory7,
    mut string: *const WCHAR,
    mut length: UINT32,
    mut format: *mut IDWriteTextFormat,
    mut max_width: FLOAT,
    mut max_height: FLOAT,
    mut pixels_per_dip: FLOAT,
    mut transform: *const DWRITE_MATRIX,
    mut use_gdi_natural: BOOL,
    mut layout: *mut *mut IDWriteTextLayout,
) -> HRESULT {
    let mut desc: textlayout_desc = textlayout_desc {
        factory: ::core::ptr::null_mut::<IDWriteFactory7>(),
        string: ::core::ptr::null::<WCHAR>(),
        length: 0,
        format: ::core::ptr::null_mut::<IDWriteTextFormat>(),
        max_width: 0.,
        max_height: 0.,
        is_gdi_compatible: 0,
        ppdip: 0.,
        transform: ::core::ptr::null::<DWRITE_MATRIX>(),
        use_gdi_natural: 0,
    };
    WINE_TRACE!("%p, %s:%u, %p, %.8e, %.8e, %.8e, %p, %d, %p.\n", iface, debugstr_wn(string, length as ::core::ffi::c_int), length, format, max_width as ::core::ffi::c_double, max_height as ::core::ffi::c_double, pixels_per_dip as ::core::ffi::c_double, transform, use_gdi_natural, layout);
    desc.factory = iface;
    desc.string = string;
    desc.length = length;
    desc.format = format;
    desc.max_width = max_width;
    desc.max_height = max_height;
    desc.is_gdi_compatible = (TRUE as i32);
    desc.ppdip = pixels_per_dip;
    desc.transform = transform;
    desc.use_gdi_natural = use_gdi_natural;
    return create_textlayout(core::ptr::addr_of_mut!(desc), layout);
}
unsafe extern "system" fn dwritefactory_CreateEllipsisTrimmingSign(
    iface: *mut IDWriteFactory7,
    format: *mut IDWriteTextFormat,
    trimming_sign: *mut *mut IDWriteInlineObject,
) -> HRESULT {
    // TRACE("%p, %p, %p.\n", iface, format, trimming_sign);
    create_trimmingsign(iface, format, trimming_sign)
}

unsafe extern "system" fn dwritefactory_CreateTextAnalyzer(iface: *mut IDWriteFactory7, analyzer: *mut *mut IDWriteTextAnalyzer) -> HRESULT {
    *analyzer = get_text_analyzer() as *mut IDWriteTextAnalyzer;

    return S_OK;
}

unsafe extern "system" fn dwritefactory_CreateNumberSubstitution(
    iface: *mut IDWriteFactory7,
    method: DWRITE_NUMBER_SUBSTITUTION_METHOD,
    locale: *const WCHAR,
    ignore_user_override: BOOL,
    substitution: *mut *mut IDWriteNumberSubstitution,
) -> HRESULT {
    return create_numbersubstitution(method, locale, ignore_user_override, substitution);
}
unsafe extern "system" fn dwritefactory_CreateGlyphRunAnalysis(
    mut iface: *mut IDWriteFactory7,
    mut run: *const DWRITE_GLYPH_RUN,
    mut ppdip: FLOAT,
    mut transform: *const DWRITE_MATRIX,
    mut rendering_mode: DWRITE_RENDERING_MODE,
    mut measuring_mode: DWRITE_MEASURING_MODE,
    mut originX: FLOAT,
    mut originY: FLOAT,
    mut analysis: *mut *mut IDWriteGlyphRunAnalysis,
) -> HRESULT {
    let mut desc: glyphrunanalysis_desc = core::mem::zeroed();
    let mut m: DWRITE_MATRIX = DWRITE_MATRIX {
        m11: 0.,
        m12: 0.,
        m21: 0.,
        m22: 0.,
        dx: 0.,
        dy: 0.,
    };
    let mut scale: DWRITE_MATRIX = DWRITE_MATRIX {
        m11: 0 as ::core::ffi::c_int as FLOAT,
        m12: 0.,
        m21: 0.,
        m22: 0.,
        dx: 0.,
        dy: 0.,
    };
    WINE_TRACE!("%p, %p, %.8e, %p, %d, %d, %.8e, %.8e, %p.\n", iface, run, ppdip as ::core::ffi::c_double, transform, rendering_mode as ::core::ffi::c_uint, measuring_mode as ::core::ffi::c_uint, originX as ::core::ffi::c_double, originY as ::core::ffi::c_double, analysis);
    if ppdip <= 0.0f32 {
        *analysis = ::core::ptr::null_mut::<IDWriteGlyphRunAnalysis>();
        return E_INVALIDARG;
    }
    m = if !transform.is_null() {
        *transform
    } else {
        identity
    };
    scale.m11 = ppdip;
    scale.m22 = ppdip;
    dwrite_matrix_multiply(&raw mut m, &raw mut scale);
    desc.run = run;
    desc.transform = &raw mut m;
    desc.rendering_mode = rendering_mode as DWRITE_RENDERING_MODE1;
    desc.measuring_mode = measuring_mode;
    desc.gridfit_mode = DWRITE_GRID_FIT_MODE_DEFAULT;
    desc.aa_mode = DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE;
    desc.origin.x = originX as ::core::ffi::c_float;
    desc.origin.y = originY as ::core::ffi::c_float;
    return create_glyphrunanalysis(&raw mut desc, analysis);
}
unsafe extern "system" fn dwritefactory1_GetEudcFontCollection(iface: *mut IDWriteFactory7, collection: *mut *mut IDWriteFontCollection, check_for_updates: BOOL) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut hr: HRESULT = S_OK;

    if check_for_updates != 0 {
        FIXME!("checking for eudc updates not implemented\n");
    }

    if !(*factory).eudc_collection.is_null() {
        IDWriteFontCollection1_AddRef((*factory).eudc_collection);
    } else {
        let mut eudc_collection: *mut IDWriteFontCollection3 = core::ptr::null_mut();

        hr = get_eudc_fontcollection(iface, core::ptr::addr_of_mut!(eudc_collection));
        if hr < 0 {
            *collection = core::ptr::null_mut();
            WARN!("Failed to get EUDC collection, hr %#lx.\n", hr);
            return hr;
        }

        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!((*factory).eudc_collection) as *mut *mut core::ffi::c_void,
            eudc_collection as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            IDWriteFontCollection3_Release(eudc_collection);
        }
    }

    *collection = (*factory).eudc_collection as *mut IDWriteFontCollection;

    return hr;
}

unsafe extern "system" fn dwritefactory1_CreateCustomRenderingParams(iface: *mut IDWriteFactory7, gamma: FLOAT, enhcontrast: FLOAT, enhcontrast_grayscale: FLOAT, cleartype_level: FLOAT, geometry: DWRITE_PIXEL_GEOMETRY, mode: DWRITE_RENDERING_MODE, params: *mut *mut IDWriteRenderingParams1) -> HRESULT {
    let mut params3: *mut IDWriteRenderingParams3 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (mode as UINT32) > DWRITE_RENDERING_MODE_OUTLINE {
        *params = core::ptr::null_mut();
        return E_INVALIDARG;
    }

    hr = IDWriteFactory7_CreateCustomRenderingParams(iface, gamma, enhcontrast, enhcontrast_grayscale,
        cleartype_level, geometry, mode as DWRITE_RENDERING_MODE1, DWRITE_GRID_FIT_MODE_DEFAULT, core::ptr::addr_of_mut!(params3));
    *params = params3 as *mut IDWriteRenderingParams1;
    return hr;
}
unsafe extern "system" fn dwritefactory2_GetSystemFontFallback(iface: *mut IDWriteFactory7, fallback: *mut *mut IDWriteFontFallback) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    *fallback = core::ptr::null_mut();

    if (*factory).fallback.is_null() {
        let hr: HRESULT = create_system_fontfallback(iface, core::ptr::addr_of_mut!((*factory).fallback));
        if hr < 0 {
            return hr;
        }
    }

    *fallback = (*factory).fallback as *mut IDWriteFontFallback;
    IDWriteFontFallback_AddRef(*fallback);
    return S_OK;
}
unsafe extern "system" fn dwritefactory2_CreateFontFallbackBuilder(
    iface: *mut IDWriteFactory7,
    fallbackbuilder: *mut *mut IDWriteFontFallbackBuilder,
) -> HRESULT {
    // TRACE("%p, %p.\n", iface, fallbackbuilder);
    create_fontfallback_builder(iface, fallbackbuilder)
}

unsafe extern "system" fn dwritefactory2_TranslateColorGlyphRun(
    mut iface: *mut IDWriteFactory7,
    mut originX: FLOAT,
    mut originY: FLOAT,
    mut run: *const DWRITE_GLYPH_RUN,
    mut run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION,
    mut measuring_mode: DWRITE_MEASURING_MODE,
    mut transform: *const DWRITE_MATRIX,
    mut palette: UINT32,
    mut layers: *mut *mut IDWriteColorGlyphRunEnumerator,
) -> HRESULT {
    let mut origin: D2D1_POINT_2F = D2D_POINT_2F {
        x: originX as ::core::ffi::c_float,
        y: originY as ::core::ffi::c_float,
    };
    WINE_TRACE!("%p, %.8e, %.8e, %p, %p, %d, %p, %u, %p.\n", iface, originX as ::core::ffi::c_double, originY as ::core::ffi::c_double, run, run_desc, measuring_mode as ::core::ffi::c_uint, transform, palette, layers);
    return create_colorglyphenum(
        origin,
        run,
        run_desc,
        (DWRITE_GLYPH_IMAGE_FORMATS_TRUETYPE as ::core::ffi::c_int
            | DWRITE_GLYPH_IMAGE_FORMATS_CFF as ::core::ffi::c_int
            | DWRITE_GLYPH_IMAGE_FORMATS_COLR as ::core::ffi::c_int)
            as DWRITE_GLYPH_IMAGE_FORMATS,
        measuring_mode,
        transform,
        palette,
        layers as *mut *mut IDWriteColorGlyphRunEnumerator1,
    );
}

unsafe extern "system" fn dwritefactory2_CreateCustomRenderingParams(
    iface: *mut IDWriteFactory7,
    gamma: FLOAT,
    contrast: FLOAT,
    grayscalecontrast: FLOAT,
    cleartype_level: FLOAT,
    geometry: DWRITE_PIXEL_GEOMETRY,
    mode: DWRITE_RENDERING_MODE,
    gridfit: DWRITE_GRID_FIT_MODE,
    params: *mut *mut IDWriteRenderingParams2,
) -> HRESULT {
    let mut params3: *mut IDWriteRenderingParams3 = core::ptr::null_mut::<IDWriteRenderingParams3>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %.8e, %.8e, %.8e, %.8e, %d, %d, %d, %p.\n", iface, gamma as ::core::ffi::c_double, contrast as ::core::ffi::c_double, grayscalecontrast as ::core::ffi::c_double, cleartype_level as ::core::ffi::c_double, geometry as ::core::ffi::c_uint, mode as ::core::ffi::c_uint, gridfit as ::core::ffi::c_uint, params);
    if mode as UINT32 > DWRITE_RENDERING_MODE_OUTLINE {
        *params = core::ptr::null_mut::<IDWriteRenderingParams2>();
        return E_INVALIDARG;
    }
    hr = IDWriteFactory7_CreateCustomRenderingParams(
        iface,
        gamma,
        contrast,
        grayscalecontrast,
        cleartype_level,
        geometry,
        mode as DWRITE_RENDERING_MODE1,
        DWRITE_GRID_FIT_MODE_DEFAULT,
        core::ptr::addr_of_mut!(params3),
    );
    *params = params3 as *mut IDWriteRenderingParams2;
    return hr;
}

unsafe extern "C" fn factory_create_glyphrun_analysis(
    run: *const DWRITE_GLYPH_RUN,
    transform: *const DWRITE_MATRIX,
    rendering_mode: DWRITE_RENDERING_MODE1,
    measuring_mode: DWRITE_MEASURING_MODE,
    gridfit_mode: DWRITE_GRID_FIT_MODE,
    aa_mode: DWRITE_TEXT_ANTIALIAS_MODE,
    originX: FLOAT,
    originY: FLOAT,
    analysis: *mut *mut IDWriteGlyphRunAnalysis,
) -> HRESULT {
    let mut desc: glyphrunanalysis_desc = glyphrunanalysis_desc {
        run: core::ptr::null::<DWRITE_GLYPH_RUN>(),
        transform: core::ptr::null::<DWRITE_MATRIX>(),
        rendering_mode: DWRITE_RENDERING_MODE1_DEFAULT,
        measuring_mode: DWRITE_MEASURING_MODE_NATURAL,
        gridfit_mode: DWRITE_GRID_FIT_MODE_DEFAULT,
        aa_mode: DWRITE_TEXT_ANTIALIAS_MODE_CLEARTYPE,
        origin: D2D_POINT_2F { x: 0., y: 0. },
    };
    desc.run = run;
    desc.transform = transform;
    desc.rendering_mode = rendering_mode;
    desc.measuring_mode = measuring_mode;
    desc.gridfit_mode = gridfit_mode;
    desc.aa_mode = aa_mode;
    desc.origin.x = originX;
    desc.origin.y = originY;
    return create_glyphrunanalysis(core::ptr::addr_of_mut!(desc), analysis);
}

unsafe extern "system" fn dwritefactory2_CreateGlyphRunAnalysis(iface: *mut IDWriteFactory7, run: *const DWRITE_GLYPH_RUN, transform: *const DWRITE_MATRIX, rendering_mode: DWRITE_RENDERING_MODE, measuring_mode: DWRITE_MEASURING_MODE, gridfit_mode: DWRITE_GRID_FIT_MODE, aa_mode: DWRITE_TEXT_ANTIALIAS_MODE, originX: FLOAT, originY: FLOAT, analysis: *mut *mut IDWriteGlyphRunAnalysis) -> HRESULT {
    return factory_create_glyphrun_analysis(run, transform, rendering_mode as DWRITE_RENDERING_MODE1, measuring_mode, gridfit_mode, aa_mode, originX, originY, analysis);
}
unsafe extern "system" fn dwritefactory3_CreateGlyphRunAnalysis(
    iface: *mut IDWriteFactory7,
    run: *const DWRITE_GLYPH_RUN,
    transform: *const DWRITE_MATRIX,
    rendering_mode: DWRITE_RENDERING_MODE1,
    measuring_mode: DWRITE_MEASURING_MODE,
    gridfit_mode: DWRITE_GRID_FIT_MODE,
    aa_mode: DWRITE_TEXT_ANTIALIAS_MODE,
    originX: FLOAT,
    originY: FLOAT,
    analysis: *mut *mut IDWriteGlyphRunAnalysis,
) -> HRESULT {
    return factory_create_glyphrun_analysis(
        run,
        transform,
        rendering_mode,
        measuring_mode,
        gridfit_mode,
        aa_mode,
        originX,
        originY,
        analysis,
    );
}
unsafe extern "system" fn dwritefactory3_CreateCustomRenderingParams(
    mut iface: *mut IDWriteFactory7,
    mut gamma: FLOAT,
    mut contrast: FLOAT,
    mut grayscale_contrast: FLOAT,
    mut cleartype_level: FLOAT,
    mut pixel_geometry: DWRITE_PIXEL_GEOMETRY,
    mut rendering_mode: DWRITE_RENDERING_MODE1,
    mut gridfit_mode: DWRITE_GRID_FIT_MODE,
    mut params: *mut *mut IDWriteRenderingParams3,
) -> HRESULT {
    WINE_TRACE!("%p, %.8e, %.8e, %.8e, %.8e, %d, %d, %d, %p.\n", iface, gamma as ::core::ffi::c_double, contrast as ::core::ffi::c_double, grayscale_contrast as ::core::ffi::c_double, cleartype_level as ::core::ffi::c_double, pixel_geometry as ::core::ffi::c_uint, rendering_mode as ::core::ffi::c_uint, gridfit_mode as ::core::ffi::c_uint, params);
    return create_renderingparams(
        gamma,
        contrast,
        grayscale_contrast,
        cleartype_level,
        pixel_geometry,
        rendering_mode,
        gridfit_mode,
        params,
    );
}
unsafe extern "system" fn dwritefactory3_CreateFontFaceReference_(iface: *mut IDWriteFactory7, file: *mut IDWriteFontFile, index: UINT32, simulations: DWRITE_FONT_SIMULATIONS, reference: *mut *mut IDWriteFontFaceReference) -> HRESULT {
    return create_fontfacereference(iface, file, index, simulations, core::ptr::null::<DWRITE_FONT_AXIS_VALUE>(), 0, reference as *mut *mut IDWriteFontFaceReference1);
}
unsafe extern "system" fn dwritefactory3_CreateFontFaceReference(
    iface: *mut IDWriteFactory7,
    path: *const WCHAR,
    writetime: *const FILETIME,
    index: UINT32,
    simulations: DWRITE_FONT_SIMULATIONS,
    reference: *mut *mut IDWriteFontFaceReference,
) -> HRESULT {
    let mut file: *mut IDWriteFontFile = core::ptr::null_mut();
    let mut hr: HRESULT;
    WINE_TRACE!("%p, %s, %p, %u, %#x, %p.\n", iface, debugstr_w(path), writetime, index, simulations as core::ffi::c_uint, reference);

    hr = IDWriteFactory7_CreateFontFileReference(iface, path, writetime, core::ptr::addr_of_mut!(file));
    if hr < 0 as HRESULT {
        *reference = core::ptr::null_mut();
        return hr;
    }

    hr = create_fontfacereference(
        iface,
        file,
        index,
        simulations,
        core::ptr::null::<DWRITE_FONT_AXIS_VALUE>(),
        0 as UINT32,
        reference as *mut *mut IDWriteFontFaceReference1,
    );
    IDWriteFontFile_Release(file);
    return hr;
}

unsafe extern "C" fn open_fonts_key() -> HKEY {
    let mut hkey: HKEY = core::ptr::null_mut();

    RegOpenKeyExW(HKEY_LOCAL_MACHINE, RUSTCONV_WSTR_614592BB8969.as_ptr() as *const u16,
            0, GENERIC_READ | KEY_QUERY_VALUE, &mut hkey as *mut HKEY);

    return hkey;
}

unsafe extern "C" fn create_system_path_list(
    mut ret: *mut *mut *mut WCHAR,
    mut ret_count: *mut ::core::ffi::c_uint,
) -> HRESULT {
    let mut index: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut value_size: ::core::ffi::c_uint = 0;
    let mut max_name_count: ::core::ffi::c_uint = 0;
    let mut paths: *mut *mut WCHAR = ::core::ptr::null_mut::<*mut WCHAR>();
    let mut name: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut value: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut name_count: DWORD = 0;
    let mut type_0: DWORD = 0;
    let mut data_size: DWORD = 0;
    let mut capacity: size_t = 0 as size_t;
    let mut count: size_t = 0 as size_t;
    let mut hkey: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut r: LONG = 0;

    hkey = open_fonts_key();
    if hkey.is_null() {
        return E_UNEXPECTED as HRESULT;
    }

    value_size = (MAX_PATH as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
        as ::core::ffi::c_uint;
    value = malloc(value_size as size_t) as *mut WCHAR;

    max_name_count = MAX_PATH as ::core::ffi::c_uint;
    name = malloc(
        (max_name_count as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;

    loop {
        if value.is_null() {
            value_size = (MAX_PATH as usize).wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
                as ::core::ffi::c_uint;
            value = malloc(value_size as size_t) as *mut WCHAR;
        }

        loop {
            name_count = max_name_count as DWORD;
            data_size = (value_size as usize).wrapping_sub(::core::mem::size_of::<WCHAR>() as usize)
                as DWORD;

            r = RegEnumValueW(
                hkey,
                index as DWORD,
                name as LPWSTR,
                &raw mut name_count,
                ::core::ptr::null_mut::<DWORD>(),
                &raw mut type_0,
                value as LPBYTE,
                &raw mut data_size,
            ) as LONG;

            if r == ERROR_MORE_DATA as LONG {
                if name_count >= max_name_count as DWORD {
                    max_name_count = max_name_count.wrapping_mul(2 as ::core::ffi::c_uint);
                    free(name as *mut ::core::ffi::c_void);
                    name = malloc(
                        (max_name_count as size_t)
                            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                    ) as *mut WCHAR;
                }

                if data_size as usize
                    > (value_size as usize).wrapping_sub(::core::mem::size_of::<WCHAR>() as usize)
                {
                    free(value as *mut ::core::ffi::c_void);
                    value_size = max!(
                        (data_size as usize).wrapping_add(::core::mem::size_of::<WCHAR>() as usize)
                            as ::core::ffi::c_uint,
                        value_size.wrapping_mul(2 as ::core::ffi::c_uint),
                    );
                    value = malloc(value_size as size_t) as *mut WCHAR;
                }
            }

            if !(r == ERROR_MORE_DATA as LONG) {
                break;
            }
        }

        if r != ERROR_SUCCESS as LONG {
            break;
        }

        *value.offset(
            (data_size as usize).wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as isize,
        ) = 0 as WCHAR;

        if type_0 == REG_SZ as DWORD && *name as ::core::ffi::c_int != '@' as i32 {
            if dwrite_array_reserve(
                &raw mut paths as *mut *mut ::core::ffi::c_void,
                &raw mut capacity,
                count.wrapping_add(1 as size_t),
                ::core::mem::size_of::<*mut WCHAR>() as size_t,
            ) != 0
            {
                if wcschr(value, '\\' as i32 as wchar_t).is_null() {
                    let mut ptrW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();

                    ptrW = malloc(
                        (MAX_PATH as size_t)
                            .wrapping_add(wcslen(value) as size_t)
                            .wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
                    ) as *mut WCHAR;
                    GetWindowsDirectoryW(ptrW as LPWSTR, MAX_PATH as UINT);
                    wcscat(ptrW as *mut wchar_t, RUSTCONV_WSTR_D0DEE89FB5F4.as_ptr());
                    wcscat(ptrW as *mut wchar_t, value);

                    free(value as *mut ::core::ffi::c_void);
                    value = ptrW;
                }

                let fresh15 = count;
                count = count.wrapping_add(1);
                let ref mut fresh16 = *paths.offset(fresh15 as isize);
                *fresh16 = value;
                value = ::core::ptr::null_mut::<WCHAR>();
            }
        }

        index = index.wrapping_add(1);
    }

    free(value as *mut ::core::ffi::c_void);
    free(name as *mut ::core::ffi::c_void);

    *ret = paths;
    *ret_count = count as ::core::ffi::c_uint;

    RegCloseKey(hkey);

    return S_OK as HRESULT;
}

unsafe extern "C" fn get_system_fonts_mtime(mtime: *mut FILETIME) {
    let mut hkey: HKEY = core::ptr::null_mut::<HKEY__>();

    memset(
        mtime as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<FILETIME>() as usize,
    );

    hkey = open_fonts_key();
    if !hkey.is_null() {
        RegQueryInfoKeyW(
            hkey,
            core::ptr::null_mut::<WCHAR>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            core::ptr::null_mut::<DWORD>(),
            mtime,
        );
        RegCloseKey(hkey);
    }
}

unsafe extern "C" fn create_system_fontset_compare(left: *const core::ffi::c_void, right: *const core::ffi::c_void) -> core::ffi::c_int {
    let _l: *const WCHAR = *(left as *mut *mut WCHAR);
    let _r: *const WCHAR = *(right as *mut *mut WCHAR);
    return wcsicmp(_l, _r);
}

unsafe extern "C" fn factory_create_system_fontset(factory: *mut dwritefactory, timestamp: *const FILETIME) -> HRESULT {
    let mut builder: *mut IDWriteFontSetBuilder2 = core::ptr::null_mut();
    let mut i: u32;
    let mut j: u32;
    let mut count: u32 = core::mem::zeroed();
    let mut paths: *mut *mut WCHAR = core::mem::zeroed();
    let mut hr: HRESULT;

    factory_cleanup_fontset(factory);
    (*factory).system_set.timestamp = *timestamp;

    hr = create_fontset_builder(core::ptr::addr_of_mut!((*factory).IDWriteFactory7_iface), (TRUE) as BOOL, core::ptr::addr_of_mut!(builder));
    if hr < 0 {
        return hr;
    }

    hr = create_system_path_list(core::ptr::addr_of_mut!(paths), core::ptr::addr_of_mut!(count));
    if hr >= 0 {
        /* Sort, skip duplicates. */

        qsort(
            paths as *mut core::ffi::c_void,
            count as usize,
            core::mem::size_of::<*mut WCHAR>(),
            Some(
                create_system_fontset_compare
                    as unsafe extern "C" fn(
                        *const core::ffi::c_void,
                        *const core::ffi::c_void,
                    ) -> core::ffi::c_int,
            ),
        );

        i = 0;
        j = 0;
        while i < count {
            if !(i != j && wcsicmp(*paths.offset(i as isize), *paths.offset(j as isize)) == 0) {
                hr = IDWriteFontSetBuilder2_AddFontFile(builder, *paths.offset(i as isize));
                if hr < 0 && hr != DWRITE_E_FILEFORMAT {
                    WARN!("Failed to add font file, hr %#lx, path %s.\n", hr, debugstr_w(*paths.offset(i as isize)));
                }
                j = i;
            }
            i += 1;
        }

        i = 0;
        while i < count {
            free(*paths.offset(i as isize) as *mut core::ffi::c_void);
            i += 1;
        }
        free(paths as *mut core::ffi::c_void);
    }

    hr = fontset_builder_get_entries(
        builder,
        core::ptr::addr_of_mut!((*factory).system_set.entries),
        core::ptr::addr_of_mut!((*factory).system_set.count),
    );
    IDWriteFontSetBuilder2_Release(builder);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn create_system_fontset(
    factory_iface: *mut IDWriteFactory7,
    riid: *const IID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(factory_iface);
    let mut fontset: *mut IDWriteFontSet = core::ptr::null_mut();
    let mut timestamp: FILETIME = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut hr: HRESULT = S_OK;

    *obj = core::ptr::null_mut();

    get_system_fonts_mtime(core::ptr::addr_of_mut!(timestamp));

    EnterCriticalSection(core::ptr::addr_of_mut!((*factory).cs));

    if CompareFileTime(
        core::ptr::addr_of_mut!(timestamp),
        core::ptr::addr_of_mut!((*factory).system_set.timestamp),
    ) > 0
    {
        hr = factory_create_system_fontset(factory, core::ptr::addr_of_mut!(timestamp));
    }

    if hr >= 0 {
        hr = fontset_create_from_set(
            factory_iface,
            (*factory).system_set.entries,
            (*factory).system_set.count,
            (TRUE) as BOOL,
            core::ptr::addr_of_mut!(fontset),
        );
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*factory).cs));

    if hr >= 0 {
        hr = IDWriteFontSet_QueryInterface(fontset, riid, obj);
        IDWriteFontSet_Release(fontset);
    }

    return hr;
}

unsafe extern "system" fn dwritefactory3_GetSystemFontSet(iface: *mut IDWriteFactory7, fontset: *mut *mut IDWriteFontSet) -> HRESULT {
    return create_system_fontset(iface, core::ptr::addr_of!(IID_IDWriteFontSet), fontset as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn dwritefactory3_CreateFontSetBuilder(iface: *mut IDWriteFactory7, builder: *mut *mut IDWriteFontSetBuilder) -> HRESULT {
    return create_fontset_builder(iface, (FALSE) as BOOL, builder as *mut *mut IDWriteFontSetBuilder2);
}
unsafe extern "system" fn dwritefactory3_CreateFontCollectionFromFontSet(
    iface: *mut IDWriteFactory7,
    fontset: *mut IDWriteFontSet,
    collection: *mut *mut IDWriteFontCollection1,
) -> HRESULT {
    return create_font_collection_from_set(
        iface,
        fontset,
        DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE,
        core::ptr::addr_of!(IID_IDWriteFontCollection1),
        collection as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn dwritefactory3_GetSystemFontCollection(iface: *mut IDWriteFactory7, include_downloadable: BOOL, collection: *mut *mut IDWriteFontCollection1, check_for_updates: BOOL) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    if include_downloadable != 0 {
        FIXME!("remote fonts are not supported\n");
    }

    if check_for_updates != 0 {
        FIXME!("checking for system font updates not implemented\n");
    }

    return factory_get_system_collection(factory, DWRITE_FONT_FAMILY_MODEL_WEIGHT_STRETCH_STYLE,
            core::ptr::addr_of!(IID_IDWriteFontCollection1), collection as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn dwritefactory3_GetFontDownloadQueue(iface: *mut IDWriteFactory7, queue: *mut *mut IDWriteFontDownloadQueue) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    *queue = core::ptr::addr_of_mut!((*factory).IDWriteFontDownloadQueue_iface);
    IDWriteFontDownloadQueue_AddRef(*queue);
    return S_OK;
}

unsafe extern "system" fn dwritefactory4_TranslateColorGlyphRun(
    iface: *mut IDWriteFactory7,
    origin: D2D1_POINT_2F,
    run: *const DWRITE_GLYPH_RUN,
    run_desc: *const DWRITE_GLYPH_RUN_DESCRIPTION,
    desired_formats: DWRITE_GLYPH_IMAGE_FORMATS,
    measuring_mode: DWRITE_MEASURING_MODE,
    transform: *const DWRITE_MATRIX,
    palette: UINT32,
    layers: *mut *mut IDWriteColorGlyphRunEnumerator1,
) -> HRESULT {
    return create_colorglyphenum(origin, run, run_desc, desired_formats, measuring_mode, transform, palette, layers);
}
#[no_mangle]
pub unsafe extern "C" fn compute_glyph_origins(
    run: *const DWRITE_GLYPH_RUN,
    measuring_mode: DWRITE_MEASURING_MODE,
    mut baseline_origin: D2D1_POINT_2F,
    transform: *const DWRITE_MATRIX,
    origins: *mut D2D1_POINT_2F,
) -> HRESULT {
    let mut font_obj: *mut dwrite_fontface;
    let mut i: u32;
    let mut advance: f32 = 0.0;

    font_obj = unsafe_impl_from_IDWriteFontFace((*run).fontFace);

    i = 0;
    while i < (*run).glyphCount {
        *origins.offset(i as isize) = baseline_origin;

        if (*run).bidiLevel & 1 != 0 {
            advance = fontface_get_scaled_design_advance(
                font_obj,
                measuring_mode,
                (*run).fontEmSize as f32,
                1.0f32,
                transform,
                *(*run).glyphIndices.offset(i as isize),
                (*run).isSideways,
            );

            (*origins.offset(i as isize)).x -= advance;

            if !(*run).glyphOffsets.is_null() {
                (*origins.offset(i as isize)).x -=
                    (*(*run).glyphOffsets.offset(i as isize)).advanceOffset as f32;
                (*origins.offset(i as isize)).y -=
                    (*(*run).glyphOffsets.offset(i as isize)).ascenderOffset as f32;
            }

            baseline_origin.x -= if !(*run).glyphAdvances.is_null() {
                *(*run).glyphAdvances.offset(i as isize) as f32
            } else {
                advance
            };
        } else {
            if !(*run).glyphOffsets.is_null() {
                (*origins.offset(i as isize)).x +=
                    (*(*run).glyphOffsets.offset(i as isize)).advanceOffset as f32;
                (*origins.offset(i as isize)).y -=
                    (*(*run).glyphOffsets.offset(i as isize)).ascenderOffset as f32;
            }

            baseline_origin.x += if !(*run).glyphAdvances.is_null() {
                *(*run).glyphAdvances.offset(i as isize) as f32
            } else {
                fontface_get_scaled_design_advance(
                    font_obj,
                    measuring_mode,
                    (*run).fontEmSize as f32,
                    1.0f32,
                    transform,
                    *(*run).glyphIndices.offset(i as isize),
                    (*run).isSideways,
                )
            };
        }
        i = i.wrapping_add(1);
    }

    return S_OK;
}
unsafe extern "system" fn dwritefactory4_ComputeGlyphOrigins_(iface: *mut IDWriteFactory7, run: *const DWRITE_GLYPH_RUN, baseline_origin: D2D1_POINT_2F, origins: *mut D2D1_POINT_2F) -> HRESULT {
    TRACE!("%p, %p, {%.8e,%.8e}, %p.\n", iface, run, baseline_origin.x as f64, baseline_origin.y as f64, origins);

    return compute_glyph_origins(run, DWRITE_MEASURING_MODE_NATURAL, baseline_origin, core::ptr::null(), origins);
}
unsafe extern "system" fn dwritefactory4_ComputeGlyphOrigins(
    iface: *mut IDWriteFactory7,
    run: *const DWRITE_GLYPH_RUN,
    measuring_mode: DWRITE_MEASURING_MODE,
    baseline_origin: D2D1_POINT_2F,
    transform: *const DWRITE_MATRIX,
    origins: *mut D2D1_POINT_2F,
) -> HRESULT {
    if (*__wine_dbch___default).flags as i32 & (1i32) << 3i32 != 0 {
        // __WINE_DBCL_TRACE
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = 3; // __WINE_DBCL_TRACE
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/directx/wine/dwrite/main.c\0".as_ptr() as *const i8,
            b"dwritefactory4_ComputeGlyphOrigins\0".as_ptr() as *const i8,
            1856i32,
            b"%p, %p, %d, {%.8e,%.8e}, %p, %p.\n\0".as_ptr() as *const i8,
            iface,
            run,
            measuring_mode as u32,
            baseline_origin.x as f64,
            baseline_origin.y as f64,
            transform,
            origins,
        );
    }
    return compute_glyph_origins(run, measuring_mode, baseline_origin, transform, origins);
}
unsafe extern "system" fn dwritefactory5_CreateFontSetBuilder(
    mut iface: *mut IDWriteFactory7,
    mut builder: *mut *mut IDWriteFontSetBuilder1,
) -> HRESULT {
    WINE_TRACE!("%p, %p.\n", iface, builder);
    return create_fontset_builder(
        iface,
        (FALSE) as BOOL,
        builder as *mut *mut IDWriteFontSetBuilder2,
    );
}

unsafe extern "system" fn dwritefactory5_CreateInMemoryFontFileLoader(
    iface: *mut IDWriteFactory7,
    loader: *mut *mut IDWriteInMemoryFontFileLoader,
) -> HRESULT {
    return create_inmemory_fileloader(loader);
}
unsafe extern "system" fn dwritefactory5_CreateHttpFontFileLoader(
    iface: *mut IDWriteFactory7,
    referrer_url: *const WCHAR,
    extra_headers: *const WCHAR,
    loader: *mut *mut IDWriteRemoteFontFileLoader,
) -> HRESULT {
    // FIXME("%p, %s, %s, %p: stub\n", iface, debugstr_w(referrer_url), wine_dbgstr_w(extra_headers), loader);
    E_NOTIMPL
}
unsafe extern "system" fn dwritefactory5_AnalyzeContainerType(iface: *mut IDWriteFactory7, data: *const core::ffi::c_void, data_size: UINT32) -> DWRITE_CONTAINER_TYPE {
    let _ = iface;
    return opentype_analyze_container_type(data, data_size);
}
unsafe extern "system" fn dwritefactory5_UnpackFontFile(
    iface: *mut IDWriteFactory7,
    container_type: DWRITE_CONTAINER_TYPE,
    data: *const core::ffi::c_void,
    data_size: UINT32,
    stream: *mut *mut IDWriteFontFileStream,
) -> HRESULT {
    // FIXME("%p, %d, %p, %u, %p: stub\n", iface, container_type, data, data_size, stream);
    E_NOTIMPL
}
unsafe extern "system" fn dwritefactory6_CreateFontFaceReference(
    iface: *mut IDWriteFactory7,
    file: *mut IDWriteFontFile,
    face_index: UINT32,
    simulations: DWRITE_FONT_SIMULATIONS,
    axis_values: *const DWRITE_FONT_AXIS_VALUE,
    axis_values_count: UINT32,
    reference: *mut *mut IDWriteFontFaceReference1,
) -> HRESULT {
    // TRACE("%p, %p, %u, %#x, %p, %u, %p.\n", iface, file, face_index, simulations, axis_values, axis_values_count, reference);
    create_fontfacereference(iface, file, face_index, simulations, axis_values, axis_values_count, reference)
}
unsafe extern "system" fn dwritefactory6_CreateFontResource(
    iface: *mut IDWriteFactory7,
    file: *mut IDWriteFontFile,
    face_index: UINT32,
    resource: *mut *mut IDWriteFontResource,
) -> HRESULT {
    // TRACE("%p, %p, %u, %p.\n", iface, file, face_index, resource);
    create_font_resource(iface, file, face_index, resource)
}
unsafe extern "system" fn dwritefactory6_GetSystemFontSet(iface: *mut IDWriteFactory7, include_downloadable: BOOL, fontset: *mut *mut IDWriteFontSet1) -> HRESULT {
    TRACE!("%p, %d, %p.\n", iface, include_downloadable, fontset);

    if include_downloadable != 0 {
        FIXME!("Downloadable fonts are not supported.\n");
    }

    return create_system_fontset(iface, core::ptr::addr_of!(IID_IDWriteFontSet1), fontset as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn dwritefactory6_GetSystemFontCollection(iface: *mut IDWriteFactory7, include_downloadable: BOOL, family_model: DWRITE_FONT_FAMILY_MODEL, collection: *mut *mut IDWriteFontCollection2) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    if include_downloadable != 0 {
        FIXME!("remote fonts are not supported\n");
    }

    return factory_get_system_collection(factory, family_model, core::ptr::addr_of!(IID_IDWriteFontCollection2), collection as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn dwritefactory6_CreateFontCollectionFromFontSet(
    iface: *mut IDWriteFactory7,
    fontset: *mut IDWriteFontSet,
    family_model: DWRITE_FONT_FAMILY_MODEL,
    collection: *mut *mut IDWriteFontCollection2,
) -> HRESULT {
    return create_font_collection_from_set(iface, fontset, family_model, &raw const IID_IDWriteFontCollection2, collection as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn dwritefactory6_CreateFontSetBuilder(iface: *mut IDWriteFactory7, builder: *mut *mut IDWriteFontSetBuilder2) -> HRESULT {
    return create_fontset_builder(iface, (FALSE) as BOOL, builder);
}
unsafe extern "system" fn dwritefactory6_CreateTextFormat(
    mut iface: *mut IDWriteFactory7,
    mut family_name: *const WCHAR,
    mut collection: *mut IDWriteFontCollection,
    mut axis_values: *const DWRITE_FONT_AXIS_VALUE,
    mut num_axis: UINT32,
    mut size: ::core::ffi::c_float,
    mut locale: *const WCHAR,
    mut format: *mut *mut IDWriteTextFormat3,
) -> HRESULT {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %s, %p, %p, %u, %.8e, %s, %p.\n", iface, debugstr_w(family_name), collection, axis_values, num_axis, size as ::core::ffi::c_double, debugstr_w(locale), format);
    *format = ::core::ptr::null_mut::<IDWriteTextFormat3>();
    if !axis_values.is_null() {
        WINE_FIXME!("Axis values are ignored.\n");
    }
    if !collection.is_null() {
        IDWriteFontCollection_AddRef(collection);
    } else {
        hr = factory_get_system_collection(
            factory,
            DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC,
            &raw const IID_IDWriteFontCollection,
            &raw mut collection as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            return hr;
        }
    }
    hr = create_text_format(
        family_name,
        collection,
        DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_STRETCH_NORMAL,
        size,
        locale,
        &raw const IID_IDWriteTextFormat3,
        format as *mut *mut ::core::ffi::c_void,
    );
    IDWriteFontCollection_Release(collection);
    return hr;
}

unsafe extern "system" fn dwritefactory7_GetSystemFontSet(iface: *mut IDWriteFactory7, include_downloadable: BOOL, fontset: *mut *mut IDWriteFontSet2) -> HRESULT {

    if include_downloadable != 0 {
        FIXME!("Downloadable fonts are not supported.\n");
    }

    return create_system_fontset(iface, core::ptr::addr_of!(IID_IDWriteFontSet2), fontset as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn dwritefactory7_GetSystemFontCollection(iface: *mut IDWriteFactory7, include_downloadable: BOOL, family_model: DWRITE_FONT_FAMILY_MODEL, collection: *mut *mut IDWriteFontCollection3) -> HRESULT {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);

    if include_downloadable != 0 {
        FIXME!("remote fonts are not supported\n");
    }

    return factory_get_system_collection(factory, family_model, core::ptr::addr_of!(IID_IDWriteFontCollection3), collection as *mut *mut core::ffi::c_void);
}
unsafe extern "system" fn shareddwritefactory_AddRef(iface: *mut IDWriteFactory7) -> ULONG {
    // TRACE("%p.\n", iface);
    2
}
unsafe extern "system" fn shareddwritefactory_Release(iface: *mut IDWriteFactory7) -> ULONG {
    // TRACE("%p.\n", iface);
    1
}

unsafe extern "C" fn impl_from_IDWriteFontDownloadQueue(
    iface: *mut IDWriteFontDownloadQueue,
) -> *mut dwritefactory {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(dwritefactory, IDWriteFontDownloadQueue_iface),
    ) as *mut dwritefactory;
}

unsafe extern "system" fn dwritefontdownloadqueue_QueryInterface(iface: *mut IDWriteFontDownloadQueue, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDWriteFontDownloadQueue)) != false
    {
        *out = iface as *mut core::ffi::c_void;
        IDWriteFontDownloadQueue_AddRef(iface);
        return S_OK;
    }

    *out = core::ptr::null_mut();
    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
    return E_NOINTERFACE;
}

unsafe extern "system" fn dwritefontdownloadqueue_AddRef(iface: *mut IDWriteFontDownloadQueue) -> ULONG {
    let factory: *mut dwritefactory = impl_from_IDWriteFontDownloadQueue(iface);
    return IDWriteFactory7_AddRef(core::ptr::addr_of_mut!((*factory).IDWriteFactory7_iface));
}

unsafe extern "system" fn dwritefontdownloadqueue_Release(iface: *mut IDWriteFontDownloadQueue) -> ULONG {
    let factory: *mut dwritefactory = impl_from_IDWriteFontDownloadQueue(iface);
    return IDWriteFactory7_Release(core::ptr::addr_of_mut!((*factory).IDWriteFactory7_iface));
}
unsafe extern "system" fn dwritefontdownloadqueue_AddListener(
    iface: *mut IDWriteFontDownloadQueue,
    listener: *mut IDWriteFontDownloadListener,
    token: *mut UINT32,
) -> HRESULT {
    // FIXME("%p, %p, %p stub!\n", iface, listener, token);
    E_NOTIMPL
}
unsafe extern "system" fn dwritefontdownloadqueue_RemoveListener(
    iface: *mut IDWriteFontDownloadQueue,
    token: UINT32,
) -> HRESULT {
    // FIXME("%p, %#x stub!\n", iface, token);
    E_NOTIMPL
}
unsafe extern "system" fn dwritefontdownloadqueue_IsEmpty(
    iface: *mut IDWriteFontDownloadQueue,
) -> BOOL {
    // FIXME("%p stub!\n", iface);
    (TRUE as i32)
}
unsafe extern "system" fn dwritefontdownloadqueue_BeginDownload(
    iface: *mut IDWriteFontDownloadQueue,
    context: *mut IUnknown,
) -> HRESULT {
    // FIXME("%p, %p stub!\n", iface, context);
    E_NOTIMPL
}
unsafe extern "system" fn dwritefontdownloadqueue_CancelDownload(
    iface: *mut IDWriteFontDownloadQueue,
) -> HRESULT {
    // FIXME("%p stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn dwritefontdownloadqueue_GetGenerationCount(
    iface: *mut IDWriteFontDownloadQueue,
) -> UINT64 {
    // FIXME("%p stub!\n", iface);
    0
}

unsafe extern "C" fn init_dwritefactory(
    mut factory: *mut dwritefactory,
    mut type_: DWRITE_FACTORY_TYPE,
) {
    (*factory).IDWriteFactory7_iface.lpVtbl = if type_ == DWRITE_FACTORY_TYPE_SHARED {
        &raw const shareddwritefactoryvtbl
    } else {
        &raw const dwritefactoryvtbl
    };
    (*factory).IDWriteFontDownloadQueue_iface.lpVtbl =
        &raw const dwritefontdownloadqueue_vtbl as *const IDWriteFontDownloadQueueVtbl;
    (*factory).refcount = 1 as LONG;
    (*factory).localfontfileloader = get_local_fontfile_loader();

    list_init(&raw mut (*factory).collection_loaders);
    list_init(&raw mut (*factory).file_loaders);
    list_init(&raw mut (*factory).localfontfaces);

    InitializeCriticalSectionEx(
        &raw mut (*factory).cs,
        0 as DWORD,
        RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO as DWORD,
    );
    (*(*factory).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": dwritefactory.lock\0").as_ptr() as DWORD_PTR;
}
#[no_mangle]
pub unsafe extern "C" fn factory_detach_fontcollection(
    iface: *mut IDWriteFactory7,
    collection: *mut IDWriteFontCollection3,
) {
    let factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    let mut i: ::core::ffi::c_uint;

    i = 0;
    while (i as usize) < (*factory).system_collections.len() {
        InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!((*factory).system_collections[i as usize])
                as *mut *mut ::core::ffi::c_void,
            core::ptr::null_mut(),
            collection as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    InterlockedCompareExchangePointer(
        core::ptr::addr_of_mut!((*factory).eudc_collection) as *mut *mut ::core::ffi::c_void,
        core::ptr::null_mut(),
        collection as *mut ::core::ffi::c_void,
    );
    IDWriteFactory7_Release(iface);
}
#[no_mangle]
pub unsafe extern "C" fn factory_detach_gdiinterop(
    mut iface: *mut IDWriteFactory7,
    mut interop: *mut IDWriteGdiInterop1,
) {
    let mut factory: *mut dwritefactory = impl_from_IDWriteFactory7(iface);
    (*factory).gdiinterop = core::ptr::null_mut::<IDWriteGdiInterop1>();
    IDWriteFactory7_Release(iface);
}

#[no_mangle]
pub unsafe extern "system" fn DWriteCreateFactory(
    type_: DWRITE_FACTORY_TYPE,
    riid: REFIID,
    ret: *mut *mut IUnknown,
) -> HRESULT {
    let mut factory: *mut dwritefactory = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%d, %s, %p.\n", type_ as core::ffi::c_uint, debugstr_guid(riid as *const _GUID), ret);

    *ret = core::ptr::null_mut();

    if type_ == DWRITE_FACTORY_TYPE_SHARED && !shared_factory.is_null() {
        return IDWriteFactory7_QueryInterface(
            shared_factory,
            riid,
            ret as *mut *mut core::ffi::c_void,
        );
    }

    factory = calloc(
        1 as size_t,
        core::mem::size_of::<dwritefactory>() as size_t,
    ) as *mut dwritefactory;
    if factory.is_null() {
        return E_OUTOFMEMORY;
    }

    init_dwritefactory(factory, type_);

    if type_ == DWRITE_FACTORY_TYPE_SHARED {
        if !InterlockedCompareExchangePointer(
            &raw mut shared_factory as *mut *mut core::ffi::c_void
                as *mut *mut core::ffi::c_void,
            &raw mut (*factory).IDWriteFactory7_iface as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            release_shared_factory(&raw mut (*factory).IDWriteFactory7_iface);
            return IDWriteFactory7_QueryInterface(
                shared_factory,
                riid,
                ret as *mut *mut core::ffi::c_void,
            );
        }
    }

    hr = IDWriteFactory7_QueryInterface(
        &raw mut (*factory).IDWriteFactory7_iface,
        riid,
        ret as *mut *mut core::ffi::c_void,
    );
    IDWriteFactory7_Release(&raw mut (*factory).IDWriteFactory7_iface);
    return hr;
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:212 `static const IDWriteRenderingParams3Vtbl renderingparamsvtbl`  (slot order: rust:types_amd64.rs)
pub static renderingparamsvtbl: IDWriteRenderingParams3Vtbl = IDWriteRenderingParams3Vtbl {
    QueryInterface: Some(renderingparams_QueryInterface),
    AddRef: Some(renderingparams_AddRef),
    Release: Some(renderingparams_Release),
    GetGamma: Some(renderingparams_GetGamma),
    GetEnhancedContrast: Some(renderingparams_GetEnhancedContrast),
    GetClearTypeLevel: Some(renderingparams_GetClearTypeLevel),
    GetPixelGeometry: Some(renderingparams_GetPixelGeometry),
    GetRenderingMode: Some(renderingparams_GetRenderingMode),
    GetGrayscaleEnhancedContrast: Some(renderingparams1_GetGrayscaleEnhancedContrast),
    GetGridFitMode: Some(renderingparams2_GetGridFitMode),
    GetRenderingMode1: Some(renderingparams3_GetRenderingMode1),
};

/// main.c:436 `static const IDWriteLocalizedStringsVtbl localizedstringsvtbl`  (slot order: rust:types_amd64.rs)
pub static localizedstringsvtbl: IDWriteLocalizedStringsVtbl = IDWriteLocalizedStringsVtbl {
    QueryInterface: Some(localizedstrings_QueryInterface),
    AddRef: Some(localizedstrings_AddRef),
    Release: Some(localizedstrings_Release),
    GetCount: Some(localizedstrings_GetCount),
    FindLocaleName: Some(localizedstrings_FindLocaleName),
    GetLocaleNameLength: Some(localizedstrings_GetLocaleNameLength),
    GetLocaleName: Some(localizedstrings_GetLocaleName),
    GetStringLength: Some(localizedstrings_GetStringLength),
    GetString: Some(localizedstrings_GetString),
};

/// main.c:2012 `static const IDWriteFactory7Vtbl dwritefactoryvtbl`  (slot order: rust:types_amd64.rs)
pub static dwritefactoryvtbl: IDWriteFactory7Vtbl = IDWriteFactory7Vtbl {
    QueryInterface: Some(dwritefactory_QueryInterface),
    AddRef: Some(dwritefactory_AddRef),
    Release: Some(dwritefactory_Release),
    GetSystemFontCollection: Some(dwritefactory_GetSystemFontCollection),
    CreateCustomFontCollection: Some(dwritefactory_CreateCustomFontCollection),
    RegisterFontCollectionLoader: Some(dwritefactory_RegisterFontCollectionLoader),
    UnregisterFontCollectionLoader: Some(dwritefactory_UnregisterFontCollectionLoader),
    CreateFontFileReference: Some(dwritefactory_CreateFontFileReference),
    CreateCustomFontFileReference: Some(dwritefactory_CreateCustomFontFileReference),
    CreateFontFace: Some(dwritefactory_CreateFontFace),
    CreateRenderingParams: Some(dwritefactory_CreateRenderingParams),
    CreateMonitorRenderingParams: Some(dwritefactory_CreateMonitorRenderingParams),
    CreateCustomRenderingParams: Some(dwritefactory_CreateCustomRenderingParams),
    RegisterFontFileLoader: Some(dwritefactory_RegisterFontFileLoader),
    UnregisterFontFileLoader: Some(dwritefactory_UnregisterFontFileLoader),
    CreateTextFormat: Some(dwritefactory_CreateTextFormat),
    CreateTypography: Some(dwritefactory_CreateTypography),
    GetGdiInterop: Some(dwritefactory_GetGdiInterop),
    CreateTextLayout: Some(dwritefactory_CreateTextLayout),
    CreateGdiCompatibleTextLayout: Some(dwritefactory_CreateGdiCompatibleTextLayout),
    CreateEllipsisTrimmingSign: Some(dwritefactory_CreateEllipsisTrimmingSign),
    CreateTextAnalyzer: Some(dwritefactory_CreateTextAnalyzer),
    CreateNumberSubstitution: Some(dwritefactory_CreateNumberSubstitution),
    CreateGlyphRunAnalysis: Some(dwritefactory_CreateGlyphRunAnalysis),
    GetEudcFontCollection: Some(dwritefactory1_GetEudcFontCollection),
    IDWriteFactory1_CreateCustomRenderingParams: Some(dwritefactory1_CreateCustomRenderingParams),
    GetSystemFontFallback: Some(dwritefactory2_GetSystemFontFallback),
    CreateFontFallbackBuilder: Some(dwritefactory2_CreateFontFallbackBuilder),
    TranslateColorGlyphRun: Some(dwritefactory2_TranslateColorGlyphRun),
    IDWriteFactory2_CreateCustomRenderingParams: Some(dwritefactory2_CreateCustomRenderingParams),
    IDWriteFactory2_CreateGlyphRunAnalysis: Some(dwritefactory2_CreateGlyphRunAnalysis),
    IDWriteFactory3_CreateGlyphRunAnalysis: Some(dwritefactory3_CreateGlyphRunAnalysis),
    IDWriteFactory3_CreateCustomRenderingParams: Some(dwritefactory3_CreateCustomRenderingParams),
    CreateFontFaceReference_: Some(dwritefactory3_CreateFontFaceReference_),
    CreateFontFaceReference: Some(dwritefactory3_CreateFontFaceReference),
    GetSystemFontSet: Some(dwritefactory3_GetSystemFontSet),
    CreateFontSetBuilder: Some(dwritefactory3_CreateFontSetBuilder),
    CreateFontCollectionFromFontSet: Some(dwritefactory3_CreateFontCollectionFromFontSet),
    IDWriteFactory3_GetSystemFontCollection: Some(dwritefactory3_GetSystemFontCollection),
    GetFontDownloadQueue: Some(dwritefactory3_GetFontDownloadQueue),
    IDWriteFactory4_TranslateColorGlyphRun: Some(dwritefactory4_TranslateColorGlyphRun),
    ComputeGlyphOrigins_: Some(dwritefactory4_ComputeGlyphOrigins_),
    ComputeGlyphOrigins: Some(dwritefactory4_ComputeGlyphOrigins),
    IDWriteFactory5_CreateFontSetBuilder: Some(dwritefactory5_CreateFontSetBuilder),
    CreateInMemoryFontFileLoader: Some(dwritefactory5_CreateInMemoryFontFileLoader),
    CreateHttpFontFileLoader: Some(dwritefactory5_CreateHttpFontFileLoader),
    AnalyzeContainerType: Some(dwritefactory5_AnalyzeContainerType),
    UnpackFontFile: Some(dwritefactory5_UnpackFontFile),
    IDWriteFactory6_CreateFontFaceReference: Some(dwritefactory6_CreateFontFaceReference),
    CreateFontResource: Some(dwritefactory6_CreateFontResource),
    IDWriteFactory6_GetSystemFontSet: Some(dwritefactory6_GetSystemFontSet),
    IDWriteFactory6_GetSystemFontCollection: Some(dwritefactory6_GetSystemFontCollection),
    IDWriteFactory6_CreateFontCollectionFromFontSet: Some(dwritefactory6_CreateFontCollectionFromFontSet),
    IDWriteFactory6_CreateFontSetBuilder: Some(dwritefactory6_CreateFontSetBuilder),
    IDWriteFactory6_CreateTextFormat: Some(dwritefactory6_CreateTextFormat),
    IDWriteFactory7_GetSystemFontSet: Some(dwritefactory7_GetSystemFontSet),
    IDWriteFactory7_GetSystemFontCollection: Some(dwritefactory7_GetSystemFontCollection),
};

/// main.c:2087 `static const IDWriteFactory7Vtbl shareddwritefactoryvtbl`  (slot order: rust:types_amd64.rs)
pub static shareddwritefactoryvtbl: IDWriteFactory7Vtbl = IDWriteFactory7Vtbl {
    QueryInterface: Some(dwritefactory_QueryInterface),
    AddRef: Some(shareddwritefactory_AddRef),
    Release: Some(shareddwritefactory_Release),
    GetSystemFontCollection: Some(dwritefactory_GetSystemFontCollection),
    CreateCustomFontCollection: Some(dwritefactory_CreateCustomFontCollection),
    RegisterFontCollectionLoader: Some(dwritefactory_RegisterFontCollectionLoader),
    UnregisterFontCollectionLoader: Some(dwritefactory_UnregisterFontCollectionLoader),
    CreateFontFileReference: Some(dwritefactory_CreateFontFileReference),
    CreateCustomFontFileReference: Some(dwritefactory_CreateCustomFontFileReference),
    CreateFontFace: Some(dwritefactory_CreateFontFace),
    CreateRenderingParams: Some(dwritefactory_CreateRenderingParams),
    CreateMonitorRenderingParams: Some(dwritefactory_CreateMonitorRenderingParams),
    CreateCustomRenderingParams: Some(dwritefactory_CreateCustomRenderingParams),
    RegisterFontFileLoader: Some(dwritefactory_RegisterFontFileLoader),
    UnregisterFontFileLoader: Some(dwritefactory_UnregisterFontFileLoader),
    CreateTextFormat: Some(dwritefactory_CreateTextFormat),
    CreateTypography: Some(dwritefactory_CreateTypography),
    GetGdiInterop: Some(dwritefactory_GetGdiInterop),
    CreateTextLayout: Some(dwritefactory_CreateTextLayout),
    CreateGdiCompatibleTextLayout: Some(dwritefactory_CreateGdiCompatibleTextLayout),
    CreateEllipsisTrimmingSign: Some(dwritefactory_CreateEllipsisTrimmingSign),
    CreateTextAnalyzer: Some(dwritefactory_CreateTextAnalyzer),
    CreateNumberSubstitution: Some(dwritefactory_CreateNumberSubstitution),
    CreateGlyphRunAnalysis: Some(dwritefactory_CreateGlyphRunAnalysis),
    GetEudcFontCollection: Some(dwritefactory1_GetEudcFontCollection),
    IDWriteFactory1_CreateCustomRenderingParams: Some(dwritefactory1_CreateCustomRenderingParams),
    GetSystemFontFallback: Some(dwritefactory2_GetSystemFontFallback),
    CreateFontFallbackBuilder: Some(dwritefactory2_CreateFontFallbackBuilder),
    TranslateColorGlyphRun: Some(dwritefactory2_TranslateColorGlyphRun),
    IDWriteFactory2_CreateCustomRenderingParams: Some(dwritefactory2_CreateCustomRenderingParams),
    IDWriteFactory2_CreateGlyphRunAnalysis: Some(dwritefactory2_CreateGlyphRunAnalysis),
    IDWriteFactory3_CreateGlyphRunAnalysis: Some(dwritefactory3_CreateGlyphRunAnalysis),
    IDWriteFactory3_CreateCustomRenderingParams: Some(dwritefactory3_CreateCustomRenderingParams),
    CreateFontFaceReference_: Some(dwritefactory3_CreateFontFaceReference_),
    CreateFontFaceReference: Some(dwritefactory3_CreateFontFaceReference),
    GetSystemFontSet: Some(dwritefactory3_GetSystemFontSet),
    CreateFontSetBuilder: Some(dwritefactory3_CreateFontSetBuilder),
    CreateFontCollectionFromFontSet: Some(dwritefactory3_CreateFontCollectionFromFontSet),
    IDWriteFactory3_GetSystemFontCollection: Some(dwritefactory3_GetSystemFontCollection),
    GetFontDownloadQueue: Some(dwritefactory3_GetFontDownloadQueue),
    IDWriteFactory4_TranslateColorGlyphRun: Some(dwritefactory4_TranslateColorGlyphRun),
    ComputeGlyphOrigins_: Some(dwritefactory4_ComputeGlyphOrigins_),
    ComputeGlyphOrigins: Some(dwritefactory4_ComputeGlyphOrigins),
    IDWriteFactory5_CreateFontSetBuilder: Some(dwritefactory5_CreateFontSetBuilder),
    CreateInMemoryFontFileLoader: Some(dwritefactory5_CreateInMemoryFontFileLoader),
    CreateHttpFontFileLoader: Some(dwritefactory5_CreateHttpFontFileLoader),
    AnalyzeContainerType: Some(dwritefactory5_AnalyzeContainerType),
    UnpackFontFile: Some(dwritefactory5_UnpackFontFile),
    IDWriteFactory6_CreateFontFaceReference: Some(dwritefactory6_CreateFontFaceReference),
    CreateFontResource: Some(dwritefactory6_CreateFontResource),
    IDWriteFactory6_GetSystemFontSet: Some(dwritefactory6_GetSystemFontSet),
    IDWriteFactory6_GetSystemFontCollection: Some(dwritefactory6_GetSystemFontCollection),
    IDWriteFactory6_CreateFontCollectionFromFontSet: Some(dwritefactory6_CreateFontCollectionFromFontSet),
    IDWriteFactory6_CreateFontSetBuilder: Some(dwritefactory6_CreateFontSetBuilder),
    IDWriteFactory6_CreateTextFormat: Some(dwritefactory6_CreateTextFormat),
    IDWriteFactory7_GetSystemFontSet: Some(dwritefactory7_GetSystemFontSet),
    IDWriteFactory7_GetSystemFontCollection: Some(dwritefactory7_GetSystemFontCollection),
};

/// main.c:2219 `static const IDWriteFontDownloadQueueVtbl dwritefontdownloadqueue_vtbl`  (slot order: rust:types_amd64.rs)
pub static dwritefontdownloadqueue_vtbl: IDWriteFontDownloadQueueVtbl = IDWriteFontDownloadQueueVtbl {
    QueryInterface: Some(dwritefontdownloadqueue_QueryInterface),
    AddRef: Some(dwritefontdownloadqueue_AddRef),
    Release: Some(dwritefontdownloadqueue_Release),
    AddListener: Some(dwritefontdownloadqueue_AddListener),
    RemoveListener: Some(dwritefontdownloadqueue_RemoveListener),
    IsEmpty: Some(dwritefontdownloadqueue_IsEmpty),
    BeginDownload: Some(dwritefontdownloadqueue_BeginDownload),
    CancelDownload: Some(dwritefontdownloadqueue_CancelDownload),
    GetGenerationCount: Some(dwritefontdownloadqueue_GetGenerationCount),
};
