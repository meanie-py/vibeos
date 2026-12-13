use crate::prelude::*;
use core::ffi::c_void;

extern "C" {
    fn debugstr_matrix(matrix: *const GpMatrix) -> *const ::core::ffi::c_char;
}

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut HatchBrushes: [[::core::ffi::c_uchar; 9]; 53] = [
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        TRUE as ::core::ffi::c_uchar,
    ],
    [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        TRUE as ::core::ffi::c_uchar,
    ],
    [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        TRUE as ::core::ffi::c_uchar,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xc1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x51 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
    [
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xfe as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0,
    ],
];

// No file-scope declarations to emit from this preamble.
// `COBJMACROS` is a bare flag with no value, `WINE_DEFAULT_DEBUG_CHANNEL(gdiplus)` is a function-like macro invocation, `erf` is a function definition, and the HatchBrushes data is supplied by c2rust file-scope data.

const __WINE_DBCL_TRACE: core::ffi::c_int = 3; // wine/debug.h (was 4: TRACE gated on a bit no channel sets)
#[no_mangle]
pub unsafe extern "C" fn erf(mut x: f64) -> f64 {
    let a1: f32 = 0.254829592f32;
    let a2: f32 = -0.284496736f32;
    let a3: f32 = 1.421413741f32;
    let a4: f32 = -1.453152027f32;
    let a5: f32 = 1.061405429f32;
    let p: f32 = 0.3275911f32;
    let mut t: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut sign: f32 = 0.0;

    /* Save the sign of x */
    sign = 1 as f32;
    if x < 0 as f64 {
        sign = -(1 as f32);
    }
    x = abs(x as i32) as f64;

    /* A & S 7.1.26 */
    t = (1.0f64 / (1.0f64 + p as f64 * x)) as f32;
    y = (1.0f64
        - (((((a5 * t + a4) * t + a3) * t + a2) * t + a1) * t) as f64
            * exp(-x * x)) as f32;

    return (sign * y) as f64;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCloneBrush(brush: *mut GpBrush, clone: *mut *mut GpBrush) -> GpStatus {
    TRACE!("(%p, %p)\n", brush, clone);

    if brush.is_null() || clone.is_null() {
        return InvalidParameter;
    }

    match (*brush).bt as u32 {
        0 => {
            let mut dest: *mut GpSolidFill =
                malloc(core::mem::size_of::<GpSolidFill>() as size_t) as *mut GpSolidFill;
            if dest.is_null() {
                return OutOfMemory;
            }
            memcpy(
                dest as *mut core::ffi::c_void,
                brush as *const core::ffi::c_void,
                core::mem::size_of::<GpSolidFill>() as size_t,
            );
            *clone = core::ptr::addr_of_mut!((*dest).brush);
        }
        1 => {
            let mut hatch: *mut GpHatch = brush as *mut GpHatch;

            return GdipCreateHatchBrush(
                (*hatch).hatchstyle,
                (*hatch).forecol,
                (*hatch).backcol,
                clone as *mut *mut GpHatch,
            );
        }
        3 => {
            let mut src: *mut GpPathGradient = core::ptr::null_mut::<GpPathGradient>();
            let mut dest: *mut GpPathGradient = core::ptr::null_mut::<GpPathGradient>();
            let mut count: INT = 0;
            let mut pcount: INT = 0;
            let mut stat: GpStatus = Ok_0;

            dest = malloc(core::mem::size_of::<GpPathGradient>() as size_t) as *mut GpPathGradient;
            if dest.is_null() {
                return OutOfMemory;
            }

            src = brush as *mut GpPathGradient;

            memcpy(
                dest as *mut core::ffi::c_void,
                src as *const core::ffi::c_void,
                core::mem::size_of::<GpPathGradient>() as size_t,
            );

            stat = GdipClonePath((*src).path, core::ptr::addr_of_mut!((*dest).path));

            if stat != Ok_0 {
                free(dest as *mut core::ffi::c_void);
                return stat;
            }

            (*dest).transform = (*src).transform;

            /* blending */
            count = (*src).blendcount;
            (*dest).blendcount = count;
            (*dest).blendfac = malloc(
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            ) as *mut REAL;
            (*dest).blendpos = malloc(
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            ) as *mut REAL;
            (*dest).surroundcolors = malloc(
                ((*dest).surroundcolorcount as size_t).wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
            ) as *mut ARGB;
            pcount = (*dest).pblendcount;
            if pcount != 0 {
                (*dest).pblendcolor = malloc(
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
                ) as *mut ARGB;
                (*dest).pblendpos = malloc(
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
                ) as *mut REAL;
            }

            if (*dest).blendfac.is_null()
                || (*dest).blendpos.is_null()
                || (*dest).surroundcolors.is_null()
                || (pcount != 0 && ((*dest).pblendcolor.is_null() || (*dest).pblendpos.is_null()))
            {
                GdipDeletePath((*dest).path);
                free((*dest).blendfac as *mut core::ffi::c_void);
                free((*dest).blendpos as *mut core::ffi::c_void);
                free((*dest).surroundcolors as *mut core::ffi::c_void);
                free((*dest).pblendcolor as *mut core::ffi::c_void);
                free((*dest).pblendpos as *mut core::ffi::c_void);
                free(dest as *mut core::ffi::c_void);
                return OutOfMemory;
            }

            memcpy(
                (*dest).blendfac as *mut core::ffi::c_void,
                (*src).blendfac as *const core::ffi::c_void,
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            );
            memcpy(
                (*dest).blendpos as *mut core::ffi::c_void,
                (*src).blendpos as *const core::ffi::c_void,
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            );
            memcpy(
                (*dest).surroundcolors as *mut core::ffi::c_void,
                (*src).surroundcolors as *const core::ffi::c_void,
                ((*dest).surroundcolorcount as size_t).wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
            );

            if pcount != 0 {
                memcpy(
                    (*dest).pblendcolor as *mut core::ffi::c_void,
                    (*src).pblendcolor as *const core::ffi::c_void,
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
                );
                memcpy(
                    (*dest).pblendpos as *mut core::ffi::c_void,
                    (*src).pblendpos as *const core::ffi::c_void,
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
                );
            }

            *clone = core::ptr::addr_of_mut!((*dest).brush);
        }
        4 => {
            let mut dest: *mut GpLineGradient = core::ptr::null_mut::<GpLineGradient>();
            let mut src: *mut GpLineGradient = core::ptr::null_mut::<GpLineGradient>();
            let mut count: INT = 0;
            let mut pcount: INT = 0;

            dest = malloc(core::mem::size_of::<GpLineGradient>() as size_t) as *mut GpLineGradient;
            if dest.is_null() {
                return OutOfMemory;
            }

            src = brush as *mut GpLineGradient;

            memcpy(
                dest as *mut core::ffi::c_void,
                src as *const core::ffi::c_void,
                core::mem::size_of::<GpLineGradient>() as size_t,
            );

            count = (*dest).blendcount;
            (*dest).blendfac = malloc(
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            ) as *mut REAL;
            (*dest).blendpos = malloc(
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            ) as *mut REAL;
            pcount = (*dest).pblendcount;
            if pcount != 0 {
                (*dest).pblendcolor = malloc(
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
                ) as *mut ARGB;
                (*dest).pblendpos = malloc(
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
                ) as *mut REAL;
            }

            if (*dest).blendfac.is_null()
                || (*dest).blendpos.is_null()
                || (pcount != 0 && ((*dest).pblendcolor.is_null() || (*dest).pblendpos.is_null()))
            {
                free((*dest).blendfac as *mut core::ffi::c_void);
                free((*dest).blendpos as *mut core::ffi::c_void);
                free((*dest).pblendcolor as *mut core::ffi::c_void);
                free((*dest).pblendpos as *mut core::ffi::c_void);
                free(dest as *mut core::ffi::c_void);
                return OutOfMemory;
            }

            (*dest).transform = (*src).transform;

            memcpy(
                (*dest).blendfac as *mut core::ffi::c_void,
                (*src).blendfac as *const core::ffi::c_void,
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            );
            memcpy(
                (*dest).blendpos as *mut core::ffi::c_void,
                (*src).blendpos as *const core::ffi::c_void,
                (count as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
            );

            if pcount != 0 {
                memcpy(
                    (*dest).pblendcolor as *mut core::ffi::c_void,
                    (*src).pblendcolor as *const core::ffi::c_void,
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<ARGB>() as size_t),
                );
                memcpy(
                    (*dest).pblendpos as *mut core::ffi::c_void,
                    (*src).pblendpos as *const core::ffi::c_void,
                    (pcount as size_t).wrapping_mul(core::mem::size_of::<REAL>() as size_t),
                );
            }

            *clone = core::ptr::addr_of_mut!((*dest).brush);
        }
        2 => {
            let mut stat: GpStatus = Ok_0;
            let mut texture: *mut GpTexture = brush as *mut GpTexture;
            let mut new_texture: *mut GpTexture = core::ptr::null_mut::<GpTexture>();
            let mut width: UINT = 0;
            let mut height: UINT = 0;

            stat = GdipGetImageWidth((*texture).image, core::ptr::addr_of_mut!(width));
            if stat != Ok_0 {
                return stat;
            }
            stat = GdipGetImageHeight((*texture).image, core::ptr::addr_of_mut!(height));
            if stat != Ok_0 {
                return stat;
            }

            stat = GdipCreateTextureIA(
                (*texture).image,
                (*texture).imageattributes,
                0 as REAL,
                0 as REAL,
                width as REAL,
                height as REAL,
                core::ptr::addr_of_mut!(new_texture),
            );

            if stat == Ok_0 {
                (*new_texture).transform = (*texture).transform;
                *clone = core::ptr::addr_of_mut!((*new_texture).brush);
            } else {
                *clone = core::ptr::null_mut();
            }

            return stat;
        }
        _ => {
            ERR!("not implemented for brush type %d\n", (*brush).bt);
            return NotImplemented;
        }
    }

    TRACE!("<-- %p\n", *clone);
    return Ok_0;
}
#[no_mangle]
pub unsafe extern "C" fn get_hatch_data(hatchstyle: GpHatchStyle, result: *mut *const ::core::ffi::c_uchar) -> GpStatus {
    if (hatchstyle as usize) < (core::mem::size_of::<[[u8; 9]; 53]>() / core::mem::size_of::<[u8; 9]>()) {
        *result = (&raw const HatchBrushes as *const [u8; 9]).offset(hatchstyle as isize) as *const u8;
        return Ok_0;
    } else {
        return NotImplemented;
    }
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateHatchBrush(
    hatchstyle: GpHatchStyle,
    forecol: ARGB,
    backcol: ARGB,
    brush: *mut *mut GpHatch,
) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }

    if (hatchstyle as u32) < (HatchStyleMin as i32 as u32)
        || (hatchstyle as u32) > (HatchStyleMax as i32 as u32)
    {
        return InvalidParameter;
    }

    *brush = calloc(
        1 as size_t,
        core::mem::size_of::<GpHatch>() as size_t,
    ) as *mut GpHatch;
    if (*brush).is_null() {
        return OutOfMemory;
    }

    (**brush).brush.bt = BrushTypeHatchFill;
    (**brush).forecol = forecol;
    (**brush).backcol = backcol;
    (**brush).hatchstyle = hatchstyle;

    return Ok_0;
}

