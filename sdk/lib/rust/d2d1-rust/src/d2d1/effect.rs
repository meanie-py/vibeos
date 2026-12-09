// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_44C8518BCAAF: [u16; 6] = [0x0066u16, 0x0061, 0x006C, 0x0073, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_4F8320D91E97: [u16; 2] = [0x0030u16, 0x0000];
pub static RUSTCONV_WSTR_5214893A9803: [u16; 10] = [0x0050u16, 0x0072, 0x0065, 0x0063, 0x0069, 0x0073, 0x0069, 0x006F, 0x006E, 0x0000];
pub static RUSTCONV_WSTR_AFF3436D7481: [u16; 6] = [0x0043u16, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static RUSTCONV_WSTR_BC443C083BF1: [u16; 7] = [0x0043u16, 0x0061, 0x0063, 0x0068, 0x0065, 0x0064, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut _2d_affine_transform_description: [WCHAR; 703] = unsafe {
    ::core::mem::transmute::<
        [u8; 1406],
        [WCHAR; 703],
    >(
        *b"<\0?\0x\0m\0l\0 \0v\0e\0r\0s\0i\0o\0n\0=\0'\x001\0.\x000\0'\0?\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0E\0f\0f\0e\0c\0t\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0i\0s\0p\0l\0a\0y\0N\0a\0m\0e\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\x002\0D\0 \0A\0f\0f\0i\0n\0e\0 \0T\0r\0a\0n\0s\0f\0o\0r\0m\0'\0/\0>\0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0A\0u\0t\0h\0o\0r\0'\0 \0 \0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0T\0h\0e\0 \0W\0i\0n\0e\0 \0P\0r\0o\0j\0e\0c\0t\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0C\0a\0t\0e\0g\0o\0r\0y\0'\0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0t\0u\0b\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0e\0s\0c\0r\0i\0p\0t\0i\0o\0n\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\x002\0D\0 \0A\0f\0f\0i\0n\0e\0 \0T\0r\0a\0n\0s\0f\0o\0r\0m\0'\0/\0>\0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0E\0f\0f\0e\0c\0t\0>\0\0\0",
    )
};

static mut _3d_perspective_transform_description: [WCHAR; 748] = unsafe {
    ::core::mem::transmute::<
        [u8; 1496],
        [WCHAR; 748],
    >(
        *b"<\0?\0x\0m\0l\0 \0v\0e\0r\0s\0i\0o\0n\0=\0'\x001\0.\x000\0'\0?\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0E\0f\0f\0e\0c\0t\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0i\0s\0p\0l\0a\0y\0N\0a\0m\0e\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\x003\0D\0 \0P\0e\0r\0s\0p\0e\0c\0t\0i\0v\0e\0 \0T\0r\0a\0n\0s\0f\0o\0r\0m\0'\0/\0>\0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0A\0u\0t\0h\0o\0r\0'\0 \0 \0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0T\0h\0e\0 \0W\0i\0n\0e\0 \0P\0r\0o\0j\0e\0c\0t\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0C\0a\0t\0e\0g\0o\0r\0y\0'\0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0t\0u\0b\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0e\0s\0c\0r\0i\0p\0t\0i\0o\0n\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\x003\0D\0 \0P\0e\0r\0s\0p\0e\0c\0t\0i\0v\0e\0 \0T\0r\0a\0n\0s\0f\0o\0r\0m\0'\0/\0>\0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0E\0f\0f\0e\0c\0t\0>\0\0\0",
    )
};

static mut composite_description: [WCHAR; 750] = unsafe {
    ::core::mem::transmute::<
        [u8; 1500],
        [WCHAR; 750],
    >(
        *b"<\0?\0x\0m\0l\0 \0v\0e\0r\0s\0i\0o\0n\0=\0'\x001\0.\x000\0'\0?\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0E\0f\0f\0e\0c\0t\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0i\0s\0p\0l\0a\0y\0N\0a\0m\0e\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0C\0o\0m\0p\0o\0s\0i\0t\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0A\0u\0t\0h\0o\0r\0'\0 \0 \0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0T\0h\0e\0 \0W\0i\0n\0e\0 \0P\0r\0o\0j\0e\0c\0t\0'\0/\0>\0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0C\0a\0t\0e\0g\0o\0r\0y\0'\0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0t\0u\0b\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0e\0s\0c\0r\0i\0p\0t\0i\0o\0n\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0C\0o\0m\0p\0o\0s\0i\0t\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0s\0 \0m\0i\0n\0i\0m\0u\0m\0=\0'\x001\0'\0 \0m\0a\0x\0i\0m\0u\0m\0=\0'\x000\0x\0f\0f\0f\0f\0f\0f\0f\0f\0'\0 \0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\x001\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\x002\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0E\0f\0f\0e\0c\0t\0>\0\0\0",
    )
};

static mut crop_description: [WCHAR; 750] = unsafe {
    ::core::mem::transmute::<
        [u8; 1500],
        [WCHAR; 750],
    >(
        *b"<\0?\0x\0m\0l\0 \0v\0e\0r\0s\0i\0o\0n\0=\0'\x001\0.\x000\0'\0?\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0E\0f\0f\0e\0c\0t\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0i\0s\0p\0l\0a\0y\0N\0a\0m\0e\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0C\0r\0o\0p\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0A\0u\0t\0h\0o\0r\0'\0 \0 \0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0T\0h\0e\0 \0W\0i\0n\0e\0 \0P\0r\0o\0j\0e\0c\0t\0'\0/\0>\0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0C\0a\0t\0e\0g\0o\0r\0y\0'\0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0t\0u\0b\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0e\0s\0c\0r\0i\0p\0t\0i\0o\0n\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0C\0r\0o\0p\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0s\0 \0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0R\0e\0c\0t\0'\0 \0t\0y\0p\0e\0=\0'\0v\0e\0c\0t\0o\0r\x004\0'\0 \0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0E\0f\0f\0e\0c\0t\0>\0\0\0",
    )
};

static mut shadow_description: [WCHAR; 676] = unsafe {
    ::core::mem::transmute::<
        [u8; 1352],
        [WCHAR; 676],
    >(
        *b"<\0?\0x\0m\0l\0 \0v\0e\0r\0s\0i\0o\0n\0=\0'\x001\0.\x000\0'\0?\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0E\0f\0f\0e\0c\0t\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0i\0s\0p\0l\0a\0y\0N\0a\0m\0e\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0h\0a\0d\0o\0w\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0A\0u\0t\0h\0o\0r\0'\0 \0 \0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0T\0h\0e\0 \0W\0i\0n\0e\0 \0P\0r\0o\0j\0e\0c\0t\0'\0/\0>\0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0C\0a\0t\0e\0g\0o\0r\0y\0'\0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0t\0u\0b\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0e\0s\0c\0r\0i\0p\0t\0i\0o\0n\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0h\0a\0d\0o\0w\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0s\0 \0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0E\0f\0f\0e\0c\0t\0>\0\0\0",
    )
};

static mut grayscale_description: [WCHAR; 676] = unsafe {
    ::core::mem::transmute::<
        [u8; 1352],
        [WCHAR; 676],
    >(
        *b"<\0?\0x\0m\0l\0 \0v\0e\0r\0s\0i\0o\0n\0=\0'\x001\0.\x000\0'\0?\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0E\0f\0f\0e\0c\0t\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0i\0s\0p\0l\0a\0y\0N\0a\0m\0e\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0G\0r\0a\0y\0s\0c\0a\0l\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0A\0u\0t\0h\0o\0r\0'\0 \0 \0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0T\0h\0e\0 \0W\0i\0n\0e\0 \0P\0r\0o\0j\0e\0c\0t\0'\0/\0>\0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0C\0a\0t\0e\0g\0o\0r\0y\0'\0 \0 \0 \0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0S\0t\0u\0b\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0P\0r\0o\0p\0e\0r\0t\0y\0 \0n\0a\0m\0e\0=\0'\0D\0e\0s\0c\0r\0i\0p\0t\0i\0o\0n\0'\0 \0t\0y\0p\0e\0=\0'\0s\0t\0r\0i\0n\0g\0'\0 \0v\0a\0l\0u\0e\0=\0'\0G\0r\0a\0y\0s\0c\0a\0l\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0s\0 \0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0I\0n\0p\0u\0t\0 \0n\0a\0m\0e\0=\0'\0S\0o\0u\0r\0c\0e\0'\0/\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0I\0n\0p\0u\0t\0s\0>\0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0 \0<\0/\0E\0f\0f\0e\0c\0t\0>\0\0\0",
    )
};

const __WINE_DBCL_TRACE: u32 = 3;

// No local `__wine_dbch___default` here: effect.c logs on the module's default channel (d2d),
// which the prelude defines. A null local shadowed it, so LLVM proved every WARN!/TRACE!
// dereferences null and folded each logging path to `ud2`, dropping the hr checks with it.
unsafe extern "C" fn impl_from_ID2D1OffsetTransform(
    iface: *mut ID2D1OffsetTransform,
) -> *mut d2d_transform {
    return (iface as *mut u8).sub(core::mem::offset_of!(d2d_transform, ID2D1TransformNode_iface)) as *mut d2d_transform;
}

unsafe extern "C" fn impl_from_ID2D1BlendTransform(iface: *mut ID2D1BlendTransform) -> *mut d2d_transform {
    return (iface as *mut u8).sub(core::mem::offset_of!(d2d_transform, ID2D1TransformNode_iface)) as *mut d2d_transform;
}

unsafe extern "C" fn impl_from_ID2D1BorderTransform(
    iface: *mut ID2D1BorderTransform,
) -> *mut d2d_transform {
    CONTAINING_RECORD!(iface, d2d_transform, ID2D1TransformNode_iface)
}

unsafe extern "C" fn impl_from_ID2D1BoundsAdjustmentTransform(
    iface: *mut ID2D1BoundsAdjustmentTransform,
) -> *mut d2d_transform {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_transform, ID2D1TransformNode_iface),
    ) as *mut d2d_transform;
}

unsafe extern "C" fn impl_from_ID2D1VertexBuffer(mut iface: *mut ID2D1VertexBuffer) -> *mut d2d_vertex_buffer {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(d2d_vertex_buffer, ID2D1VertexBuffer_iface))) as *mut d2d_vertex_buffer;
}
unsafe extern "system" fn d2d_vertex_buffer_QueryInterface(iface: *mut ID2D1VertexBuffer, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1VertexBuffer)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *out = iface as *mut core::ffi::c_void;
        ID2D1VertexBuffer_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_vertex_buffer_AddRef(iface: *mut ID2D1VertexBuffer) -> ULONG {
    let buffer: *mut d2d_vertex_buffer = impl_from_ID2D1VertexBuffer(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*buffer).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    return refcount;
}

unsafe extern "system" fn d2d_vertex_buffer_Release(iface: *mut ID2D1VertexBuffer) -> ULONG {
    let buffer: *mut d2d_vertex_buffer = impl_from_ID2D1VertexBuffer(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*buffer).refcount) as *mut i32,
    ) as ULONG;

    TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        free(buffer as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_vertex_buffer_Map(
    iface: *mut ID2D1VertexBuffer,
    data: *mut *mut BYTE,
    size: UINT32,
) -> HRESULT {
    // FIXME("iface %p, data %p, size %u.\n", iface, data, size);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_vertex_buffer_Unmap(iface: *mut ID2D1VertexBuffer) -> HRESULT {
    // FIXME("iface %p.\n", iface);
    E_NOTIMPL
}

unsafe extern "C" fn d2d_vertex_buffer_create(buffer: *mut *mut ID2D1VertexBuffer) -> HRESULT {
    let mut object: *mut d2d_vertex_buffer = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<d2d_vertex_buffer>()) as *mut d2d_vertex_buffer;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1VertexBuffer_iface.lpVtbl = core::ptr::addr_of!(d2d_vertex_buffer_vtbl);
    (*object).refcount = 1;

    *buffer = core::ptr::addr_of_mut!((*object).ID2D1VertexBuffer_iface);

    return S_OK;
}
unsafe extern "system" fn d2d_offset_transform_QueryInterface(iface: *mut ID2D1OffsetTransform, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1OffsetTransform))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1TransformNode))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        *out = iface as *mut core::ffi::c_void;
        ID2D1OffsetTransform_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_offset_transform_AddRef(iface: *mut ID2D1OffsetTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1OffsetTransform(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*transform).refcount) as *mut i32) as ULONG;

    if ((*(*core::ptr::addr_of_mut!(__wine_dbch___default))).flags as i32
        & ((1i32) << (__WINE_DBCL_TRACE as i32)))
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default; // already the channel pointer (wine/debug.h)
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            (__dbcl) as u32,
            __dbch,
            b"dll/directx/wine/d2d1/effect.c\0".as_ptr() as *const i8,
            b"d2d_offset_transform_AddRef\0".as_ptr() as *const i8,
            152,
            b"%p increasing refcount to %lu.\n\0".as_ptr() as *const i8,
            iface,
            refcount,
        );
    }

    return refcount;
}
unsafe extern "system" fn d2d_offset_transform_Release(iface: *mut ID2D1OffsetTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1OffsetTransform(iface);
    let refcount: ULONG = (InterlockedDecrement(core::ptr::addr_of_mut!((*transform).refcount))) as ULONG;

    if refcount == 0 {
        free(transform as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_offset_transform_GetInputCount(
    iface: *mut ID2D1OffsetTransform,
) -> UINT32 {
    // TRACE("iface %p.\n", iface);
    1
}
unsafe extern "system" fn d2d_offset_transform_SetOffset(
    iface: *mut ID2D1OffsetTransform,
    offset: D2D1_POINT_2L,
) {
    let mut offset = offset;
    let transform: *mut d2d_transform = impl_from_ID2D1OffsetTransform(iface);

    WINE_TRACE!("iface %p, offset %s.\n", iface, debug_d2d_point_2l(core::ptr::addr_of_mut!(offset)));

    (*transform).__bindgen_anon_1.offset = offset;
}
unsafe extern "system" fn d2d_offset_transform_GetOffset(
    iface: *mut ID2D1OffsetTransform,
    offset: *mut D2D1_POINT_2L,
) -> *mut D2D1_POINT_2L {
    let transform: *mut d2d_transform = impl_from_ID2D1OffsetTransform(iface);

    *offset = (*transform).__bindgen_anon_1.offset;
    return offset;
}

unsafe extern "C" fn d2d_offset_transform_create(
    mut offset: D2D1_POINT_2L,
    mut transform: *mut *mut ID2D1OffsetTransform,
) -> HRESULT {
    let mut object: *mut d2d_transform = ::core::ptr::null_mut::<d2d_transform>();
    object = calloc(
        1 as size_t,
        ::core::mem::size_of::<d2d_transform>() as size_t,
    ) as *mut d2d_transform;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).ID2D1TransformNode_iface.lpVtbl =
        &raw const d2d_offset_transform_vtbl as *mut ID2D1TransformNodeVtbl;
    (*object).refcount = 1 as LONG;
    (*object).__bindgen_anon_1.offset = offset;
    *transform = &raw mut (*object).ID2D1TransformNode_iface as *mut ID2D1OffsetTransform;
    return S_OK;
}

unsafe extern "system" fn d2d_blend_transform_QueryInterface(iface: *mut ID2D1BlendTransform, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1BlendTransform))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1ConcreteTransform))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1TransformNode))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        *out = iface as *mut core::ffi::c_void;
        ID2D1BlendTransform_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_blend_transform_AddRef(iface: *mut ID2D1BlendTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1BlendTransform(iface);
    let refcount: ULONG = InterlockedIncrement(
        &raw mut (*transform).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_blend_transform_Release(iface: *mut ID2D1BlendTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1BlendTransform(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*transform).refcount) as *mut i32) as ULONG;

    if refcount == 0 {
        free(transform as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_blend_transform_GetInputCount(iface: *mut ID2D1BlendTransform) -> UINT32 {
    let mut transform: *mut d2d_transform = impl_from_ID2D1BlendTransform(iface);

    return (*transform).input_count;
}
unsafe extern "system" fn d2d_blend_transform_SetOutputBuffer(
    iface: *mut ID2D1BlendTransform,
    precision: D2D1_BUFFER_PRECISION,
    depth: D2D1_CHANNEL_DEPTH,
) -> HRESULT {
    // FIXME("iface %p, precision %u, depth %u stub.\n", iface, precision, depth);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_blend_transform_SetCached(
    iface: *mut ID2D1BlendTransform,
    is_cached: BOOL,
) {
    // FIXME("iface %p, is_cached %d stub.\n", iface, is_cached);
}
unsafe extern "system" fn d2d_blend_transform_SetDescription(
    iface: *mut ID2D1BlendTransform,
    description: *const D2D1_BLEND_DESCRIPTION,
) {
    let mut transform: *mut d2d_transform = impl_from_ID2D1BlendTransform(iface);

    (*transform).__bindgen_anon_1.blend_desc = *description;
}
unsafe extern "system" fn d2d_blend_transform_GetDescription(
    mut iface: *mut ID2D1BlendTransform,
    mut description: *mut D2D1_BLEND_DESCRIPTION,
) {
    let mut transform: *mut d2d_transform = impl_from_ID2D1BlendTransform(iface);
    *description = (*transform).__bindgen_anon_1.blend_desc;
}

unsafe extern "C" fn d2d_blend_transform_create(input_count: UINT32, blend_desc: *const D2D1_BLEND_DESCRIPTION, transform: *mut *mut ID2D1BlendTransform) -> HRESULT {
    let mut object: *mut d2d_transform = core::ptr::null_mut();

    *transform = core::ptr::null_mut();

    if input_count == 0 {
        return E_INVALIDARG;
    }

    object = calloc(1, core::mem::size_of::<d2d_transform>() as usize) as *mut d2d_transform;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1TransformNode_iface.lpVtbl = core::ptr::addr_of!(d2d_blend_transform_vtbl) as *mut ID2D1TransformNodeVtbl;
    (*object).refcount = 1;
    (*object).input_count = input_count;
    (*object).__bindgen_anon_1.blend_desc = *blend_desc;

    *transform = core::ptr::addr_of_mut!((*object).ID2D1TransformNode_iface) as *mut ID2D1BlendTransform;

    return S_OK;
}
unsafe extern "system" fn d2d_border_transform_QueryInterface(
    iface: *mut ID2D1BorderTransform,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1BorderTransform)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1ConcreteTransform)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1TransformNode)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *out = iface as *mut core::ffi::c_void;
        ID2D1BorderTransform_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(iid));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_border_transform_AddRef(iface: *mut ID2D1BorderTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1BorderTransform(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*transform).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}
