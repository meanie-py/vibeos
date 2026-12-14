// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_4E0416912D07: [u16; 3] = [0x0025u16, 0x0069, 0x0000];
pub static RUSTCONV_WSTR_A9EDBA2FC474: [u16; 3] = [0x0025u16, 0x0064, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut clsid_keyname: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"C\0L\0S\0I\0D\0\0\0") };

static mut author_valuename: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Author\0") };

static mut friendlyname_valuename: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"FriendlyName\0") };

static mut vendor_valuename: [WCHAR; 7] =
    unsafe { ::core::mem::transmute::<[u8; 14], [WCHAR; 7]>(*b"V\0e\0n\0d\0o\0r\0\0\0") };

static mut containerformat_valuename: [WCHAR; 16] = unsafe {
    ::core::mem::transmute::<[u8; 32], [WCHAR; 16]>(
        *b"C\0o\0n\0t\0a\0i\0n\0e\0r\0F\0o\0r\0m\0a\0t\0\0\0",
    )
};

static mut version_valuename: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"Version\0") };

static mut mimetypes_valuename: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"MimeTypes\0") };

static mut extensions_valuename: [::core::ffi::c_char; 15] =
    unsafe { ::core::mem::transmute::<[u8; 15], [::core::ffi::c_char; 15]>(*b"FileExtensions\0") };

static mut formats_keyname: [WCHAR; 8] =
    unsafe { ::core::mem::transmute::<[u8; 16], [WCHAR; 8]>(*b"F\0o\0r\0m\0a\0t\0s\0\0\0") };

static mut patterns_keyname: [WCHAR; 9] =
    unsafe { ::core::mem::transmute::<[u8; 18], [WCHAR; 9]>(*b"P\0a\0t\0t\0e\0r\0n\0s\0\0\0") };

static mut instance_keyname: [WCHAR; 9] =
    unsafe { ::core::mem::transmute::<[u8; 18], [WCHAR; 9]>(*b"I\0n\0s\0t\0a\0n\0c\0e\0\0\0") };

static mut clsid_valuename: [WCHAR; 6] =
    unsafe { ::core::mem::transmute::<[u8; 12], [WCHAR; 6]>(*b"C\0L\0S\0I\0D\0\0\0") };

static mut length_valuename: [::core::ffi::c_char; 7] =
    unsafe { ::core::mem::transmute::<[u8; 7], [::core::ffi::c_char; 7]>(*b"Length\0") };

static mut position_valuename: [::core::ffi::c_char; 9] =
    unsafe { ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"Position\0") };

static mut pattern_valuename: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"Pattern\0") };

static mut mask_valuename: [::core::ffi::c_char; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"Mask\0") };

static mut endofstream_valuename: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"EndOfStream\0") };

static mut pixelformats_keyname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"P\0i\0x\0e\0l\0F\0o\0r\0m\0a\0t\0s\0\0\0")
};

static mut metadataformat_valuename: [WCHAR; 15] = unsafe {
    ::core::mem::transmute::<[u8; 30], [WCHAR; 15]>(
        *b"M\0e\0t\0a\0d\0a\0t\0a\0F\0o\0r\0m\0a\0t\0\0\0",
    )
};

static mut specversion_valuename: [::core::ffi::c_char; 12] =
    unsafe { ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"SpecVersion\0") };

static mut requiresfullstream_valuename: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<[u8; 19], [::core::ffi::c_char; 19]>(*b"RequiresFullStream\0")
};

static mut supportspadding_valuename: [::core::ffi::c_char; 16] =
    unsafe { ::core::mem::transmute::<[u8; 16], [::core::ffi::c_char; 16]>(*b"SupportsPadding\0") };

static mut requiresfixedsize_valuename: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"FixedSize\0") };

static mut containers_keyname: [WCHAR; 11] = unsafe {
    ::core::mem::transmute::<[u8; 22], [WCHAR; 11]>(*b"C\0o\0n\0t\0a\0i\0n\0e\0r\0s\0\0\0")
};

static mut dataoffset_valuename: [::core::ffi::c_char; 11] =
    unsafe { ::core::mem::transmute::<[u8; 11], [::core::ffi::c_char; 11]>(*b"DataOffset\0") };

static mut bitsperpixel_valuename: [::core::ffi::c_char; 10] =
    unsafe { ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"BitLength\0") };

static mut channelcount_valuename: [::core::ffi::c_char; 13] =
    unsafe { ::core::mem::transmute::<[u8; 13], [::core::ffi::c_char; 13]>(*b"ChannelCount\0") };

static mut numericrepresentation_valuename: [::core::ffi::c_char; 22] = unsafe {
    ::core::mem::transmute::<[u8; 22], [::core::ffi::c_char; 22]>(*b"NumericRepresentation\0")
};

static mut supportstransparency_valuename: [::core::ffi::c_char; 21] = unsafe {
    ::core::mem::transmute::<[u8; 21], [::core::ffi::c_char; 21]>(*b"SupportsTransparency\0")
};

static mut channelmasks_keyname: [WCHAR; 13] = unsafe {
    ::core::mem::transmute::<[u8; 26], [WCHAR; 13]>(*b"C\0h\0a\0n\0n\0e\0l\0M\0a\0s\0k\0s\0\0\0")
};