unsafe extern "C" fn create_line_brush(rect: *const GpRectF, startcolor: ARGB, endcolor: ARGB, wrap: GpWrapMode, line: *mut *mut GpLineGradient) -> GpStatus {
    *line = calloc(1 as size_t, core::mem::size_of::<GpLineGradient>() as size_t) as *mut GpLineGradient;
    if (*line).is_null() {
        return OutOfMemory;
    }

    (**line).brush.bt = BrushTypeLinearGradient;
    (**line).startcolor = startcolor;
    (**line).endcolor = endcolor;
    (**line).wrap = wrap;
    (**line).gamma = FALSE as BOOL;
    (**line).rect = *rect;
    (**line).blendcount = 1 as INT;
    (**line).blendfac = malloc(core::mem::size_of::<REAL>() as size_t) as *mut REAL;
    (**line).blendpos = malloc(core::mem::size_of::<REAL>() as size_t) as *mut REAL;

    if (**line).blendfac.is_null() || (**line).blendpos.is_null() {
        free((**line).blendfac as *mut core::ffi::c_void);
        free((**line).blendpos as *mut core::ffi::c_void);
        free(*line as *mut core::ffi::c_void);
        *line = core::ptr::null_mut::<GpLineGradient>();
        return OutOfMemory;
    }

    *(**line).blendfac.offset(0 as isize) = 1.0f32 as REAL;
    *(**line).blendpos.offset(0 as isize) = 1.0f32 as REAL;

    (**line).pblendcolor = core::ptr::null_mut::<ARGB>();
    (**line).pblendpos = core::ptr::null_mut::<REAL>();
    (**line).pblendcount = 0 as INT;

    GdipSetMatrixElements(&raw mut (**line).transform, 1.0f32, 0.0f32, 0.0f32, 1.0f32, 0.0f32, 0.0f32);

    return Ok_0;
}