unsafe extern "system" fn d2d_border_transform_Release(iface: *mut ID2D1BorderTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1BorderTransform(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*transform).refcount) as *mut LONG) as ULONG;

    if refcount == 0 {
        free(transform as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_border_transform_GetInputCount(
    iface: *mut ID2D1BorderTransform,
) -> UINT32 {
    // TRACE("iface %p.\n", iface);
    1
}
unsafe extern "system" fn d2d_border_transform_SetOutputBuffer(
    iface: *mut ID2D1BorderTransform,
    precision: D2D1_BUFFER_PRECISION,
    depth: D2D1_CHANNEL_DEPTH,
) -> HRESULT {
    // FIXME("iface %p, precision %u, depth %u stub.\n", iface, precision, depth);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_border_transform_SetCached(
    iface: *mut ID2D1BorderTransform,
    is_cached: BOOL,
) {
    // FIXME("iface %p, is_cached %d stub.\n", iface, is_cached);
}
unsafe extern "system" fn d2d_border_transform_SetExtendModeX(
    iface: *mut ID2D1BorderTransform,
    mode: D2D1_EXTEND_MODE,
) {
    let transform: *mut d2d_transform = impl_from_ID2D1BorderTransform(iface);

    match mode as u32 {
        D2D1_EXTEND_MODE_CLAMP | D2D1_EXTEND_MODE_WRAP | D2D1_EXTEND_MODE_MIRROR => {
            (*transform).__bindgen_anon_1.border.mode_x = mode;
        }
        _ => {}
    }
}
unsafe extern "system" fn d2d_border_transform_SetExtendModeY(
    iface: *mut ID2D1BorderTransform,
    mode: D2D1_EXTEND_MODE,
) {
    let transform: *mut d2d_transform = impl_from_ID2D1BorderTransform(iface);

    match mode as u32 {
        D2D1_EXTEND_MODE_CLAMP | D2D1_EXTEND_MODE_WRAP | D2D1_EXTEND_MODE_MIRROR => {
            (*transform).__bindgen_anon_1.border.mode_y = mode;
        }
        _ => {
            ;
        }
    }
}

unsafe extern "system" fn d2d_border_transform_GetExtendModeX(
    iface: *mut ID2D1BorderTransform,
) -> D2D1_EXTEND_MODE {
    let mut transform: *mut d2d_transform = impl_from_ID2D1BorderTransform(iface);
    TRACE!("iface %p.\n", iface);
    return (*transform).__bindgen_anon_1.border.mode_x;
}

unsafe extern "system" fn d2d_border_transform_GetExtendModeY(
    iface: *mut ID2D1BorderTransform,
) -> D2D1_EXTEND_MODE {
    let mut transform: *mut d2d_transform = impl_from_ID2D1BorderTransform(iface);

    return (*transform).__bindgen_anon_1.border.mode_y;
}

unsafe extern "C" fn d2d_border_transform_create(
    mut mode_x: D2D1_EXTEND_MODE,
    mut mode_y: D2D1_EXTEND_MODE,
    mut transform: *mut *mut ID2D1BorderTransform,
) -> HRESULT {
    let mut object: *mut d2d_transform = core::ptr::null_mut();

    *transform = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<d2d_transform>()) as *mut d2d_transform;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1TransformNode_iface.lpVtbl = core::ptr::addr_of!(d2d_border_transform_vtbl) as *mut ID2D1TransformNodeVtbl;
    (*object).refcount = 1;
    (*object).__bindgen_anon_1.border.mode_x = mode_x;
    (*object).__bindgen_anon_1.border.mode_y = mode_y;

    *transform = core::ptr::addr_of_mut!((*object).ID2D1TransformNode_iface) as *mut ID2D1BorderTransform;

    return S_OK;
}

unsafe extern "system" fn d2d_bounds_adjustment_transform_QueryInterface(
    iface: *mut ID2D1BoundsAdjustmentTransform,
    iid: REFIID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1BoundsAdjustmentTransform))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1TransformNode))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        *out = iface as *mut core::ffi::c_void;
        ID2D1BoundsAdjustmentTransform_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(iid as *const GUID));
    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_bounds_adjustment_transform_AddRef(
    iface: *mut ID2D1BoundsAdjustmentTransform,
) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1BoundsAdjustmentTransform(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*transform).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn d2d_bounds_adjustment_transform_Release(iface: *mut ID2D1BoundsAdjustmentTransform) -> ULONG {
    let transform: *mut d2d_transform = impl_from_ID2D1BoundsAdjustmentTransform(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*transform).refcount) as ULONG;

    if refcount == 0 {
        free(transform as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_bounds_adjustment_transform_GetInputCount(
    iface: *mut ID2D1BoundsAdjustmentTransform,
) -> UINT32 {
    // TRACE("iface %p.\n", iface);
    1
}
unsafe extern "system" fn d2d_bounds_adjustment_transform_SetOutputBounds(
    iface: *mut ID2D1BoundsAdjustmentTransform,
    bounds: *const D2D1_RECT_L,
) {
    let transform: *mut d2d_transform = impl_from_ID2D1BoundsAdjustmentTransform(iface);

    (*transform).__bindgen_anon_1.bounds = *bounds;
}

unsafe extern "system" fn d2d_bounds_adjustment_transform_GetOutputBounds(
    iface: *mut ID2D1BoundsAdjustmentTransform,
    bounds: *mut D2D1_RECT_L,
) {
    let mut transform: *mut d2d_transform = impl_from_ID2D1BoundsAdjustmentTransform(iface);

    *bounds = (*transform).__bindgen_anon_1.bounds;
}

unsafe extern "C" fn d2d_bounds_adjustment_transform_create(rect: *const D2D1_RECT_L, transform: *mut *mut ID2D1BoundsAdjustmentTransform) -> HRESULT {
    let mut object: *mut d2d_transform = core::ptr::null_mut();

    *transform = core::ptr::null_mut();

    object = calloc(1 as usize, core::mem::size_of::<d2d_transform>()) as *mut d2d_transform;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1TransformNode_iface.lpVtbl = core::ptr::addr_of!(d2d_bounds_adjustment_transform_vtbl) as *mut ID2D1TransformNodeVtbl;
    (*object).refcount = 1;
    (*object).__bindgen_anon_1.bounds = *rect;

    *transform = core::ptr::addr_of_mut!((*object).ID2D1TransformNode_iface) as *mut ID2D1BoundsAdjustmentTransform;

    return S_OK;
}

unsafe extern "C" fn d2d_transform_graph_get_node(
    graph: *const d2d_transform_graph,
    object: *mut ID2D1TransformNode,
) -> *mut d2d_transform_node {
    let mut node: *mut d2d_transform_node;
    node = CONTAINING_RECORD!((*graph).nodes.next, d2d_transform_node, entry);
    while &raw mut (*node).entry != &raw const (*graph).nodes as *mut list {
        if (*node).object == object {
            return node;
        }
        node = CONTAINING_RECORD!((*node).entry.next, d2d_transform_node, entry);
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn d2d_transform_graph_add_node(
    mut graph: *mut d2d_transform_graph,
    mut object: *mut ID2D1TransformNode,
) -> HRESULT {
    let mut node: *mut d2d_transform_node = core::ptr::null_mut::<d2d_transform_node>();
    node = calloc(
        1 as size_t,
        core::mem::size_of::<d2d_transform_node>() as size_t,
    ) as *mut d2d_transform_node;
    if node.is_null() {
        return E_OUTOFMEMORY;
    }
    (*node).input_count = ID2D1TransformNode_GetInputCount(object) as UINT32;
    (*node).inputs = calloc(
        (*node).input_count as size_t,
        core::mem::size_of::<*mut d2d_transform_node>() as size_t,
    ) as *mut *mut d2d_transform_node;
    if (*node).inputs.is_null() {
        free(node as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    (*node).object = object;
    ID2D1TransformNode_AddRef((*node).object);
    list_add_tail(
        core::ptr::addr_of_mut!((*graph).nodes),
        core::ptr::addr_of_mut!((*node).entry),
    );

    return S_OK;
}

unsafe extern "C" fn d2d_transform_node_disconnect(node: *mut d2d_transform_node) {
    let mut output: *mut d2d_transform_node = (*node).output;
    let mut i: UINT32 = 0;

    if output.is_null() {
        return;
    }

    i = 0;
    while i < (*output).input_count {
        if *(*output).inputs.offset(i as isize) == node {
            *(*output).inputs.offset(i as isize) = core::ptr::null_mut();
            break;
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn d2d_transform_graph_delete_node(
    mut graph: *mut d2d_transform_graph,
    mut node: *mut d2d_transform_node,
) {
    let mut i: ::core::ffi::c_uint;

    list_remove(core::ptr::addr_of_mut!((*node).entry));
    ID2D1TransformNode_Release((*node).object);

    i = 0 as ::core::ffi::c_uint;
    while i < (*graph).input_count {
        if (*(*graph).inputs.offset(i as isize)).node == node {
            memset(
                core::ptr::addr_of_mut!((*(*graph).inputs.offset(i as isize)).node) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                core::mem::size_of::<*mut d2d_transform_node>(),
            );
        }
        i = i.wrapping_add(1);
    }

    if (*graph).output == node {
        (*graph).output = core::ptr::null_mut::<d2d_transform_node>();
    }

    if !(*node).render_info.is_null() {
        ID2D1DrawInfo_Release(core::ptr::addr_of_mut!((*(*node).render_info).ID2D1DrawInfo_iface));
    }

    d2d_transform_node_disconnect(node);

    free((*node).inputs as *mut ::core::ffi::c_void);
    free(node as *mut ::core::ffi::c_void);
}

unsafe extern "C" fn d2d_transform_graph_clear(graph: *mut d2d_transform_graph) {
    let mut node: *mut d2d_transform_node = core::ptr::null_mut();
    let mut node_next: *mut d2d_transform_node = core::ptr::null_mut();
    node = ((*graph).nodes.next as *mut u8)
        .sub(core::mem::offset_of!(d2d_transform_node, entry)) as *mut d2d_transform_node;
    node_next = ((*node).entry.next as *mut u8)
        .sub(core::mem::offset_of!(d2d_transform_node, entry)) as *mut d2d_transform_node;
    while core::ptr::addr_of_mut!((*node).entry) != core::ptr::addr_of_mut!((*graph).nodes) {
        d2d_transform_graph_delete_node(graph, node);
        node = node_next;
        node_next = ((*node).entry.next as *mut u8)
            .sub(core::mem::offset_of!(d2d_transform_node, entry)) as *mut d2d_transform_node;
    }
    (*graph).passthrough = false;
}

unsafe extern "C" fn impl_from_ID2D1TransformGraph(
    mut iface: *mut ID2D1TransformGraph,
) -> *mut d2d_transform_graph {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_transform_graph, ID2D1TransformGraph_iface),
    ) as *mut d2d_transform_graph;
}
unsafe extern "system" fn d2d_transform_graph_QueryInterface(mut iface: *mut ID2D1TransformGraph, iid: *const IID, mut out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid as *const GUID, core::ptr::addr_of!(IID_ID2D1TransformGraph) as *const GUID) != false
        || IsEqualGUID!(iid as *const GUID, core::ptr::addr_of!(IID_IUnknown) as *const GUID) != false
    {
        ID2D1TransformGraph_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_transform_graph_AddRef(iface: *mut ID2D1TransformGraph) -> ULONG {
    let graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*graph).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_transform_graph_Release(mut iface: *mut ID2D1TransformGraph) -> ULONG {
    let mut graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*graph).refcount) as *mut LONG,
    ) as ULONG;

    if refcount == 0 {
        d2d_transform_graph_clear(graph);
        free((*graph).inputs as *mut core::ffi::c_void);
        free(graph as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_transform_graph_GetInputCount(
    mut iface: *mut ID2D1TransformGraph,
) -> UINT32 {
    let mut graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*graph).input_count as UINT32;
}
unsafe extern "system" fn d2d_transform_graph_SetSingleTransformNode(
    mut iface: *mut ID2D1TransformGraph,
    mut object: *mut ID2D1TransformNode,
) -> HRESULT {
    let mut graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let mut node: *mut d2d_transform_node = core::ptr::null_mut::<d2d_transform_node>();
    let mut i: core::ffi::c_uint = 0;
    let mut input_count: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, object %p.\n", iface, object);

    d2d_transform_graph_clear(graph);
    hr = d2d_transform_graph_add_node(graph, object);
    if hr < 0 {
        return hr;
    }

    node = d2d_transform_graph_get_node(graph, object);
    (*graph).output = node;

    input_count = ID2D1TransformNode_GetInputCount(object) as core::ffi::c_uint;
    if (*graph).input_count != input_count {
        return E_INVALIDARG;
    }

    i = 0;
    while i < (*graph).input_count {
        (*(*graph).inputs.add(i as usize)).node = node;
        (*(*graph).inputs.add(i as usize)).index = i;
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "system" fn d2d_transform_graph_AddNode(
    iface: *mut ID2D1TransformGraph,
    object: *mut ID2D1TransformNode,
) -> HRESULT {
    let graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    WINE_TRACE!("iface %p, object %p.\n", iface, object);
    if !d2d_transform_graph_get_node(graph, object).is_null() {
        return E_INVALIDARG;
    }
    return d2d_transform_graph_add_node(graph, object);
}

unsafe extern "system" fn d2d_transform_graph_RemoveNode(
    iface: *mut ID2D1TransformGraph,
    object: *mut ID2D1TransformNode,
) -> HRESULT {
    let mut graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let mut node: *mut d2d_transform_node;

    node = d2d_transform_graph_get_node(graph, object);
    if node.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }

    d2d_transform_graph_delete_node(graph, node);
    return S_OK;
}
unsafe extern "system" fn d2d_transform_graph_SetOutputNode(iface: *mut ID2D1TransformGraph, object: *mut ID2D1TransformNode) -> HRESULT {
    let mut graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let mut node: *mut d2d_transform_node = core::ptr::null_mut();
    TRACE!("iface %p, object %p.\n", iface, object);
    node = d2d_transform_graph_get_node(graph, object);
    if node.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }
    (*graph).output = node;
    (*graph).passthrough = false;
    return S_OK;
}

unsafe extern "system" fn d2d_transform_graph_ConnectNode(
    mut iface: *mut ID2D1TransformGraph,
    mut from_node: *mut ID2D1TransformNode,
    mut to_node: *mut ID2D1TransformNode,
    mut index: UINT32,
) -> HRESULT {
    let mut graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let mut from: *mut d2d_transform_node = core::ptr::null_mut::<d2d_transform_node>();
    let mut to: *mut d2d_transform_node = core::ptr::null_mut::<d2d_transform_node>();
    WINE_TRACE!("iface %p, from_node %p, to_node %p, index %u.\n", iface, from_node, to_node, index);
    from = d2d_transform_graph_get_node(graph, from_node);
    if from.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }
    to = d2d_transform_graph_get_node(graph, to_node);
    if to.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }
    if index >= (*to).input_count {
        return E_INVALIDARG;
    }
    d2d_transform_node_disconnect(from);
    let ref mut fresh17 = *(*to).inputs.offset(index as isize);
    *fresh17 = from;
    (*from).output = to;
    return S_OK;
}

unsafe extern "system" fn d2d_transform_graph_ConnectToEffectInput(
    iface: *mut ID2D1TransformGraph,
    input_index: UINT32,
    object: *mut ID2D1TransformNode,
    node_index: UINT32,
) -> HRESULT {
    let graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    let mut node: *mut d2d_transform_node;
    let mut count: core::ffi::c_uint;

    node = d2d_transform_graph_get_node(graph, object);
    if node.is_null() {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }

    if input_index >= (*graph).input_count {
        return E_INVALIDARG;
    }

    count = ID2D1TransformNode_GetInputCount(object) as core::ffi::c_uint;
    if node_index >= count {
        return E_INVALIDARG;
    }

    (*(*graph).inputs.offset(input_index as isize)).node = node;
    (*(*graph).inputs.offset(input_index as isize)).index = node_index;
    (*graph).passthrough = false;

    return S_OK;
}

unsafe extern "system" fn d2d_transform_graph_Clear(iface: *mut ID2D1TransformGraph) {
    let graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);

    TRACE!("iface %p.\n", iface);

    d2d_transform_graph_clear(graph);
}

unsafe extern "system" fn d2d_transform_graph_SetPassthroughGraph(iface: *mut ID2D1TransformGraph, index: UINT32) -> HRESULT {
    let graph: *mut d2d_transform_graph = impl_from_ID2D1TransformGraph(iface);
    TRACE!("iface %p, index %u.\n", iface, index);
    if index >= (*graph).input_count {
        return E_INVALIDARG;
    }
    d2d_transform_graph_clear(graph);
    (*graph).passthrough = true;
    (*graph).passthrough_input = index;
    return S_OK;
}

unsafe extern "C" fn d2d_transform_graph_create(input_count: UINT32, graph: *mut *mut d2d_transform_graph) -> HRESULT {
    let mut object: *mut d2d_transform_graph;

    object = calloc(1 as size_t, ::core::mem::size_of::<d2d_transform_graph>() as size_t) as *mut d2d_transform_graph;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1TransformGraph_iface.lpVtbl = &raw const d2d_transform_graph_vtbl;
    (*object).refcount = 1 as LONG;
    list_init(&raw mut (*object).nodes);

    (*object).inputs = calloc(input_count as size_t, ::core::mem::size_of::<d2d_transform_node_connection>() as size_t) as *mut d2d_transform_node_connection;
    if (*object).inputs.is_null() {
        free(object as *mut ::core::ffi::c_void);
        return E_OUTOFMEMORY;
    }
    (*object).input_count = input_count as ::core::ffi::c_uint;

    *graph = object;

    return S_OK;
}

unsafe extern "system" fn d2d_effect_impl_QueryInterface(iface: *mut ID2D1EffectImpl, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, &IID_ID2D1EffectImpl) != false
            || IsEqualGUID!(iid, &IID_IUnknown) != false
    {
        ID2D1EffectImpl_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_effect_impl_AddRef(iface: *mut ID2D1EffectImpl) -> ULONG {
    2
}
unsafe extern "system" fn d2d_effect_impl_Release(iface: *mut ID2D1EffectImpl) -> ULONG {
    1
}
unsafe extern "system" fn d2d_effect_impl_Initialize(
    iface: *mut ID2D1EffectImpl,
    context: *mut ID2D1EffectContext,
    graph: *mut ID2D1TransformGraph,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn d2d_effect_impl_PrepareForRender(
    iface: *mut ID2D1EffectImpl,
    r#type: D2D1_CHANGE_TYPE,
) -> HRESULT {
    S_OK
}
unsafe extern "system" fn d2d_effect_impl_SetGraph(
    iface: *mut ID2D1EffectImpl,
    graph: *mut ID2D1TransformGraph,
) -> HRESULT {
    S_OK
}

unsafe extern "system" fn builtin_factory_stub(effect_impl: *mut *mut IUnknown) -> HRESULT {
    static mut builtin_stub: ID2D1EffectImpl = ID2D1EffectImpl {
        lpVtbl: core::ptr::addr_of!(d2d_effect_impl_vtbl),
    };

    *effect_impl = core::ptr::addr_of_mut!(builtin_stub) as *mut IUnknown;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effects_init_builtins(mut factory: *mut d2d_factory) {
    static mut builtin_effects: [builtin_description; 6] = unsafe {
        [
            builtin_description {
                clsid: &raw const CLSID_D2D12DAffineTransform,
                description: &raw const _2d_affine_transform_description as *const WCHAR,
            },
            builtin_description {
                clsid: &raw const CLSID_D2D13DPerspectiveTransform,
                description: &raw const _3d_perspective_transform_description as *const WCHAR,
            },
            builtin_description {
                clsid: &raw const CLSID_D2D1Composite,
                description: &raw const composite_description as *const WCHAR,
            },
            builtin_description {
                clsid: &raw const CLSID_D2D1Crop,
                description: &raw const crop_description as *const WCHAR,
            },
            builtin_description {
                clsid: &raw const CLSID_D2D1Shadow,
                description: &raw const shadow_description as *const WCHAR,
            },
            builtin_description {
                clsid: &raw const CLSID_D2D1Grayscale,
                description: &raw const grayscale_description as *const WCHAR,
            },
        ]
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    i = 0;
    while (i as usize) < (ARRAY_SIZE!(builtin_effects) as usize) {
        hr = d2d_factory_register_builtin_effect(
            factory,
            builtin_effects[i as usize].clsid,
            builtin_effects[i as usize].description,
            ::core::ptr::null::<D2D1_PROPERTY_BINDING>(),
            0 as UINT32,
            Some(builtin_factory_stub),
        );
        if hr < 0 {
            WARN!(
                "Failed to register the effect %s, hr %#lx.\n",
                wine_dbgstr_guid(builtin_effects[i as usize].clsid as *const GUID),
                hr
            );
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn d2d_effect_parse_float_array(
    mut type_0: D2D1_PROPERTY_TYPE,
    mut value: *const WCHAR,
    mut vec: *mut ::core::ffi::c_float,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;
    let mut num_components: ::core::ffi::c_uint = 0;
    let mut end_ptr: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    match type_0 as ::core::ffi::c_uint {
        D2D1_PROPERTY_TYPE_VECTOR2 | D2D1_PROPERTY_TYPE_VECTOR3 | D2D1_PROPERTY_TYPE_VECTOR4 => {
            num_components = (type_0 as ::core::ffi::c_uint)
                .wrapping_sub(D2D1_PROPERTY_TYPE_VECTOR2 as ::core::ffi::c_uint)
                .wrapping_add(2 as ::core::ffi::c_uint);
        }
        D2D1_PROPERTY_TYPE_MATRIX_3X2 => {
            num_components = 6 as ::core::ffi::c_uint;
        }
        D2D1_PROPERTY_TYPE_MATRIX_4X3 | D2D1_PROPERTY_TYPE_MATRIX_4X4 | D2D1_PROPERTY_TYPE_MATRIX_5X4 => {
            num_components = (type_0 as ::core::ffi::c_uint)
                .wrapping_sub(D2D1_PROPERTY_TYPE_MATRIX_4X3 as ::core::ffi::c_uint)
                .wrapping_mul(4 as ::core::ffi::c_uint)
                .wrapping_add(12 as ::core::ffi::c_uint);
        }
        _ => return E_UNEXPECTED,
    }
    let fresh20 = value;
    value = value.offset(1);
    if *fresh20 as ::core::ffi::c_int != '(' as i32 {
        return E_INVALIDARG;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < num_components {
        *vec.offset(i as isize) =
            wcstof(value as *const wchar_t, &raw mut end_ptr);
        if value == end_ptr as *const WCHAR {
            return E_INVALIDARG;
        }
        value = end_ptr;
        if !(i == num_components.wrapping_sub(1 as ::core::ffi::c_uint)) {
            let fresh21 = value;
            value = value.offset(1);
            if *fresh21 as ::core::ffi::c_int != ',' as i32 {
                return E_INVALIDARG;
            }
        }
        i = i.wrapping_add(1);
    }
    return S_OK;
}

unsafe extern "C" fn d2d_effect_properties_internal_add(
    mut props: *mut d2d_effect_properties,
    mut name: *const WCHAR,
    mut index: UINT32,
    mut subprop: BOOL,
    mut type_0: D2D1_PROPERTY_TYPE,
    mut value: *const WCHAR,
) -> HRESULT {
    let mut sizes: [UINT32; 19] = [0; 19];
    sizes[D2D1_PROPERTY_TYPE_UNKNOWN as usize] = 0 as UINT32;
    sizes[D2D1_PROPERTY_TYPE_STRING as usize] = 0 as UINT32;
    sizes[D2D1_PROPERTY_TYPE_BOOL as usize] = ::core::mem::size_of::<BOOL>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_UINT32 as usize] = ::core::mem::size_of::<UINT32>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_INT32 as usize] = ::core::mem::size_of::<INT32>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_FLOAT as usize] = ::core::mem::size_of::<::core::ffi::c_float>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_VECTOR2 as usize] = ::core::mem::size_of::<D2D_VECTOR_2F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_VECTOR3 as usize] = ::core::mem::size_of::<D2D_VECTOR_3F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_VECTOR4 as usize] = ::core::mem::size_of::<D2D_VECTOR_4F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_BLOB as usize] = 0 as UINT32;
    sizes[D2D1_PROPERTY_TYPE_IUNKNOWN as usize] = ::core::mem::size_of::<*mut IUnknown>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_ENUM as usize] = ::core::mem::size_of::<UINT32>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_ARRAY as usize] = ::core::mem::size_of::<UINT32>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_CLSID as usize] = ::core::mem::size_of::<CLSID>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_MATRIX_3X2 as usize] = ::core::mem::size_of::<D2D_MATRIX_3X2_F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_MATRIX_4X3 as usize] = ::core::mem::size_of::<D2D_MATRIX_4X3_F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_MATRIX_4X4 as usize] = ::core::mem::size_of::<D2D_MATRIX_4X4_F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_MATRIX_5X4 as usize] = ::core::mem::size_of::<D2D_MATRIX_5X4_F>() as UINT32;
    sizes[D2D1_PROPERTY_TYPE_COLOR_CONTEXT as usize] = ::core::mem::size_of::<*mut ID2D1ColorContext>() as UINT32;

    let mut p: *mut d2d_effect_property = ::core::ptr::null_mut::<d2d_effect_property>();
    let mut hr: HRESULT = 0;

    assert!(
        (type_0 as UINT32) >= D2D1_PROPERTY_TYPE_STRING && (type_0 as UINT32) <= D2D1_PROPERTY_TYPE_COLOR_CONTEXT
    );

    if d2d_array_reserve(
        ::core::ptr::addr_of_mut!((*props).properties) as *mut *mut ::core::ffi::c_void,
        ::core::ptr::addr_of_mut!((*props).size),
        (*props).count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<d2d_effect_property>() as size_t,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }

    /* TODO: we could save some space for properties that have both getter and setter. */
    if d2d_array_reserve(
        ::core::ptr::addr_of_mut!((*props).data.ptr) as *mut *mut ::core::ffi::c_void,
        ::core::ptr::addr_of_mut!((*props).data.size),
        (*props).data.count.wrapping_add(sizes[type_0 as usize] as size_t),
        ::core::mem::size_of::<BYTE>() as size_t,
    ) == 0
    {
        return E_OUTOFMEMORY;
    }
    (*props).data.count = (*props).data.count.wrapping_add(sizes[type_0 as usize] as size_t);

    let fresh19 = (*props).count;
    (*props).count = (*props).count.wrapping_add(1);
    p = (*props).properties.offset(fresh19 as isize);
    memset(
        p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<d2d_effect_property>() as size_t,
    );
    (*p).index = index;
    if (*p).index < 0x80000000 as UINT32 {
        (*props).custom_count = (*props).custom_count.wrapping_add(1);
        /* FIXME: this should probably be controlled by subproperty */
        (*p).readonly = FALSE as BOOL;
    } else if subprop != 0 {
        (*p).readonly = TRUE as BOOL;
    } else {
        (*p).readonly = (index != D2D1_PROPERTY_CACHED as UINT32
            && index != D2D1_PROPERTY_PRECISION as UINT32) as ::core::ffi::c_int as BOOL;
    }
    (*p).name = wcsdup(name) as *mut WCHAR;
    (*p).type_ = type_0;
    if (*p).type_ as UINT32 == D2D1_PROPERTY_TYPE_STRING as UINT32 {
        (*p).data.ptr = wcsdup(value) as *mut ::core::ffi::c_void;
        (*p).size = (if !value.is_null() {
            (wcslen(value) as usize)
                .wrapping_add(1 as usize)
                .wrapping_mul(::core::mem::size_of::<WCHAR>() as usize)
        } else {
            ::core::mem::size_of::<WCHAR>() as usize
        }) as UINT32;
    } else if (*p).type_ as UINT32 == D2D1_PROPERTY_TYPE_BLOB as UINT32 {
        (*p).data.ptr = ::core::ptr::null_mut();
        (*p).size = 0 as UINT32;
    } else {
        let mut src: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
        let mut _uint32: UINT32 = 0;
        let mut _vec: [::core::ffi::c_float; 20] = [0.0; 20];
        let mut _clsid: CLSID = ::core::mem::zeroed();
        let mut _bool: BOOL = 0;

        (*p).data.offset = (*props).offset;
        (*p).size = sizes[type_0 as usize];
        (*props).offset = (*props).offset.wrapping_add((*p).size as size_t);

        if !value.is_null() {
            match (*p).type_ as UINT32 {
                D2D1_PROPERTY_TYPE_UINT32 | D2D1_PROPERTY_TYPE_INT32 => {
                    _uint32 = wcstoul(
                        value,
                        ::core::ptr::null_mut(),
                        0 as ::core::ffi::c_int,
                    ) as UINT32;
                    src = ::core::ptr::addr_of_mut!(_uint32) as *mut ::core::ffi::c_void;
                }
                D2D1_PROPERTY_TYPE_ENUM => {
                    _uint32 = wcstoul(
                        value,
                        ::core::ptr::null_mut(),
                        10 as ::core::ffi::c_int,
                    ) as UINT32;
                    src = ::core::ptr::addr_of_mut!(_uint32) as *mut ::core::ffi::c_void;
                }
                D2D1_PROPERTY_TYPE_BOOL => {
                    if wcscmp(value, RUSTCONV_WSTR_CD28B1A69262.as_ptr()) == 0 {
                        _bool = TRUE as BOOL;
                    } else if wcscmp(value, RUSTCONV_WSTR_44C8518BCAAF.as_ptr()) == 0 {
                        _bool = FALSE as BOOL;
                    } else {
                        return E_INVALIDARG;
                    }
                    src = ::core::ptr::addr_of_mut!(_bool) as *mut ::core::ffi::c_void;
                }
                D2D1_PROPERTY_TYPE_CLSID => {
                    CLSIDFromString(value, ::core::ptr::addr_of_mut!(_clsid));
                    src = ::core::ptr::addr_of_mut!(_clsid) as *mut ::core::ffi::c_void;
                }
                D2D1_PROPERTY_TYPE_VECTOR2
                | D2D1_PROPERTY_TYPE_VECTOR3
                | D2D1_PROPERTY_TYPE_VECTOR4
                | D2D1_PROPERTY_TYPE_MATRIX_3X2
                | D2D1_PROPERTY_TYPE_MATRIX_4X3
                | D2D1_PROPERTY_TYPE_MATRIX_4X4
                | D2D1_PROPERTY_TYPE_MATRIX_5X4 => {
                    hr = d2d_effect_parse_float_array(
                        (*p).type_,
                        value,
                        ::core::ptr::addr_of_mut!(_vec) as *mut ::core::ffi::c_float,
                    );
                    if hr < 0 as HRESULT {
                        WARN!(
                            "Failed to parse float array %s for type %u.\n",
                            wine_dbgstr_w(value),
                            (*p).type_ as UINT32
                        );
                        return hr;
                    }
                    src = ::core::ptr::addr_of_mut!(_vec) as *mut ::core::ffi::c_float
                        as *mut ::core::ffi::c_void;
                }
                D2D1_PROPERTY_TYPE_IUNKNOWN | D2D1_PROPERTY_TYPE_COLOR_CONTEXT => {}
                _ => {
                    FIXME!(
                        "Initial value for property type %u is not handled.\n",
                        (*p).type_ as UINT32
                    );
                }
            }

            if !src.is_null() && (*p).size != 0 {
                memcpy(
                    (*props).data.ptr.offset((*p).data.offset as isize) as *mut ::core::ffi::c_void,
                    src,
                    (*p).size as size_t,
                );
            }
        } else if (*p).size != 0 {
            memset(
                (*props).data.ptr.offset((*p).data.offset as isize) as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (*p).size as size_t,
            );
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_properties_add(props: *mut d2d_effect_properties, name: *const WCHAR, index: UINT32, type_0: D2D1_PROPERTY_TYPE, value: *const WCHAR) -> HRESULT {
    return d2d_effect_properties_internal_add(props, name, index, (FALSE) as BOOL, type_0, value);
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_subproperties_add(props: *mut d2d_effect_properties, name: *const WCHAR, index: UINT32, type_: D2D1_PROPERTY_TYPE, value: *const WCHAR) -> HRESULT {
    return d2d_effect_properties_internal_add(props, name, index, (TRUE) as BOOL, type_, value);
}

unsafe extern "C" fn d2d_effect_duplicate_properties(
    mut effect: *mut d2d_effect,
    mut dst: *mut d2d_effect_properties,
    mut src: *const d2d_effect_properties,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut i: size_t = 0 as size_t;
    *dst = *src;
    (*dst).effect = effect as *mut d2d_effect;
    (*dst).data.ptr = malloc((*dst).data.size) as *mut BYTE;
    if (*dst).data.ptr.is_null() {
        return E_OUTOFMEMORY;
    }
    memcpy(
        (*dst).data.ptr as *mut ::core::ffi::c_void,
        (*src).data.ptr as *const ::core::ffi::c_void,
        (*dst).data.size,
    );
    (*dst).properties = calloc(
        (*dst).size,
        ::core::mem::size_of::<d2d_effect_property>() as size_t,
    ) as *mut d2d_effect_property;
    if (*dst).properties.is_null() {
        return E_OUTOFMEMORY;
    }
    while i < (*dst).count {
        let mut d: *mut d2d_effect_property =
            (*dst).properties.offset(i as isize) as *mut d2d_effect_property;
        let mut s: *const d2d_effect_property =
            (*src).properties.offset(i as isize) as *mut d2d_effect_property;
        *d = *s;
        (*d).name = wcsdup((*s).name) as *mut WCHAR;
        if (*d).type_ as ::core::ffi::c_uint
            == D2D1_PROPERTY_TYPE_STRING as ::core::ffi::c_uint
        {
            (*d).data.ptr = wcsdup((*s).data.ptr as *mut WCHAR) as *mut ::core::ffi::c_void;
        }
        if !(*s).subproperties.is_null() {
            (*d).subproperties = calloc(
                1 as size_t,
                ::core::mem::size_of::<d2d_effect_properties>() as size_t,
            ) as *mut d2d_effect_properties;
            if (*d).subproperties.is_null() {
                return E_OUTOFMEMORY;
            }
            hr = d2d_effect_duplicate_properties(
                effect,
                (*d).subproperties as *mut d2d_effect_properties,
                (*s).subproperties,
            );
            if hr < 0 {
                return hr;
            }
        }
        i = i.wrapping_add(1);
    }
    return S_OK;
}

unsafe extern "C" fn d2d_effect_properties_get_property_by_index(
    properties: *const d2d_effect_properties,
    index: UINT32,
) -> *mut d2d_effect_property {
    let mut i: ::core::ffi::c_uint = 0;
    while (i as size_t) < (*properties).count {
        if (*(*properties).properties.offset(i as isize)).index == index {
            return (*properties).properties.offset(i as isize) as *mut d2d_effect_property;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<d2d_effect_property>();
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_properties_get_property_by_name(properties: *const d2d_effect_properties, name: *const WCHAR) -> *mut d2d_effect_property {
    let mut i: u32 = 0;
    i = 0 as u32;
    while (i as usize) < (*properties).count as usize {
        if wcscmp(
            (*(*properties).properties.offset(i as isize)).name,
            name,
        ) == 0
        {
            return (*properties).properties.offset(i as isize) as *mut d2d_effect_property;
        }
        i = i.wrapping_add(1);
    }
    return core::ptr::null_mut::<d2d_effect_property>();
}

unsafe extern "C" fn d2d_effect_properties_get_value_size(
    properties: *const d2d_effect_properties,
    index: UINT32,
) -> UINT32 {
    let effect: *mut d2d_effect = (*properties).effect as *mut d2d_effect;
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    let mut size: UINT32 = 0;

    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return 0;
    }

    if (*prop).get_function.is_some() {
        if (*prop).get_function.unwrap_unchecked()(
            (*effect).impl_ as *mut IUnknown,
            core::ptr::null_mut::<BYTE>(),
            0,
            core::ptr::addr_of_mut!(size),
        ) < 0
        {
            return 0;
        }
        return size;
    }

    return (*prop).size;
}

unsafe extern "C" fn d2d_effect_return_string(str: *const WCHAR, buffer: *mut WCHAR, buffer_size: UINT32) -> HRESULT {
    let mut size: UINT32 = if !str.is_null() {
        wcslen(str) as UINT32
    } else {
        0
    };
    if size >= buffer_size {
        return D2DERR_INSUFFICIENT_BUFFER;
    }
    if !str.is_null() {
        memcpy(
            buffer as *mut core::ffi::c_void,
            str as *const core::ffi::c_void,
            (size.wrapping_add(1) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
        );
    } else {
        *buffer = 0;
    }
    return S_OK;
}

unsafe extern "C" fn d2d_effect_property_get_value(
    properties: *const d2d_effect_properties,
    prop: *const d2d_effect_property,
    type_0: D2D1_PROPERTY_TYPE,
    value: *mut BYTE,
    size: UINT32,
) -> HRESULT {
    let effect: *mut d2d_effect = (*properties).effect as *mut d2d_effect;
    let mut actual_size: UINT32 = 0;

    memset(value as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, size as size_t);

    if type_0 as ::core::ffi::c_uint != D2D1_PROPERTY_TYPE_UNKNOWN as ::core::ffi::c_uint
        && (*prop).type_ as ::core::ffi::c_uint != type_0 as ::core::ffi::c_uint
    {
        return E_INVALIDARG;
    }
    /* Do not check sizes for variable-length properties. */
    if (*prop).type_ as ::core::ffi::c_uint != D2D1_PROPERTY_TYPE_STRING as ::core::ffi::c_uint
        && (*prop).type_ as ::core::ffi::c_uint != D2D1_PROPERTY_TYPE_BLOB as ::core::ffi::c_uint
        && (*prop).size != size
    {
        return E_INVALIDARG;
    }

    if (*prop).get_function.is_some() {
        return (*prop).get_function.unwrap_unchecked()(
            (*effect).impl_ as *mut IUnknown,
            value,
            size,
            &raw mut actual_size,
        );
    }

    match (*prop).type_ as ::core::ffi::c_uint {
        D2D1_PROPERTY_TYPE_BLOB => {
            memset(value as *mut ::core::ffi::c_void, 0 as ::core::ffi::c_int, size as size_t);
        }
        D2D1_PROPERTY_TYPE_STRING => {
            return d2d_effect_return_string(
                (*prop).data.ptr as *const WCHAR,
                value as *mut WCHAR,
                (size as usize).wrapping_div(::core::mem::size_of::<WCHAR>() as usize) as UINT32,
            );
        }
        _ => {
            memcpy(
                value as *mut ::core::ffi::c_void,
                (*properties).data.ptr.offset((*prop).data.offset as isize) as *const ::core::ffi::c_void,
                size as size_t,
            );
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_property_get_uint32_value(properties: *const d2d_effect_properties, prop: *const d2d_effect_property, value: *mut UINT32) -> HRESULT {
    return d2d_effect_property_get_value(
        properties,
        prop,
        D2D1_PROPERTY_TYPE_UINT32,
        value as *mut BYTE,
        core::mem::size_of::<UINT32>() as UINT32,
    );
}

unsafe extern "C" fn d2d_effect_property_set_value(
    properties: *mut d2d_effect_properties,
    prop: *mut d2d_effect_property,
    type_0: D2D1_PROPERTY_TYPE,
    value: *const BYTE,
    size: UINT32,
) -> HRESULT {
    let effect: *mut d2d_effect = (*properties).effect as *mut d2d_effect;
    if (*prop).readonly != 0 || effect.is_null() {
        return E_INVALIDARG;
    }
    if type_0 as ::core::ffi::c_uint != D2D1_PROPERTY_TYPE_UNKNOWN as ::core::ffi::c_uint
        && (*prop).type_ as ::core::ffi::c_uint != type_0 as ::core::ffi::c_uint
    {
        return E_INVALIDARG;
    }
    if (*prop).get_function.is_some() && (*prop).set_function.is_none() {
        return E_INVALIDARG;
    }
    if (*prop).index < 0x80000000 && (*prop).set_function.is_none() {
        return E_INVALIDARG;
    }

    if (*prop).set_function.is_some() {
        return (*prop).set_function.unwrap_unchecked()(
            (*effect).impl_ as *mut IUnknown,
            value,
            size,
        );
    }

    if (*prop).size != size {
        return E_INVALIDARG;
    }

    match (*prop).type_ as ::core::ffi::c_uint {
        D2D1_PROPERTY_TYPE_BOOL | D2D1_PROPERTY_TYPE_UINT32 | D2D1_PROPERTY_TYPE_ENUM => {
            memcpy(
                (*properties).data.ptr.offset((*prop).data.offset as isize)
                    as *mut ::core::ffi::c_void,
                value as *const ::core::ffi::c_void,
                size as usize,
            );
        }
        _ => {
            FIXME!("Unhandled type %u.\n", (*prop).type_ as ::core::ffi::c_uint);
        }
    }

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_properties_cleanup(props: *mut d2d_effect_properties) {
    let mut p: *mut d2d_effect_property;
    let mut i: size_t = 0;
    while i < (*props).count {
        p = (*props).properties.add(i as usize);
        free(((*p).name).cast());
        if (*p).type_ as ::core::ffi::c_uint == D2D1_PROPERTY_TYPE_STRING as ::core::ffi::c_uint {
            free((*p).data.ptr);
        }
        if !(*p).subproperties.is_null() {
            d2d_effect_properties_cleanup((*p).subproperties as *mut d2d_effect_properties);
            free(((*p).subproperties).cast());
        }
        i = i.wrapping_add(1);
    }
    free(((*props).properties).cast());
    free(((*props).data.ptr).cast());
}

unsafe extern "C" fn impl_from_ID2D1EffectContext(
    iface: *mut ID2D1EffectContext,
) -> *mut d2d_effect_context {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_effect_context, ID2D1EffectContext_iface),
    ) as *mut d2d_effect_context;
}

unsafe extern "system" fn d2d_effect_context_QueryInterface(iface: *mut ID2D1EffectContext, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1EffectContext)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        ID2D1EffectContext_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_effect_context_AddRef(mut iface: *mut ID2D1EffectContext) -> ULONG {
    let mut effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*effect_context).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_effect_context_Release(iface: *mut ID2D1EffectContext) -> ULONG {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*effect_context).refcount) as *mut i32,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        ID2D1DeviceContext6_Release(
            core::ptr::addr_of_mut!((*(*effect_context).device_context).ID2D1DeviceContext6_iface),
        );
        free(effect_context as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_effect_context_GetDpi(iface: *mut ID2D1EffectContext, dpi_x: *mut f32, dpi_y: *mut f32) {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);

    ID2D1DeviceContext6_GetDpi(core::ptr::addr_of_mut!((*(*effect_context).device_context).ID2D1DeviceContext6_iface), dpi_x, dpi_y);
}

unsafe extern "system" fn d2d_effect_context_CreateEffect(
    mut iface: *mut ID2D1EffectContext,
    clsid: *const CLSID,
    mut effect: *mut *mut ID2D1Effect,
) -> HRESULT {
    let mut effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    WINE_TRACE!("iface %p, clsid %s, effect %p.\n", iface, debugstr_guid(clsid as *const _GUID), effect);
    return ID2D1DeviceContext6_CreateEffect(
        &raw mut (*(*effect_context).device_context).ID2D1DeviceContext6_iface,
        clsid,
        effect,
    );
}
unsafe extern "system" fn d2d_effect_context_GetMaximumSupportedFeatureLevel(
    iface: *mut ID2D1EffectContext,
    levels: *const D3D_FEATURE_LEVEL,
    level_count: UINT32,
    max_level: *mut D3D_FEATURE_LEVEL,
) -> HRESULT {
    // FIXME("iface %p, levels %p, level_count %u, max_level %p stub!\n", iface, levels, level_count, max_level);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_effect_context_CreateTransformNodeFromEffect(
    iface: *mut ID2D1EffectContext,
    effect: *mut ID2D1Effect,
    node: *mut *mut ID2D1TransformNode,
) -> HRESULT {
    // FIXME("iface %p, effect %p, node %p stub!\n", iface, effect, node);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_effect_context_CreateBlendTransform(
    iface: *mut ID2D1EffectContext,
    num_inputs: UINT32,
    description: *const D2D1_BLEND_DESCRIPTION,
    transform: *mut *mut ID2D1BlendTransform,
) -> HRESULT {
    WINE_TRACE!("iface %p, num_inputs %u, description %p, transform %p,\n", iface, num_inputs, description, transform);
    return d2d_blend_transform_create(num_inputs, description, transform);
}

unsafe extern "system" fn d2d_effect_context_CreateBorderTransform(
    iface: *mut ID2D1EffectContext,
    mode_x: D2D1_EXTEND_MODE,
    mode_y: D2D1_EXTEND_MODE,
    transform: *mut *mut ID2D1BorderTransform,
) -> HRESULT {
    WINE_TRACE!("iface %p, mode_x %#x, mode_y %#x, transform %p.\n", iface, mode_x as ::core::ffi::c_uint, mode_y as ::core::ffi::c_uint, transform);
    return d2d_border_transform_create(mode_x, mode_y, transform);
}
unsafe extern "system" fn d2d_effect_context_CreateOffsetTransform(
    mut iface: *mut ID2D1EffectContext,
    mut offset: D2D1_POINT_2L,
    mut transform: *mut *mut ID2D1OffsetTransform,
) -> HRESULT {
    WINE_TRACE!("iface %p, offset %s, transform %p.\n", iface, debug_d2d_point_2l(core::ptr::addr_of_mut!(offset)), transform);
    return d2d_offset_transform_create(offset, transform);
}

unsafe extern "system" fn d2d_effect_context_CreateBoundsAdjustmentTransform(
    mut iface: *mut ID2D1EffectContext,
    mut output_rect: *const D2D1_RECT_L,
    mut transform: *mut *mut ID2D1BoundsAdjustmentTransform,
) -> HRESULT {
    return d2d_bounds_adjustment_transform_create(output_rect, transform);
}
unsafe extern "system" fn d2d_effect_context_LoadPixelShader(
    iface: *mut ID2D1EffectContext,
    shader_id: REFGUID,
    buffer: *const BYTE,
    buffer_size: UINT32,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let device: *mut d2d_device = (*(*effect_context).device_context).device;
    let mut shader: *mut ID3D11PixelShader = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, shader_id %s, buffer %p, buffer_size %u.\n",
        iface,
        debugstr_guid(shader_id),
        buffer,
        buffer_size
    );

    if d2d_device_get_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        core::ptr::null_mut(),
    ) != 0
    {
        return S_OK;
    }

    hr = ID3D11Device1_CreatePixelShader(
        (*(*effect_context).device_context).d3d_device,
        buffer as *const core::ffi::c_void,
        buffer_size as SIZE_T,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(shader),
    );
    if hr < 0 {
        WARN!("Failed to create a pixel shader, hr %#lx.\n", hr);
        return hr;
    }

    hr = d2d_device_add_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        shader as *mut IUnknown,
    );
    ID3D11PixelShader_Release(shader);

    return hr;
}

unsafe extern "system" fn d2d_effect_context_LoadVertexShader(
    iface: *mut ID2D1EffectContext,
    shader_id: REFGUID,
    buffer: *const BYTE,
    buffer_size: UINT32,
) -> HRESULT {
    let mut effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let mut device: *mut d2d_device = (*(*effect_context).device_context).device;
    let mut shader: *mut ID3D11VertexShader = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, shader_id %s, buffer %p, buffer_size %u.\n",
        iface,
        debugstr_guid(shader_id),
        buffer,
        buffer_size
    );

    if d2d_device_get_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        core::ptr::null_mut(),
    ) != 0
    {
        return S_OK;
    }

    hr = ID3D11Device1_CreateVertexShader(
        (*(*effect_context).device_context).d3d_device,
        buffer as *const core::ffi::c_void,
        buffer_size as SIZE_T,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(shader),
    );
    if hr < 0 {
        WARN!("Failed to create vertex shader, hr %#lx.\n", hr);
        return hr;
    }

    hr = d2d_device_add_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        shader as *mut IUnknown,
    );
    ID3D11VertexShader_Release(shader);

    return hr;
}

unsafe extern "system" fn d2d_effect_context_LoadComputeShader(
    iface: *mut ID2D1EffectContext,
    shader_id: *const GUID,
    buffer: *const BYTE,
    buffer_size: UINT32,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let device: *mut d2d_device = (*(*effect_context).device_context).device as *mut d2d_device;
    let mut shader: *mut ID3D11ComputeShader = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if d2d_device_get_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        core::ptr::null_mut(),
    ) != 0
    {
        return S_OK;
    }

    hr = ID3D11Device1_CreateComputeShader(
        (*(*effect_context).device_context).d3d_device,
        buffer as *const core::ffi::c_void,
        (buffer_size) as SIZE_T,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(shader),
    );
    if hr < 0 {
        WARN!("Failed to create a compute shader, hr %#lx.\n", hr);
        return hr;
    }

    hr = d2d_device_add_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        shader as *mut IUnknown,
    );
    ID3D11ComputeShader_Release(shader);

    return hr;
}