static mut mask_all: [BYTE; 18] = [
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
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut bmp_magic: [BYTE; 2] = [
    0x42 as ::core::ffi::c_int as BYTE,
    0x4d as ::core::ffi::c_int as BYTE,
];

static mut bmp_formats: [*const GUID; 10] = unsafe {
    [
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat2bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        &raw const GUID_WICPixelFormat16bppBGR555,
        &raw const GUID_WICPixelFormat16bppBGR565,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat32bppBGR,
        &raw const GUID_WICPixelFormat32bppBGRA,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut bmp_patterns: [decoder_pattern; 2] = unsafe {
    [
        decoder_pattern {
            length: 2 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const bmp_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut dds_magic: [BYTE; 5] =
    unsafe { ::core::mem::transmute::<[u8; 5], [BYTE; 5]>(*b"DDS \0") };

static mut dds_formats: [*const GUID; 2] = unsafe {
    [
        &raw const GUID_WICPixelFormat32bppBGRA,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut dds_patterns: [decoder_pattern; 2] = unsafe {
    [
        decoder_pattern {
            length: 4 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const dds_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut gif87a_magic: [BYTE; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [BYTE; 6]>(*b"GIF87a") };

static mut gif89a_magic: [BYTE; 6] =
    unsafe { ::core::mem::transmute::<[u8; 6], [BYTE; 6]>(*b"GIF89a") };

static mut gif_formats: [*const GUID; 2] = unsafe {
    [
        &raw const GUID_WICPixelFormat8bppIndexed,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut gif_patterns: [decoder_pattern; 3] = unsafe {
    [
        decoder_pattern {
            length: 6 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const gif87a_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 6 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const gif89a_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut ico_magic: [BYTE; 4] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0o1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut ico_formats: [*const GUID; 2] = unsafe {
    [
        &raw const GUID_WICPixelFormat32bppBGRA,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut ico_patterns: [decoder_pattern; 2] = unsafe {
    [
        decoder_pattern {
            length: 4 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const ico_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut jpeg_magic: [BYTE; 2] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xd8 as ::core::ffi::c_int as BYTE,
];

static mut jpeg_formats: [*const GUID; 4] = unsafe {
    [
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat32bppCMYK,
        &raw const GUID_WICPixelFormat8bppGray,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut jpeg_patterns: [decoder_pattern; 2] = unsafe {
    [
        decoder_pattern {
            length: 2 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const jpeg_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut wmp_magic_v0: [BYTE; 4] = [
    0x49 as ::core::ffi::c_int as BYTE,
    0x49 as ::core::ffi::c_int as BYTE,
    0xbc as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut wmp_magic_v1: [BYTE; 4] = [
    0x49 as ::core::ffi::c_int as BYTE,
    0x49 as ::core::ffi::c_int as BYTE,
    0xbc as ::core::ffi::c_int as BYTE,
    0x1 as ::core::ffi::c_int as BYTE,
];

static mut wmp_formats: [*const GUID; 30] = unsafe {
    [
        &raw const GUID_WICPixelFormat128bppRGBAFixedPoint,
        &raw const GUID_WICPixelFormat128bppRGBAFloat,
        &raw const GUID_WICPixelFormat128bppRGBFloat,
        &raw const GUID_WICPixelFormat16bppBGR555,
        &raw const GUID_WICPixelFormat16bppBGR565,
        &raw const GUID_WICPixelFormat16bppGray,
        &raw const GUID_WICPixelFormat16bppGrayFixedPoint,
        &raw const GUID_WICPixelFormat16bppGrayHalf,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat24bppRGB,
        &raw const GUID_WICPixelFormat32bppBGR,
        &raw const GUID_WICPixelFormat32bppBGR101010,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat32bppCMYK,
        &raw const GUID_WICPixelFormat32bppGrayFixedPoint,
        &raw const GUID_WICPixelFormat32bppGrayFloat,
        &raw const GUID_WICPixelFormat32bppRGBE,
        &raw const GUID_WICPixelFormat40bppCMYKAlpha,
        &raw const GUID_WICPixelFormat48bppRGB,
        &raw const GUID_WICPixelFormat48bppRGBFixedPoint,
        &raw const GUID_WICPixelFormat48bppRGBHalf,
        &raw const GUID_WICPixelFormat64bppCMYK,
        &raw const GUID_WICPixelFormat64bppRGBA,
        &raw const GUID_WICPixelFormat64bppRGBAFixedPoint,
        &raw const GUID_WICPixelFormat64bppRGBAHalf,
        &raw const GUID_WICPixelFormat80bppCMYKAlpha,
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat96bppRGBFixedPoint,
        &raw const GUID_WICPixelFormatBlackWhite,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut wmp_patterns: [decoder_pattern; 3] = unsafe {
    [
        decoder_pattern {
            length: 4 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const wmp_magic_v0 as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 4 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const wmp_magic_v1 as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut png_magic: [BYTE; 8] = [
    137 as ::core::ffi::c_int as BYTE,
    80 as ::core::ffi::c_int as BYTE,
    78 as ::core::ffi::c_int as BYTE,
    71 as ::core::ffi::c_int as BYTE,
    13 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
    26 as ::core::ffi::c_int as BYTE,
    10 as ::core::ffi::c_int as BYTE,
];

static mut png_formats: [*const GUID; 14] = unsafe {
    [
        &raw const GUID_WICPixelFormatBlackWhite,
        &raw const GUID_WICPixelFormat2bppGray,
        &raw const GUID_WICPixelFormat4bppGray,
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat16bppGray,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat64bppRGBA,
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat2bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat48bppRGB,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut png_patterns: [decoder_pattern; 2] = unsafe {
    [
        decoder_pattern {
            length: 8 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const png_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut tiff_magic_le: [BYTE; 4] = [
    0x49 as ::core::ffi::c_int as BYTE,
    0x49 as ::core::ffi::c_int as BYTE,
    42 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut tiff_magic_be: [BYTE; 4] = [
    0x4d as ::core::ffi::c_int as BYTE,
    0x4d as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    42 as ::core::ffi::c_int as BYTE,
];

static mut tiff_decode_formats: [*const GUID; 22] = unsafe {
    [
        &raw const GUID_WICPixelFormatBlackWhite,
        &raw const GUID_WICPixelFormat4bppGray,
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat16bppGray,
        &raw const GUID_WICPixelFormat32bppGrayFloat,
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat2bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat32bppBGR,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat32bppPBGRA,
        &raw const GUID_WICPixelFormat48bppRGB,
        &raw const GUID_WICPixelFormat64bppRGBA,
        &raw const GUID_WICPixelFormat64bppPRGBA,
        &raw const GUID_WICPixelFormat32bppCMYK,
        &raw const GUID_WICPixelFormat64bppCMYK,
        &raw const GUID_WICPixelFormat96bppRGBFloat,
        &raw const GUID_WICPixelFormat128bppRGBAFloat,
        &raw const GUID_WICPixelFormat128bppPRGBAFloat,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut tiff_patterns: [decoder_pattern; 3] = unsafe {
    [
        decoder_pattern {
            length: 4 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const tiff_magic_le as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 4 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const tiff_magic_be as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut tga_footer_magic: [BYTE; 18] =
    unsafe { ::core::mem::transmute::<[u8; 18], [BYTE; 18]>(*b"TRUEVISION-XFILE.\0") };

static mut tga_indexed_magic: [BYTE; 18] = [
    0 as ::core::ffi::c_int as BYTE,
    1 as ::core::ffi::c_int as BYTE,
    1 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    8 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut tga_indexed_mask: [BYTE; 18] = [
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xf7 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xcf as ::core::ffi::c_int as BYTE,
];

static mut tga_truecolor_magic: [BYTE; 18] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    2 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut tga_truecolor_mask: [BYTE; 18] = [
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xf7 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0x87 as ::core::ffi::c_int as BYTE,
    0xc0 as ::core::ffi::c_int as BYTE,
];

static mut tga_grayscale_magic: [BYTE; 18] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    3 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    8 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut tga_grayscale_mask: [BYTE; 18] = [
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xf7 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xcf as ::core::ffi::c_int as BYTE,
];

static mut tga_formats: [*const GUID; 8] = unsafe {
    [
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat8bppIndexed,
        &raw const GUID_WICPixelFormat16bppGray,
        &raw const GUID_WICPixelFormat16bppBGR555,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat32bppPBGRA,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut tga_patterns: [decoder_pattern; 5] = unsafe {
    [
        decoder_pattern {
            length: 18 as DWORD,
            position: 18 as DWORD,
            pattern: &raw const tga_footer_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            endofstream: 1 as DWORD,
        },
        decoder_pattern {
            length: 18 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const tga_indexed_magic as *const BYTE,
            mask: &raw const tga_indexed_mask as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 18 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const tga_truecolor_magic as *const BYTE,
            mask: &raw const tga_truecolor_mask as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 18 as DWORD,
            position: 0 as DWORD,
            pattern: &raw const tga_grayscale_magic as *const BYTE,
            mask: &raw const tga_grayscale_mask as *const BYTE,
            endofstream: 0 as DWORD,
        },
        decoder_pattern {
            length: 0 as DWORD,
            position: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            endofstream: 0,
        },
    ]
};

static mut decoder_list: [regsvr_decoder; 10] = unsafe {
    [
        regsvr_decoder {
            clsid: &raw const CLSID_WICBmpDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"BMP Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatBmp,
            mimetypes: b"image/bmp\0" as *const u8 as LPCSTR,
            extensions: b".bmp,.dib,.rle\0" as *const u8 as LPCSTR,
            formats: &raw const bmp_formats as *const *const GUID,
            patterns: &raw const bmp_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICDdsDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"DDS Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatDds,
            mimetypes: b"image/vnd.ms-dds\0" as *const u8 as LPCSTR,
            extensions: b".dds\0" as *const u8 as LPCSTR,
            formats: &raw const dds_formats as *const *const GUID,
            patterns: &raw const dds_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICGifDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"GIF Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatGif,
            mimetypes: b"image/gif\0" as *const u8 as LPCSTR,
            extensions: b".gif\0" as *const u8 as LPCSTR,
            formats: &raw const gif_formats as *const *const GUID,
            patterns: &raw const gif_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICIcoDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"ICO Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatIco,
            mimetypes: b"image/vnd.microsoft.icon\0" as *const u8 as LPCSTR,
            extensions: b".ico\0" as *const u8 as LPCSTR,
            formats: &raw const ico_formats as *const *const GUID,
            patterns: &raw const ico_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICJpegDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"JPEG Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatJpeg,
            mimetypes: b"image/jpeg\0" as *const u8 as LPCSTR,
            extensions: b".jpg;.jpeg;.jfif\0" as *const u8 as LPCSTR,
            formats: &raw const jpeg_formats as *const *const GUID,
            patterns: &raw const jpeg_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICWmpDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"JPEG-XR Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatWmp,
            mimetypes: b"image/jxr\0" as *const u8 as LPCSTR,
            extensions: b".jxr;.hdp;.wdp\0" as *const u8 as LPCSTR,
            formats: &raw const wmp_formats as *const *const GUID,
            patterns: &raw const wmp_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICPngDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"PNG Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatPng,
            mimetypes: b"image/png\0" as *const u8 as LPCSTR,
            extensions: b".png\0" as *const u8 as LPCSTR,
            formats: &raw const png_formats as *const *const GUID,
            patterns: &raw const png_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WICTiffDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"TIFF Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatTiff,
            mimetypes: b"image/tiff\0" as *const u8 as LPCSTR,
            extensions: b".tif;.tiff\0" as *const u8 as LPCSTR,
            formats: &raw const tiff_decode_formats as *const *const GUID,
            patterns: &raw const tiff_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: &raw const CLSID_WineTgaDecoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"TGA Decoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorWine,
            container_format: &raw const GUID_WineContainerFormatTga,
            mimetypes: b"image/x-targa\0" as *const u8 as LPCSTR,
            extensions: b".tga;.tpic\0" as *const u8 as LPCSTR,
            formats: &raw const tga_formats as *const *const GUID,
            patterns: &raw const tga_patterns as *const decoder_pattern,
        },
        regsvr_decoder {
            clsid: ::core::ptr::null::<CLSID>(),
            author: ::core::ptr::null::<CHAR>(),
            friendlyname: ::core::ptr::null::<CHAR>(),
            version: ::core::ptr::null::<CHAR>(),
            vendor: ::core::ptr::null::<GUID>(),
            container_format: ::core::ptr::null::<GUID>(),
            mimetypes: ::core::ptr::null::<CHAR>(),
            extensions: ::core::ptr::null::<CHAR>(),
            formats: ::core::ptr::null::<*const GUID>(),
            patterns: ::core::ptr::null::<decoder_pattern>(),
        },
    ]
};

static mut bmp_encode_formats: [*const GUID; 9] = unsafe {
    [
        &raw const GUID_WICPixelFormat16bppBGR555,
        &raw const GUID_WICPixelFormat16bppBGR565,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat32bppBGR,
        &raw const GUID_WICPixelFormatBlackWhite,
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut png_encode_formats: [*const GUID; 15] = unsafe {
    [
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormatBlackWhite,
        &raw const GUID_WICPixelFormat2bppGray,
        &raw const GUID_WICPixelFormat4bppGray,
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat16bppGray,
        &raw const GUID_WICPixelFormat32bppBGR,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat48bppRGB,
        &raw const GUID_WICPixelFormat64bppRGBA,
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat2bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut tiff_encode_formats: [*const GUID; 13] = unsafe {
    [
        &raw const GUID_WICPixelFormatBlackWhite,
        &raw const GUID_WICPixelFormat4bppGray,
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat32bppPBGRA,
        &raw const GUID_WICPixelFormat48bppRGB,
        &raw const GUID_WICPixelFormat64bppRGBA,
        &raw const GUID_WICPixelFormat64bppPRGBA,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut encoder_list: [regsvr_encoder; 6] = unsafe {
    [
        regsvr_encoder {
            clsid: &raw const CLSID_WICBmpEncoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"BMP Encoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatBmp,
            mimetypes: b"image/bmp\0" as *const u8 as LPCSTR,
            extensions: b".bmp,.dib,.rle\0" as *const u8 as LPCSTR,
            formats: &raw const bmp_encode_formats as *const *const GUID,
        },
        regsvr_encoder {
            clsid: &raw const CLSID_WICGifEncoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"GIF Encoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatGif,
            mimetypes: b"image/gif\0" as *const u8 as LPCSTR,
            extensions: b".gif\0" as *const u8 as LPCSTR,
            formats: &raw const gif_formats as *const *const GUID,
        },
        regsvr_encoder {
            clsid: &raw const CLSID_WICJpegEncoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"JPEG Encoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatJpeg,
            mimetypes: b"image/jpeg\0" as *const u8 as LPCSTR,
            extensions: b".jpg;.jpeg;.jfif\0" as *const u8 as LPCSTR,
            formats: &raw const jpeg_formats as *const *const GUID,
        },
        regsvr_encoder {
            clsid: &raw const CLSID_WICPngEncoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"PNG Encoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatPng,
            mimetypes: b"image/png\0" as *const u8 as LPCSTR,
            extensions: b".png\0" as *const u8 as LPCSTR,
            formats: &raw const png_encode_formats as *const *const GUID,
        },
        regsvr_encoder {
            clsid: &raw const CLSID_WICTiffEncoder,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"TIFF Encoder\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            container_format: &raw const GUID_ContainerFormatTiff,
            mimetypes: b"image/tiff\0" as *const u8 as LPCSTR,
            extensions: b".tif;.tiff\0" as *const u8 as LPCSTR,
            formats: &raw const tiff_encode_formats as *const *const GUID,
        },
        regsvr_encoder {
            clsid: ::core::ptr::null::<CLSID>(),
            author: ::core::ptr::null::<CHAR>(),
            friendlyname: ::core::ptr::null::<CHAR>(),
            version: ::core::ptr::null::<CHAR>(),
            vendor: ::core::ptr::null::<GUID>(),
            container_format: ::core::ptr::null::<GUID>(),
            mimetypes: ::core::ptr::null::<CHAR>(),
            extensions: ::core::ptr::null::<CHAR>(),
            formats: ::core::ptr::null::<*const GUID>(),
        },
    ]
};

static mut converter_formats: [*const GUID; 25] = unsafe {
    [
        &raw const GUID_WICPixelFormat1bppIndexed,
        &raw const GUID_WICPixelFormat2bppIndexed,
        &raw const GUID_WICPixelFormat4bppIndexed,
        &raw const GUID_WICPixelFormat8bppIndexed,
        &raw const GUID_WICPixelFormatBlackWhite,
        &raw const GUID_WICPixelFormat2bppGray,
        &raw const GUID_WICPixelFormat4bppGray,
        &raw const GUID_WICPixelFormat8bppGray,
        &raw const GUID_WICPixelFormat16bppGray,
        &raw const GUID_WICPixelFormat16bppBGR555,
        &raw const GUID_WICPixelFormat16bppBGR565,
        &raw const GUID_WICPixelFormat16bppBGRA5551,
        &raw const GUID_WICPixelFormat24bppBGR,
        &raw const GUID_WICPixelFormat24bppRGB,
        &raw const GUID_WICPixelFormat32bppBGR,
        &raw const GUID_WICPixelFormat32bppRGB,
        &raw const GUID_WICPixelFormat32bppBGRA,
        &raw const GUID_WICPixelFormat32bppRGBA,
        &raw const GUID_WICPixelFormat32bppPBGRA,
        &raw const GUID_WICPixelFormat32bppPRGBA,
        &raw const GUID_WICPixelFormat32bppGrayFloat,
        &raw const GUID_WICPixelFormat48bppRGB,
        &raw const GUID_WICPixelFormat64bppRGBA,
        &raw const GUID_WICPixelFormat32bppCMYK,
        ::core::ptr::null::<GUID>(),
    ]
};

static mut converter_list: [regsvr_converter; 2] = unsafe {
    [
        regsvr_converter {
            clsid: &raw const CLSID_WICDefaultFormatConverter,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Default Pixel Format Converter\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            formats: &raw const converter_formats as *const *const GUID,
        },
        regsvr_converter {
            clsid: ::core::ptr::null::<CLSID>(),
            author: ::core::ptr::null::<CHAR>(),
            friendlyname: ::core::ptr::null::<CHAR>(),
            version: ::core::ptr::null::<CHAR>(),
            vendor: ::core::ptr::null::<GUID>(),
            formats: ::core::ptr::null::<*const GUID>(),
        },
    ]
};

static mut no_magic: [BYTE; 1] = [0 as ::core::ffi::c_int as BYTE];

static mut no_mask: [BYTE; 1] = [0 as ::core::ffi::c_int as BYTE];

static mut ifd_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 0 as DWORD,
            length: 1 as DWORD,
            pattern: &raw const no_magic as *const BYTE,
            mask: &raw const no_mask as *const BYTE,
            data_offset: 0 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut ifd_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatTiff,
            patterns: &raw const ifd_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut tEXt: [BYTE; 5] = unsafe { ::core::mem::transmute::<[u8; 5], [BYTE; 5]>(*b"tEXt\0") };

static mut pngtext_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 4 as DWORD,
            length: 4 as DWORD,
            pattern: &raw const tEXt as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 4 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut pngtext_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatPng,
            patterns: &raw const pngtext_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut gAMA: [BYTE; 5] = unsafe { ::core::mem::transmute::<[u8; 5], [BYTE; 5]>(*b"gAMA\0") };

static mut pnggama_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 4 as DWORD,
            length: 4 as DWORD,
            pattern: &raw const gAMA as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 4 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut pnggama_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatPng,
            patterns: &raw const pnggama_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut cHRM: [BYTE; 5] = unsafe { ::core::mem::transmute::<[u8; 5], [BYTE; 5]>(*b"cHRM\0") };

static mut pngchrm_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 4 as DWORD,
            length: 4 as DWORD,
            pattern: &raw const cHRM as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 4 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut pngchrm_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatPng,
            patterns: &raw const pngchrm_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut hIST: [BYTE; 5] = unsafe { ::core::mem::transmute::<[u8; 5], [BYTE; 5]>(*b"hIST\0") };

static mut pnghist_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 4 as DWORD,
            length: 4 as DWORD,
            pattern: &raw const hIST as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 4 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut pnghist_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatPng,
            patterns: &raw const pnghist_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut tIME: [BYTE; 5] = unsafe { ::core::mem::transmute::<[u8; 5], [BYTE; 5]>(*b"tIME\0") };

static mut pngtime_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 4 as DWORD,
            length: 4 as DWORD,
            pattern: &raw const tIME as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 4 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut pngtime_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatPng,
            patterns: &raw const pngtime_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut lsd_metadata_patterns: [metadata_pattern; 3] = unsafe {
    [
        metadata_pattern {
            position: 0 as DWORD,
            length: 6 as DWORD,
            pattern: &raw const gif87a_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 0 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 6 as DWORD,
            pattern: &raw const gif89a_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 0 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut lsd_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatGif,
            patterns: &raw const lsd_metadata_patterns as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut imd_magic: [BYTE; 1] = [0x2c as ::core::ffi::c_int as BYTE];

static mut imd_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 0 as DWORD,
            length: 1 as DWORD,
            pattern: &raw const imd_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 1 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut imd_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatGif,
            patterns: &raw const imd_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut gce_magic: [BYTE; 3] = [
    0x21 as ::core::ffi::c_int as BYTE,
    0xf9 as ::core::ffi::c_int as BYTE,
    0x4 as ::core::ffi::c_int as BYTE,
];

static mut gce_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 0 as DWORD,
            length: 3 as DWORD,
            pattern: &raw const gce_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 3 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut gce_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatGif,
            patterns: &raw const gce_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut ape_magic: [BYTE; 3] = [
    0x21 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xb as ::core::ffi::c_int as BYTE,
];

static mut ape_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 0 as DWORD,
            length: 3 as DWORD,
            pattern: &raw const ape_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 0 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut ape_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatGif,
            patterns: &raw const ape_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut gif_comment_magic: [BYTE; 2] = [
    0x21 as ::core::ffi::c_int as BYTE,
    0xfe as ::core::ffi::c_int as BYTE,
];

static mut gif_comment_metadata_pattern: [metadata_pattern; 2] = unsafe {
    [
        metadata_pattern {
            position: 0 as DWORD,
            length: 2 as DWORD,
            pattern: &raw const gif_comment_magic as *const BYTE,
            mask: &raw const mask_all as *const BYTE,
            data_offset: 0 as DWORD,
        },
        metadata_pattern {
            position: 0 as DWORD,
            length: 0,
            pattern: ::core::ptr::null::<BYTE>(),
            mask: ::core::ptr::null::<BYTE>(),
            data_offset: 0,
        },
    ]
};

static mut gif_comment_containers: [reader_containers; 2] = unsafe {
    [
        reader_containers {
            format: &raw const GUID_ContainerFormatGif,
            patterns: &raw const gif_comment_metadata_pattern as *const metadata_pattern,
        },
        reader_containers {
            format: ::core::ptr::null::<GUID>(),
            patterns: ::core::ptr::null::<metadata_pattern>(),
        },
    ]
};

static mut metadatareader_list: [regsvr_metadatareader; 13] = unsafe {
    [
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICUnknownMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Unknown Metadata Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatUnknown,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: ::core::ptr::null::<reader_containers>(),
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICIfdMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Ifd Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatIfd,
            requires_fullstream: 1 as DWORD,
            supports_padding: 1 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const ifd_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICPngChrmMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Chunk cHRM Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatChunkcHRM,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const pngchrm_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICPngGamaMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Chunk gAMA Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatChunkgAMA,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const pnggama_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICPngHistMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Chunk hIST Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatChunkhIST,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const pnghist_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICPngTextMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Chunk tEXt Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatChunktEXt,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const pngtext_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICPngTimeMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Chunk tIME Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatChunktIME,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const pngtime_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICLSDMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Logical Screen Descriptor Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatLSD,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const lsd_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICIMDMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Image Descriptor Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatIMD,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const imd_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICGCEMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Graphic Control Extension Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatGCE,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const gce_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICAPEMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Application Extension Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatAPE,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const ape_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: &raw const CLSID_WICGifCommentMetadataReader,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Comment Extension Reader\0" as *const u8 as LPCSTR,
            version: b"1.0.0.0\0" as *const u8 as LPCSTR,
            specversion: b"1.0.0.0\0" as *const u8 as LPCSTR,
            vendor: &raw const GUID_VendorMicrosoft,
            metadata_format: &raw const GUID_MetadataFormatGifComment,
            requires_fullstream: 0 as DWORD,
            supports_padding: 0 as DWORD,
            requires_fixedsize: 0 as DWORD,
            containers: &raw const gif_comment_containers as *const reader_containers,
        },
        regsvr_metadatareader {
            clsid: ::core::ptr::null::<CLSID>(),
            author: ::core::ptr::null::<CHAR>(),
            friendlyname: ::core::ptr::null::<CHAR>(),
            version: ::core::ptr::null::<CHAR>(),
            specversion: ::core::ptr::null::<CHAR>(),
            vendor: ::core::ptr::null::<GUID>(),
            metadata_format: ::core::ptr::null::<GUID>(),
            requires_fullstream: 0,
            supports_padding: 0,
            requires_fixedsize: 0,
            containers: ::core::ptr::null::<reader_containers>(),
        },
    ]
};

static mut channel_mask_1bit: [BYTE; 1] = [0x1 as ::core::ffi::c_int as BYTE];

static mut channel_mask_2bit: [BYTE; 1] = [0x3 as ::core::ffi::c_int as BYTE];

static mut channel_mask_4bit: [BYTE; 1] = [0xf as ::core::ffi::c_int as BYTE];

static mut channel_mask_8bit: [BYTE; 4] = [
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_8bit2: [BYTE; 4] = [
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_8bit3: [BYTE; 4] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_8bit4: [BYTE; 4] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_16bit: [BYTE; 8] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_16bit2: [BYTE; 8] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_16bit3: [BYTE; 8] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_16bit4: [BYTE; 8] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_32bit: [BYTE; 8] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_96bit1: [BYTE; 12] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_96bit2: [BYTE; 12] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_96bit3: [BYTE; 12] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_128bit1: [BYTE; 16] = [
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_128bit2: [BYTE; 16] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_128bit3: [BYTE; 16] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_128bit4: [BYTE; 16] = [
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
    0xff as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_5bit: [BYTE; 2] = [
    0x1f as ::core::ffi::c_int as BYTE,
    0 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_5bit2: [BYTE; 2] = [
    0xe0 as ::core::ffi::c_int as BYTE,
    0x3 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_5bit3: [BYTE; 2] = [
    0 as ::core::ffi::c_int as BYTE,
    0x7c as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_5bit4: [BYTE; 2] = [
    0 as ::core::ffi::c_int as BYTE,
    0x80 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_BGR565_2: [BYTE; 2] = [
    0xe0 as ::core::ffi::c_int as BYTE,
    0x7 as ::core::ffi::c_int as BYTE,
];

static mut channel_mask_BGR565_3: [BYTE; 2] = [
    0 as ::core::ffi::c_int as BYTE,
    0xf8 as ::core::ffi::c_int as BYTE,
];

static mut channel_masks_1bit: [*const BYTE; 1] =
    unsafe { [&raw const channel_mask_1bit as *const BYTE] };

static mut channel_masks_2bit: [*const BYTE; 1] =
    unsafe { [&raw const channel_mask_2bit as *const BYTE] };

static mut channel_masks_4bit: [*const BYTE; 1] =
    unsafe { [&raw const channel_mask_4bit as *const BYTE] };

static mut channel_masks_8bit: [*const BYTE; 4] = unsafe {
    [
        &raw const channel_mask_8bit as *const BYTE,
        &raw const channel_mask_8bit2 as *const BYTE,
        &raw const channel_mask_8bit3 as *const BYTE,
        &raw const channel_mask_8bit4 as *const BYTE,
    ]
};

static mut channel_masks_16bit: [*const BYTE; 4] = unsafe {
    [
        &raw const channel_mask_16bit as *const BYTE,
        &raw const channel_mask_16bit2 as *const BYTE,
        &raw const channel_mask_16bit3 as *const BYTE,
        &raw const channel_mask_16bit4 as *const BYTE,
    ]
};

static mut channel_masks_32bit: [*const BYTE; 1] =
    unsafe { [&raw const channel_mask_32bit as *const BYTE] };

static mut channel_masks_96bit: [*const BYTE; 3] = unsafe {
    [
        &raw const channel_mask_96bit1 as *const BYTE,
        &raw const channel_mask_96bit2 as *const BYTE,
        &raw const channel_mask_96bit3 as *const BYTE,
    ]
};

static mut channel_masks_128bit: [*const BYTE; 4] = unsafe {
    [
        &raw const channel_mask_128bit1 as *const BYTE,
        &raw const channel_mask_128bit2 as *const BYTE,
        &raw const channel_mask_128bit3 as *const BYTE,
        &raw const channel_mask_128bit4 as *const BYTE,
    ]
};

static mut channel_masks_BGRA5551: [*const BYTE; 4] = unsafe {
    [
        &raw const channel_mask_5bit as *const BYTE,
        &raw const channel_mask_5bit2 as *const BYTE,
        &raw const channel_mask_5bit3 as *const BYTE,
        &raw const channel_mask_5bit4 as *const BYTE,
    ]
};

static mut channel_masks_BGR565: [*const BYTE; 3] = unsafe {
    [
        &raw const channel_mask_5bit as *const BYTE,
        &raw const channel_mask_BGR565_2 as *const BYTE,
        &raw const channel_mask_BGR565_3 as *const BYTE,
    ]
};

static mut pixelformat_list: [regsvr_pixelformat; 30] = unsafe {
    [
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat1bppIndexed,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"1bpp Indexed\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 1 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_1bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationIndexed,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat2bppIndexed,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"2bpp Indexed\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 2 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_2bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationIndexed,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat4bppIndexed,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"4bpp Indexed\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 4 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_4bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationIndexed,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat8bppIndexed,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"8bpp Indexed\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 8 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationIndexed,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormatBlackWhite,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"Black and White\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 1 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_1bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat2bppGray,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"2bpp Grayscale\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 2 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_2bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat4bppGray,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"4bpp Grayscale\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 4 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_4bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat8bppGray,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"8bpp Grayscale\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 8 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat16bppGray,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"16bpp Grayscale\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 16 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_16bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat16bppBGR555,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"16bpp BGR555\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 16 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_BGRA5551 as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat16bppBGR565,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"16bpp BGR565\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 16 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_BGR565 as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat16bppBGRA5551,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"16bpp BGRA5551\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 16 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_BGRA5551 as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat24bppBGR,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"24bpp BGR\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 24 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat24bppRGB,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"24bpp RGB\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 24 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppBGR,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp BGR\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppRGB,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp RGB\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppBGRA,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp BGRA\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppRGBA,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp RGBA\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppPBGRA,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp PBGRA\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppPRGBA,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp PRGBA\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppGrayFloat,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp GrayFloat\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 1 as UINT,
            channelmasks: &raw const channel_masks_32bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationFloat,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat48bppRGB,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"48bpp RGB\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 48 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_16bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat64bppRGBA,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"64bpp RGBA\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 64 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_16bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat64bppPRGBA,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"64bpp PRGBA\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 64 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_16bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat32bppCMYK,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"32bpp CMYK\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 32 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_8bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat64bppCMYK,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"64bpp CMYK\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 64 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_16bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationUnsignedInteger,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat96bppRGBFloat,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"96bpp RGBFloat\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 96 as UINT,
            channelcount: 3 as UINT,
            channelmasks: &raw const channel_masks_96bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationFloat,
            supportsalpha: 0 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat128bppRGBAFloat,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"128bpp RGBAFloat\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 128 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_128bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationFloat,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: &raw const GUID_WICPixelFormat128bppPRGBAFloat,
            author: b"The Wine Project\0" as *const u8 as LPCSTR,
            friendlyname: b"128bpp PRGBAFloat\0" as *const u8 as LPCSTR,
            version: ::core::ptr::null::<CHAR>(),
            vendor: &raw const GUID_VendorMicrosoft,
            bitsperpixel: 128 as UINT,
            channelcount: 4 as UINT,
            channelmasks: &raw const channel_masks_128bit as *const *const BYTE,
            numericrepresentation: WICPixelFormatNumericRepresentationFloat,
            supportsalpha: 1 as UINT,
        },
        regsvr_pixelformat {
            clsid: ::core::ptr::null::<CLSID>(),
            author: ::core::ptr::null::<CHAR>(),
            friendlyname: ::core::ptr::null::<CHAR>(),
            version: ::core::ptr::null::<CHAR>(),
            vendor: ::core::ptr::null::<GUID>(),
            bitsperpixel: 0,
            channelcount: 0,
            channelmasks: ::core::ptr::null::<*const BYTE>(),
            numericrepresentation: WICPixelFormatNumericRepresentationUnspecified,
            supportsalpha: 0,
        },
    ]
};

static mut category_list: [regsvr_category; 6] = unsafe {
    [
        regsvr_category {
            clsid: &raw const CATID_WICBitmapDecoders,
        },
        regsvr_category {
            clsid: &raw const CATID_WICBitmapEncoders,
        },
        regsvr_category {
            clsid: &raw const CATID_WICFormatConverters,
        },
        regsvr_category {
            clsid: &raw const CATID_WICMetadataReader,
        },
        regsvr_category {
            clsid: &raw const CATID_WICPixelFormats,
        },
        regsvr_category {
            clsid: ::core::ptr::null::<CLSID>(),
        },
    ]
};

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct decoder_pattern {
    pub length: DWORD,
    pub position: DWORD,
    pub pattern: *const BYTE,
    pub mask: *const BYTE,
    pub endofstream: DWORD,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct regsvr_decoder {
    pub clsid: *const CLSID,
    pub author: LPCSTR,
    pub friendlyname: LPCSTR,
    pub version: LPCSTR,
    pub vendor: *const GUID,
    pub container_format: *const GUID,
    pub mimetypes: LPCSTR,
    pub extensions: LPCSTR,
    pub formats: *const *const GUID,
    pub patterns: *const decoder_pattern,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct regsvr_encoder {
    pub clsid: *const CLSID,
    pub author: LPCSTR,
    pub friendlyname: LPCSTR,
    pub version: LPCSTR,
    pub vendor: *const GUID,
    pub container_format: *const GUID,
    pub mimetypes: LPCSTR,
    pub extensions: LPCSTR,
    pub formats: *const *const GUID,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct regsvr_converter {
    pub clsid: *const CLSID,
    pub author: LPCSTR,
    pub friendlyname: LPCSTR,
    pub version: LPCSTR,
    pub vendor: *const GUID,
    pub formats: *const *const GUID,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct metadata_pattern {
    pub position: DWORD,
    pub length: DWORD,
    pub pattern: *const BYTE,
    pub mask: *const BYTE,
    pub data_offset: DWORD,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct reader_containers {
    pub format: *const GUID,
    pub patterns: *const metadata_pattern,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct regsvr_metadatareader {
    pub clsid: *const CLSID,
    pub author: LPCSTR,
    pub friendlyname: LPCSTR,
    pub version: LPCSTR,
    pub specversion: LPCSTR,
    pub vendor: *const GUID,
    pub metadata_format: *const GUID,
    pub requires_fullstream: DWORD,
    pub supports_padding: DWORD,
    pub requires_fixedsize: DWORD,
    pub containers: *const reader_containers,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct regsvr_pixelformat {
    pub clsid: *const CLSID,
    pub author: LPCSTR,
    pub friendlyname: LPCSTR,
    pub version: LPCSTR,
    pub vendor: *const GUID,
    pub bitsperpixel: UINT,
    pub channelcount: UINT,
    pub channelmasks: *const *const BYTE,
    pub numericrepresentation: WICPixelFormatNumericRepresentation,
    pub supportsalpha: UINT,
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub struct regsvr_category {
    pub clsid: *const CLSID,
}

unsafe extern "C" fn register_decoders(mut list: *const regsvr_decoder) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS as i32);
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut decoders_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();
    'error_return: {
        'error_close_coclass_key: {
            res = RegCreateKeyExW(
                HKEY_CLASSES_ROOT,
                &raw const clsid_keyname as LPCWSTR,
                0,
                core::ptr::null_mut(),
                0,
                (KEY_READ | KEY_WRITE) as REGSAM,
                core::ptr::null_mut(),
                &raw mut coclass_key,
                core::ptr::null_mut(),
            ) as LONG;
            if res == (ERROR_SUCCESS as LONG) {
                StringFromGUID2(
                    &raw const CATID_WICBitmapDecoders,
                    &raw mut buf as LPOLESTR,
                    39,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    &raw mut buf as *mut WCHAR as LPCWSTR,
                    0,
                    core::ptr::null_mut(),
                    0,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut(),
                    &raw mut decoders_key,
                    core::ptr::null_mut(),
                ) as LONG;
                if res == (ERROR_SUCCESS as LONG) {
                    res = RegCreateKeyExW(
                        decoders_key,
                        &raw const instance_keyname as LPCWSTR,
                        0,
                        core::ptr::null_mut(),
                        0,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        &raw mut instance_key,
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_coclass_key;
                    }
                }
                if res != (ERROR_SUCCESS as LONG) {
                    RegCloseKey(coclass_key);
                }
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'error_return;
            }

            while res == (ERROR_SUCCESS as LONG) && !(*list).clsid.is_null() {
                let mut clsid_key: HKEY = core::ptr::null_mut();
                let mut instance_clsid_key: HKEY = core::ptr::null_mut();

                'error_close_clsid_key: {
                    StringFromGUID2((*list).clsid, &raw mut buf as LPOLESTR, 39);
                    res = RegCreateKeyExW(
                        coclass_key,
                        &raw mut buf as *mut WCHAR as LPCWSTR,
                        0,
                        core::ptr::null_mut(),
                        0,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        &raw mut clsid_key,
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_coclass_key;
                    }

                    StringFromGUID2((*list).clsid, &raw mut buf as LPOLESTR, 39);
                    res = RegCreateKeyExW(
                        instance_key,
                        &raw mut buf as *mut WCHAR as LPCWSTR,
                        0,
                        core::ptr::null_mut(),
                        0,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        &raw mut instance_clsid_key,
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res == (ERROR_SUCCESS as LONG) {
                        res = RegSetValueExW(
                            instance_clsid_key,
                            &raw const clsid_valuename as LPCWSTR,
                            0,
                            REG_SZ,
                            &raw mut buf as *mut WCHAR as *const BYTE,
                            78,
                        ) as LONG;
                        RegCloseKey(instance_clsid_key);
                    }
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_clsid_key;
                    }

                    if !(*list).author.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const author_valuename as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).author as *const BYTE,
                            (strlen((*list).author as *const ::core::ffi::c_char)
                                + 1) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).friendlyname.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const friendlyname_valuename as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).friendlyname as *const BYTE,
                            (strlen((*list).friendlyname as *const ::core::ffi::c_char)
                                + 1) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).vendor.is_null() {
                        StringFromGUID2((*list).vendor, &raw mut buf as LPOLESTR, 39);
                        res = RegSetValueExW(
                            clsid_key,
                            &raw const vendor_valuename as LPCWSTR,
                            0,
                            REG_SZ,
                            &raw mut buf as *mut WCHAR as *const BYTE,
                            78,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).container_format.is_null() {
                        StringFromGUID2((*list).container_format, &raw mut buf as LPOLESTR, 39);
                        res = RegSetValueExW(
                            clsid_key,
                            &raw const containerformat_valuename as LPCWSTR,
                            0,
                            REG_SZ,
                            &raw mut buf as *mut WCHAR as *const BYTE,
                            78,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).version.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const version_valuename as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).version as *const BYTE,
                            (strlen((*list).version as *const ::core::ffi::c_char)
                                + 1) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).mimetypes.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const mimetypes_valuename as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).mimetypes as *const BYTE,
                            (strlen((*list).mimetypes as *const ::core::ffi::c_char)
                                + 1) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).extensions.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const extensions_valuename as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).extensions as *const BYTE,
                            (strlen((*list).extensions as *const ::core::ffi::c_char)
                                + 1) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).formats.is_null() {
                        let mut formats_key: HKEY = core::ptr::null_mut();
                        let mut format: *const *const GUID = core::ptr::null();

                        res = RegCreateKeyExW(
                            clsid_key,
                            &raw const formats_keyname as LPCWSTR,
                            0,
                            core::ptr::null_mut(),
                            0,
                            (KEY_READ | KEY_WRITE) as REGSAM,
                            core::ptr::null_mut(),
                            &raw mut formats_key,
                            core::ptr::null_mut(),
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                        format = (*list).formats;
                        while !(*format).is_null() {
                            let mut format_key: HKEY = core::ptr::null_mut();
                            StringFromGUID2(*format, &raw mut buf as LPOLESTR, 39);
                            res = RegCreateKeyExW(
                                formats_key,
                                &raw mut buf as *mut WCHAR as LPCWSTR,
                                0,
                                core::ptr::null_mut(),
                                0,
                                (KEY_READ | KEY_WRITE) as REGSAM,
                                core::ptr::null_mut(),
                                &raw mut format_key,
                                core::ptr::null_mut(),
                            ) as LONG;
                            if res != (ERROR_SUCCESS as LONG) {
                                break;
                            }
                            RegCloseKey(format_key);
                            format = format.offset(1);
                        }
                        RegCloseKey(formats_key);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).patterns.is_null() {
                        let mut patterns_key: HKEY = core::ptr::null_mut();
                        let mut i: ::core::ffi::c_int = 0;

                        res = RegCreateKeyExW(
                            clsid_key,
                            &raw const patterns_keyname as LPCWSTR,
                            0,
                            core::ptr::null_mut(),
                            0,
                            (KEY_READ | KEY_WRITE) as REGSAM,
                            core::ptr::null_mut(),
                            &raw mut patterns_key,
                            core::ptr::null_mut(),
                        ) as LONG;
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                        i = 0 as ::core::ffi::c_int;
                        while (*(*list).patterns.offset(i as isize)).length != 0 {
                            let mut pattern_key: HKEY = core::ptr::null_mut();
                            swprintf(
                                &raw mut buf as *mut WCHAR as *mut wchar_t,
                                39,
                                RUSTCONV_WSTR_4E0416912D07.as_ptr(),
                                i,
                            );
                            res = RegCreateKeyExW(
                                patterns_key,
                                &raw mut buf as *mut WCHAR as LPCWSTR,
                                0,
                                core::ptr::null_mut(),
                                0,
                                (KEY_READ | KEY_WRITE) as REGSAM,
                                core::ptr::null_mut(),
                                &raw mut pattern_key,
                                core::ptr::null_mut(),
                            ) as LONG;
                            if res != (ERROR_SUCCESS as LONG) {
                                break;
                            }
                            res = RegSetValueExA(
                                pattern_key,
                                &raw const length_valuename as LPCSTR,
                                0,
                                REG_DWORD,
                                &raw const (*(*list).patterns.offset(i as isize)).length as *const BYTE,
                                4,
                            ) as LONG;
                            if res == (ERROR_SUCCESS as LONG) {
                                res = RegSetValueExA(
                                    pattern_key,
                                    &raw const position_valuename as LPCSTR,
                                    0,
                                    REG_DWORD,
                                    &raw const (*(*list).patterns.offset(i as isize)).position as *const BYTE,
                                    4,
                                ) as LONG;
                            }
                            if res == (ERROR_SUCCESS as LONG) {
                                res = RegSetValueExA(
                                    pattern_key,
                                    &raw const pattern_valuename as LPCSTR,
                                    0,
                                    REG_BINARY,
                                    (*(*list).patterns.offset(i as isize)).pattern,
                                    (*(*list).patterns.offset(i as isize)).length,
                                ) as LONG;
                            }
                            if res == (ERROR_SUCCESS as LONG) {
                                res = RegSetValueExA(
                                    pattern_key,
                                    &raw const mask_valuename as LPCSTR,
                                    0,
                                    REG_BINARY,
                                    (*(*list).patterns.offset(i as isize)).mask,
                                    (*(*list).patterns.offset(i as isize)).length,
                                ) as LONG;
                            }
                            if res == (ERROR_SUCCESS as LONG) {
                                res = RegSetValueExA(
                                    pattern_key,
                                    &raw const endofstream_valuename as LPCSTR,
                                    0,
                                    REG_DWORD,
                                    &raw const (*(*list).patterns.offset(i as isize)).endofstream as *const BYTE,
                                    4,
                                ) as LONG;
                            }
                            RegCloseKey(pattern_key);
                            i += 1;
                        }
                        RegCloseKey(patterns_key);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }
                }
                RegCloseKey(clsid_key);
                list = list.offset(1);
            }
        }
        RegCloseKey(instance_key);
        RegCloseKey(decoders_key);
        RegCloseKey(coclass_key);
    }
    return if res != (ERROR_SUCCESS as LONG) {
        HRESULT_FROM_WIN32!(res as DWORD)
    } else {
        S_OK
    };
}

unsafe extern "C" fn unregister_decoders(mut list: *const regsvr_decoder) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS as i32);
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut decoders_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    'ret: {
        'close: {
            res = RegOpenKeyExW(
                HKEY_CLASSES_ROOT as HKEY,
                core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
                0 as DWORD,
                (KEY_READ | KEY_WRITE) as REGSAM,
                core::ptr::addr_of_mut!(coclass_key),
            ) as LONG;
            if res == (ERROR_FILE_NOT_FOUND as LONG) {
                return S_OK;
            }

            if res == (ERROR_SUCCESS as LONG) {
                StringFromGUID2(
                    core::ptr::addr_of!(CATID_WICBitmapDecoders),
                    core::ptr::addr_of_mut!(buf) as LPOLESTR,
                    39 as INT,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                    0 as DWORD,
                    core::ptr::null_mut(),
                    0 as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(decoders_key),
                    core::ptr::null_mut(),
                ) as LONG;
                if res == (ERROR_SUCCESS as LONG) {
                    res = RegCreateKeyExW(
                        decoders_key,
                        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
                        0 as DWORD,
                        core::ptr::null_mut(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(instance_key),
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close;
                    }
                }
                if res != (ERROR_SUCCESS as LONG) {
                    RegCloseKey(coclass_key);
                }
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'ret;
            }

            while res == (ERROR_SUCCESS as LONG) && !(*list).clsid.is_null() {
                StringFromGUID2(
                    (*list).clsid as *const GUID,
                    core::ptr::addr_of_mut!(buf) as LPOLESTR,
                    39 as INT,
                );

                res = RegDeleteTreeW(
                    coclass_key,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                ) as LONG;
                if res == (ERROR_FILE_NOT_FOUND as LONG) {
                    res = (ERROR_SUCCESS as i32);
                }
                if res != (ERROR_SUCCESS as LONG) {
                    break 'close;
                }

                res = RegDeleteTreeW(
                    instance_key,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                ) as LONG;
                if res == (ERROR_FILE_NOT_FOUND as LONG) {
                    res = (ERROR_SUCCESS as i32);
                }
                if res != (ERROR_SUCCESS as LONG) {
                    break 'close;
                }

                list = list.add(1);
            }
        }

        // error_close_coclass_key:
        RegCloseKey(instance_key);
        RegCloseKey(decoders_key);
        RegCloseKey(coclass_key);
    }
    // error_return:
    return if res != (ERROR_SUCCESS as LONG) {
        HRESULT_FROM_WIN32!(res as u32)
    } else {
        S_OK
    };
}

unsafe extern "C" fn register_encoders(mut list: *const regsvr_encoder) -> HRESULT {
    let mut res: LONG = ERROR_SUCCESS as LONG;
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0 as WCHAR; 39];
    let mut encoders_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    'error_return: {
        'error_close_coclass_key: {
            res = RegCreateKeyExW(
                HKEY_CLASSES_ROOT as HKEY,
                core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
                0 as DWORD,
                core::ptr::null_mut(),
                0 as DWORD,
                (KEY_READ | KEY_WRITE) as REGSAM,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(coclass_key),
                core::ptr::null_mut(),
            ) as LONG;
            if res == ERROR_SUCCESS as LONG {
                StringFromGUID2(
                    core::ptr::addr_of!(CATID_WICBitmapEncoders),
                    buf.as_mut_ptr() as LPOLESTR,
                    39 as INT,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    buf.as_mut_ptr() as LPCWSTR,
                    0 as DWORD,
                    core::ptr::null_mut(),
                    0 as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(encoders_key),
                    core::ptr::null_mut(),
                ) as LONG;
                if res == ERROR_SUCCESS as LONG {
                    res = RegCreateKeyExW(
                        encoders_key,
                        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
                        0 as DWORD,
                        core::ptr::null_mut(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(instance_key),
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != ERROR_SUCCESS as LONG {
                        break 'error_close_coclass_key;
                    }
                }
                if res != ERROR_SUCCESS as LONG {
                    RegCloseKey(coclass_key);
                }
            }
            if res != ERROR_SUCCESS as LONG {
                break 'error_return;
            }

            while res == ERROR_SUCCESS as LONG && !(*list).clsid.is_null() {
                let mut clsid_key: HKEY = core::ptr::null_mut();
                let mut instance_clsid_key: HKEY = core::ptr::null_mut();

                'error_close_clsid_key: {
                    StringFromGUID2(
                        (*list).clsid as *const GUID,
                        buf.as_mut_ptr() as LPOLESTR,
                        39 as INT,
                    );
                    res = RegCreateKeyExW(
                        coclass_key,
                        buf.as_mut_ptr() as LPCWSTR,
                        0 as DWORD,
                        core::ptr::null_mut(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(clsid_key),
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != ERROR_SUCCESS as LONG {
                        break 'error_close_coclass_key;
                    }

                    StringFromGUID2(
                        (*list).clsid as *const GUID,
                        buf.as_mut_ptr() as LPOLESTR,
                        39 as INT,
                    );
                    res = RegCreateKeyExW(
                        instance_key,
                        buf.as_mut_ptr() as LPCWSTR,
                        0 as DWORD,
                        core::ptr::null_mut(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(instance_clsid_key),
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res == ERROR_SUCCESS as LONG {
                        res = RegSetValueExW(
                            instance_clsid_key,
                            core::ptr::addr_of!(clsid_valuename) as LPCWSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            buf.as_mut_ptr() as *const BYTE,
                            78 as DWORD,
                        ) as LONG;
                        RegCloseKey(instance_clsid_key);
                    }
                    if res != ERROR_SUCCESS as LONG {
                        break 'error_close_clsid_key;
                    }

                    if !(*list).author.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(author_valuename) as LPCSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            (*list).author as *const BYTE,
                            (strlen((*list).author as *const ::core::ffi::c_char)
                                + 1 as usize) as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).friendlyname.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(friendlyname_valuename) as LPCSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            (*list).friendlyname as *const BYTE,
                            (strlen((*list).friendlyname as *const ::core::ffi::c_char)
                                + 1 as usize) as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).vendor.is_null() {
                        StringFromGUID2(
                            (*list).vendor,
                            buf.as_mut_ptr() as LPOLESTR,
                            39 as INT,
                        );
                        res = RegSetValueExW(
                            clsid_key,
                            core::ptr::addr_of!(vendor_valuename) as LPCWSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            buf.as_mut_ptr() as *const BYTE,
                            78 as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).container_format.is_null() {
                        StringFromGUID2(
                            (*list).container_format,
                            buf.as_mut_ptr() as LPOLESTR,
                            39 as INT,
                        );
                        res = RegSetValueExW(
                            clsid_key,
                            core::ptr::addr_of!(containerformat_valuename) as LPCWSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            buf.as_mut_ptr() as *const BYTE,
                            78 as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).version.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(version_valuename) as LPCSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            (*list).version as *const BYTE,
                            (strlen((*list).version as *const ::core::ffi::c_char)
                                + 1 as usize) as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).mimetypes.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(mimetypes_valuename) as LPCSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            (*list).mimetypes as *const BYTE,
                            (strlen((*list).mimetypes as *const ::core::ffi::c_char)
                                + 1 as usize) as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).extensions.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(extensions_valuename) as LPCSTR,
                            0 as DWORD,
                            REG_SZ as DWORD,
                            (*list).extensions as *const BYTE,
                            (strlen((*list).extensions as *const ::core::ffi::c_char)
                                + 1 as usize) as DWORD,
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).formats.is_null() {
                        let mut formats_key: HKEY = core::ptr::null_mut();
                        let mut format: *const *const GUID = core::ptr::null();

                        res = RegCreateKeyExW(
                            clsid_key,
                            core::ptr::addr_of!(formats_keyname) as LPCWSTR,
                            0 as DWORD,
                            core::ptr::null_mut(),
                            0 as DWORD,
                            (KEY_READ | KEY_WRITE) as REGSAM,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(formats_key),
                            core::ptr::null_mut(),
                        ) as LONG;
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }

                        format = (*list).formats;
                        while !(*format).is_null() {
                            let mut format_key: HKEY = core::ptr::null_mut();

                            StringFromGUID2(
                                *format,
                                buf.as_mut_ptr() as LPOLESTR,
                                39 as INT,
                            );
                            res = RegCreateKeyExW(
                                formats_key,
                                buf.as_mut_ptr() as LPCWSTR,
                                0 as DWORD,
                                core::ptr::null_mut(),
                                0 as DWORD,
                                (KEY_READ | KEY_WRITE) as REGSAM,
                                core::ptr::null_mut(),
                                core::ptr::addr_of_mut!(format_key),
                                core::ptr::null_mut(),
                            ) as LONG;
                            if res != ERROR_SUCCESS as LONG {
                                break;
                            }
                            RegCloseKey(format_key);
                            format = format.offset(1);
                        }
                        RegCloseKey(formats_key);
                        if res != ERROR_SUCCESS as LONG {
                            break 'error_close_clsid_key;
                        }
                    }
                }
                // error_close_clsid_key:
                RegCloseKey(clsid_key);
                list = list.offset(1);
            }
        }
        // error_close_coclass_key:
        RegCloseKey(instance_key);
        RegCloseKey(encoders_key);
        RegCloseKey(coclass_key);
    }
    // error_return:
    return if res != ERROR_SUCCESS as LONG {
        HRESULT_FROM_WIN32!(res)
    } else {
        S_OK as HRESULT
    };
}

unsafe extern "C" fn unregister_encoders(mut list: *const regsvr_encoder) -> HRESULT {
    let mut res: LONG = ERROR_SUCCESS as LONG;
    let mut coclass_key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut buf: [WCHAR; 39 as usize] = [0; 39 as usize];
    let mut encoders_key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut instance_key: HKEY = core::ptr::null_mut::<HKEY__>();

    'error_return: {
        'error_close_coclass_key: {
            res = RegOpenKeyExW(
                HKEY_CLASSES_ROOT,
                core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
                0 as DWORD,
                (KEY_READ | KEY_WRITE) as REGSAM,
                core::ptr::addr_of_mut!(coclass_key),
            ) as LONG;
            if res == ERROR_FILE_NOT_FOUND as LONG {
                return S_OK;
            }

            if res == ERROR_SUCCESS as LONG {
                StringFromGUID2(
                    core::ptr::addr_of!(CATID_WICBitmapEncoders),
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPOLESTR,
                    39 as INT,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                    0 as DWORD,
                    core::ptr::null_mut::<WCHAR>(),
                    0 as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                    core::ptr::addr_of_mut!(encoders_key),
                    core::ptr::null_mut::<DWORD>(),
                ) as LONG;
                if res == ERROR_SUCCESS as LONG {
                    res = RegCreateKeyExW(
                        encoders_key,
                        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
                        0 as DWORD,
                        core::ptr::null_mut::<WCHAR>(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                        core::ptr::addr_of_mut!(instance_key),
                        core::ptr::null_mut::<DWORD>(),
                    ) as LONG;
                    if res != ERROR_SUCCESS as LONG {
                        break 'error_close_coclass_key;
                    }
                }
                if res != ERROR_SUCCESS as LONG {
                    RegCloseKey(coclass_key);
                }
            }
            if res != ERROR_SUCCESS as LONG {
                break 'error_return;
            }

            while res == ERROR_SUCCESS as LONG && !(*list).clsid.is_null() {
                StringFromGUID2(
                    (*list).clsid,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPOLESTR,
                    39 as INT,
                );

                res = RegDeleteTreeW(
                    coclass_key,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                ) as LONG;
                if res == ERROR_FILE_NOT_FOUND as LONG {
                    res = ERROR_SUCCESS as LONG;
                }
                if res != ERROR_SUCCESS as LONG {
                    break 'error_close_coclass_key;
                }

                res = RegDeleteTreeW(
                    instance_key,
                    core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                ) as LONG;
                if res == ERROR_FILE_NOT_FOUND as LONG {
                    res = ERROR_SUCCESS as LONG;
                }
                if res != ERROR_SUCCESS as LONG {
                    break 'error_close_coclass_key;
                }

                list = list.offset(1);
            }
        }

        RegCloseKey(instance_key);
        RegCloseKey(encoders_key);
        RegCloseKey(coclass_key);
    }

    return if res != ERROR_SUCCESS as LONG {
        HRESULT_FROM_WIN32!(res as u32)
    } else {
        S_OK
    };
}

unsafe extern "C" fn register_converters(mut list: *const regsvr_converter) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS as i32);
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut converters_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    'error_return: {
        'error_close_coclass_key: {
            res = RegCreateKeyExW(HKEY_CLASSES_ROOT, core::ptr::addr_of!(clsid_keyname) as LPCWSTR, 0, core::ptr::null_mut(), 0,
                KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(coclass_key), core::ptr::null_mut());
            if res == (ERROR_SUCCESS as LONG) {
                StringFromGUID2(core::ptr::addr_of!(CATID_WICFormatConverters), core::ptr::addr_of_mut!(buf) as LPOLESTR, 39);
                res = RegCreateKeyExW(coclass_key, core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR, 0, core::ptr::null_mut(), 0,
                    KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(converters_key), core::ptr::null_mut());
                if res == (ERROR_SUCCESS as LONG) {
                    res = RegCreateKeyExW(converters_key, core::ptr::addr_of!(instance_keyname) as LPCWSTR, 0, core::ptr::null_mut(), 0,
                        KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(instance_key), core::ptr::null_mut());
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_coclass_key;
                    }
                }
                if res != (ERROR_SUCCESS as LONG) {
                    RegCloseKey(coclass_key);
                }
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'error_return;
            }

            while res == (ERROR_SUCCESS as LONG) && !(*list).clsid.is_null() {
                let mut clsid_key: HKEY = core::ptr::null_mut();
                let mut instance_clsid_key: HKEY = core::ptr::null_mut();

                'error_close_clsid_key: {
                    StringFromGUID2((*list).clsid, core::ptr::addr_of_mut!(buf) as LPOLESTR, 39);
                    res = RegCreateKeyExW(coclass_key, core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR, 0, core::ptr::null_mut(), 0,
                        KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(clsid_key), core::ptr::null_mut());
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_coclass_key;
                    }

                    StringFromGUID2((*list).clsid, core::ptr::addr_of_mut!(buf) as LPOLESTR, 39);
                    res = RegCreateKeyExW(instance_key, core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR, 0, core::ptr::null_mut(), 0,
                        KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(instance_clsid_key), core::ptr::null_mut());
                    if res == (ERROR_SUCCESS as LONG) {
                        res = RegSetValueExW(instance_clsid_key, core::ptr::addr_of!(clsid_valuename) as LPCWSTR, 0, REG_SZ,
                            core::ptr::addr_of_mut!(buf) as *mut WCHAR as *const BYTE, 78);
                        RegCloseKey(instance_clsid_key);
                    }
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_clsid_key;
                    }

                    if !(*list).author.is_null() {
                        res = RegSetValueExA(clsid_key, core::ptr::addr_of!(author_valuename) as LPCSTR, 0, REG_SZ,
                            (*list).author as *const BYTE,
                            (strlen((*list).author as *const core::ffi::c_char) + 1) as DWORD);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).friendlyname.is_null() {
                        res = RegSetValueExA(clsid_key, core::ptr::addr_of!(friendlyname_valuename) as LPCSTR, 0, REG_SZ,
                            (*list).friendlyname as *const BYTE,
                            (strlen((*list).friendlyname as *const core::ffi::c_char) + 1) as DWORD);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).vendor.is_null() {
                        StringFromGUID2((*list).vendor, core::ptr::addr_of_mut!(buf) as LPOLESTR, 39);
                        res = RegSetValueExW(clsid_key, core::ptr::addr_of!(vendor_valuename) as LPCWSTR, 0, REG_SZ,
                            core::ptr::addr_of_mut!(buf) as *mut WCHAR as *const BYTE, 78);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).version.is_null() {
                        res = RegSetValueExA(clsid_key, core::ptr::addr_of!(version_valuename) as LPCSTR, 0, REG_SZ,
                            (*list).version as *const BYTE,
                            (strlen((*list).version as *const core::ffi::c_char) + 1) as DWORD);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).formats.is_null() {
                        let mut formats_key: HKEY = core::ptr::null_mut();
                        let mut format: *const *const GUID = core::ptr::null();

                        res = RegCreateKeyExW(clsid_key, core::ptr::addr_of!(pixelformats_keyname) as LPCWSTR, 0, core::ptr::null_mut(), 0,
                            KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(formats_key), core::ptr::null_mut());
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                        format = (*list).formats;
                        while !(*format).is_null() {
                            let mut format_key: HKEY = core::ptr::null_mut();
                            StringFromGUID2(*format, core::ptr::addr_of_mut!(buf) as LPOLESTR, 39);
                            res = RegCreateKeyExW(formats_key, core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR, 0, core::ptr::null_mut(), 0,
                                KEY_READ | KEY_WRITE, core::ptr::null_mut(), core::ptr::addr_of_mut!(format_key), core::ptr::null_mut());
                            if res != (ERROR_SUCCESS as LONG) {
                                break;
                            }
                            RegCloseKey(format_key);
                            format = format.offset(1);
                        }
                        RegCloseKey(formats_key);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'error_close_clsid_key;
                        }
                    }
                }
                RegCloseKey(clsid_key);
                list = list.offset(1);
            }
        }

        RegCloseKey(instance_key);
        RegCloseKey(converters_key);
        RegCloseKey(coclass_key);
    }
    return if res != (ERROR_SUCCESS as LONG) { HRESULT_FROM_WIN32!(res) } else { S_OK };
}

unsafe extern "C" fn unregister_converters(mut list: *const regsvr_converter) -> HRESULT {
    let mut res: LONG = ERROR_SUCCESS as LONG;
    let mut coclass_key: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut converters_key: HKEY = ::core::ptr::null_mut::<HKEY__>();
    let mut instance_key: HKEY = ::core::ptr::null_mut::<HKEY__>();

    res = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        &raw const clsid_keyname as LPCWSTR,
        0 as DWORD,
        (KEY_READ | KEY_WRITE) as REGSAM,
        &raw mut coclass_key,
    ) as LONG;
    if res == ERROR_FILE_NOT_FOUND as LONG {
        return S_OK as HRESULT;
    }

    'error_return: {
        'error_close_coclass_key: {
            if res == ERROR_SUCCESS as LONG {
                StringFromGUID2(
                    &raw const CATID_WICFormatConverters,
                    &raw mut buf as LPOLESTR,
                    39 as INT,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    &raw mut buf as *mut WCHAR as LPCWSTR,
                    0 as DWORD,
                    ::core::ptr::null_mut::<WCHAR>(),
                    0 as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                    &raw mut converters_key,
                    ::core::ptr::null_mut::<DWORD>(),
                ) as LONG;
                if res == ERROR_SUCCESS as LONG {
                    res = RegCreateKeyExW(
                        converters_key,
                        &raw const instance_keyname as LPCWSTR,
                        0 as DWORD,
                        ::core::ptr::null_mut::<WCHAR>(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        ::core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                        &raw mut instance_key,
                        ::core::ptr::null_mut::<DWORD>(),
                    ) as LONG;
                    if res != ERROR_SUCCESS as LONG {
                        break 'error_close_coclass_key;
                    }
                }
                if res != ERROR_SUCCESS as LONG {
                    RegCloseKey(coclass_key);
                }
            }
            if res != ERROR_SUCCESS as LONG {
                break 'error_return;
            }

            while res == ERROR_SUCCESS as LONG && !(*list).clsid.is_null() {
                StringFromGUID2(
                    (*list).clsid as *const GUID,
                    &raw mut buf as LPOLESTR,
                    39 as INT,
                );

                res = RegDeleteTreeW(
                    coclass_key,
                    &raw mut buf as *mut WCHAR as LPCWSTR,
                ) as LONG;
                if res == ERROR_FILE_NOT_FOUND as LONG {
                    res = ERROR_SUCCESS as LONG;
                }
                if res != ERROR_SUCCESS as LONG {
                    break 'error_close_coclass_key;
                }

                res = RegDeleteTreeW(
                    instance_key,
                    &raw mut buf as *mut WCHAR as LPCWSTR,
                ) as LONG;
                if res == ERROR_FILE_NOT_FOUND as LONG {
                    res = ERROR_SUCCESS as LONG;
                }
                if res != ERROR_SUCCESS as LONG {
                    break 'error_close_coclass_key;
                }

                list = list.offset(1);
            }
        }

        RegCloseKey(instance_key);
        RegCloseKey(converters_key);
        RegCloseKey(coclass_key);
    }

    return if res != ERROR_SUCCESS as LONG {
        HRESULT_FROM_WIN32!(res)
    } else {
        S_OK as HRESULT
    };
}

unsafe extern "C" fn register_metadatareaders(mut list: *const regsvr_metadatareader) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS) as LONG;
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; (39) as usize] = [0; (39) as usize];
    let mut readers_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();
    'error_return: {
        'error_close_coclass_key: {
            res = RegCreateKeyExW(
                HKEY_CLASSES_ROOT,
                &raw const clsid_keyname as LPCWSTR,
                (0) as DWORD,
                core::ptr::null_mut::<WCHAR>(),
                (0) as DWORD,
                (KEY_READ | KEY_WRITE) as REGSAM,
                core::ptr::null_mut(),
                &raw mut coclass_key,
                core::ptr::null_mut(),
            ) as LONG;
            if res == (ERROR_SUCCESS) as LONG {
                StringFromGUID2(
                    &raw const CATID_WICMetadataReader,
                    &raw mut buf as LPOLESTR,
                    (39) as INT,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    &raw mut buf as *mut WCHAR as LPCWSTR,
                    (0) as DWORD,
                    core::ptr::null_mut::<WCHAR>(),
                    (0) as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut(),
                    &raw mut readers_key,
                    core::ptr::null_mut(),
                ) as LONG;
                if res == (ERROR_SUCCESS) as LONG {
                    res = RegCreateKeyExW(
                        readers_key,
                        &raw const instance_keyname as LPCWSTR,
                        (0) as DWORD,
                        core::ptr::null_mut::<WCHAR>(),
                        (0) as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        &raw mut instance_key,
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != (ERROR_SUCCESS) as LONG {
                        break 'error_close_coclass_key;
                    }
                }
                if res != (ERROR_SUCCESS) as LONG {
                    RegCloseKey(coclass_key);
                }
            }
            if res != (ERROR_SUCCESS) as LONG {
                break 'error_return;
            }

            while res == (ERROR_SUCCESS) as LONG && !(*list).clsid.is_null() {
                let mut clsid_key: HKEY = core::ptr::null_mut();
                let mut instance_clsid_key: HKEY = core::ptr::null_mut();
                'error_close_clsid_key: {
                    StringFromGUID2(
                        (*list).clsid as *const GUID,
                        &raw mut buf as LPOLESTR,
                        (39) as INT,
                    );
                    res = RegCreateKeyExW(
                        coclass_key,
                        &raw mut buf as *mut WCHAR as LPCWSTR,
                        (0) as DWORD,
                        core::ptr::null_mut::<WCHAR>(),
                        (0) as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        &raw mut clsid_key,
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res != (ERROR_SUCCESS) as LONG {
                        break 'error_close_coclass_key;
                    }

                    StringFromGUID2(
                        (*list).clsid as *const GUID,
                        &raw mut buf as LPOLESTR,
                        (39) as INT,
                    );
                    res = RegCreateKeyExW(
                        instance_key,
                        &raw mut buf as *mut WCHAR as LPCWSTR,
                        (0) as DWORD,
                        core::ptr::null_mut::<WCHAR>(),
                        (0) as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut(),
                        &raw mut instance_clsid_key,
                        core::ptr::null_mut(),
                    ) as LONG;
                    if res == (ERROR_SUCCESS) as LONG {
                        res = RegSetValueExW(
                            instance_clsid_key,
                            &raw const clsid_valuename as LPCWSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            &raw mut buf as *mut WCHAR as *const BYTE,
                            (78) as DWORD,
                        ) as LONG;
                        RegCloseKey(instance_clsid_key);
                    }
                    if res != (ERROR_SUCCESS) as LONG {
                        break 'error_close_clsid_key;
                    }

                    if !(*list).author.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const author_valuename as LPCSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            (*list).author as *const BYTE,
                            (strlen((*list).author) as usize + (1) as usize) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).friendlyname.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const friendlyname_valuename as LPCSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            (*list).friendlyname as *const BYTE,
                            (strlen((*list).friendlyname) as usize + (1) as usize) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).vendor.is_null() {
                        StringFromGUID2(
                            (*list).vendor,
                            &raw mut buf as LPOLESTR,
                            (39) as INT,
                        );
                        res = RegSetValueExW(
                            clsid_key,
                            &raw const vendor_valuename as LPCWSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            &raw mut buf as *mut WCHAR as *const BYTE,
                            (78) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).metadata_format.is_null() {
                        StringFromGUID2(
                            (*list).metadata_format,
                            &raw mut buf as LPOLESTR,
                            (39) as INT,
                        );
                        res = RegSetValueExW(
                            clsid_key,
                            &raw const metadataformat_valuename as LPCWSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            &raw mut buf as *mut WCHAR as *const BYTE,
                            (78) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).version.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const version_valuename as LPCSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            (*list).version as *const BYTE,
                            (strlen((*list).version) as usize + (1) as usize) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).specversion.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const specversion_valuename as LPCSTR,
                            (0) as DWORD,
                            (REG_SZ) as DWORD,
                            (*list).version as *const BYTE,
                            (strlen((*list).version) as usize + (1) as usize) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    res = RegSetValueExA(
                        clsid_key,
                        &raw const requiresfullstream_valuename as LPCSTR,
                        (0) as DWORD,
                        (REG_DWORD) as DWORD,
                        &raw const (*list).requires_fullstream as *const BYTE,
                        (4) as DWORD,
                    ) as LONG;
                    if res != (ERROR_SUCCESS) as LONG {
                        break 'error_close_clsid_key;
                    }

                    res = RegSetValueExA(
                        clsid_key,
                        &raw const supportspadding_valuename as LPCSTR,
                        (0) as DWORD,
                        (REG_DWORD) as DWORD,
                        &raw const (*list).supports_padding as *const BYTE,
                        (4) as DWORD,
                    ) as LONG;
                    if res != (ERROR_SUCCESS) as LONG {
                        break 'error_close_clsid_key;
                    }

                    if (*list).requires_fixedsize != 0 {
                        res = RegSetValueExA(
                            clsid_key,
                            &raw const requiresfixedsize_valuename as LPCSTR,
                            (0) as DWORD,
                            (REG_DWORD) as DWORD,
                            &raw const (*list).requires_fixedsize as *const BYTE,
                            (4) as DWORD,
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }
                    }

                    if !(*list).containers.is_null() {
                        let mut containers_key: HKEY = core::ptr::null_mut();
                        let mut container: *const reader_containers = core::ptr::null();

                        res = RegCreateKeyExW(
                            clsid_key,
                            &raw const containers_keyname as LPCWSTR,
                            (0) as DWORD,
                            core::ptr::null_mut::<WCHAR>(),
                            (0) as DWORD,
                            (KEY_READ | KEY_WRITE) as REGSAM,
                            core::ptr::null_mut(),
                            &raw mut containers_key,
                            core::ptr::null_mut(),
                        ) as LONG;
                        if res != (ERROR_SUCCESS) as LONG {
                            break 'error_close_clsid_key;
                        }

                        container = (*list).containers;
                        while !(*container).format.is_null() {
                            let mut format_key: HKEY = core::ptr::null_mut();
                            let mut i: core::ffi::c_int;

                            StringFromGUID2(
                                (*container).format,
                                &raw mut buf as LPOLESTR,
                                (39) as INT,
                            );
                            res = RegCreateKeyExW(
                                containers_key,
                                &raw mut buf as *mut WCHAR as LPCWSTR,
                                (0) as DWORD,
                                core::ptr::null_mut::<WCHAR>(),
                                (0) as DWORD,
                                (KEY_READ | KEY_WRITE) as REGSAM,
                                core::ptr::null_mut(),
                                &raw mut format_key,
                                core::ptr::null_mut(),
                            ) as LONG;
                            if res != (ERROR_SUCCESS) as LONG {
                                break;
                            }

                            i = (0) as core::ffi::c_int;
                            while (*(*container).patterns.offset(i as isize)).length != 0 {
                                let mut pattern_key: HKEY = core::ptr::null_mut();

                                swprintf(
                                    &raw mut buf as *mut WCHAR,
                                    (39) as usize,
                                    RUSTCONV_WSTR_4E0416912D07.as_ptr(),
                                    i,
                                );
                                res = RegCreateKeyExW(
                                    format_key,
                                    &raw mut buf as *mut WCHAR as LPCWSTR,
                                    (0) as DWORD,
                                    core::ptr::null_mut::<WCHAR>(),
                                    (0) as DWORD,
                                    (KEY_READ | KEY_WRITE) as REGSAM,
                                    core::ptr::null_mut(),
                                    &raw mut pattern_key,
                                    core::ptr::null_mut(),
                                ) as LONG;
                                if res != (ERROR_SUCCESS) as LONG {
                                    break;
                                }
                                res = RegSetValueExA(
                                    pattern_key,
                                    &raw const position_valuename as LPCSTR,
                                    (0) as DWORD,
                                    (REG_DWORD) as DWORD,
                                    &raw const (*(*container).patterns.offset(i as isize)).position as *const BYTE,
                                    (4) as DWORD,
                                ) as LONG;
                                if res == (ERROR_SUCCESS) as LONG {
                                    res = RegSetValueExA(
                                        pattern_key,
                                        &raw const pattern_valuename as LPCSTR,
                                        (0) as DWORD,
                                        (REG_BINARY) as DWORD,
                                        (*(*container).patterns.offset(i as isize)).pattern,
                                        (*(*container).patterns.offset(i as isize)).length,
                                    ) as LONG;
                                }
                                if res == (ERROR_SUCCESS) as LONG {
                                    res = RegSetValueExA(
                                        pattern_key,
                                        &raw const mask_valuename as LPCSTR,
                                        (0) as DWORD,
                                        (REG_BINARY) as DWORD,
                                        (*(*container).patterns.offset(i as isize)).mask,
                                        (*(*container).patterns.offset(i as isize)).length,
                                    ) as LONG;
                                }
                                if res == (ERROR_SUCCESS) as LONG
                                    && (*(*container).patterns.offset(i as isize)).data_offset != 0
                                {
                                    res = RegSetValueExA(
                                        pattern_key,
                                        &raw const dataoffset_valuename as LPCSTR,
                                        (0) as DWORD,
                                        (REG_DWORD) as DWORD,
                                        &raw const (*(*container).patterns.offset(i as isize)).data_offset as *const BYTE,
                                        (4) as DWORD,
                                    ) as LONG;
                                }
                                RegCloseKey(pattern_key);
                                i += 1;
                            }

                            RegCloseKey(format_key);
                            container = container.offset(1);
                        }
                        RegCloseKey(containers_key);
                    }
                }
                RegCloseKey(clsid_key);
                list = list.offset(1);
            }
        }
        RegCloseKey(instance_key);
        RegCloseKey(readers_key);
        RegCloseKey(coclass_key);
    }
    return if res != (ERROR_SUCCESS) as LONG {
        HRESULT_FROM_WIN32!(res as u32) as HRESULT
    } else {
        (S_OK) as HRESULT
    };
}

unsafe extern "C" fn unregister_metadatareaders(mut list: *const regsvr_metadatareader) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS as i32);
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut readers_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    res = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
        0 as DWORD,
        (KEY_READ | KEY_WRITE) as REGSAM,
        core::ptr::addr_of_mut!(coclass_key),
    ) as LONG;
    if res == (ERROR_FILE_NOT_FOUND as LONG) {
        return S_OK;
    }

    'error_return: {
        'error_close_coclass_key: {
            if res == (ERROR_SUCCESS as LONG) {
                StringFromGUID2(
                    core::ptr::addr_of!(CATID_WICMetadataReader),
                    buf.as_mut_ptr() as LPOLESTR,
                    39 as INT,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    buf.as_mut_ptr() as LPCWSTR,
                    0 as DWORD,
                    core::ptr::null_mut::<WCHAR>(),
                    0 as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                    core::ptr::addr_of_mut!(readers_key),
                    core::ptr::null_mut::<DWORD>(),
                ) as LONG;
                if res == (ERROR_SUCCESS as LONG) {
                    res = RegCreateKeyExW(
                        readers_key,
                        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
                        0 as DWORD,
                        core::ptr::null_mut::<WCHAR>(),
                        0 as DWORD,
                        (KEY_READ | KEY_WRITE) as REGSAM,
                        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                        core::ptr::addr_of_mut!(instance_key),
                        core::ptr::null_mut::<DWORD>(),
                    ) as LONG;
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'error_close_coclass_key;
                    }
                }
                if res != (ERROR_SUCCESS as LONG) {
                    RegCloseKey(coclass_key);
                }
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'error_return;
            }

            while res == (ERROR_SUCCESS as LONG) && !(*list).clsid.is_null() {
                StringFromGUID2(
                    (*list).clsid as *const GUID,
                    buf.as_mut_ptr() as LPOLESTR,
                    39 as INT,
                );

                res = RegDeleteTreeW(coclass_key, buf.as_mut_ptr() as LPCWSTR) as LONG;
                if res == (ERROR_FILE_NOT_FOUND as LONG) {
                    res = (ERROR_SUCCESS as i32);
                }
                if res != (ERROR_SUCCESS as LONG) {
                    break 'error_close_coclass_key;
                }

                res = RegDeleteTreeW(instance_key, buf.as_mut_ptr() as LPCWSTR) as LONG;
                if res == (ERROR_FILE_NOT_FOUND as LONG) {
                    res = (ERROR_SUCCESS as i32);
                }
                if res != (ERROR_SUCCESS as LONG) {
                    break 'error_close_coclass_key;
                }

                list = list.offset(1);
            }
        }

        // error_close_coclass_key:
        RegCloseKey(instance_key);
        RegCloseKey(readers_key);
        RegCloseKey(coclass_key);
    }

    // error_return:
    return if res != (ERROR_SUCCESS as LONG) {
        HRESULT_FROM_WIN32!(res as DWORD)
    } else {
        S_OK
    };
}

unsafe extern "C" fn register_pixelformats(mut list: *const regsvr_pixelformat) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS as i32);
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut formats_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    'ret: {
        'close_coclass: {
            res = RegCreateKeyExW(
                HKEY_CLASSES_ROOT,
                core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
                0,
                core::ptr::null_mut(),
                0,
                KEY_READ | KEY_WRITE,
                core::ptr::null_mut(),
                core::ptr::addr_of_mut!(coclass_key),
                core::ptr::null_mut(),
            );
            if res == (ERROR_SUCCESS as LONG) {
                StringFromGUID2(
                    core::ptr::addr_of!(CATID_WICPixelFormats),
                    buf.as_mut_ptr(),
                    39,
                );
                res = RegCreateKeyExW(
                    coclass_key,
                    buf.as_mut_ptr() as LPCWSTR,
                    0,
                    core::ptr::null_mut(),
                    0,
                    KEY_READ | KEY_WRITE,
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!(formats_key),
                    core::ptr::null_mut(),
                );
                if res == (ERROR_SUCCESS as LONG) {
                    res = RegCreateKeyExW(
                        formats_key,
                        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
                        0,
                        core::ptr::null_mut(),
                        0,
                        KEY_READ | KEY_WRITE,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(instance_key),
                        core::ptr::null_mut(),
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_coclass;
                    }
                }
                if res != (ERROR_SUCCESS as LONG) {
                    RegCloseKey(coclass_key);
                }
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'ret;
            }

            while res == (ERROR_SUCCESS as LONG) && !(*list).clsid.is_null() {
                let mut clsid_key: HKEY = core::ptr::null_mut();
                let mut instance_clsid_key: HKEY = core::ptr::null_mut();

                'close_clsid: {
                    StringFromGUID2(
                        (*list).clsid as *const GUID,
                        buf.as_mut_ptr(),
                        39,
                    );
                    res = RegCreateKeyExW(
                        coclass_key,
                        buf.as_mut_ptr() as LPCWSTR,
                        0,
                        core::ptr::null_mut(),
                        0,
                        KEY_READ | KEY_WRITE,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(clsid_key),
                        core::ptr::null_mut(),
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_coclass;
                    }

                    StringFromGUID2(
                        (*list).clsid as *const GUID,
                        buf.as_mut_ptr(),
                        39,
                    );
                    res = RegCreateKeyExW(
                        instance_key,
                        buf.as_mut_ptr() as LPCWSTR,
                        0,
                        core::ptr::null_mut(),
                        0,
                        KEY_READ | KEY_WRITE,
                        core::ptr::null_mut(),
                        core::ptr::addr_of_mut!(instance_clsid_key),
                        core::ptr::null_mut(),
                    );
                    if res == (ERROR_SUCCESS as LONG) {
                        res = RegSetValueExW(
                            instance_clsid_key,
                            core::ptr::addr_of!(clsid_valuename) as LPCWSTR,
                            0,
                            REG_SZ,
                            buf.as_mut_ptr() as *const BYTE,
                            78,
                        );
                        RegCloseKey(instance_clsid_key);
                    }
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_clsid;
                    }

                    if !(*list).author.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(author_valuename) as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).author as *const BYTE,
                            strlen((*list).author as *const ::core::ffi::c_char) as DWORD
                                + 1,
                        );
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'close_clsid;
                        }
                    }

                    if !(*list).friendlyname.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(friendlyname_valuename) as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).friendlyname as *const BYTE,
                            strlen((*list).friendlyname as *const ::core::ffi::c_char) as DWORD
                                + 1,
                        );
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'close_clsid;
                        }
                    }

                    if !(*list).vendor.is_null() {
                        StringFromGUID2(
                            (*list).vendor,
                            buf.as_mut_ptr(),
                            39,
                        );
                        res = RegSetValueExW(
                            clsid_key,
                            core::ptr::addr_of!(vendor_valuename) as LPCWSTR,
                            0,
                            REG_SZ,
                            buf.as_mut_ptr() as *const BYTE,
                            78,
                        );
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'close_clsid;
                        }
                    }

                    if !(*list).version.is_null() {
                        res = RegSetValueExA(
                            clsid_key,
                            core::ptr::addr_of!(version_valuename) as LPCSTR,
                            0,
                            REG_SZ,
                            (*list).version as *const BYTE,
                            strlen((*list).version as *const ::core::ffi::c_char) as DWORD
                                + 1,
                        );
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'close_clsid;
                        }
                    }

                    res = RegSetValueExA(
                        clsid_key,
                        core::ptr::addr_of!(bitsperpixel_valuename) as LPCSTR,
                        0,
                        REG_DWORD,
                        core::ptr::addr_of!((*list).bitsperpixel) as *const BYTE,
                        4,
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_clsid;
                    }

                    res = RegSetValueExA(
                        clsid_key,
                        core::ptr::addr_of!(channelcount_valuename) as LPCSTR,
                        0,
                        REG_DWORD,
                        core::ptr::addr_of!((*list).channelcount) as *const BYTE,
                        4,
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_clsid;
                    }

                    res = RegSetValueExA(
                        clsid_key,
                        core::ptr::addr_of!(numericrepresentation_valuename) as LPCSTR,
                        0,
                        REG_DWORD,
                        core::ptr::addr_of!((*list).numericrepresentation) as *const BYTE,
                        4,
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_clsid;
                    }

                    res = RegSetValueExA(
                        clsid_key,
                        core::ptr::addr_of!(supportstransparency_valuename) as LPCSTR,
                        0,
                        REG_DWORD,
                        core::ptr::addr_of!((*list).supportsalpha) as *const BYTE,
                        4,
                    );
                    if res != (ERROR_SUCCESS as LONG) {
                        break 'close_clsid;
                    }

                    if !(*list).channelmasks.is_null() {
                        let mut masks_key: HKEY = core::ptr::null_mut();
                        let mut i: UINT = 0;
                        let mut mask_size: UINT = 0;
                        let mut mask_valuename_local: [WCHAR; 11] = [0; 11];

                        mask_size = ((*list).bitsperpixel + 7) / 8;

                        res = RegCreateKeyExW(
                            clsid_key,
                            core::ptr::addr_of!(channelmasks_keyname) as LPCWSTR,
                            0,
                            core::ptr::null_mut(),
                            0,
                            KEY_READ | KEY_WRITE,
                            core::ptr::null_mut(),
                            core::ptr::addr_of_mut!(masks_key),
                            core::ptr::null_mut(),
                        );
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'close_clsid;
                        }
                        i = 0;
                        while i < (*list).channelcount {
                            swprintf(
                                mask_valuename_local.as_mut_ptr(),
                                (ARRAY_SIZE!(mask_valuename)) as _,
                                RUSTCONV_WSTR_A9EDBA2FC474.as_ptr(),
                                i,
                            );
                            res = RegSetValueExW(
                                masks_key,
                                mask_valuename_local.as_mut_ptr() as LPCWSTR,
                                0,
                                REG_BINARY,
                                *(*list).channelmasks.add(i as usize),
                                mask_size,
                            );
                            if res != (ERROR_SUCCESS as LONG) {
                                break;
                            }
                            i += 1;
                        }
                        RegCloseKey(masks_key);
                        if res != (ERROR_SUCCESS as LONG) {
                            break 'close_clsid;
                        }
                    }
                }
                RegCloseKey(clsid_key);
                list = list.add(1);
            }
        }

        RegCloseKey(instance_key);
        RegCloseKey(formats_key);
        RegCloseKey(coclass_key);
    }
    return if res != (ERROR_SUCCESS as LONG) {
        HRESULT_FROM_WIN32!(res)
    } else {
        S_OK
    };
}
unsafe extern "C" fn unregister_pixelformats(mut list: *const regsvr_pixelformat) -> HRESULT {
    let mut res: LONG = (ERROR_SUCCESS as i32);
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut formats_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    res = RegOpenKeyExW(
        HKEY_CLASSES_ROOT as HKEY,
        core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
        0 as DWORD,
        (KEY_READ | KEY_WRITE) as REGSAM,
        core::ptr::addr_of_mut!(coclass_key),
    );
    if res == (ERROR_FILE_NOT_FOUND as LONG) {
        return S_OK;
    }

    'close: {
        if res == (ERROR_SUCCESS as LONG) {
            StringFromGUID2(
                core::ptr::addr_of!(CATID_WICPixelFormats) as *const GUID,
                core::ptr::addr_of_mut!(buf) as LPOLESTR,
                39 as INT,
            );
            res = RegCreateKeyExW(
                coclass_key,
                core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
                0 as DWORD,
                core::ptr::null_mut::<WCHAR>(),
                0 as DWORD,
                (KEY_READ | KEY_WRITE) as REGSAM,
                core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                core::ptr::addr_of_mut!(formats_key),
                core::ptr::null_mut::<DWORD>(),
            );
            if res == (ERROR_SUCCESS as LONG) {
                res = RegCreateKeyExW(
                    formats_key,
                    core::ptr::addr_of!(instance_keyname) as LPCWSTR,
                    0 as DWORD,
                    core::ptr::null_mut::<WCHAR>(),
                    0 as DWORD,
                    (KEY_READ | KEY_WRITE) as REGSAM,
                    core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
                    core::ptr::addr_of_mut!(instance_key),
                    core::ptr::null_mut::<DWORD>(),
                );
                if res != (ERROR_SUCCESS as LONG) {
                    break 'close;
                }
            }
            if res != (ERROR_SUCCESS as LONG) {
                RegCloseKey(coclass_key);
            }
        }
        if res != (ERROR_SUCCESS as LONG) {
            return if res != (ERROR_SUCCESS as LONG) {
                HRESULT_FROM_WIN32!(res as DWORD)
            } else {
                S_OK
            };
        }

        while res == (ERROR_SUCCESS as LONG) && !(*list).clsid.is_null() {
            StringFromGUID2(
                (*list).clsid as *const GUID,
                core::ptr::addr_of_mut!(buf) as LPOLESTR,
                39 as INT,
            );

            res = RegDeleteTreeW(
                coclass_key,
                core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            );
            if res == (ERROR_FILE_NOT_FOUND as LONG) {
                res = (ERROR_SUCCESS as i32);
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'close;
            }

            res = RegDeleteTreeW(
                instance_key,
                core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            );
            if res == (ERROR_FILE_NOT_FOUND as LONG) {
                res = (ERROR_SUCCESS as i32);
            }
            if res != (ERROR_SUCCESS as LONG) {
                break 'close;
            }

            list = list.add(1);
        }
    }

    RegCloseKey(instance_key);
    RegCloseKey(formats_key);
    RegCloseKey(coclass_key);

    return if res != (ERROR_SUCCESS as LONG) {
        HRESULT_FROM_WIN32!(res as DWORD)
    } else {
        S_OK
    };
}

unsafe extern "C" fn register_categories(mut list: *const regsvr_category) -> HRESULT {
    let mut res: LONG = 0;
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut coclass_key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut categories_key: HKEY = core::ptr::null_mut::<HKEY__>();
    let mut instance_key: HKEY = core::ptr::null_mut::<HKEY__>();

    res = RegCreateKeyExW(
        HKEY_CLASSES_ROOT,
        core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
        0,
        core::ptr::null_mut::<WCHAR>(),
        0,
        KEY_READ | KEY_WRITE,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        core::ptr::addr_of_mut!(coclass_key),
        core::ptr::null_mut::<DWORD>(),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        return HRESULT_FROM_WIN32!(res);
    }

    StringFromGUID2(
        core::ptr::addr_of!(CLSID_WICImagingCategories),
        core::ptr::addr_of_mut!(buf) as LPOLESTR,
        39,
    );
    res = RegCreateKeyExW(
        coclass_key,
        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
        0,
        core::ptr::null_mut::<WCHAR>(),
        0,
        KEY_READ | KEY_WRITE,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        core::ptr::addr_of_mut!(categories_key),
        core::ptr::null_mut::<DWORD>(),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        RegCloseKey(coclass_key);
        return HRESULT_FROM_WIN32!(res);
    }

    res = RegCreateKeyExW(
        categories_key,
        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
        0,
        core::ptr::null_mut::<WCHAR>(),
        0,
        KEY_READ | KEY_WRITE,
        core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
        core::ptr::addr_of_mut!(instance_key),
        core::ptr::null_mut::<DWORD>(),
    ) as LONG;

    while res == ERROR_SUCCESS as LONG && !(*list).clsid.is_null() {
        let mut instance_clsid_key: HKEY = core::ptr::null_mut::<HKEY__>();

        StringFromGUID2(
            (*list).clsid as *const GUID,
            core::ptr::addr_of_mut!(buf) as LPOLESTR,
            39,
        );
        res = RegCreateKeyExW(
            instance_key,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
            0,
            core::ptr::null_mut::<WCHAR>(),
            0,
            KEY_READ | KEY_WRITE,
            core::ptr::null_mut::<_SECURITY_ATTRIBUTES>(),
            core::ptr::addr_of_mut!(instance_clsid_key),
            core::ptr::null_mut::<DWORD>(),
        ) as LONG;
        if res == ERROR_SUCCESS as LONG {
            res = RegSetValueExW(
                instance_clsid_key,
                core::ptr::addr_of!(clsid_valuename) as LPCWSTR,
                0,
                REG_SZ,
                core::ptr::addr_of_mut!(buf) as *mut WCHAR as *const BYTE,
                78,
            ) as LONG;
            RegCloseKey(instance_clsid_key);
        }
        list = list.offset(1);
    }

    RegCloseKey(instance_key);
    RegCloseKey(categories_key);
    RegCloseKey(coclass_key);

    return if res != ERROR_SUCCESS as LONG {
        HRESULT_FROM_WIN32!(res)
    } else {
        S_OK
    };
}

unsafe extern "C" fn unregister_categories(mut list: *const regsvr_category) -> HRESULT {
    let mut res: LONG = 0;
    let mut buf: [WCHAR; 39] = [0; 39];
    let mut coclass_key: HKEY = core::ptr::null_mut();
    let mut categories_key: HKEY = core::ptr::null_mut();
    let mut instance_key: HKEY = core::ptr::null_mut();

    res = RegOpenKeyExW(
        HKEY_CLASSES_ROOT,
        core::ptr::addr_of!(clsid_keyname) as LPCWSTR,
        0,
        (KEY_READ | KEY_WRITE) as REGSAM,
        core::ptr::addr_of_mut!(coclass_key),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        return HRESULT_FROM_WIN32!(res);
    }

    StringFromGUID2(
        core::ptr::addr_of!(CLSID_WICImagingCategories),
        core::ptr::addr_of_mut!(buf) as LPOLESTR,
        39 as INT,
    );
    res = RegOpenKeyExW(
        coclass_key,
        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
        0,
        (KEY_READ | KEY_WRITE) as REGSAM,
        core::ptr::addr_of_mut!(categories_key),
    ) as LONG;
    if res != ERROR_SUCCESS as LONG {
        if res == ERROR_FILE_NOT_FOUND as LONG {
            res = ERROR_SUCCESS as LONG;
        }
        RegCloseKey(coclass_key);
        return HRESULT_FROM_WIN32!(res);
    }

    res = RegOpenKeyExW(
        categories_key,
        core::ptr::addr_of!(instance_keyname) as LPCWSTR,
        0,
        (KEY_READ | KEY_WRITE) as REGSAM,
        core::ptr::addr_of_mut!(instance_key),
    ) as LONG;

    while res == ERROR_SUCCESS as LONG && !(*list).clsid.is_null() {
        StringFromGUID2(
            (*list).clsid as *const GUID,
            core::ptr::addr_of_mut!(buf) as LPOLESTR,
            39 as INT,
        );
        res = RegDeleteTreeW(
            instance_key,
            core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
        ) as LONG;
        list = list.offset(1);
    }

    RegCloseKey(instance_key);
    RegCloseKey(categories_key);

    StringFromGUID2(
        core::ptr::addr_of!(CLSID_WICImagingCategories),
        core::ptr::addr_of_mut!(buf) as LPOLESTR,
        39 as INT,
    );
    res = RegDeleteTreeW(
        coclass_key,
        core::ptr::addr_of_mut!(buf) as *mut WCHAR as LPCWSTR,
    ) as LONG;

    RegCloseKey(coclass_key);

    return if res != ERROR_SUCCESS as LONG {
        HRESULT_FROM_WIN32!(res)
    } else {
        S_OK as HRESULT
    };
}

#[no_mangle]
pub unsafe extern "system" fn DllRegisterServer() -> HRESULT {
    let mut hr: HRESULT;

    hr = WIC_DllRegisterServer();
    if hr >= 0 {
        hr = register_categories(&raw const category_list as *const regsvr_category);
    }
    if hr >= 0 {
        hr = register_decoders(&raw const decoder_list as *const regsvr_decoder);
    }
    if hr >= 0 {
        hr = register_encoders(&raw const encoder_list as *const regsvr_encoder);
    }
    if hr >= 0 {
        hr = register_converters(&raw const converter_list as *const regsvr_converter);
    }
    if hr >= 0 {
        hr = register_metadatareaders(
            &raw const metadatareader_list as *const regsvr_metadatareader,
        );
    }
    if hr >= 0 {
        hr = register_pixelformats(&raw const pixelformat_list as *const regsvr_pixelformat);
    }
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DllUnregisterServer() -> HRESULT {
    let mut hr: HRESULT;

    hr = WIC_DllUnregisterServer();
    if hr >= 0 {
        hr = unregister_categories(core::ptr::addr_of!(category_list) as *const regsvr_category);
    }
    if hr >= 0 {
        hr = unregister_decoders(core::ptr::addr_of!(decoder_list) as *const regsvr_decoder);
    }
    if hr >= 0 {
        hr = unregister_encoders(core::ptr::addr_of!(encoder_list) as *const regsvr_encoder);
    }
    if hr >= 0 {
        hr = unregister_converters(core::ptr::addr_of!(converter_list) as *const regsvr_converter);
    }
    if hr >= 0 {
        hr = unregister_metadatareaders(
            core::ptr::addr_of!(metadatareader_list) as *const regsvr_metadatareader,
        );
    }
    if hr >= 0 {
        hr = unregister_pixelformats(core::ptr::addr_of!(pixelformat_list) as *const regsvr_pixelformat);
    }
    return hr;
}