unsafe extern "C" fn linegradient_init_transform(startpoint: *const GpPointF, endpoint: *const GpPointF, line: *mut GpLineGradient) {
    let mut trans_x: f32 = (*line).rect.X + ((*line).rect.Width / 2.0f32);
    let mut trans_y: f32 = (*line).rect.Y + ((*line).rect.Height / 2.0f32);
    let mut dx: f32 = (*endpoint).X - (*startpoint).X;
    let mut dy: f32 = (*endpoint).Y - (*startpoint).Y;
    let mut t_cos: f32;
    let mut t_sin: f32;
    let mut w_ratio: f32;
    let mut h_ratio: f32;
    let mut h: f32;
    let mut rot: GpMatrix = core::mem::zeroed();

    h = sqrtf(dx * dx + dy * dy);

    t_cos = dx / h;
    t_sin = dy / h;

    w_ratio = ((fabs(t_cos as f64) * (*line).rect.Width as f64 + fabs(t_sin as f64) * (*line).rect.Height as f64) / (*line).rect.Width as f64) as f32;
    h_ratio = ((fabs(t_sin as f64) * (*line).rect.Width as f64 + fabs(t_cos as f64) * (*line).rect.Height as f64) / (*line).rect.Height as f64) as f32;

    GdipSetMatrixElements(core::ptr::addr_of_mut!((*line).transform), 1.0f32, 0.0f32, 0.0f32, 1.0f32, 0.0f32, 0.0f32);

    GdipSetMatrixElements(core::ptr::addr_of_mut!(rot), t_cos, t_sin, -1.0f32 * t_sin, t_cos, 0.0, 0.0);

    /* center about the origin */
    GdipTranslateMatrix(core::ptr::addr_of_mut!((*line).transform), -trans_x, -trans_y, MatrixOrderAppend);

    /* scale to normalize gradient along gradient line (?) */
    GdipScaleMatrix(core::ptr::addr_of_mut!((*line).transform), w_ratio, h_ratio, MatrixOrderAppend);

    /* rotate so the gradient is horizontal */
    GdipMultiplyMatrix(core::ptr::addr_of_mut!((*line).transform), core::ptr::addr_of_mut!(rot), MatrixOrderAppend);

    /* restore original offset in new coords */
    GdipTranslateMatrix(core::ptr::addr_of_mut!((*line).transform), trans_x, trans_y, MatrixOrderAppend);
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateLineBrush(
    startpoint: *const GpPointF,
    endpoint: *const GpPointF,
    startcolor: ARGB,
    endcolor: ARGB,
    wrap: GpWrapMode,
    line: *mut *mut GpLineGradient,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut rect: RectF = RectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    WINE_TRACE!("(%s, %s, %lx, %lx, %d, %p)\n", debugstr_pointf(startpoint as *const PointF), debugstr_pointf(endpoint as *const PointF), startcolor, endcolor, wrap as ::core::ffi::c_uint, line);
    if line.is_null()
        || startpoint.is_null()
        || endpoint.is_null()
        || wrap as ::core::ffi::c_uint == WrapModeClamp as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    if (*startpoint).X == (*endpoint).X && (*startpoint).Y == (*endpoint).Y {
        return OutOfMemory;
    }
    rect.X = if (*startpoint).X < (*endpoint).X {
        (*startpoint).X
    } else {
        (*endpoint).X
    };
    rect.Y = if (*startpoint).Y < (*endpoint).Y {
        (*startpoint).Y
    } else {
        (*endpoint).Y
    };
    rect.Width = fabs(((*startpoint).X - (*endpoint).X) as ::core::ffi::c_double) as REAL;
    rect.Height = fabs(((*startpoint).Y - (*endpoint).Y) as ::core::ffi::c_double) as REAL;
    if rect.Width == 0.0f32 {
        rect.X -= rect.Height as ::core::ffi::c_float / 2.0f32;
        rect.Width = rect.Height;
    } else if rect.Height == 0.0f32 {
        rect.Y -= rect.Width as ::core::ffi::c_float / 2.0f32;
        rect.Height = rect.Width;
    }
    stat = create_line_brush(
        core::ptr::addr_of_mut!(rect),
        startcolor,
        endcolor,
        wrap,
        line,
    );
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    linegradient_init_transform(startpoint, endpoint, *line);
    WINE_TRACE!("<-- %p\n", *line);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateLineBrushI(
    startpoint: *const GpPoint,
    endpoint: *const GpPoint,
    startcolor: ARGB,
    endcolor: ARGB,
    wrap: GpWrapMode,
    line: *mut *mut GpLineGradient,
) -> GpStatus {
    let mut stF: GpPointF = PointF { X: 0., Y: 0. };
    let mut endF: GpPointF = PointF { X: 0., Y: 0. };

    if startpoint.is_null() || endpoint.is_null() {
        return InvalidParameter;
    }

    stF.X = (*startpoint).X as REAL;
    stF.Y = (*startpoint).Y as REAL;
    endF.X = (*endpoint).X as REAL;
    endF.Y = (*endpoint).Y as REAL;

    return GdipCreateLineBrush(
        core::ptr::addr_of_mut!(stF),
        core::ptr::addr_of_mut!(endF),
        startcolor,
        endcolor,
        wrap,
        line,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateLineBrushFromRect(
    rect: *const GpRectF,
    startcolor: ARGB,
    endcolor: ARGB,
    mode: LinearGradientMode,
    wrap: GpWrapMode,
    line: *mut *mut GpLineGradient,
) -> GpStatus {
    let angle: f32;
    WINE_TRACE!("(%s, %lx, %lx, %d, %d, %p)\n", debugstr_rectf(rect as *const RectF), startcolor, endcolor, mode as u32, wrap as u32, line);
    if line.is_null() || rect.is_null() {
        return InvalidParameter;
    }
    match mode as i32 {
        0 => {
            angle = 0.0f32;
        }
        1 => {
            angle = 90.0f32;
        }
        2 => {
            angle = 45.0f32;
        }
        3 => {
            angle = 135.0f32;
        }
        _ => return InvalidParameter,
    }
    return GdipCreateLineBrushFromRectWithAngle(
        rect,
        startcolor,
        endcolor,
        angle as REAL,
        TRUE,
        wrap,
        line,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateLineBrushFromRectI(
    rect: *const GpRect,
    startcolor: ARGB,
    endcolor: ARGB,
    mode: LinearGradientMode,
    wrap: GpWrapMode,
    line: *mut *mut GpLineGradient,
) -> GpStatus {
    let mut rectF: GpRectF = core::mem::zeroed();

    set_rect(
        core::ptr::addr_of_mut!(rectF),
        (*rect).X as REAL,
        (*rect).Y as REAL,
        (*rect).Width as REAL,
        (*rect).Height as REAL,
    );
    return GdipCreateLineBrushFromRect(
        core::ptr::addr_of_mut!(rectF),
        startcolor,
        endcolor,
        mode,
        wrap,
        line,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateLineBrushFromRectWithAngle(
    rect: *const GpRectF,
    startcolor: ARGB,
    endcolor: ARGB,
    mut angle: REAL,
    isAngleScalable: BOOL,
    wrap: GpWrapMode,
    line: *mut *mut GpLineGradient,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut exofs: REAL;
    let mut eyofs: REAL;
    let mut far_x: REAL;
    let mut far_y: REAL;
    let mut sin_angle: REAL;
    let mut cos_angle: REAL;
    let mut sin_cos_angle: REAL;
    let mut start: GpPointF = GpPointF { X: 0.0, Y: 0.0 };
    let mut end: GpPointF = GpPointF { X: 0.0, Y: 0.0 };

    WINE_TRACE!("(%s, %lx, %lx, %.2f, %d, %d, %p)\n", debugstr_rectf(rect as *const RectF), startcolor, endcolor, angle as ::core::ffi::c_double, isAngleScalable, wrap as ::core::ffi::c_uint, line);

    if rect.is_null()
        || line.is_null()
        || wrap as ::core::ffi::c_uint == WrapModeClamp as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }

    if (*rect).Width == 0.0 || (*rect).Height == 0.0 {
        return OutOfMemory;
    }

    angle = fmodf(angle, 360.0);
    if angle < 0.0 {
        angle += 360.0;
    }

    if isAngleScalable != 0 {
        let mut add_angle: f32 = 0.0;

        while angle >= 90.0 {
            angle -= 180.0;
            add_angle += (M_PI) as REAL;
        }

        if angle != 90.0 && angle != -90.0 {
            angle = atan(
                (((*rect).Width / (*rect).Height) as f64)
                    * tan(deg2rad(angle) as f64),
            ) as REAL;
        } else {
            angle = deg2rad(angle);
        }
        angle += add_angle;
    } else {
        angle = deg2rad(angle);
    }

    sin_angle = sinf(angle as f32) as REAL;
    cos_angle = cosf(angle as f32) as REAL;
    sin_cos_angle = sin_angle * cos_angle;

    far_x = (*rect).X + (*rect).Width;
    far_y = (*rect).Y + (*rect).Height;

    if angle == 0.0 {
        start.X = min!((*rect).X, far_x);
        start.Y = (*rect).Y;
        end.X = max!((*rect).X, far_x);
        end.Y = (*rect).Y;
    } else if sin_cos_angle >= 0.0 {
        start.X = min!((*rect).X, far_x);
        start.Y = min!((*rect).Y, far_y);
        end.X = max!((*rect).X, far_x);
        end.Y = max!((*rect).Y, far_y);
    } else {
        start.X = max!((*rect).X, far_x);
        start.Y = min!((*rect).Y, far_y);
        end.X = min!((*rect).X, far_x);
        end.Y = max!((*rect).Y, far_y);
    }

    stat = create_line_brush(rect, startcolor, endcolor, wrap, line);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint
        || angle == 0.0
    {
        return stat;
    }

    if sin_cos_angle >= 0.0 {
        exofs = (*rect).Height * sin_cos_angle + (*rect).Width * cos_angle * cos_angle;
        eyofs = (*rect).Height * sin_angle * sin_angle + (*rect).Width * sin_cos_angle;
    } else {
        exofs = (*rect).Width * sin_angle * sin_angle + (*rect).Height * sin_cos_angle;
        eyofs = -(*rect).Width * sin_cos_angle + (*rect).Height * sin_angle * sin_angle;
    }

    if sin_angle >= 0.0 {
        end.X = (*rect).X + exofs;
        end.Y = (*rect).Y + eyofs;
    } else {
        end.X = start.X;
        end.Y = start.Y;
        start.X = (*rect).X + exofs;
        start.Y = (*rect).Y + eyofs;
    }

    linegradient_init_transform(
        core::ptr::addr_of_mut!(start),
        core::ptr::addr_of_mut!(end),
        *line,
    );

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateLineBrushFromRectWithAngleI(
    rect: *const GpRect,
    startcolor: ARGB,
    endcolor: ARGB,
    angle: REAL,
    isAngleScalable: BOOL,
    wrap: GpWrapMode,
    line: *mut *mut GpLineGradient,
) -> GpStatus {
    WINE_TRACE!("(%p, %lx, %lx, %.2f, %d, %d, %p)\n", rect, startcolor, endcolor, angle as f64, isAngleScalable, wrap as u32, line);
    return GdipCreateLineBrushFromRectI(
        rect,
        startcolor,
        endcolor,
        LinearGradientModeForwardDiagonal,
        wrap,
        line,
    );
}

unsafe extern "C" fn create_path_gradient(
    mut path: *mut GpPath,
    mut centercolor: ARGB,
    mut grad: *mut *mut GpPathGradient,
) -> GpStatus {
    let mut i: INT = 0;
    let mut sum_x: REAL = 0.0;
    let mut sum_y: REAL = 0.0;

    if path.is_null() || grad.is_null() {
        return InvalidParameter;
    }

    if (*path).pathdata.Count < 2 {
        return OutOfMemory;
    }

    *grad = calloc(
        1 as size_t,
        ::core::mem::size_of::<GpPathGradient>() as size_t,
    ) as *mut GpPathGradient;
    if (*grad).is_null() {
        return OutOfMemory;
    }

    GdipSetMatrixElements(
        &raw mut (**grad).transform,
        1.0f32,
        0.0f32,
        0.0f32,
        1.0f32,
        0.0f32,
        0.0f32,
    );

    (**grad).blendfac = malloc(
        ::core::mem::size_of::<REAL>() as size_t,
    ) as *mut REAL;
    (**grad).blendpos = malloc(
        ::core::mem::size_of::<REAL>() as size_t,
    ) as *mut REAL;
    (**grad).surroundcolors = malloc(
        ::core::mem::size_of::<ARGB>() as size_t,
    ) as *mut ARGB;
    if (**grad).blendfac.is_null()
        || (**grad).blendpos.is_null()
        || (**grad).surroundcolors.is_null()
    {
        free((**grad).blendfac as *mut ::core::ffi::c_void);
        free((**grad).blendpos as *mut ::core::ffi::c_void);
        free((**grad).surroundcolors as *mut ::core::ffi::c_void);
        free(*grad as *mut ::core::ffi::c_void);
        *grad = ::core::ptr::null_mut::<GpPathGradient>();
        return OutOfMemory;
    }
    *(**grad).blendfac.offset(0 as isize) = 1.0f32;
    *(**grad).blendpos.offset(0 as isize) = 1.0f32;
    (**grad).blendcount = 1;

    (**grad).path = path;

    (**grad).brush.bt = BrushTypePathGradient;
    (**grad).centercolor = centercolor;
    (**grad).wrap = WrapModeClamp;
    (**grad).gamma = FALSE;
    i = 0;
    while i < (*path).pathdata.Count {
        sum_x += (*(*path).pathdata.Points.offset(i as isize)).X;
        sum_y += (*(*path).pathdata.Points.offset(i as isize)).Y;
        i += 1;
    }
    (**grad).center.X = sum_x / (*path).pathdata.Count as REAL;
    (**grad).center.Y = sum_y / (*path).pathdata.Count as REAL;

    (**grad).focus.X = 0.0f32;
    (**grad).focus.Y = 0.0f32;
    *(**grad).surroundcolors.offset(0 as isize) = 0xffffffff;
    (**grad).surroundcolorcount = 1;

    WINE_TRACE!("<-- %p\n", *grad);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePathGradient(
    mut points: *const GpPointF,
    mut count: INT,
    mut wrap: GpWrapMode,
    mut grad: *mut *mut GpPathGradient,
) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut path: *mut GpPath = ::core::ptr::null_mut::<GpPath>();
    WINE_TRACE!("(%p, %d, %d, %p)\n", points, count, wrap as ::core::ffi::c_uint, grad);
    if grad.is_null() {
        return InvalidParameter;
    }
    if points.is_null() || count <= 0 {
        return OutOfMemory;
    }
    stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        stat = GdipAddPathLine2(path, points, count);
        if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            stat = create_path_gradient(path, 0xff000000 as ARGB, grad);
        }
        if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            GdipDeletePath(path);
        }
    }
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        (**grad).wrap = wrap;
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePathGradientI(
    points: *const GpPoint,
    count: INT,
    wrap: GpWrapMode,
    grad: *mut *mut GpPathGradient,
) -> GpStatus {
    let mut stat: GpStatus;
    let mut path: *mut GpPath = core::ptr::null_mut();

    if grad.is_null() {
        return InvalidParameter;
    }

    if points.is_null() || count <= 0 {
        return OutOfMemory;
    }

    stat = GdipCreatePath(FillModeAlternate, core::ptr::addr_of_mut!(path));

    if stat == Ok_0 {
        stat = GdipAddPathLine2I(path, points, count);

        if stat == Ok_0 {
            stat = create_path_gradient(path, 0xff000000 as ARGB, grad);
        }

        if stat != Ok_0 {
            GdipDeletePath(path);
        }
    }

    if stat == Ok_0 {
        (**grad).wrap = wrap;
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreatePathGradientFromPath(path: *const GpPath, grad: *mut *mut GpPathGradient) -> GpStatus {
    let mut stat: GpStatus = Ok_0;
    let mut new_path: *mut GpPath = core::ptr::null_mut();
    if grad.is_null() {
        return InvalidParameter;
    }
    if path.is_null() {
        return OutOfMemory;
    }
    stat = GdipClonePath(path as *mut GpPath, core::ptr::addr_of_mut!(new_path));
    if stat == Ok_0 {
        stat = create_path_gradient(new_path, 0xffffffff, grad);
        if stat != Ok_0 {
            GdipDeletePath(new_path);
        }
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateSolidFill(color: ARGB, sf: *mut *mut GpSolidFill) -> GpStatus {
    if sf.is_null() {
        return InvalidParameter;
    }

    *sf = calloc(1, core::mem::size_of::<GpSolidFill>()) as *mut GpSolidFill;
    if (*sf).is_null() {
        return OutOfMemory;
    }

    (**sf).brush.bt = BrushTypeSolidColor;
    (**sf).color = color;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateTexture(
    mut image: *mut GpImage,
    mut wrapmode: GpWrapMode,
    mut texture: *mut *mut GpTexture,
) -> GpStatus {
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut attributes: *mut GpImageAttributes = ::core::ptr::null_mut::<GpImageAttributes>();
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("%p, %d %p\n", image, wrapmode as ::core::ffi::c_uint, texture);
    if !(!image.is_null() && !texture.is_null()) {
        return InvalidParameter;
    }
    stat = GdipGetImageWidth(image, &raw mut width);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    stat = GdipGetImageHeight(image, &raw mut height);
    if stat as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return stat;
    }
    stat = GdipCreateImageAttributes(&raw mut attributes);
    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*attributes).wrap = wrapmode as WrapMode;
        stat = GdipCreateTextureIA(
            image,
            attributes,
            0 as REAL,
            0 as REAL,
            width as REAL,
            height as REAL,
            texture,
        );
        GdipDisposeImageAttributes(attributes);
    }
    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateTexture2(
    image: *mut GpImage,
    wrapmode: GpWrapMode,
    x: REAL,
    y: REAL,
    width: REAL,
    height: REAL,
    texture: *mut *mut GpTexture,
) -> GpStatus {
    let mut attributes: *mut GpImageAttributes = core::ptr::null_mut::<GpImageAttributes>();
    let mut stat: GpStatus;
    WINE_TRACE!("%p %d %f %f %f %f %p\n", image, wrapmode as core::ffi::c_uint, x as core::ffi::c_double, y as core::ffi::c_double, width as core::ffi::c_double, height as core::ffi::c_double, texture);

    stat = GdipCreateImageAttributes(core::ptr::addr_of_mut!(attributes));

    if stat as core::ffi::c_uint == Ok_0 as core::ffi::c_int as core::ffi::c_uint {
        (*attributes).wrap = wrapmode as WrapMode;

        stat = GdipCreateTextureIA(image, attributes, x, y, width, height, texture);

        GdipDisposeImageAttributes(attributes);
    }

    return stat;
}
#[no_mangle]
pub unsafe extern "system" fn GdipCreateTextureIA(
    mut image: *mut GpImage,
    mut imageattr: *const GpImageAttributes,
    mut x: REAL,
    mut y: REAL,
    mut width: REAL,
    mut height: REAL,
    mut texture: *mut *mut GpTexture,
) -> GpStatus {
    let mut status: GpStatus = Ok_0;
    let mut new_image: *mut GpImage = ::core::ptr::null_mut::<GpImage>();
    WINE_TRACE!("(%p, %p, %.2f, %.2f, %.2f, %.2f, %p)\n", image, imageattr, x as ::core::ffi::c_double, y as ::core::ffi::c_double, width as ::core::ffi::c_double, height as ::core::ffi::c_double, texture);
    if image.is_null()
        || texture.is_null()
        || (x as ::core::ffi::c_double) < 0.0f64
        || (y as ::core::ffi::c_double) < 0.0f64
        || (width as ::core::ffi::c_double) < 0.0f64
        || (height as ::core::ffi::c_double) < 0.0f64
    {
        return InvalidParameter;
    }
    *texture = ::core::ptr::null_mut::<GpTexture>();
    if (*image).type_ as ::core::ffi::c_uint
        != ImageTypeBitmap as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WINE_FIXME!("not implemented for image type %d\n", (*image).type_ as ::core::ffi::c_uint);
        return NotImplemented;
    }
    status = GdipCloneBitmapArea(
        x,
        y,
        width,
        height,
        PixelFormatDontCare,
        image as *mut GpBitmap,
        &raw mut new_image as *mut *mut GpBitmap,
    );
    if status as ::core::ffi::c_uint != Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        return status;
    }
    *texture = calloc(
        1 as size_t,
        ::core::mem::size_of::<GpTexture>() as size_t,
    ) as *mut GpTexture;
    if (*texture).is_null() {
        status = OutOfMemory;
    } else {
        GdipSetMatrixElements(
            &raw mut (**texture).transform,
            1.0f32,
            0.0f32,
            0.0f32,
            1.0f32,
            0.0f32,
            0.0f32,
        );
        if !imageattr.is_null() {
            status = GdipCloneImageAttributes(imageattr, &raw mut (**texture).imageattributes);
        } else {
            status = GdipCreateImageAttributes(&raw mut (**texture).imageattributes);
            if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
                (*(**texture).imageattributes).wrap = WrapModeTile;
            }
        }
        if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
            (**texture).brush.bt = BrushTypeTextureFill;
            (**texture).image = new_image;
        }
    }
    if status as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        WINE_TRACE!("<-- %p\n", *texture);
    } else {
        if !(*texture).is_null() {
            GdipDisposeImageAttributes((**texture).imageattributes);
            free(*texture as *mut ::core::ffi::c_void);
            *texture = ::core::ptr::null_mut::<GpTexture>();
        }
        GdipDisposeImage(new_image);
        WINE_TRACE!("<-- error %u\n", status as ::core::ffi::c_uint);
    }
    return status;
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateTextureIAI(
    image: *mut GpImage,
    imageattr: *const GpImageAttributes,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    texture: *mut *mut GpTexture,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %d, %d, %d, %d, %p)\n", image, imageattr, x, y, width, height, texture);
    return GdipCreateTextureIA(
        image,
        imageattr,
        x as REAL,
        y as REAL,
        width as REAL,
        height as REAL,
        texture,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipCreateTexture2I(
    image: *mut GpImage,
    wrapmode: GpWrapMode,
    x: INT,
    y: INT,
    width: INT,
    height: INT,
    texture: *mut *mut GpTexture,
) -> GpStatus {
    let mut imageattr: *mut GpImageAttributes = core::ptr::null_mut::<GpImageAttributes>();
    let mut stat: GpStatus = Ok_0;
    WINE_TRACE!("%p %d %d %d %d %d %p\n", image, wrapmode as ::core::ffi::c_uint, x, y, width, height, texture);

    stat = GdipCreateImageAttributes(core::ptr::addr_of_mut!(imageattr));

    if stat as ::core::ffi::c_uint == Ok_0 as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*imageattr).wrap = wrapmode as WrapMode;

        stat = GdipCreateTextureIA(
            image,
            imageattr,
            x as REAL,
            y as REAL,
            width as REAL,
            height as REAL,
            texture,
        );
        GdipDisposeImageAttributes(imageattr);
    }

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetBrushType(
    mut brush: *mut GpBrush,
    mut type_0: *mut GpBrushType,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", brush, type_0);
    if brush.is_null() || type_0.is_null() {
        return InvalidParameter;
    }
    *type_0 = (*brush).bt;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetHatchBackgroundColor(brush: *mut GpHatch, backcol: *mut ARGB) -> GpStatus {
    if brush.is_null() || backcol.is_null() {
        return InvalidParameter;
    }

    *backcol = (*brush).backcol;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetHatchForegroundColor(
    mut brush: *mut GpHatch,
    mut forecol: *mut ARGB,
) -> GpStatus {
    TRACE!("(%p, %p)\n", brush, forecol);
    if brush.is_null() || forecol.is_null() {
        return InvalidParameter;
    }
    *forecol = (*brush).forecol;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetHatchStyle(brush: *mut GpHatch, hatchstyle: *mut GpHatchStyle) -> GpStatus {
    if brush.is_null() || hatchstyle.is_null() {
        return InvalidParameter;
    }

    *hatchstyle = (*brush).hatchstyle;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipDeleteBrush(mut brush: *mut GpBrush) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }
    match (*brush).bt as ::core::ffi::c_uint {
        3 => {
            // BrushTypePathGradient
            GdipDeletePath((*(brush as *mut GpPathGradient)).path);
            free(((*(brush as *mut GpPathGradient)).blendfac) as *mut c_void);
            free(((*(brush as *mut GpPathGradient)).blendpos) as *mut c_void);
            free(((*(brush as *mut GpPathGradient)).surroundcolors) as *mut c_void);
            free(((*(brush as *mut GpPathGradient)).pblendcolor) as *mut c_void);
            free(((*(brush as *mut GpPathGradient)).pblendpos) as *mut c_void);
        }
        4 => {
            // BrushTypeLinearGradient
            free(((*(brush as *mut GpLineGradient)).blendfac) as *mut c_void);
            free(((*(brush as *mut GpLineGradient)).blendpos) as *mut c_void);
            free(((*(brush as *mut GpLineGradient)).pblendcolor) as *mut c_void);
            free(((*(brush as *mut GpLineGradient)).pblendpos) as *mut c_void);
        }
        2 => {
            // BrushTypeTextureFill
            GdipDisposeImage((*(brush as *mut GpTexture)).image);
            GdipDisposeImageAttributes((*(brush as *mut GpTexture)).imageattributes);
            free(((*(brush as *mut GpTexture)).bitmap_bits) as *mut c_void);
        }
        _ => {}
    }
    free((brush) as *mut c_void);
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineGammaCorrection(
    line: *mut GpLineGradient,
    usinggamma: *mut BOOL,
) -> GpStatus {
    if line.is_null() || usinggamma.is_null() {
        return InvalidParameter;
    }

    *usinggamma = (*line).gamma;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineWrapMode(brush: *mut GpLineGradient, wrapmode: *mut GpWrapMode) -> GpStatus {
    if brush.is_null() || wrapmode.is_null() || (*brush).brush.bt != BrushTypeLinearGradient as _ {
        return InvalidParameter;
    }

    *wrapmode = (*brush).wrap;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientBlend(
    mut brush: *mut GpPathGradient,
    mut blend: *mut REAL,
    mut positions: *mut REAL,
    mut count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p, %p, %d)\n", brush, blend, positions, count);
    if brush.is_null()
        || blend.is_null()
        || positions.is_null()
        || count <= 0 as INT
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    if count < (*brush).blendcount {
        return InsufficientBuffer;
    }
    memcpy(
        blend as *mut ::core::ffi::c_void,
        (*brush).blendfac as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(
            core::mem::size_of::<REAL>() as size_t,
        ),
    );
    if (*brush).blendcount > 1 as INT {
        memcpy(
            positions as *mut ::core::ffi::c_void,
            (*brush).blendpos as *const ::core::ffi::c_void,
            (count as size_t).wrapping_mul(
                core::mem::size_of::<REAL>() as size_t,
            ),
        );
    }
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientBlendCount(
    brush: *mut GpPathGradient,
    count: *mut INT,
) -> GpStatus {
    TRACE!("(%p, %p)\n", brush, count);
    if brush.is_null()
        || count.is_null()
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    *count = (*brush).blendcount;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientCenterPoint(
    grad: *mut GpPathGradient,
    point: *mut GpPointF,
) -> GpStatus {
    if grad.is_null() || point.is_null() || (*grad).brush.bt as u32 != BrushTypePathGradient as u32 {
        return InvalidParameter;
    }
    (*point).X = (*grad).center.X;
    (*point).Y = (*grad).center.Y;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientCenterPointI(grad: *mut GpPathGradient, point: *mut GpPoint) -> GpStatus {
    let mut ret: GpStatus = Ok_0;
    let mut ptf: GpPointF = core::mem::zeroed();
    if point.is_null() {
        return InvalidParameter;
    }
    ret = GdipGetPathGradientCenterPoint(grad, core::ptr::addr_of_mut!(ptf));
    if ret == Ok_0 {
        (*point).X = gdip_round(ptf.X);
        (*point).Y = gdip_round(ptf.Y);
    }
    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientCenterColor(
    grad: *mut GpPathGradient,
    colors: *mut ARGB,
) -> GpStatus {
    if grad.is_null() || colors.is_null() || (*grad).brush.bt != BrushTypePathGradient {
        return InvalidParameter;
    }

    *colors = (*grad).centercolor;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientFocusScales(
    grad: *mut GpPathGradient,
    x: *mut REAL,
    y: *mut REAL,
) -> GpStatus {
    if grad.is_null()
        || x.is_null()
        || y.is_null()
        || (*grad).brush.bt as u32 != BrushTypePathGradient as i32 as u32
    {
        return InvalidParameter;
    }

    *x = (*grad).focus.X;
    *y = (*grad).focus.Y;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientGammaCorrection(grad: *mut GpPathGradient, gamma: *mut BOOL) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", grad, gamma);
    if grad.is_null()
        || gamma.is_null()
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    *gamma = (*grad).gamma;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientPath(grad: *mut GpPathGradient, path: *mut GpPath) -> GpStatus {
    static mut calls: i32 = 0;
    TRACE!("(%p, %p)\n", grad, path);
    let fresh16 = calls;
    calls = calls + 1;
    if fresh16 == 0 {
        FIXME!("not implemented\n");
    }
    return NotImplemented;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientPointCount(
    grad: *mut GpPathGradient,
    count: *mut INT,
) -> GpStatus {
    TRACE!("(%p, %p)\n", grad, count);
    if grad.is_null()
        || count.is_null()
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    *count = (*(*grad).path).pathdata.Count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientRect(brush: *mut GpPathGradient, rect: *mut GpRectF) -> GpStatus {
    let mut stat: GpStatus;

    if brush.is_null() || rect.is_null() || (*brush).brush.bt != BrushTypePathGradient as _ {
        return InvalidParameter;
    }

    stat = GdipGetPathWorldBounds((*brush).path, rect, core::ptr::null_mut(), core::ptr::null_mut());

    return stat;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientRectI(brush: *mut GpPathGradient, rect: *mut GpRect) -> GpStatus {
    let mut rectf: GpRectF = GpRectF {
        X: 0.0,
        Y: 0.0,
        Width: 0.0,
        Height: 0.0,
    };
    let mut stat: GpStatus;

    if brush.is_null() || rect.is_null() {
        return InvalidParameter;
    }

    stat = GdipGetPathGradientRect(brush, core::ptr::addr_of_mut!(rectf));
    if stat != Ok_0 {
        return stat;
    }

    (*rect).X = gdip_round(rectf.X);
    (*rect).Y = gdip_round(rectf.Y);
    (*rect).Width = gdip_round(rectf.Width);
    (*rect).Height = gdip_round(rectf.Height);

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientSurroundColorsWithCount(
    grad: *mut GpPathGradient,
    argb: *mut ARGB,
    count: *mut INT,
) -> GpStatus {
    let mut i: INT = 0;

    if grad.is_null()
        || argb.is_null()
        || count.is_null()
        || *count < (*(*grad).path).pathdata.Count
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }

    i = 0;
    while i < (*(*grad).path).pathdata.Count {
        if i < (*grad).surroundcolorcount {
            *argb.offset(i as isize) = *(*grad).surroundcolors.offset(i as isize);
        } else {
            *argb.offset(i as isize) = *(*grad).surroundcolors.offset(
                ((*grad).surroundcolorcount as ::core::ffi::c_int
                    - 1 as ::core::ffi::c_int) as isize,
            );
        }
        i += 1;
    }

    *count = (*grad).surroundcolorcount;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientSurroundColorCount(
    brush: *mut GpPathGradient,
    count: *mut INT,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", brush, count);
    if brush.is_null()
        || count.is_null()
        || (*brush).brush.bt as u32
            != BrushTypePathGradient as i32 as u32
    {
        return InvalidParameter;
    }
    *count = (*(*brush).path).pathdata.Count;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientWrapMode(
    brush: *mut GpPathGradient,
    wrapmode: *mut GpWrapMode,
) -> GpStatus {
    if brush.is_null()
        || wrapmode.is_null()
        || (*brush).brush.bt as u32 != BrushTypePathGradient as u32
    {
        return InvalidParameter;
    }

    *wrapmode = (*brush).wrap;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetSolidFillColor(
    mut sf: *mut GpSolidFill,
    mut argb: *mut ARGB,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", sf, argb);
    if sf.is_null() || argb.is_null() {
        return InvalidParameter;
    }
    *argb = (*sf).color;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetTextureImage(
    mut brush: *mut GpTexture,
    mut image: *mut *mut GpImage,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", brush, image);
    if brush.is_null() || image.is_null() {
        return 2; // InvalidParameter
    }
    return GdipCloneImage((*brush).image, image);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetTextureTransform(
    mut brush: *mut GpTexture,
    mut matrix: *mut GpMatrix,
) -> GpStatus {
    TRACE!("(%p, %s)\n", brush, debugstr_matrix(matrix));
    if brush.is_null() || matrix.is_null() {
        return InvalidParameter;
    }
    *matrix = (*brush).transform;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetTextureWrapMode(
    mut brush: *mut GpTexture,
    mut wrapmode: *mut GpWrapMode,
) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", brush, wrapmode);
    if brush.is_null() || wrapmode.is_null() {
        return InvalidParameter;
    }
    *wrapmode = (*(*brush).imageattributes).wrap as GpWrapMode;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipMultiplyTextureTransform(
    brush: *mut GpTexture,
    matrix: *const GpMatrix,
    order: GpMatrixOrder,
) -> GpStatus {
    if brush.is_null() || matrix.is_null() {
        return 2; // InvalidParameter
    }

    return GdipMultiplyMatrix(core::ptr::addr_of_mut!((*brush).transform), matrix, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetTextureTransform(brush: *mut GpTexture) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }

    return GdipSetMatrixElements(
        core::ptr::addr_of_mut!((*brush).transform),
        1.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipScaleTextureTransform(
    brush: *mut GpTexture,
    sx: REAL,
    sy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }
    return GdipScaleMatrix(core::ptr::addr_of_mut!((*brush).transform), sx, sy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineBlend(
    brush: *mut GpLineGradient,
    factors: *const REAL,
    positions: *const REAL,
    count: INT,
) -> GpStatus {
    let mut new_blendfac: *mut REAL = core::ptr::null_mut();
    let mut new_blendpos: *mut REAL = core::ptr::null_mut();

    TRACE!("(%p, %p, %p, %i)\n", brush, factors, positions, count);

    if brush.is_null()
        || factors.is_null()
        || positions.is_null()
        || count <= 0
        || (*brush).brush.bt as core::ffi::c_uint
            != BrushTypeLinearGradient as core::ffi::c_int as core::ffi::c_uint
        || (count >= 2
            && (*positions.offset(0 as isize) != 0.0f32
                || *positions.offset((count - 1) as isize) != 1.0f32))
    {
        return InvalidParameter;
    }

    new_blendfac = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    ) as *mut REAL;
    new_blendpos = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    ) as *mut REAL;

    if new_blendfac.is_null() || new_blendpos.is_null() {
        free(new_blendfac as *mut core::ffi::c_void);
        free(new_blendpos as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    memcpy(
        new_blendfac as *mut core::ffi::c_void,
        factors as *const core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );
    memcpy(
        new_blendpos as *mut core::ffi::c_void,
        positions as *const core::ffi::c_void,
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );

    free((*brush).blendfac as *mut core::ffi::c_void);
    free((*brush).blendpos as *mut core::ffi::c_void);

    (*brush).blendcount = count;
    (*brush).blendfac = new_blendfac;
    (*brush).blendpos = new_blendpos;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineBlend(
    brush: *mut GpLineGradient,
    factors: *mut REAL,
    positions: *mut REAL,
    count: INT,
) -> GpStatus {
    if brush.is_null()
        || factors.is_null()
        || positions.is_null()
        || count <= 0
        || (*brush).brush.bt != BrushTypeLinearGradient
    {
        return InvalidParameter;
    }

    if count < (*brush).blendcount {
        return InsufficientBuffer;
    }

    memcpy(
        factors as *mut core::ffi::c_void,
        (*brush).blendfac as *const core::ffi::c_void,
        ((*brush).blendcount as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );
    memcpy(
        positions as *mut core::ffi::c_void,
        (*brush).blendpos as *const core::ffi::c_void,
        ((*brush).blendcount as usize).wrapping_mul(core::mem::size_of::<REAL>()),
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineBlendCount(brush: *mut GpLineGradient, count: *mut INT) -> GpStatus {
    // The C source has no TRACE statement here (the TRACE line is blank), so the
    // anchor's debug-channel log call is omitted.
    if brush.is_null()
        || count.is_null()
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypeLinearGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }

    *count = (*brush).blendcount;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineGammaCorrection(
    line: *mut GpLineGradient,
    usegamma: BOOL,
) -> GpStatus {
    TRACE!("(%p, %d)\n", line, usegamma);
    if line.is_null()
        || (*line).brush.bt as u32 != BrushTypeLinearGradient as i32 as u32
    {
        return InvalidParameter;
    }
    (*line).gamma = usegamma;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineSigmaBlend(
    line: *mut GpLineGradient,
    focus: REAL,
    scale: REAL,
) -> GpStatus {
    let mut factors: [REAL; 33] = [0.0; 33];
    let mut positions: [REAL; 33] = [0.0; 33];
    let mut num_points: core::ffi::c_int = 0 as core::ffi::c_int;
    let mut i: core::ffi::c_int = 0;
    let precision: core::ffi::c_int = 16 as core::ffi::c_int;
    let mut erf_range: REAL = 0.0;
    let mut min_erf: REAL = 0.0;
    let mut scale_erf: REAL = 0.0;
    WINE_TRACE!("(%p, %0.2f, %0.2f)\n", line, focus as core::ffi::c_double, scale as core::ffi::c_double);

    if line.is_null()
        || (focus as f64) < 0.0f64
        || (focus as f64) > 1.0f64
        || (scale as f64) < 0.0f64
        || (scale as f64) > 1.0f64
        || (*line).brush.bt as core::ffi::c_uint
            != BrushTypeLinearGradient as core::ffi::c_int as core::ffi::c_uint
    {
        return InvalidParameter;
    }

    /* we want 2 standard deviations */
    erf_range = (2.0f64 / sqrt(2 as f64)) as REAL;

    /* calculate the constants we need to normalize the error function to be
        between 0.0 and scale over the range we need */
    min_erf = erf((-erf_range) as f64) as REAL;
    scale_erf = ((scale as f64) / (-2.0f64 * (min_erf as f64))) as REAL;

    if (focus as f64) != 0.0f64 {
        positions[0 as usize] = 0.0;
        factors[0 as usize] = 0.0;
        i = 1 as core::ffi::c_int;
        while i < precision {
            positions[i as usize] = focus * i as REAL / precision as REAL;
            factors[i as usize] = ((scale_erf as f64)
                * (erf(
                    (2 as REAL * erf_range * i as REAL / precision as REAL
                        - erf_range) as f64,
                ) - (min_erf as f64))) as REAL;
            i += 1;
        }
        num_points += precision;
    }

    positions[num_points as usize] = focus;
    factors[num_points as usize] = scale;
    num_points += 1 as core::ffi::c_int;

    if (focus as f64) != 1.0f64 {
        i = 1 as core::ffi::c_int;
        while i < precision {
            positions[(i + num_points - 1 as core::ffi::c_int) as usize] =
                ((focus as f64)
                    + ((1.0f64 - focus as f64) * i as f64 / precision as f64)) as REAL;
            factors[(i + num_points - 1 as core::ffi::c_int) as usize] =
                ((scale_erf as f64)
                    * (erf(
                        (erf_range
                            - 2 as REAL * erf_range * i as REAL
                                / precision as REAL) as f64,
                    ) - (min_erf as f64))) as REAL;
            i += 1;
        }
        num_points += precision;
        positions[(num_points - 1 as core::ffi::c_int) as usize] = 1.0;
        factors[(num_points - 1 as core::ffi::c_int) as usize] = 0.0;
    }

    return GdipSetLineBlend(
        line,
        factors.as_ptr(),
        positions.as_ptr(),
        num_points as INT,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineWrapMode(line: *mut GpLineGradient, wrap: GpWrapMode) -> GpStatus {
    if line.is_null()
        || wrap == WrapModeClamp
        || (*line).brush.bt != BrushTypeLinearGradient
    {
        return InvalidParameter;
    }

    (*line).wrap = wrap;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientBlend(
    mut brush: *mut GpPathGradient,
    mut blend: *const REAL,
    mut pos: *const REAL,
    mut count: INT,
) -> GpStatus {
    let mut new_blendfac: *mut REAL = ::core::ptr::null_mut::<REAL>();
    let mut new_blendpos: *mut REAL = ::core::ptr::null_mut::<REAL>();

    if brush.is_null()
        || blend.is_null()
        || pos.is_null()
        || count <= 0
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
        || count >= 2
            && (*pos.offset(0 as isize) != 0.0f32
                || *pos.offset((count - 1) as isize) != 1.0f32)
    {
        return InvalidParameter;
    }

    new_blendfac = malloc(
        (count as usize).wrapping_mul(::core::mem::size_of::<REAL>()),
    ) as *mut REAL;
    new_blendpos = malloc(
        (count as usize).wrapping_mul(::core::mem::size_of::<REAL>()),
    ) as *mut REAL;

    if new_blendfac.is_null() || new_blendpos.is_null() {
        free(new_blendfac as *mut ::core::ffi::c_void);
        free(new_blendpos as *mut ::core::ffi::c_void);
        return OutOfMemory;
    }

    memcpy(
        new_blendfac as *mut ::core::ffi::c_void,
        blend as *const ::core::ffi::c_void,
        (count as usize).wrapping_mul(::core::mem::size_of::<REAL>()),
    );
    memcpy(
        new_blendpos as *mut ::core::ffi::c_void,
        pos as *const ::core::ffi::c_void,
        (count as usize).wrapping_mul(::core::mem::size_of::<REAL>()),
    );

    free((*brush).blendfac as *mut ::core::ffi::c_void);
    free((*brush).blendpos as *mut ::core::ffi::c_void);

    (*brush).blendcount = count;
    (*brush).blendfac = new_blendfac;
    (*brush).blendpos = new_blendpos;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientLinearBlend(
    brush: *mut GpPathGradient,
    focus: REAL,
    scale: REAL,
) -> GpStatus {
    let mut factors: [REAL; 3] = [0.0f32; 3];
    let mut positions: [REAL; 3] = [0.0f32; 3];
    let mut num_points: ::core::ffi::c_int = 0;

    if brush.is_null()
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }

    if focus as ::core::ffi::c_double != 0.0f64 {
        factors[num_points as usize] = 0.0f32;
        positions[num_points as usize] = 0.0f32;
        num_points += 1;
    }

    factors[num_points as usize] = scale;
    positions[num_points as usize] = focus;
    num_points += 1;

    if focus as ::core::ffi::c_double != 1.0f64 {
        factors[num_points as usize] = 0.0f32;
        positions[num_points as usize] = 1.0f32;
        num_points += 1;
    }

    return GdipSetPathGradientBlend(
        brush,
        factors.as_mut_ptr(),
        positions.as_mut_ptr(),
        num_points as INT,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientPresetBlend(
    brush: *mut GpPathGradient,
    blend: *const ARGB,
    pos: *const REAL,
    count: INT,
) -> GpStatus {
    let mut new_color: *mut ARGB = ::core::ptr::null_mut::<ARGB>();
    let mut new_pos: *mut REAL = ::core::ptr::null_mut::<REAL>();

    if brush.is_null()
        || blend.is_null()
        || pos.is_null()
        || count < 2
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
        || *pos.offset(0 as isize) != 0.0f32
        || *pos.offset((count - 1) as isize) != 1.0f32
    {
        return InvalidParameter;
    }

    new_color = malloc(
        (count as usize).wrapping_mul(::core::mem::size_of::<ARGB>() as usize),
    ) as *mut ARGB;
    new_pos = malloc(
        (count as usize).wrapping_mul(::core::mem::size_of::<REAL>() as usize),
    ) as *mut REAL;
    if new_color.is_null() || new_pos.is_null() {
        free(new_color as *mut ::core::ffi::c_void);
        free(new_pos as *mut ::core::ffi::c_void);
        return OutOfMemory;
    }

    memcpy(
        new_color as *mut ::core::ffi::c_void,
        blend as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ARGB>() as usize).wrapping_mul(count as usize),
    );
    memcpy(
        new_pos as *mut ::core::ffi::c_void,
        pos as *const ::core::ffi::c_void,
        (::core::mem::size_of::<REAL>() as usize).wrapping_mul(count as usize),
    );

    free((*brush).pblendcolor as *mut ::core::ffi::c_void);
    free((*brush).pblendpos as *mut ::core::ffi::c_void);

    (*brush).pblendcolor = new_color;
    (*brush).pblendpos = new_pos;
    (*brush).pblendcount = count;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientPresetBlend(
    mut brush: *mut GpPathGradient,
    mut blend: *mut ARGB,
    mut pos: *mut REAL,
    mut count: INT,
) -> GpStatus {
    WINE_TRACE!("(%p,%p,%p,%i)\n", brush, blend, pos, count);
    if count < 0 {
        return OutOfMemory;
    }
    if brush.is_null()
        || blend.is_null()
        || pos.is_null()
        || count < 2
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    if (*brush).pblendcount == 0 {
        return GenericError;
    }
    if count != (*brush).pblendcount {
        WINE_FIXME!("Braindead behavior on wrong-sized buffer not implemented.\n");
        return InvalidParameter;
    }
    memcpy(
        blend as *mut ::core::ffi::c_void,
        (*brush).pblendcolor as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ARGB>() as usize).wrapping_mul((*brush).pblendcount as usize),
    );
    memcpy(
        pos as *mut ::core::ffi::c_void,
        (*brush).pblendpos as *const ::core::ffi::c_void,
        (::core::mem::size_of::<REAL>() as usize).wrapping_mul((*brush).pblendcount as usize),
    );
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientPresetBlendCount(
    brush: *mut GpPathGradient,
    count: *mut INT,
) -> GpStatus {
    if brush.is_null()
        || count.is_null()
        || (*brush).brush.bt as u32 != BrushTypePathGradient as u32
    {
        return InvalidParameter;
    }

    *count = (*brush).pblendcount;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientCenterColor(grad: *mut GpPathGradient, argb: ARGB) -> GpStatus {
    WINE_TRACE!("(%p, %lx)\n", grad, argb);
    if grad.is_null() || (*grad).brush.bt as u32 != BrushTypePathGradient as i32 as u32 {
        return InvalidParameter;
    }
    (*grad).centercolor = argb;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientCenterPoint(
    grad: *mut GpPathGradient,
    point: *mut GpPointF,
) -> GpStatus {
    WINE_TRACE!("(%p, %s)\n", grad, debugstr_pointf(point));
    if grad.is_null()
        || point.is_null()
        || (*grad).brush.bt as u32
            != BrushTypePathGradient as i32 as u32
    {
        return InvalidParameter;
    }
    (*grad).center.X = (*point).X;
    (*grad).center.Y = (*point).Y;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientCenterPointI(
    grad: *mut GpPathGradient,
    point: *mut GpPoint,
) -> GpStatus {
    let mut ptf: GpPointF = GpPointF { X: 0.0, Y: 0.0 };

    if point.is_null() {
        return InvalidParameter;
    }

    ptf.X = (*point).X as REAL;
    ptf.Y = (*point).Y as REAL;

    return GdipSetPathGradientCenterPoint(grad, core::ptr::addr_of_mut!(ptf));
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientFocusScales(
    grad: *mut GpPathGradient,
    x: REAL,
    y: REAL,
) -> GpStatus {
    if grad.is_null() || (*grad).brush.bt as u32 != BrushTypePathGradient as i32 as u32 {
        return InvalidParameter;
    }
    (*grad).focus.X = x;
    (*grad).focus.Y = y;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientGammaCorrection(
    grad: *mut GpPathGradient,
    gamma: BOOL,
) -> GpStatus {
    WINE_TRACE!("(%p, %d)\n", grad, gamma);
    if grad.is_null()
        || (*grad).brush.bt as u32
            != BrushTypePathGradient as i32 as u32
    {
        return InvalidParameter;
    }
    (*grad).gamma = gamma;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientPath(
    mut grad: *mut GpPathGradient,
    mut path: *const GpPath,
) -> GpStatus {
    static mut calls: i32 = 0;
    TRACE!("(%p, %p)\n", grad, path);
    let fresh17 = calls;
    calls = calls + 1;
    if fresh17 == 0 {
        FIXME!("not implemented\n");
    }
    return NotImplemented;
}
#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientSigmaBlend(grad: *mut GpPathGradient, focus: REAL, scale: REAL) -> GpStatus {
    let mut factors: [REAL; 33] = [0.0; 33];
    let mut positions: [REAL; 33] = [0.0; 33];
    let mut num_points: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let precision: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
    let mut erf_range: REAL = 0.0;
    let mut min_erf: REAL = 0.0;
    let mut scale_erf: REAL = 0.0;
    WINE_TRACE!("(%p,%0.2f,%0.2f)\n", grad, focus as ::core::ffi::c_double, scale as ::core::ffi::c_double);
    if grad.is_null()
        || focus < 0.0
        || focus > 1.0
        || scale < 0.0
        || scale > 1.0
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }

    /* we want 2 standard deviations */
    erf_range = (2.0f64
        / sqrt(2 as ::core::ffi::c_double))
        as REAL;

    /* calculate the constants we need to normalize the error function to be
        between 0.0 and scale over the range we need */
    min_erf = erf(-erf_range as ::core::ffi::c_double) as REAL;
    scale_erf = (scale as ::core::ffi::c_double
        / (-2.0f64 * min_erf as ::core::ffi::c_double)) as REAL;

    if focus != 0.0 {
        positions[0 as usize] = 0.0;
        factors[0 as usize] = 0.0;
        i = 1 as ::core::ffi::c_int;
        while i < precision {
            positions[i as usize] = focus * i as REAL / precision as REAL;
            factors[i as usize] = (scale_erf as ::core::ffi::c_double
                * (erf(
                    (2 as REAL * erf_range * i as REAL / precision as REAL
                        - erf_range) as ::core::ffi::c_double,
                ) - min_erf as ::core::ffi::c_double)) as REAL;
            i += 1;
        }
        num_points += precision;
    }

    positions[num_points as usize] = focus;
    factors[num_points as usize] = scale;
    num_points += 1 as ::core::ffi::c_int;

    if focus != 1.0 {
        i = 1 as ::core::ffi::c_int;
        while i < precision {
            positions[(i + num_points - 1 as ::core::ffi::c_int) as usize] =
                (focus as ::core::ffi::c_double
                    + ((1.0f64 - focus as ::core::ffi::c_double) * i as ::core::ffi::c_double
                        / precision as ::core::ffi::c_double)) as REAL;
            factors[(i + num_points - 1 as ::core::ffi::c_int) as usize] =
                (scale_erf as ::core::ffi::c_double
                    * (erf(
                        (erf_range
                            - 2 as REAL * erf_range * i as REAL
                                / precision as REAL) as ::core::ffi::c_double,
                    ) - min_erf as ::core::ffi::c_double)) as REAL;
            i += 1;
        }
        num_points += precision;
        positions[(num_points - 1 as ::core::ffi::c_int) as usize] = 1.0;
        factors[(num_points - 1 as ::core::ffi::c_int) as usize] = 0.0;
    }

    return GdipSetPathGradientBlend(
        grad,
        core::ptr::addr_of_mut!(factors) as *mut REAL,
        core::ptr::addr_of_mut!(positions) as *mut REAL,
        num_points as INT,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientSurroundColorsWithCount(
    grad: *mut GpPathGradient,
    argb: *const ARGB,
    count: *mut INT,
) -> GpStatus {
    let mut new_surroundcolors: *mut ARGB = core::ptr::null_mut();
    let mut i: INT = 0;
    let mut num_colors: INT = 0;

    if grad.is_null()
        || argb.is_null()
        || count.is_null()
        || *count <= 0
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
        || *count > (*(*grad).path).pathdata.Count
    {
        return InvalidParameter;
    }

    num_colors = *count;

    /* If all colors are the same, only store 1 color. */
    if *count > 1 {
        i = 1 as INT;
        while i < num_colors {
            if *argb.offset(i as isize)
                != *argb.offset((i - 1 as INT) as isize)
            {
                break;
            }
            i += 1;
        }

        if i == num_colors {
            num_colors = 1 as INT;
        }
    }

    new_surroundcolors = malloc(
        (num_colors as usize).wrapping_mul(core::mem::size_of::<ARGB>()),
    ) as *mut ARGB;
    if new_surroundcolors.is_null() {
        return OutOfMemory;
    }

    memcpy(
        new_surroundcolors as *mut ::core::ffi::c_void,
        argb as *const ::core::ffi::c_void,
        (num_colors as usize).wrapping_mul(core::mem::size_of::<ARGB>()),
    );

    free((*grad).surroundcolors as *mut ::core::ffi::c_void);

    (*grad).surroundcolors = new_surroundcolors;
    (*grad).surroundcolorcount = num_colors;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientWrapMode(
    mut grad: *mut GpPathGradient,
    mut wrap: GpWrapMode,
) -> GpStatus {
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE as __wine_debug_class;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/gdiplus/brush.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"GdipSetPathGradientWrapMode\0" as *const u8 as *const core::ffi::c_char,
            1861 as core::ffi::c_int,
            b"(%p, %d)\n\0" as *const u8 as *const core::ffi::c_char,
            grad,
            wrap as core::ffi::c_uint,
        );
    }
    if grad.is_null()
        || (*grad).brush.bt as core::ffi::c_uint
            != BrushTypePathGradient as core::ffi::c_int as core::ffi::c_uint
    {
        return InvalidParameter;
    }
    (*grad).wrap = wrap;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetPathGradientTransform(
    mut grad: *mut GpPathGradient,
    mut matrix: *mut GpMatrix,
) -> GpStatus {
    WINE_TRACE!("(%p,%s)\n", grad, debugstr_matrix(matrix));
    if grad.is_null()
        || matrix.is_null()
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    (*grad).transform = *matrix;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetPathGradientTransform(
    mut grad: *mut GpPathGradient,
    mut matrix: *mut GpMatrix,
) -> GpStatus {
    WINE_TRACE!("(%p,%s)\n", grad, debugstr_matrix(matrix));
    if grad.is_null()
        || matrix.is_null()
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    *matrix = (*grad).transform;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipMultiplyPathGradientTransform(
    mut grad: *mut GpPathGradient,
    mut matrix: *const GpMatrix,
    mut order: GpMatrixOrder,
) -> GpStatus {
    WINE_TRACE!("(%p,%s,%i)\n", grad, debugstr_matrix(matrix), order as ::core::ffi::c_uint);
    if grad.is_null()
        || (*grad).brush.bt as ::core::ffi::c_uint
            != BrushTypePathGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    return GdipMultiplyMatrix(
        core::ptr::addr_of_mut!((*grad).transform),
        matrix,
        order,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetPathGradientTransform(grad: *mut GpPathGradient) -> GpStatus {
    if grad.is_null() || (*grad).brush.bt != BrushTypePathGradient {
        return InvalidParameter;
    }

    return GdipSetMatrixElements(
        core::ptr::addr_of_mut!((*grad).transform),
        1.0f32,
        0.0f32,
        0.0f32,
        1.0f32,
        0.0f32,
        0.0f32,
    );
}
#[no_mangle]
pub unsafe extern "system" fn GdipRotatePathGradientTransform(grad: *mut GpPathGradient, angle: REAL, order: GpMatrixOrder) -> GpStatus {
    if grad.is_null() || (*grad).brush.bt != BrushTypePathGradient {
        return InvalidParameter;
    }

    return GdipRotateMatrix(core::ptr::addr_of_mut!((*grad).transform), angle, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipScalePathGradientTransform(
    grad: *mut GpPathGradient,
    sx: REAL,
    sy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if grad.is_null() || (*grad).brush.bt != BrushTypePathGradient as _ {
        return InvalidParameter;
    }

    return GdipScaleMatrix(core::ptr::addr_of_mut!((*grad).transform), sx, sy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslatePathGradientTransform(
    grad: *mut GpPathGradient,
    dx: REAL,
    dy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if grad.is_null() || (*grad).brush.bt != BrushTypePathGradient as _ {
        return InvalidParameter;
    }

    return GdipTranslateMatrix(core::ptr::addr_of_mut!((*grad).transform), dx, dy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetSolidFillColor(sf: *mut GpSolidFill, argb: ARGB) -> GpStatus {
    if sf.is_null() {
        return InvalidParameter;
    }
    (*sf).color = argb;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetTextureTransform(
    texture: *mut GpTexture,
    matrix: *const GpMatrix,
) -> GpStatus {
    TRACE!("(%p, %s)\n", texture, debugstr_matrix(matrix));
    if texture.is_null() || matrix.is_null() {
        return InvalidParameter;
    }
    (*texture).transform = *matrix;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetTextureWrapMode(brush: *mut GpTexture, wrapmode: GpWrapMode) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }

    (*(*brush).imageattributes).wrap = wrapmode as WrapMode;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineColors(
    mut brush: *mut GpLineGradient,
    mut color1: ARGB,
    mut color2: ARGB,
) -> GpStatus {
    TRACE!("(%p, %lx, %lx)\n", brush, color1, color2);
    if brush.is_null()
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypeLinearGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    (*brush).startcolor = color1;
    (*brush).endcolor = color2;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineColors(brush: *mut GpLineGradient, colors: *mut ARGB) -> GpStatus {
    WINE_TRACE!("(%p, %p)\n", brush, colors);
    if brush.is_null()
        || colors.is_null()
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypeLinearGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }
    *colors.offset(0 as isize) = (*brush).startcolor;
    *colors.offset(1 as isize) = (*brush).endcolor;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipRotateTextureTransform(
    brush: *mut GpTexture,
    angle: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }

    return GdipRotateMatrix(core::ptr::addr_of_mut!((*brush).transform), angle, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineLinearBlend(
    brush: *mut GpLineGradient,
    focus: REAL,
    scale: REAL,
) -> GpStatus {
    let mut factors: [REAL; 3] = [0.0; 3];
    let mut positions: [REAL; 3] = [0.0; 3];
    let mut num_points: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    WINE_TRACE!("(%p,%.2f,%.2f)\n", brush, focus as ::core::ffi::c_double, scale as ::core::ffi::c_double);
    if brush.is_null() {
        return InvalidParameter;
    }
    if focus as ::core::ffi::c_double != 0.0f64 {
        factors[num_points as usize] = 0.0f32;
        positions[num_points as usize] = 0.0f32;
        num_points += 1;
    }
    factors[num_points as usize] = scale;
    positions[num_points as usize] = focus;
    num_points += 1;
    if focus as ::core::ffi::c_double != 1.0f64 {
        factors[num_points as usize] = 0.0f32;
        positions[num_points as usize] = 1.0f32;
        num_points += 1;
    }
    return GdipSetLineBlend(
        brush,
        core::ptr::addr_of_mut!(factors) as *mut REAL,
        core::ptr::addr_of_mut!(positions) as *mut REAL,
        num_points as INT,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLinePresetBlend(
    brush: *mut GpLineGradient,
    blend: *const ARGB,
    positions: *const REAL,
    count: INT,
) -> GpStatus {
    let mut new_color: *mut ARGB = core::ptr::null_mut();
    let mut new_pos: *mut REAL = core::ptr::null_mut();

    if brush.is_null()
        || blend.is_null()
        || positions.is_null()
        || count < 2
        || (*brush).brush.bt != BrushTypeLinearGradient as _
        || *positions.offset(0 as isize) != 0.0f32
        || *positions.offset((count - 1) as isize) != 1.0f32
    {
        return InvalidParameter;
    }

    new_color = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<ARGB>() as usize),
    ) as *mut ARGB;
    new_pos = malloc(
        (count as usize).wrapping_mul(core::mem::size_of::<REAL>() as usize),
    ) as *mut REAL;
    if new_color.is_null() || new_pos.is_null() {
        free(new_color as *mut core::ffi::c_void);
        free(new_pos as *mut core::ffi::c_void);
        return OutOfMemory;
    }

    memcpy(
        new_color as *mut core::ffi::c_void,
        blend as *const core::ffi::c_void,
        (core::mem::size_of::<ARGB>()).wrapping_mul(count as usize),
    );
    memcpy(
        new_pos as *mut core::ffi::c_void,
        positions as *const core::ffi::c_void,
        (core::mem::size_of::<REAL>()).wrapping_mul(count as usize),
    );

    free((*brush).pblendcolor as *mut core::ffi::c_void);
    free((*brush).pblendpos as *mut core::ffi::c_void);

    (*brush).pblendcolor = new_color;
    (*brush).pblendpos = new_pos;
    (*brush).pblendcount = count;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLinePresetBlend(
    mut brush: *mut GpLineGradient,
    mut blend: *mut ARGB,
    mut positions: *mut REAL,
    mut count: INT,
) -> GpStatus {
    if brush.is_null()
        || blend.is_null()
        || positions.is_null()
        || count < 2
        || (*brush).brush.bt as ::core::ffi::c_uint
            != BrushTypeLinearGradient as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return InvalidParameter;
    }

    if (*brush).pblendcount == 0 {
        return GenericError;
    }

    if count < (*brush).pblendcount {
        return InsufficientBuffer;
    }

    memcpy(
        blend as *mut ::core::ffi::c_void,
        (*brush).pblendcolor as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ARGB>() as usize).wrapping_mul((*brush).pblendcount as usize),
    );
    memcpy(
        positions as *mut ::core::ffi::c_void,
        (*brush).pblendpos as *const ::core::ffi::c_void,
        (::core::mem::size_of::<REAL>() as usize).wrapping_mul((*brush).pblendcount as usize),
    );

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLinePresetBlendCount(
    brush: *mut GpLineGradient,
    count: *mut INT,
) -> GpStatus {
    if brush.is_null() || count.is_null() || (*brush).brush.bt != BrushTypeLinearGradient {
        return InvalidParameter;
    }

    *count = (*brush).pblendcount;

    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipResetLineTransform(brush: *mut GpLineGradient) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }
    return GdipSetMatrixElements(
        core::ptr::addr_of_mut!((*brush).transform),
        1.0f32,
        0.0f32,
        0.0f32,
        1.0f32,
        0.0f32,
        0.0f32,
    );
}

#[no_mangle]
pub unsafe extern "system" fn GdipSetLineTransform(
    mut brush: *mut GpLineGradient,
    mut matrix: *const GpMatrix,
) -> GpStatus {
    WINE_TRACE!("(%p,%s)\n", brush, debugstr_matrix(matrix));
    if brush.is_null() || matrix.is_null() {
        return InvalidParameter;
    }
    (*brush).transform = *matrix;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineTransform(
    mut brush: *mut GpLineGradient,
    mut matrix: *mut GpMatrix,
) -> GpStatus {
    WINE_TRACE!("(%p,%s)\n", brush, debugstr_matrix(matrix));
    if brush.is_null() || matrix.is_null() {
        return InvalidParameter;
    }
    *matrix = (*brush).transform;
    return Ok_0;
}

#[no_mangle]
pub unsafe extern "system" fn GdipScaleLineTransform(
    brush: *mut GpLineGradient,
    sx: REAL,
    sy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }

    return GdipScaleMatrix(core::ptr::addr_of_mut!((*brush).transform), sx, sy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipMultiplyLineTransform(brush: *mut GpLineGradient, matrix: *const GpMatrix, order: GpMatrixOrder) -> GpStatus {
    if brush.is_null() {
        return 2; // InvalidParameter
    }
    if matrix.is_null() {
        return 0; // Ok_0
    }
    return GdipMultiplyMatrix(core::ptr::addr_of_mut!((*brush).transform), matrix, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateLineTransform(
    brush: *mut GpLineGradient,
    dx: REAL,
    dy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }

    return GdipTranslateMatrix(core::ptr::addr_of_mut!((*brush).transform), dx, dy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipTranslateTextureTransform(
    brush: *mut GpTexture,
    dx: REAL,
    dy: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    if brush.is_null() {
        return InvalidParameter;
    }
    return GdipTranslateMatrix(core::ptr::addr_of_mut!((*brush).transform), dx, dy, order);
}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineRect(brush: *mut GpLineGradient, rect: *mut GpRectF) -> GpStatus {
    TRACE!("(%p, %p)\n", brush, rect);
    if brush.is_null() || rect.is_null() || (*brush).brush.bt as u32 != BrushTypeLinearGradient as u32 {
        return InvalidParameter;
    }
    *rect = (*brush).rect as GpRectF;
    return Ok_0;
}

unsafe extern "system" fn helper_placeholder() {}

#[no_mangle]
pub unsafe extern "system" fn GdipGetLineRectI(brush: *mut GpLineGradient, rect: *mut GpRect) -> GpStatus {
    let mut rectF: GpRectF = GpRectF { X: 0.0, Y: 0.0, Width: 0.0, Height: 0.0 };
    let mut ret: GpStatus;

    if rect.is_null() {
        return InvalidParameter;
    }

    ret = GdipGetLineRect(brush, core::ptr::addr_of_mut!(rectF));

    if ret as u32 == Ok_0 as u32 {
        (*rect).X = gdip_round(rectF.X);
        (*rect).Y = gdip_round(rectF.Y);
        (*rect).Width = gdip_round(rectF.Width);
        (*rect).Height = gdip_round(rectF.Height);
    }

    return ret;
}

#[no_mangle]
pub unsafe extern "system" fn GdipRotateLineTransform(
    brush: *mut GpLineGradient,
    angle: REAL,
    order: GpMatrixOrder,
) -> GpStatus {
    static mut calls: i32 = 0;

    if brush.is_null() || (*brush).brush.bt != BrushTypeLinearGradient as _ {
        return InvalidParameter;
    }

    let fresh = calls;
    calls = calls + 1;
    if fresh == 0 {
        FIXME!("(%p, %.2f, %d) stub\n", brush, (angle) as f64, order);
    }

    return NotImplemented;
}