unsafe extern "system" fn d2d_effect_context_IsShaderLoaded(iface: *mut ID2D1EffectContext, shader_id: *const GUID) -> BOOL {
    let mut effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let mut device: *mut d2d_device = (*(*effect_context).device_context).device as *mut d2d_device;
    return d2d_device_get_indexed_object(
        core::ptr::addr_of_mut!((*device).shaders),
        shader_id,
        core::ptr::null_mut::<*mut IUnknown>(),
    );
}
unsafe extern "system" fn d2d_effect_context_CreateResourceTexture(
    iface: *mut ID2D1EffectContext,
    id: *const GUID,
    texture_properties: *const D2D1_RESOURCE_TEXTURE_PROPERTIES,
    data: *const BYTE,
    strides: *const UINT32,
    data_size: UINT32,
    texture: *mut *mut ID2D1ResourceTexture,
) -> HRESULT {
    // FIXME("iface %p, id %s, texture_properties %p, data %p, strides %p, data_size %u, texture %p stub!\n", iface, debugstr_guid(id), texture_properties, data, strides, data_size, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_effect_context_FindResourceTexture(
    iface: *mut ID2D1EffectContext,
    id: *const GUID,
    texture: *mut *mut ID2D1ResourceTexture,
) -> HRESULT {
    // FIXME("iface %p, id %s, texture %p stub!\n", iface, debugstr_guid(id), texture);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_effect_context_CreateVertexBuffer(
    iface: *mut ID2D1EffectContext,
    buffer_properties: *const D2D1_VERTEX_BUFFER_PROPERTIES,
    id: *const GUID,
    custom_buffer_properties: *const D2D1_CUSTOM_VERTEX_BUFFER_PROPERTIES,
    buffer: *mut *mut ID2D1VertexBuffer,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let context: *mut d2d_device_context = (*effect_context).device_context;
    let mut hr: HRESULT;

    FIXME!(
        "iface %p, buffer_properties %p, id %s, custom_buffer_properties %p, buffer %p stub!\n",
        iface,
        buffer_properties,
        debugstr_guid(id),
        custom_buffer_properties,
        buffer
    );

    if !id.is_null()
        && d2d_device_get_indexed_object(
            &raw mut (*context).vertex_buffers,
            id,
            buffer as *mut *mut IUnknown,
        ) != 0
    {
        return S_OK;
    }

    hr = d2d_vertex_buffer_create(buffer);
    if hr >= 0 {
        if !id.is_null() {
            hr = d2d_device_add_indexed_object(
                &raw mut (*context).vertex_buffers,
                id,
                *buffer as *mut IUnknown,
            );
        }
    }

    if hr < 0 {
        *buffer = core::ptr::null_mut();
    }

    return hr;
}

unsafe extern "system" fn d2d_effect_context_FindVertexBuffer(
    iface: *mut ID2D1EffectContext,
    id: *const GUID,
    buffer: *mut *mut ID2D1VertexBuffer,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let context: *mut d2d_device_context = (*effect_context).device_context;

    if d2d_device_get_indexed_object(
        core::ptr::addr_of_mut!((*context).vertex_buffers),
        id,
        buffer as *mut *mut IUnknown,
    ) == 0
    {
        return HRESULT_FROM_WIN32!(ERROR_NOT_FOUND);
    }

    return S_OK;
}

unsafe extern "system" fn d2d_effect_context_CreateColorContext(
    iface: *mut ID2D1EffectContext,
    space: D2D1_COLOR_SPACE,
    profile: *const BYTE,
    profile_size: UINT32,
    color_context: *mut *mut ID2D1ColorContext,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    WINE_TRACE!("iface %p, space %#x, profile %p, profile_size %u, color_context %p.\n", iface, space as ::core::ffi::c_uint, profile, profile_size, color_context);
    return ID2D1DeviceContext6_CreateColorContext(
        &raw mut (*(*effect_context).device_context).ID2D1DeviceContext6_iface,
        space,
        profile,
        profile_size,
        color_context,
    );
}

unsafe extern "system" fn d2d_effect_context_CreateColorContextFromFilename(
    iface: *mut ID2D1EffectContext,
    filename: *const WCHAR,
    color_context: *mut *mut ID2D1ColorContext,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);

    TRACE!(
        "iface %p, filename %s, color_context %p.\n",
        iface,
        debugstr_w(filename),
        color_context
    );

    return ID2D1DeviceContext6_CreateColorContextFromFilename(
        core::ptr::addr_of_mut!((*(*effect_context).device_context).ID2D1DeviceContext6_iface),
        filename,
        color_context,
    );
}
unsafe extern "system" fn d2d_effect_context_CreateColorContextFromWicColorContext(
    iface: *mut ID2D1EffectContext,
    wic_color_context: *mut IWICColorContext,
    color_context: *mut *mut ID2D1ColorContext,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);

    return ID2D1DeviceContext6_CreateColorContextFromWicColorContext(
        core::ptr::addr_of_mut!((*(*effect_context).device_context).ID2D1DeviceContext6_iface),
        wic_color_context,
        color_context,
    );
}

unsafe extern "system" fn d2d_effect_context_CheckFeatureSupport(
    iface: *mut ID2D1EffectContext,
    feature: D2D1_FEATURE,
    data: *mut core::ffi::c_void,
    data_size: UINT32,
) -> HRESULT {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);
    let mut d3d11_feature: D3D11_FEATURE;

    /* Data structures are compatible. */
    match feature as u32 {
        D2D1_FEATURE_DOUBLES => {
            d3d11_feature = D3D11_FEATURE_DOUBLES;
        }
        D2D1_FEATURE_D3D10_X_HARDWARE_OPTIONS => {
            d3d11_feature = D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS;
        }
        _ => {
            WARN!("Unexpected feature index %d.\n", feature);
            return E_INVALIDARG;
        }
    }

    return ID3D11Device1_CheckFeatureSupport(
        (*(*effect_context).device_context).d3d_device,
        d3d11_feature,
        data,
        data_size,
    );
}
unsafe extern "system" fn d2d_effect_context_IsBufferPrecisionSupported(
    iface: *mut ID2D1EffectContext,
    precision: D2D1_BUFFER_PRECISION,
) -> BOOL {
    let effect_context: *mut d2d_effect_context = impl_from_ID2D1EffectContext(iface);

    return ID2D1DeviceContext6_IsBufferPrecisionSupported(
        core::ptr::addr_of_mut!((*(*effect_context).device_context).ID2D1DeviceContext6_iface),
        precision,
    );
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_context_init(
    effect_context: *mut d2d_effect_context,
    device_context: *mut d2d_device_context,
) {
    (*effect_context).ID2D1EffectContext_iface.lpVtbl = core::ptr::addr_of!(d2d_effect_context_vtbl);
    (*effect_context).refcount = 1;
    (*effect_context).device_context = device_context;
    ID2D1DeviceContext6_AddRef(core::ptr::addr_of_mut!((*device_context).ID2D1DeviceContext6_iface));
}

unsafe extern "C" fn impl_from_ID2D1Effect(iface: *mut ID2D1Effect) -> *mut d2d_effect {
    return CONTAINING_RECORD!(iface, d2d_effect, ID2D1Effect_iface);
}

unsafe extern "C" fn d2d_effect_cleanup(effect: *mut d2d_effect) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*effect).input_count {
        if !(*(*effect).inputs.offset(i as isize)).is_null() {
            ID2D1Image_Release(*(*effect).inputs.offset(i as isize));
        }
        i = i.wrapping_add(1);
    }
    free((*effect).inputs as *mut ::core::ffi::c_void);
    ID2D1EffectContext_Release(core::ptr::addr_of_mut!((*(*effect).effect_context).ID2D1EffectContext_iface));
    if !(*effect).graph.is_null() {
        ID2D1TransformGraph_Release(core::ptr::addr_of_mut!((*(*effect).graph).ID2D1TransformGraph_iface));
    }
    d2d_effect_properties_cleanup(core::ptr::addr_of_mut!((*effect).properties));
    if !(*effect).impl_.is_null() {
        ID2D1EffectImpl_Release((*effect).impl_);
    }
}
unsafe extern "system" fn d2d_effect_QueryInterface(iface: *mut ID2D1Effect, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    if IsEqualGUID!(iid, &IID_ID2D1Effect)
        || IsEqualGUID!(iid, &IID_ID2D1Properties)
        || IsEqualGUID!(iid, &IID_IUnknown)
    {
        ID2D1Effect_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(iid, &IID_ID2D1Image)
        || IsEqualGUID!(iid, &IID_ID2D1Resource)
    {
        ID2D1Image_AddRef(core::ptr::addr_of_mut!((*effect).ID2D1Image_iface));
        *out = core::ptr::addr_of_mut!((*effect).ID2D1Image_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_effect_AddRef(mut iface: *mut ID2D1Effect) -> ULONG {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*effect).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_effect_Release(iface: *mut ID2D1Effect) -> ULONG {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*effect).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        d2d_effect_cleanup(effect);
        free(effect as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_effect_GetPropertyCount(mut iface: *mut ID2D1Effect) -> UINT32 {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return ID2D1Properties_GetPropertyCount(&raw mut (*effect).properties.ID2D1Properties_iface);
}

unsafe extern "system" fn d2d_effect_GetPropertyName(iface: *mut ID2D1Effect, index: UINT32, name: *mut WCHAR, name_count: UINT32) -> HRESULT {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    return ID2D1Properties_GetPropertyName(
        core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface),
        index,
        name,
        name_count,
    );
}
unsafe extern "system" fn d2d_effect_GetPropertyNameLength(
    mut iface: *mut ID2D1Effect,
    mut index: UINT32,
) -> UINT32 {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    WINE_TRACE!("iface %p, index %u.\n", iface, index);
    return ID2D1Properties_GetPropertyNameLength(&raw mut (*effect).properties.ID2D1Properties_iface, index);
}

unsafe extern "system" fn d2d_effect_GetType(iface: *mut ID2D1Effect, index: UINT32) -> D2D1_PROPERTY_TYPE {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    return ID2D1Properties_GetType(core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface), index);
}
unsafe extern "system" fn d2d_effect_GetPropertyIndex(iface: *mut ID2D1Effect, name: *const WCHAR) -> UINT32 {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_w(name));
    return ID2D1Properties_GetPropertyIndex(
        core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface),
        name,
    );
}
unsafe extern "system" fn d2d_effect_SetValueByName(
    iface: *mut ID2D1Effect,
    name: *const WCHAR,
    type_0: D2D1_PROPERTY_TYPE,
    value: *const BYTE,
    value_size: UINT32,
) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    return ID2D1Properties_SetValueByName(
        core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface),
        name,
        type_0,
        value,
        value_size,
    );
}

unsafe extern "system" fn d2d_effect_SetValue(
    iface: *mut ID2D1Effect,
    index: UINT32,
    type_: D2D1_PROPERTY_TYPE,
    value: *const BYTE,
    value_size: UINT32,
) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    WINE_TRACE!("iface %p, index %#x, type %u, value %p, value_size %u.\n", iface, index, type_ as ::core::ffi::c_uint, value, value_size);

    return ID2D1Properties_SetValue(
        core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface),
        index,
        type_,
        value,
        value_size,
    );
}

unsafe extern "system" fn d2d_effect_GetValueByName(iface: *mut ID2D1Effect, name: *const WCHAR, type_0: D2D1_PROPERTY_TYPE, value: *mut BYTE, value_size: UINT32) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    return ID2D1Properties_GetValueByName(core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface), name, type_0, value, value_size);
}

unsafe extern "C" fn d2d_effect_get_value(
    effect: *mut d2d_effect,
    index: UINT32,
    type_0: D2D1_PROPERTY_TYPE,
    value: *mut BYTE,
    value_size: UINT32,
) -> HRESULT {
    return ID2D1Properties_GetValue(
        core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface),
        index,
        type_0,
        value,
        value_size,
    );
}

unsafe extern "system" fn d2d_effect_GetValue(iface: *mut ID2D1Effect, index: UINT32, type_: D2D1_PROPERTY_TYPE, value: *mut BYTE, value_size: UINT32) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    return d2d_effect_get_value(effect, index, type_, value, value_size);
}
unsafe extern "system" fn d2d_effect_GetValueSize(iface: *mut ID2D1Effect, index: UINT32) -> UINT32 {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    WINE_TRACE!("iface %p, index %#x.\n", iface, index);
    return ID2D1Properties_GetValueSize(core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface), index);
}
unsafe extern "system" fn d2d_effect_GetSubProperties(
    iface: *mut ID2D1Effect,
    index: UINT32,
    props: *mut *mut ID2D1Properties,
) -> HRESULT {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    TRACE!(
        "iface %p, index %u, props %p.\n",
        iface,
        index,
        props
    );

    return ID2D1Properties_GetSubProperties(
        core::ptr::addr_of_mut!((*effect).properties.ID2D1Properties_iface),
        index,
        props,
    );
}
unsafe extern "system" fn d2d_effect_SetInput(iface: *mut ID2D1Effect, index: UINT32, input: *mut ID2D1Image, invalidate: BOOL) {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    if index as usize >= (*effect).input_count as usize {
        return;
    }

    ID2D1Image_AddRef(input);
    if !(*(*effect).inputs.offset(index as isize)).is_null() {
        ID2D1Image_Release(*(*effect).inputs.offset(index as isize));
    }
    *(*effect).inputs.offset(index as isize) = input;
}

unsafe extern "C" fn d2d_effect_set_input_count(effect: *mut d2d_effect, count: UINT32) -> HRESULT {
    let initialized: bool = !(*effect).inputs.is_null();
    let mut hr: HRESULT = S_OK;
    let mut i: core::ffi::c_uint = 0;

    if count as usize == (*effect).input_count {
        return S_OK;
    }

    if (count as usize) < (*effect).input_count {
        i = count as core::ffi::c_uint;
        while (i as usize) < (*effect).input_count {
            if !(*(*effect).inputs.offset(i as isize)).is_null() {
                ID2D1Image_Release(*(*effect).inputs.offset(i as isize));
            }
            i = i.wrapping_add(1);
        }
    } else {
        if d2d_array_reserve(
            core::ptr::addr_of_mut!((*effect).inputs) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*effect).inputs_size),
            count as usize,
            core::mem::size_of::<*mut ID2D1Image>(),
        ) == 0
        {
            ERR!("Failed to resize inputs array.\n");
            return E_OUTOFMEMORY;
        }

        memset(
            (*effect).inputs.offset((*effect).input_count as isize) as *mut core::ffi::c_void,
            0,
            core::mem::size_of::<*mut ID2D1Image>()
                .wrapping_mul((count as usize).wrapping_sub((*effect).input_count)),
        );
    }
    (*effect).input_count = count as usize;

    if initialized {
        ID2D1TransformGraph_Release(core::ptr::addr_of_mut!(
            (*(*effect).graph).ID2D1TransformGraph_iface
        ));
        (*effect).graph = core::ptr::null_mut::<d2d_transform_graph>();

        hr = d2d_transform_graph_create(count, core::ptr::addr_of_mut!((*effect).graph));
        if hr >= 0 {
            hr = ID2D1EffectImpl_SetGraph(
                (*effect).impl_,
                core::ptr::addr_of_mut!((*(*effect).graph).ID2D1TransformGraph_iface),
            );
            if hr < 0 {
                WARN!("Failed to set a new transform graph, hr %#lx.\n", hr);
            }
        }
    }

    return hr;
}

unsafe extern "system" fn d2d_effect_SetInputCount(
    iface: *mut ID2D1Effect,
    count: UINT32,
) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    let mut min_inputs: ::core::ffi::c_uint = 0;
    let mut max_inputs: ::core::ffi::c_uint = 0;
    WINE_TRACE!("iface %p, count %u.\n", iface, count);
    d2d_effect_get_value(
        effect,
        D2D1_PROPERTY_MIN_INPUTS as ::core::ffi::c_uint as UINT32,
        D2D1_PROPERTY_TYPE_UINT32,
        ::core::ptr::addr_of_mut!(min_inputs) as *mut BYTE,
        ::core::mem::size_of::<::core::ffi::c_uint>() as UINT32,
    );
    d2d_effect_get_value(
        effect,
        D2D1_PROPERTY_MAX_INPUTS as ::core::ffi::c_uint as UINT32,
        D2D1_PROPERTY_TYPE_UINT32,
        ::core::ptr::addr_of_mut!(max_inputs) as *mut BYTE,
        ::core::mem::size_of::<::core::ffi::c_uint>() as UINT32,
    );
    if count < min_inputs || count > max_inputs {
        return E_INVALIDARG;
    }
    return d2d_effect_set_input_count(effect, count);
}

unsafe extern "system" fn d2d_effect_GetInput(iface: *mut ID2D1Effect, index: UINT32, input: *mut *mut ID2D1Image) {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    if (index as usize) < (*effect).input_count && !(*(*effect).inputs.offset(index as isize)).is_null() {
        *input = *(*effect).inputs.offset(index as isize);
        ID2D1Image_AddRef(*input);
    } else {
        *input = core::ptr::null_mut::<ID2D1Image>();
    }
}
unsafe extern "system" fn d2d_effect_GetInputCount(iface: *mut ID2D1Effect) -> UINT32 {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);

    return (*effect).input_count as UINT32;
}
unsafe extern "system" fn d2d_effect_GetOutput(iface: *mut ID2D1Effect, output: *mut *mut ID2D1Image) {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Effect(iface);
    WINE_TRACE!("iface %p, output %p.\n", iface, output);
    *output = &raw mut (*effect).ID2D1Image_iface;
    ID2D1Image_AddRef(*output);
}

unsafe extern "C" fn impl_from_ID2D1Image(iface: *mut ID2D1Image) -> *mut d2d_effect {
    return CONTAINING_RECORD!(iface, d2d_effect, ID2D1Image_iface);
}
unsafe extern "system" fn d2d_effect_image_QueryInterface(iface: *mut ID2D1Image, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let effect: *mut d2d_effect = impl_from_ID2D1Image(iface);

    return d2d_effect_QueryInterface(&raw mut (*effect).ID2D1Effect_iface, iid, out);
}
unsafe extern "system" fn d2d_effect_image_AddRef(iface: *mut ID2D1Image) -> ULONG {
    let effect: *mut d2d_effect = impl_from_ID2D1Image(iface);

    return d2d_effect_AddRef(core::ptr::addr_of_mut!((*effect).ID2D1Effect_iface));
}
unsafe extern "system" fn d2d_effect_image_Release(iface: *mut ID2D1Image) -> ULONG {
    let effect: *mut d2d_effect = impl_from_ID2D1Image(iface);
    TRACE!("iface %p.\n", iface);
    return d2d_effect_Release(core::ptr::addr_of_mut!((*effect).ID2D1Effect_iface));
}

unsafe extern "system" fn d2d_effect_image_GetFactory(
    iface: *mut ID2D1Image,
    factory: *mut *mut ID2D1Factory,
) {
    let mut effect: *mut d2d_effect = impl_from_ID2D1Image(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*(*(*effect).effect_context).device_context).factory;
    ID2D1Factory_AddRef(*factory);
}

unsafe extern "C" fn impl_from_ID2D1Properties(
    iface: *mut ID2D1Properties,
) -> *mut d2d_effect_properties {
    return ((iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_effect_properties, ID2D1Properties_iface),
    )) as *mut d2d_effect_properties;
}
unsafe extern "system" fn d2d_effect_properties_QueryInterface(iface: *mut ID2D1Properties, riid: *const GUID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_ID2D1Properties)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *obj = iface as *mut core::ffi::c_void;
        ID2D1Properties_AddRef(iface);
        return S_OK;
    }

    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d2d_effect_properties_AddRef(iface: *mut ID2D1Properties) -> ULONG {
    let properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);

    if !(*properties).effect.is_null() {
        return ID2D1Effect_AddRef(core::ptr::addr_of_mut!((*(*properties).effect).ID2D1Effect_iface));
    }

    return InterlockedIncrement(
        core::ptr::addr_of_mut!((*properties).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
}

unsafe extern "system" fn d2d_effect_properties_Release(iface: *mut ID2D1Properties) -> ULONG {
    let properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut refcount: ULONG;

    if !(*properties).effect.is_null() {
        return ID2D1Effect_Release(core::ptr::addr_of_mut!((*(*properties).effect).ID2D1Effect_iface));
    }

    refcount = InterlockedDecrement(core::ptr::addr_of_mut!((*properties).refcount) as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        d2d_effect_properties_cleanup(properties);
        free(properties as *mut ::core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn d2d_effect_properties_GetPropertyCount(iface: *mut ID2D1Properties) -> UINT32 {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*properties).custom_count as UINT32;
}

unsafe extern "system" fn d2d_effect_properties_GetPropertyName(
    mut iface: *mut ID2D1Properties,
    mut index: UINT32,
    mut name: *mut WCHAR,
    mut name_count: UINT32,
) -> HRESULT {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    WINE_TRACE!("iface %p, index %u, name %p, name_count %u.\n", iface, index, name, name_count);
    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY;
    }
    return d2d_effect_return_string((*prop).name, name, name_count);
}

unsafe extern "system" fn d2d_effect_properties_GetPropertyNameLength(
    mut iface: *mut ID2D1Properties,
    mut index: UINT32,
) -> UINT32 {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut();
    WINE_TRACE!("iface %p, index %u.\n", iface, index);
    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY as UINT32;
    }
    return wcslen((*prop).name) as UINT32;
}
unsafe extern "system" fn d2d_effect_properties_GetType(
    iface: *mut ID2D1Properties,
    index: UINT32,
) -> D2D1_PROPERTY_TYPE {
    let properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut();

    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return D2D1_PROPERTY_TYPE_UNKNOWN;
    }

    return (*prop).type_;
}
unsafe extern "system" fn d2d_effect_properties_GetPropertyIndex(
    mut iface: *mut ID2D1Properties,
    mut name: *const WCHAR,
) -> UINT32 {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    WINE_TRACE!("iface %p, name %s.\n", iface, debugstr_w(name));
    prop = d2d_effect_properties_get_property_by_name(properties, name);
    if prop.is_null() {
        return D2D1_INVALID_PROPERTY_INDEX;
    }
    return (*prop).index;
}
unsafe extern "system" fn d2d_effect_properties_SetValueByName(
    iface: *mut ID2D1Properties,
    name: *const WCHAR,
    type_: D2D1_PROPERTY_TYPE,
    value: *const BYTE,
    value_size: UINT32,
) -> HRESULT {
    let properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    WINE_TRACE!("iface %p, name %s, type %u, value %p, value_size %u.\n", iface, debugstr_w(name), type_ as u32, value, value_size);
    prop = d2d_effect_properties_get_property_by_name(properties, name);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY;
    }
    return d2d_effect_property_set_value(properties, prop, type_, value, value_size);
}

unsafe extern "system" fn d2d_effect_properties_SetValue(
    iface: *mut ID2D1Properties,
    index: UINT32,
    type_0: D2D1_PROPERTY_TYPE,
    value: *const BYTE,
    value_size: UINT32,
) -> HRESULT {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut();

    WINE_TRACE!("iface %p, index %#x, type %u, value %p, value_size %u.\n", iface, index, type_0 as ::core::ffi::c_uint, value, value_size);

    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY;
    }

    return d2d_effect_property_set_value(properties, prop, type_0, value, value_size);
}

unsafe extern "system" fn d2d_effect_properties_GetValueByName(
    mut iface: *mut ID2D1Properties,
    mut name: *const WCHAR,
    mut type_0: D2D1_PROPERTY_TYPE,
    mut value: *mut BYTE,
    mut value_size: UINT32,
) -> HRESULT {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    TRACE!(
        "iface %p, name %s, type %#x, value %p, value_size %u.\n",
        iface,
        debugstr_w(name),
        type_0 as u32,
        value,
        value_size
    );
    prop = d2d_effect_properties_get_property_by_name(properties, name);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY;
    }
    return d2d_effect_property_get_value(properties, prop, type_0, value, value_size);
}

unsafe extern "system" fn d2d_effect_properties_GetValue(
    mut iface: *mut ID2D1Properties,
    mut index: UINT32,
    mut type_0: D2D1_PROPERTY_TYPE,
    mut value: *mut BYTE,
    mut value_size: UINT32,
) -> HRESULT {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    WINE_TRACE!("iface %p, index %#x, type %u, value %p, value_size %u.\n", iface, index, type_0 as u32, value, value_size);
    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY;
    }
    return d2d_effect_property_get_value(properties, prop, type_0, value, value_size);
}

unsafe extern "system" fn d2d_effect_properties_GetValueSize(iface: *mut ID2D1Properties, index: UINT32) -> UINT32 {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);

    return d2d_effect_properties_get_value_size(properties, index);
}

unsafe extern "system" fn d2d_effect_properties_GetSubProperties(
    iface: *mut ID2D1Properties,
    index: UINT32,
    props: *mut *mut ID2D1Properties,
) -> HRESULT {
    let mut properties: *mut d2d_effect_properties = impl_from_ID2D1Properties(iface);
    let mut prop: *mut d2d_effect_property = core::ptr::null_mut::<d2d_effect_property>();
    WINE_TRACE!("iface %p, index %u, props %p.\n", iface, index, props);
    prop = d2d_effect_properties_get_property_by_index(properties, index);
    if prop.is_null() {
        return D2DERR_INVALID_PROPERTY;
    }
    if (*prop).subproperties.is_null() {
        return D2DERR_NO_SUBPROPERTIES;
    }
    *props = &raw mut (*(*prop).subproperties).ID2D1Properties_iface;
    ID2D1Properties_AddRef(*props);
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_init_properties(effect: *mut d2d_effect, properties: *mut d2d_effect_properties) {
    (*properties).ID2D1Properties_iface.lpVtbl = core::ptr::addr_of!(d2d_effect_properties_vtbl);
    (*properties).effect = effect;
    (*properties).refcount = 1 as LONG;
}

unsafe extern "C" fn impl_from_ID2D1DrawInfo(iface: *mut ID2D1DrawInfo) -> *mut d2d_render_info {
    return CONTAINING_RECORD!(iface, d2d_render_info, ID2D1DrawInfo_iface);
}

unsafe extern "system" fn d2d_draw_info_QueryInterface(iface: *mut ID2D1DrawInfo, iid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1DrawInfo)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1RenderInfo)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        *obj = iface as *mut core::ffi::c_void;
        ID2D1DrawInfo_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(iid));

    *obj = core::ptr::null_mut();

    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_draw_info_AddRef(iface: *mut ID2D1DrawInfo) -> ULONG {
    let render_info: *mut d2d_render_info = impl_from_ID2D1DrawInfo(iface);
    let refcount: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*render_info).refcount))) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_draw_info_Release(iface: *mut ID2D1DrawInfo) -> ULONG {
    let render_info: *mut d2d_render_info = impl_from_ID2D1DrawInfo(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*render_info).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("iface %p refcount %lu.\n", iface, refcount);

    if refcount == 0 {
        free(render_info as *mut ::core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn d2d_draw_info_SetInputDescription(
    iface: *mut ID2D1DrawInfo,
    index: UINT32,
    description: D2D1_INPUT_DESCRIPTION,
) -> HRESULT {
    // FIXME("iface %p, index %u stub.\n", iface, index);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_draw_info_SetOutputBuffer(
    iface: *mut ID2D1DrawInfo,
    precision: D2D1_BUFFER_PRECISION,
    depth: D2D1_CHANNEL_DEPTH,
) -> HRESULT {
    // FIXME("iface %p, precision %u, depth %u stub.\n", iface, precision, depth);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_draw_info_SetCached(iface: *mut ID2D1DrawInfo, is_cached: BOOL) {
    // FIXME("iface %p, is_cached %d stub.\n", iface, is_cached);
}
unsafe extern "system" fn d2d_draw_info_SetInstructionCountHint(
    iface: *mut ID2D1DrawInfo,
    count: UINT32,
) {
    // FIXME("iface %p, count %u stub.\n", iface, count);
}
unsafe extern "system" fn d2d_draw_info_SetPixelShaderConstantBuffer(
    iface: *mut ID2D1DrawInfo,
    buffer: *const BYTE,
    size: UINT32,
) -> HRESULT {
    // FIXME("iface %p, buffer %p, size %u stub.\n", iface, buffer, size);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_draw_info_SetResourceTexture(
    iface: *mut ID2D1DrawInfo,
    index: UINT32,
    texture: *mut ID2D1ResourceTexture,
) -> HRESULT {
    // FIXME("iface %p, index %u, texture %p stub.\n", iface, index, texture);
    E_NOTIMPL
}
unsafe extern "system" fn d2d_draw_info_SetVertexShaderConstantBuffer(
    iface: *mut ID2D1DrawInfo,
    buffer: *const BYTE,
    size: UINT32,
) -> HRESULT {
    // FIXME("iface %p, buffer %p, size %u stub.\n", iface, buffer, size);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_draw_info_SetPixelShader(iface: *mut ID2D1DrawInfo, id: *const GUID, options: D2D1_PIXEL_OPTIONS) -> HRESULT {
    let mut render_info: *mut d2d_render_info = impl_from_ID2D1DrawInfo(iface);

    (*render_info).mask |= D2D_RENDER_INFO_PIXEL_SHADER;
    (*render_info).pixel_shader = *id;
    return S_OK;
}
unsafe extern "system" fn d2d_draw_info_SetVertexProcessing(
    iface: *mut ID2D1DrawInfo,
    buffer: *mut ID2D1VertexBuffer,
    options: D2D1_VERTEX_OPTIONS,
    description: *const D2D1_BLEND_DESCRIPTION,
    range: *const D2D1_VERTEX_RANGE,
    shader: *const GUID,
) -> HRESULT {
    // FIXME("iface %p, buffer %p, options %#x, description %p, range %p, shader %s stub.\n", iface, buffer, options, description, range, debugstr_guid(shader));
    E_NOTIMPL
}

unsafe extern "C" fn d2d_effect_render_info_create(obj: *mut *mut d2d_render_info) -> HRESULT {
    let mut object: *mut d2d_render_info = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<d2d_render_info>()) as *mut d2d_render_info;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1DrawInfo_iface.lpVtbl = core::ptr::addr_of!(d2d_draw_info_vtbl);
    (*object).refcount = 1;

    *obj = object;

    return S_OK;
}

unsafe extern "C" fn d2d_transform_node_needs_render_info(node: *const d2d_transform_node) -> bool {
    static mut iids: [*const GUID; 3] = [
        &raw const IID_ID2D1SourceTransform,
        &raw const IID_ID2D1ComputeTransform,
        &raw const IID_ID2D1DrawTransform,
    ];
    let mut i: ::core::ffi::c_uint;
    let mut obj: *mut IUnknown = core::mem::zeroed();

    i = 0;
    while i < ARRAY_SIZE!(iids) as ::core::ffi::c_uint {
        if (ID2D1TransformNode_QueryInterface(
            (*node).object,
            iids[i as usize],
            &raw mut obj as *mut *mut ::core::ffi::c_void,
        )) >= 0
        {
            IUnknown_Release(obj);
            return true;
        }
        i = i.wrapping_add(1);
    }

    return false;
}

unsafe extern "C" fn d2d_effect_transform_graph_initialize_nodes(
    graph: *mut d2d_transform_graph,
) -> HRESULT {
    let mut draw_transform: *mut ID2D1DrawTransform = core::ptr::null_mut();
    let mut node: *mut d2d_transform_node = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    node = ((*graph).nodes.next as *mut u8).offset(
        -(core::mem::offset_of!(d2d_transform_node, entry) as isize),
    ) as *mut d2d_transform_node;
    while core::ptr::addr_of_mut!((*node).entry) != core::ptr::addr_of_mut!((*graph).nodes) {
        if d2d_transform_node_needs_render_info(node) {
            hr = d2d_effect_render_info_create(core::ptr::addr_of_mut!((*node).render_info));
            if hr < 0 {
                return hr;
            }
        }
        if ID2D1TransformNode_QueryInterface(
            (*node).object,
            core::ptr::addr_of!(IID_ID2D1DrawTransform),
            &mut draw_transform as *mut *mut ID2D1DrawTransform as *mut *mut core::ffi::c_void,
        ) >= 0
        {
            hr = ID2D1DrawTransform_SetDrawInfo(
                draw_transform,
                core::ptr::addr_of_mut!((*(*node).render_info).ID2D1DrawInfo_iface),
            );
            ID2D1DrawTransform_Release(draw_transform);
            if hr < 0 {
                WARN!("Failed to set draw info, hr %#lx.\n", hr);
                return hr;
            }
        } else {
            return E_NOTIMPL;
        }
        node = ((*node).entry.next as *mut u8).offset(
            -(core::mem::offset_of!(d2d_transform_node, entry) as isize),
        ) as *mut d2d_transform_node;
    }
    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d2d_effect_create(context: *mut d2d_device_context, effect_id: *const CLSID, effect: *mut *mut ID2D1Effect) -> HRESULT {
    let mut effect_context: *mut d2d_effect_context = core::ptr::null_mut();
    let mut reg: *const d2d_effect_registration = core::ptr::null();
    let mut object: *mut d2d_effect = core::ptr::null_mut();
    let mut input_count: UINT32 = 0;
    let mut clsidW: [WCHAR; 39] = [0; 39];
    let mut hr: HRESULT = 0;

    reg = d2d_factory_get_registered_effect((*context).factory, effect_id);
    if reg.is_null() {
        WARN!("Effect id %s not found.\n", wine_dbgstr_guid(effect_id as *const GUID));
        return D2DERR_EFFECT_IS_NOT_REGISTERED;
    }

    effect_context = calloc(1 as size_t, core::mem::size_of::<d2d_effect_context>() as size_t) as *mut d2d_effect_context;
    if effect_context.is_null() {
        return E_OUTOFMEMORY;
    }
    d2d_effect_context_init(effect_context, context);

    object = calloc(1 as size_t, core::mem::size_of::<d2d_effect>() as size_t) as *mut d2d_effect;
    if object.is_null() {
        ID2D1EffectContext_Release(&raw mut (*effect_context).ID2D1EffectContext_iface);
        return E_OUTOFMEMORY;
    }

    (*object).ID2D1Effect_iface.lpVtbl = &raw const d2d_effect_vtbl;
    (*object).ID2D1Image_iface.lpVtbl = &raw const d2d_effect_image_vtbl;
    (*object).refcount = 1 as LONG;
    (*object).effect_context = effect_context;

    /* Create properties */
    d2d_effect_duplicate_properties(object, &raw mut (*object).properties, (*reg).properties);

    StringFromGUID2(effect_id as *const GUID, &raw mut clsidW as LPOLESTR, ARRAY_SIZE!(clsidW) as INT);
    d2d_effect_properties_add(&raw mut (*object).properties, RUSTCONV_WSTR_AFF3436D7481.as_ptr(), D2D1_PROPERTY_CLSID as UINT32, D2D1_PROPERTY_TYPE_CLSID, &raw mut clsidW as *mut WCHAR);
    d2d_effect_properties_add(&raw mut (*object).properties, RUSTCONV_WSTR_BC443C083BF1.as_ptr(), D2D1_PROPERTY_CACHED as UINT32, D2D1_PROPERTY_TYPE_BOOL, RUSTCONV_WSTR_44C8518BCAAF.as_ptr());
    d2d_effect_properties_add(&raw mut (*object).properties, RUSTCONV_WSTR_5214893A9803.as_ptr(), D2D1_PROPERTY_PRECISION as UINT32, D2D1_PROPERTY_TYPE_ENUM, RUSTCONV_WSTR_4F8320D91E97.as_ptr());

    /* Sync instance input count with default input count from the description. */
    d2d_effect_get_value(object, D2D1_PROPERTY_INPUTS, D2D1_PROPERTY_TYPE_ARRAY, &raw mut input_count as *mut BYTE, core::mem::size_of::<UINT32>() as UINT32);
    d2d_effect_set_input_count(object, input_count);

    hr = d2d_transform_graph_create(input_count, &raw mut (*object).graph);
    if hr < 0 as HRESULT {
        ID2D1EffectContext_Release(&raw mut (*effect_context).ID2D1EffectContext_iface);
        return hr;
    }

    hr = (*reg).factory.unwrap_unchecked()(&raw mut (*object).impl_ as *mut *mut IUnknown);
    if hr < 0 as HRESULT {
        WARN!("Failed to create implementation object, hr %#lx.\n", hr);
        ID2D1Effect_Release(&raw mut (*object).ID2D1Effect_iface);
        return hr;
    }

    hr = ID2D1EffectImpl_Initialize(
        (*object).impl_,
        &raw mut (*effect_context).ID2D1EffectContext_iface,
        &raw mut (*(*object).graph).ID2D1TransformGraph_iface,
    );
    if hr < 0 as HRESULT {
        WARN!("Failed to initialize effect, hr %#lx.\n", hr);
        ID2D1Effect_Release(&raw mut (*object).ID2D1Effect_iface);
        return hr;
    }

    hr = d2d_effect_transform_graph_initialize_nodes((*object).graph);
    if hr < 0 as HRESULT {
        WARN!("Failed to initialize graph nodes, hr %#lx.\n", hr);
        ID2D1Effect_Release(&raw mut (*object).ID2D1Effect_iface);
        return hr;
    }

    *effect = &raw mut (*object).ID2D1Effect_iface;

    TRACE!("Created effect %p.\n", *effect);

    return S_OK;
}

// COM vtable tables — generated from effect.c by vtbl_gen.py
/// effect.c:104 `static const ID2D1VertexBufferVtbl d2d_vertex_buffer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_vertex_buffer_vtbl: ID2D1VertexBufferVtbl = ID2D1VertexBufferVtbl {
    QueryInterface: Some(d2d_vertex_buffer_QueryInterface),
    AddRef: Some(d2d_vertex_buffer_AddRef),
    Release: Some(d2d_vertex_buffer_Release),
    Map: Some(d2d_vertex_buffer_Map),
    Unmap: Some(d2d_vertex_buffer_Unmap),
};

/// effect.c:198 `static const ID2D1OffsetTransformVtbl d2d_offset_transform_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_offset_transform_vtbl: ID2D1OffsetTransformVtbl = ID2D1OffsetTransformVtbl {
    QueryInterface: Some(d2d_offset_transform_QueryInterface),
    AddRef: Some(d2d_offset_transform_AddRef),
    Release: Some(d2d_offset_transform_Release),
    GetInputCount: Some(d2d_offset_transform_GetInputCount),
    SetOffset: Some(d2d_offset_transform_SetOffset),
    GetOffset: Some(d2d_offset_transform_GetOffset),
};

/// effect.c:310 `static const ID2D1BlendTransformVtbl d2d_blend_transform_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_blend_transform_vtbl: ID2D1BlendTransformVtbl = ID2D1BlendTransformVtbl {
    QueryInterface: Some(d2d_blend_transform_QueryInterface),
    AddRef: Some(d2d_blend_transform_AddRef),
    Release: Some(d2d_blend_transform_Release),
    GetInputCount: Some(d2d_blend_transform_GetInputCount),
    SetOutputBuffer: Some(d2d_blend_transform_SetOutputBuffer),
    SetCached: Some(d2d_blend_transform_SetCached),
    SetDescription: Some(d2d_blend_transform_SetDescription),
    GetDescription: Some(d2d_blend_transform_GetDescription),
};

/// effect.c:467 `static const ID2D1BorderTransformVtbl d2d_border_transform_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_border_transform_vtbl: ID2D1BorderTransformVtbl = ID2D1BorderTransformVtbl {
    QueryInterface: Some(d2d_border_transform_QueryInterface),
    AddRef: Some(d2d_border_transform_AddRef),
    Release: Some(d2d_border_transform_Release),
    GetInputCount: Some(d2d_border_transform_GetInputCount),
    SetOutputBuffer: Some(d2d_border_transform_SetOutputBuffer),
    SetCached: Some(d2d_border_transform_SetCached),
    SetExtendModeX: Some(d2d_border_transform_SetExtendModeX),
    SetExtendModeY: Some(d2d_border_transform_SetExtendModeY),
    GetExtendModeX: Some(d2d_border_transform_GetExtendModeX),
    GetExtendModeY: Some(d2d_border_transform_GetExtendModeY),
};

/// effect.c:573 `static const ID2D1BoundsAdjustmentTransformVtbl d2d_bounds_adjustment_transform_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_bounds_adjustment_transform_vtbl: ID2D1BoundsAdjustmentTransformVtbl = ID2D1BoundsAdjustmentTransformVtbl {
    QueryInterface: Some(d2d_bounds_adjustment_transform_QueryInterface),
    AddRef: Some(d2d_bounds_adjustment_transform_AddRef),
    Release: Some(d2d_bounds_adjustment_transform_Release),
    GetInputCount: Some(d2d_bounds_adjustment_transform_GetInputCount),
    SetOutputBounds: Some(d2d_bounds_adjustment_transform_SetOutputBounds),
    GetOutputBounds: Some(d2d_bounds_adjustment_transform_GetOutputBounds),
};

/// effect.c:900 `static const ID2D1TransformGraphVtbl d2d_transform_graph_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_transform_graph_vtbl: ID2D1TransformGraphVtbl = ID2D1TransformGraphVtbl {
    QueryInterface: Some(d2d_transform_graph_QueryInterface),
    AddRef: Some(d2d_transform_graph_AddRef),
    Release: Some(d2d_transform_graph_Release),
    GetInputCount: Some(d2d_transform_graph_GetInputCount),
    SetSingleTransformNode: Some(d2d_transform_graph_SetSingleTransformNode),
    AddNode: Some(d2d_transform_graph_AddNode),
    RemoveNode: Some(d2d_transform_graph_RemoveNode),
    SetOutputNode: Some(d2d_transform_graph_SetOutputNode),
    ConnectNode: Some(d2d_transform_graph_ConnectNode),
    ConnectToEffectInput: Some(d2d_transform_graph_ConnectToEffectInput),
    Clear: Some(d2d_transform_graph_Clear),
    SetPassthroughGraph: Some(d2d_transform_graph_SetPassthroughGraph),
};

/// effect.c:981 `static const ID2D1EffectImplVtbl d2d_effect_impl_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_effect_impl_vtbl: ID2D1EffectImplVtbl = ID2D1EffectImplVtbl {
    QueryInterface: Some(d2d_effect_impl_QueryInterface),
    AddRef: Some(d2d_effect_impl_AddRef),
    Release: Some(d2d_effect_impl_Release),
    Initialize: Some(d2d_effect_impl_Initialize),
    PrepareForRender: Some(d2d_effect_impl_PrepareForRender),
    SetGraph: Some(d2d_effect_impl_SetGraph),
};

/// effect.c:1812 `static const ID2D1EffectContextVtbl d2d_effect_context_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_effect_context_vtbl: ID2D1EffectContextVtbl = ID2D1EffectContextVtbl {
    QueryInterface: Some(d2d_effect_context_QueryInterface),
    AddRef: Some(d2d_effect_context_AddRef),
    Release: Some(d2d_effect_context_Release),
    GetDpi: Some(d2d_effect_context_GetDpi),
    CreateEffect: Some(d2d_effect_context_CreateEffect),
    GetMaximumSupportedFeatureLevel: Some(d2d_effect_context_GetMaximumSupportedFeatureLevel),
    CreateTransformNodeFromEffect: Some(d2d_effect_context_CreateTransformNodeFromEffect),
    CreateBlendTransform: Some(d2d_effect_context_CreateBlendTransform),
    CreateBorderTransform: Some(d2d_effect_context_CreateBorderTransform),
    CreateOffsetTransform: Some(d2d_effect_context_CreateOffsetTransform),
    CreateBoundsAdjustmentTransform: Some(d2d_effect_context_CreateBoundsAdjustmentTransform),
    LoadPixelShader: Some(d2d_effect_context_LoadPixelShader),
    LoadVertexShader: Some(d2d_effect_context_LoadVertexShader),
    LoadComputeShader: Some(d2d_effect_context_LoadComputeShader),
    IsShaderLoaded: Some(d2d_effect_context_IsShaderLoaded),
    CreateResourceTexture: Some(d2d_effect_context_CreateResourceTexture),
    FindResourceTexture: Some(d2d_effect_context_FindResourceTexture),
    CreateVertexBuffer: Some(d2d_effect_context_CreateVertexBuffer),
    FindVertexBuffer: Some(d2d_effect_context_FindVertexBuffer),
    CreateColorContext: Some(d2d_effect_context_CreateColorContext),
    CreateColorContextFromFilename: Some(d2d_effect_context_CreateColorContextFromFilename),
    CreateColorContextFromWicColorContext: Some(d2d_effect_context_CreateColorContextFromWicColorContext),
    CheckFeatureSupport: Some(d2d_effect_context_CheckFeatureSupport),
    IsBufferPrecisionSupported: Some(d2d_effect_context_IsBufferPrecisionSupported),
};

/// effect.c:2150 `static const ID2D1EffectVtbl d2d_effect_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_effect_vtbl: ID2D1EffectVtbl = ID2D1EffectVtbl {
    QueryInterface: Some(d2d_effect_QueryInterface),
    AddRef: Some(d2d_effect_AddRef),
    Release: Some(d2d_effect_Release),
    GetPropertyCount: Some(d2d_effect_GetPropertyCount),
    GetPropertyName: Some(d2d_effect_GetPropertyName),
    GetPropertyNameLength: Some(d2d_effect_GetPropertyNameLength),
    GetType: Some(d2d_effect_GetType),
    GetPropertyIndex: Some(d2d_effect_GetPropertyIndex),
    SetValueByName: Some(d2d_effect_SetValueByName),
    SetValue: Some(d2d_effect_SetValue),
    GetValueByName: Some(d2d_effect_GetValueByName),
    GetValue: Some(d2d_effect_GetValue),
    GetValueSize: Some(d2d_effect_GetValueSize),
    GetSubProperties: Some(d2d_effect_GetSubProperties),
    SetInput: Some(d2d_effect_SetInput),
    SetInputCount: Some(d2d_effect_SetInputCount),
    GetInput: Some(d2d_effect_GetInput),
    GetInputCount: Some(d2d_effect_GetInputCount),
    GetOutput: Some(d2d_effect_GetOutput),
};

/// effect.c:2214 `static const ID2D1ImageVtbl d2d_effect_image_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_effect_image_vtbl: ID2D1ImageVtbl = ID2D1ImageVtbl {
    QueryInterface: Some(d2d_effect_image_QueryInterface),
    AddRef: Some(d2d_effect_image_AddRef),
    Release: Some(d2d_effect_image_Release),
    GetFactory: Some(d2d_effect_image_GetFactory),
};

/// effect.c:2422 `static const ID2D1PropertiesVtbl d2d_effect_properties_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_effect_properties_vtbl: ID2D1PropertiesVtbl = ID2D1PropertiesVtbl {
    QueryInterface: Some(d2d_effect_properties_QueryInterface),
    AddRef: Some(d2d_effect_properties_AddRef),
    Release: Some(d2d_effect_properties_Release),
    GetPropertyCount: Some(d2d_effect_properties_GetPropertyCount),
    GetPropertyName: Some(d2d_effect_properties_GetPropertyName),
    GetPropertyNameLength: Some(d2d_effect_properties_GetPropertyNameLength),
    GetType: Some(d2d_effect_properties_GetType),
    GetPropertyIndex: Some(d2d_effect_properties_GetPropertyIndex),
    SetValueByName: Some(d2d_effect_properties_SetValueByName),
    SetValue: Some(d2d_effect_properties_SetValue),
    GetValueByName: Some(d2d_effect_properties_GetValueByName),
    GetValue: Some(d2d_effect_properties_GetValue),
    GetValueSize: Some(d2d_effect_properties_GetValueSize),
    GetSubProperties: Some(d2d_effect_properties_GetSubProperties),
};

/// effect.c:2571 `static const ID2D1DrawInfoVtbl d2d_draw_info_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_draw_info_vtbl: ID2D1DrawInfoVtbl = ID2D1DrawInfoVtbl {
    QueryInterface: Some(d2d_draw_info_QueryInterface),
    AddRef: Some(d2d_draw_info_AddRef),
    Release: Some(d2d_draw_info_Release),
    SetInputDescription: Some(d2d_draw_info_SetInputDescription),
    SetOutputBuffer: Some(d2d_draw_info_SetOutputBuffer),
    SetCached: Some(d2d_draw_info_SetCached),
    SetInstructionCountHint: Some(d2d_draw_info_SetInstructionCountHint),
    SetPixelShaderConstantBuffer: Some(d2d_draw_info_SetPixelShaderConstantBuffer),
    SetResourceTexture: Some(d2d_draw_info_SetResourceTexture),
    SetVertexShaderConstantBuffer: Some(d2d_draw_info_SetVertexShaderConstantBuffer),
    SetPixelShader: Some(d2d_draw_info_SetPixelShader),
    SetVertexProcessing: Some(d2d_draw_info_SetVertexProcessing),
};
