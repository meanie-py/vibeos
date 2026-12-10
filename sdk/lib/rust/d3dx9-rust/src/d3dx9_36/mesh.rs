// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::core::D3DXCreateBuffer;
use crate::d3dx9_36::math::D3DXFloat16To32Array;
use crate::d3dx9_36::math::D3DXFloat32To16Array;
use crate::d3dx9_36::math::D3DXIntersectTri;
use crate::d3dx9_36::math::D3DXMatrixMultiply;
use crate::d3dx9_36::math::D3DXVec2Normalize;
use crate::d3dx9_36::math::D3DXVec3Normalize;
use crate::d3dx9_36::math::D3DXVec3TransformCoord;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub param_name: *const ::core::ffi::c_char,
    pub name_size: DWORD,
    pub num_bytes: DWORD,
    pub value_offset: DWORD,
}

static mut material_effects: [C2RustUnnamed_18; 5] = [
        C2RustUnnamed_18 {
            param_name: b"Diffuse\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
            num_bytes: ::core::mem::size_of::<D3DCOLORVALUE>() as DWORD,
            value_offset: 0 as ::core::ffi::c_ulonglong as DWORD,
        },
        C2RustUnnamed_18 {
            param_name: b"Power\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 6]>() as DWORD,
            num_bytes: ::core::mem::size_of::<::core::ffi::c_float>() as DWORD,
            value_offset: 64 as ::core::ffi::c_ulonglong as DWORD,
        },
        C2RustUnnamed_18 {
            param_name: b"Specular\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
            num_bytes: ::core::mem::size_of::<D3DCOLORVALUE>() as DWORD,
            value_offset: 32 as ::core::ffi::c_ulonglong as DWORD,
        },
        C2RustUnnamed_18 {
            param_name: b"Emissive\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as DWORD,
            num_bytes: ::core::mem::size_of::<D3DCOLORVALUE>() as DWORD,
            value_offset: 48 as ::core::ffi::c_ulonglong as DWORD,
        },
        C2RustUnnamed_18 {
            param_name: b"Ambient\0" as *const u8 as *const ::core::ffi::c_char,
            name_size: ::core::mem::size_of::<[::core::ffi::c_char; 8]>() as DWORD,
            num_bytes: ::core::mem::size_of::<D3DCOLORVALUE>() as DWORD,
            value_offset: 16 as ::core::ffi::c_ulonglong as DWORD,
        },
    ];

#[no_mangle]
pub static mut D3DRM_XTEMPLATES: [::core::ffi::c_uchar; 3278] = [
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x36 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x81 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xca as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xae as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x30 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x86 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x66 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xdd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x54 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x46 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x84 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xda as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x41 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x59 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xee as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x23 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x63 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x99 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xfa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x13 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x49 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x44 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x90 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x27 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xcf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x40 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x32 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x28 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x33 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x2d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x34 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x21 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x53 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x50 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x79 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x98 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xbd as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x47 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x45 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x78 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x56 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x73 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x12 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7f as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x3a as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xd1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x11 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x82 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xa0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x72 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x71 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x29 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x62 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x52 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x69 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x67 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x68 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x74 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x61 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x64 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x14 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xb as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];

#[no_mangle]
pub static mut d3dx_decltype_size: [::core::ffi::c_uint; 17] = [
        ::core::mem::size_of::<FLOAT>() as ::core::ffi::c_uint,
        ::core::mem::size_of::<D3DXVECTOR2>() as ::core::ffi::c_uint,
        ::core::mem::size_of::<D3DXVECTOR3>() as ::core::ffi::c_uint,
        ::core::mem::size_of::<D3DXVECTOR4>() as ::core::ffi::c_uint,
        ::core::mem::size_of::<D3DCOLOR>() as ::core::ffi::c_uint,
        (4 as usize).wrapping_mul(::core::mem::size_of::<BYTE>() as usize) as ::core::ffi::c_uint,
        (2 as usize).wrapping_mul(::core::mem::size_of::<SHORT>() as usize) as ::core::ffi::c_uint,
        (4 as usize).wrapping_mul(::core::mem::size_of::<SHORT>() as usize) as ::core::ffi::c_uint,
        (4 as usize).wrapping_mul(::core::mem::size_of::<BYTE>() as usize) as ::core::ffi::c_uint,
        (2 as usize).wrapping_mul(::core::mem::size_of::<SHORT>() as usize) as ::core::ffi::c_uint,
        (4 as usize).wrapping_mul(::core::mem::size_of::<SHORT>() as usize) as ::core::ffi::c_uint,
        (2 as usize).wrapping_mul(::core::mem::size_of::<USHORT>() as usize) as ::core::ffi::c_uint,
        (4 as usize).wrapping_mul(::core::mem::size_of::<USHORT>() as usize) as ::core::ffi::c_uint,
        4 as ::core::ffi::c_int as ::core::ffi::c_uint,
        4 as ::core::ffi::c_int as ::core::ffi::c_uint,
        (2 as usize).wrapping_mul(::core::mem::size_of::<D3DXFLOAT16>() as usize)
            as ::core::ffi::c_uint,
        (4 as usize).wrapping_mul(::core::mem::size_of::<D3DXFLOAT16>() as usize)
            as ::core::ffi::c_uint,
    ];

#[repr(C)]
pub struct d3dx9_mesh {
    pub ID3DXMesh_iface: ID3DXMesh,
    pub r#ref: LONG,
    pub numfaces: DWORD,
    pub numvertices: DWORD,
    pub options: DWORD,
    pub fvf: DWORD,
    pub device: *mut IDirect3DDevice9,
    pub cached_declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE],
    pub vertex_declaration: *mut IDirect3DVertexDeclaration9,
    pub vertex_declaration_size: UINT,
    pub num_elem: UINT,
    pub vertex_buffer: *mut IDirect3DVertexBuffer9,
    pub index_buffer: *mut IDirect3DIndexBuffer9,
    pub attrib_buffer: *mut DWORD,
    pub attrib_buffer_lock_count: LONG,
    pub attrib_table_size: DWORD,
    pub attrib_table: *mut D3DXATTRIBUTERANGE,
}
pub type Pd3dx9_mesh = *mut d3dx9_mesh;

#[repr(C)]
pub struct edge_face {
    pub entry: LIST_ENTRY,
    pub v2: DWORD,
    pub face: DWORD,
}
pub type Pedge_face = *mut edge_face;

#[repr(C)]
pub struct edge_face_map {
    pub lists: *mut LIST_ENTRY,
    pub entries: *mut edge_face,
}
pub type Pedge_face_map = *mut edge_face_map;

#[repr(C)]
pub struct vertex_metadata {
    pub key: f32,
    pub vertex_index: DWORD,
    pub first_shared_index: DWORD,
}
pub type Pvertex_metadata = *mut vertex_metadata;

#[repr(C)]
pub struct mesh_data {
    pub num_vertices: core::ffi::c_uint,
    pub num_poly_faces: core::ffi::c_uint,
    pub num_tri_faces: core::ffi::c_uint,
    pub vertices: *mut D3DXVECTOR3,
    pub num_tri_per_face: *mut core::ffi::c_uint,
    pub indices: *mut DWORD,
    pub fvf: DWORD,
    pub num_normals: core::ffi::c_uint,
    pub normals: *mut D3DXVECTOR3,
    pub normal_indices: *mut DWORD,
    pub tex_coords: *mut D3DXVECTOR2,
    pub vertex_colors: *mut DWORD,
    pub num_materials: core::ffi::c_uint,
    pub materials: *mut D3DXMATERIAL,
    pub material_indices: *mut DWORD,
    pub skin_info: *mut ID3DXSkinInfo,
    pub bone_count: core::ffi::c_uint,
    pub skin_weights_info_count: core::ffi::c_uint,
}
pub type Pmesh_data = *mut mesh_data;

// cdecl, as mesh.c's typedef: `extern "system"` here was stdcall on i386, a mismatch
// with every extern "C" parse_* it points at.
pub type mesh_parse_func =
    Option<unsafe extern "C" fn(*mut ID3DXFileData, *mut mesh_data, DWORD) -> HRESULT>;

#[repr(C)]
pub struct mesh_container {
    pub entry: list,
    pub mesh: *mut ID3DXMesh,
    pub adjacency: *mut ID3DXBuffer,
    pub materials: *mut ID3DXBuffer,
    pub effects: *mut ID3DXBuffer,
    pub num_materials: DWORD,
    pub transform: D3DXMATRIX,
}
pub type Pmesh_container = *mut mesh_container;

#[repr(C)]
pub struct vertex {
    pub position: D3DXVECTOR3,
    pub normal: D3DXVECTOR3,
}
pub type Pvertex = *mut vertex;

pub type face = [WORD; 3];

#[repr(C)]
pub struct sincos_table {
    pub sin: *mut f32,
    pub cos: *mut f32,
}
pub type Psincos_table = *mut sincos_table;

pub type pointtype = i32;
pub const POINTTYPE_CURVE: pointtype = 0;
pub const POINTTYPE_CORNER: pointtype = 1;
pub const POINTTYPE_CURVE_START: pointtype = 2;
pub const POINTTYPE_CURVE_END: pointtype = 3;
pub const POINTTYPE_CURVE_MIDDLE: pointtype = 4;

#[repr(C)]
pub struct point2d {
    pub pos: D3DXVECTOR2,
    pub corner: pointtype,
}
pub type Ppoint2d = *mut point2d;

#[repr(C)]
pub struct dynamic_array {
    pub count: core::ffi::c_int,
    pub capacity: core::ffi::c_int,
    pub items: *mut core::ffi::c_void,
}
pub type Pdynamic_array = *mut dynamic_array;

#[repr(C)]
pub struct outline {
    pub count: core::ffi::c_int,
    pub capacity: core::ffi::c_int,
    pub items: *mut point2d,
}
pub type Poutline = *mut outline;

#[repr(C)]
pub struct outline_array {
    pub count: core::ffi::c_int,
    pub capacity: core::ffi::c_int,
    pub items: *mut outline,
}
pub type Poutline_array = *mut outline_array;

#[repr(C)]
pub struct face_array {
    pub count: core::ffi::c_int,
    pub items: *mut face,
}
pub type Pface_array = *mut face_array;

#[repr(C)]
pub struct point2d_index {
    pub outline: *mut outline,
    pub vertex: core::ffi::c_int,
}
pub type Ppoint2d_index = *mut point2d_index;

#[repr(C)]
pub struct point2d_index_array {
    pub count: core::ffi::c_int,
    pub items: *mut point2d_index,
}
pub type Ppoint2d_index_array = *mut point2d_index_array;

#[repr(C)]
pub struct glyphinfo {
    pub outlines: outline_array,
    pub faces: face_array,
    pub ordered_vertices: point2d_index_array,
    pub offset_x: f32,
}
pub type Pglyphinfo = *mut glyphinfo;

#[repr(C)]
pub struct word_array {
    pub count: core::ffi::c_int,
    pub capacity: core::ffi::c_int,
    pub items: *mut WORD,
}
pub type Pword_array = *mut word_array;

#[repr(C)]
pub struct triangulation {
    pub vertex_stack: word_array,
    pub last_on_top: BOOL,
    pub merging: BOOL,
}
pub type Ptriangulation = *mut triangulation;

#[repr(C)]
pub struct triangulation_array {
    pub count: core::ffi::c_int,
    pub capacity: core::ffi::c_int,
    pub items: *mut triangulation,
    pub glyph: *mut glyphinfo,
}
pub type Ptriangulation_array = *mut triangulation_array;

const _: () = assert!(core::mem::size_of::<FIXED>() == core::mem::size_of::<f32>());
const _: () = assert!(core::mem::size_of::<POINTFX>() == core::mem::size_of::<D3DXVECTOR2>());

#[repr(C)]
pub struct cos_table {
    pub cos_half: f32,
    pub cos_45: f32,
    pub cos_90: f32,
}
pub type Pcos_table = *mut cos_table;

#[repr(C)]
pub struct udec3 {
    pub x: UINT,
    pub y: UINT,
    pub z: UINT,
    pub w: UINT,
}
pub type Pudec3 = *mut udec3;

#[repr(C)]
pub struct dec3n {
    pub x: core::ffi::c_int,
    pub y: core::ffi::c_int,
    pub z: core::ffi::c_int,
    pub w: core::ffi::c_int,
}
pub type Pdec3n = *mut dec3n;

#[repr(C)]
pub struct frame_node {
    pub entry: LIST_ENTRY,
    pub frame: *mut D3DXFRAME,
}
pub type Pframe_node = *mut frame_node;

pub const PROVIDE_MATERIALS: u32 = 0x1;
pub const PROVIDE_SKININFO: u32 = 0x2;
pub const PROVIDE_ADJACENCY: u32 = 0x4;
unsafe extern "C" fn impl_from_ID3DXMesh(iface: *mut ID3DXMesh) -> *mut d3dx9_mesh {
    CONTAINING_RECORD!(iface, d3dx9_mesh, ID3DXMesh_iface)
}

unsafe extern "system" fn d3dx9_mesh_QueryInterface(iface: *mut ID3DXMesh, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_IUnknown)
        || IsEqualGUID!(riid, &raw const IID_ID3DXBaseMesh)
        || IsEqualGUID!(riid, &raw const IID_ID3DXMesh)
    {
        ((*(*iface).lpVtbl).AddRef.unwrap_unchecked())(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"Interface %s not found.\n\0".as_ptr() as PCHAR,
        debugstr_guid(riid),
    );

    return E_NOINTERFACE;
}

unsafe extern "system" fn d3dx9_mesh_AddRef(iface: *mut ID3DXMesh) -> ULONG {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*mesh).ref_)) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3dx9_mesh_Release(iface: *mut ID3DXMesh) -> ULONG {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*mesh).ref_)) as ULONG;

    if refcount == 0 {
        IDirect3DIndexBuffer9_Release((*mesh).index_buffer);
        IDirect3DVertexBuffer9_Release((*mesh).vertex_buffer);
        if !(*mesh).vertex_declaration.is_null() {
            IDirect3DVertexDeclaration9_Release((*mesh).vertex_declaration);
        }
        IDirect3DDevice9_Release((*mesh).device);
        free((*mesh).attrib_buffer as *mut core::ffi::c_void);
        free((*mesh).attrib_table as *mut core::ffi::c_void);
        free(mesh as *mut core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3dx9_mesh_DrawSubset(iface: *mut ID3DXMesh, attrib_id: DWORD) -> HRESULT {
    let This: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut hr: HRESULT;
    let mut face_start: DWORD;
    let mut face_end: DWORD = 0;
    let mut vertex_size: DWORD;

    if (*This).vertex_declaration.is_null() {
        WARN!(b"Can't draw a mesh with an invalid vertex declaration.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    vertex_size = (*(*iface).lpVtbl)
        .GetNumBytesPerVertex
        .unwrap_unchecked()(iface);

    hr = IDirect3DDevice9_SetVertexDeclaration((*This).device, (*This).vertex_declaration);
    if hr < 0 {
        return hr;
    }
    hr = IDirect3DDevice9_SetStreamSource(
        (*This).device,
        0,
        (*This).vertex_buffer,
        0,
        vertex_size,
    );
    if hr < 0 {
        return hr;
    }
    hr = IDirect3DDevice9_SetIndices((*This).device, (*This).index_buffer);
    if hr < 0 {
        return hr;
    }

    while face_end < (*This).numfaces {
        face_start = face_end;
        while face_start < (*This).numfaces {
            if *(*This).attrib_buffer.offset(face_start as isize) == attrib_id {
                break;
            }
            face_start = face_start.wrapping_add(1);
        }
        if face_start >= (*This).numfaces {
            break;
        }
        face_end = face_start.wrapping_add(1);
        while face_end < (*This).numfaces {
            if *(*This).attrib_buffer.offset(face_end as isize) != attrib_id {
                break;
            }
            face_end = face_end.wrapping_add(1);
        }

        hr = IDirect3DDevice9_DrawIndexedPrimitive(
            (*This).device,
            D3DPT_TRIANGLELIST,
            0,
            0,
            (*This).numvertices,
            face_start.wrapping_mul(3),
            face_end.wrapping_sub(face_start),
        );
        if hr < 0 {
            return hr;
        }
    }

    return D3D_OK;
}

unsafe extern "system" fn d3dx9_mesh_GetNumFaces(iface: *mut ID3DXMesh) -> DWORD {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    return (*mesh).numfaces;
}
unsafe extern "system" fn d3dx9_mesh_GetNumVertices(iface: *mut ID3DXMesh) -> DWORD {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    return (*mesh).numvertices;
}

unsafe extern "system" fn d3dx9_mesh_GetFVF(iface: *mut ID3DXMesh) -> DWORD {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    return (*mesh).fvf;
}
unsafe extern "C" fn copy_declaration(dst: *mut D3DVERTEXELEMENT9, src: *const D3DVERTEXELEMENT9, num_elem: UINT) {
    memcpy(
        dst as *mut core::ffi::c_void,
        src as *const core::ffi::c_void,
        (num_elem as usize).wrapping_mul(core::mem::size_of::<D3DVERTEXELEMENT9>()),
    );
}

unsafe extern "system" fn d3dx9_mesh_GetDeclaration(iface: *mut ID3DXMesh, declaration: *mut D3DVERTEXELEMENT9) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    if declaration.is_null() {
        return D3DERR_INVALIDCALL;
    }

    copy_declaration(declaration, core::ptr::addr_of_mut!((*mesh).cached_declaration) as *mut D3DVERTEXELEMENT9, (*mesh).num_elem);

    return D3D_OK;
}

unsafe extern "system" fn d3dx9_mesh_GetNumBytesPerVertex(iface: *mut ID3DXMesh) -> DWORD {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    (*mesh).vertex_declaration_size as DWORD
}

unsafe extern "system" fn d3dx9_mesh_GetOptions(iface: *mut ID3DXMesh) -> DWORD {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    (*mesh).options
}
unsafe extern "system" fn d3dx9_mesh_GetDevice(iface: *mut ID3DXMesh, device: *mut *mut IDirect3DDevice9) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *device = (*mesh).device;
    IDirect3DDevice9_AddRef((*mesh).device);
    return D3D_OK;
}

unsafe extern "system" fn d3dx9_mesh_CloneMeshFVF(
    iface: *mut ID3DXMesh,
    options: DWORD,
    fvf: DWORD,
    device: *mut IDirect3DDevice9,
    clone_mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();

    hr = D3DXDeclaratorFromFVF(fvf, declaration.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    return (*(*iface).lpVtbl).CloneMesh.unwrap_unchecked()(
        iface,
        options,
        declaration.as_mut_ptr(),
        device,
        clone_mesh,
    );
}
unsafe extern "C" fn scale_clamp_ubyten(mut value: FLOAT) -> FLOAT {
    value = value * UCHAR_MAX;

    if value < 0.0f32 {
        return 0.0f32;
    } else {
        if value > UCHAR_MAX {
            return UCHAR_MAX;
        } else {
            return value;
        }
    }
}
unsafe extern "C" fn scale_clamp_shortn(mut value: FLOAT) -> FLOAT {
    value = value * (SHRT_MAX as FLOAT);
    if value <= (SHRT_MIN as FLOAT) {
        return (SHRT_MIN as FLOAT) + (1 as FLOAT);
    } else if value > (SHRT_MAX as FLOAT) {
        return SHRT_MAX as FLOAT;
    } else {
        return value;
    }
}
unsafe extern "C" fn scale_clamp_ushortn(mut value: FLOAT) -> FLOAT {
    value = value * (USHRT_MAX) as FLOAT;

    if value < 0.0 {
        return 0.0;
    } else {
        if value > (USHRT_MAX) as FLOAT {
            return (USHRT_MAX) as FLOAT;
        } else {
            return value;
        }
    }
}
unsafe extern "C" fn simple_round(value: FLOAT) -> INT {
    let res: INT = (value + 0.5f32) as INT;

    res
}
unsafe extern "C" fn convert_float4(dst: *mut BYTE, src: *const D3DXVECTOR4, type_dst: D3DDECLTYPE) {
    let mut fixme_once: BOOL = (FALSE) as BOOL;

    match type_dst as ::core::ffi::c_uint {
        D3DDECLTYPE_FLOAT1 => {
            let dst_ptr: *mut FLOAT = dst as *mut FLOAT;
            *dst_ptr = (*src).x;
        }
        D3DDECLTYPE_FLOAT2 => {
            let dst_ptr: *mut D3DXVECTOR2 = dst as *mut D3DXVECTOR2;
            (*dst_ptr).x = (*src).x;
            (*dst_ptr).y = (*src).y;
        }
        D3DDECLTYPE_FLOAT3 => {
            let dst_ptr: *mut D3DXVECTOR3 = dst as *mut D3DXVECTOR3;
            (*dst_ptr).x = (*src).x;
            (*dst_ptr).y = (*src).y;
            (*dst_ptr).z = (*src).z;
        }
        D3DDECLTYPE_FLOAT4 => {
            let dst_ptr: *mut D3DXVECTOR4 = dst as *mut D3DXVECTOR4;
            (*dst_ptr).x = (*src).x;
            (*dst_ptr).y = (*src).y;
            (*dst_ptr).z = (*src).z;
            (*dst_ptr).w = (*src).w;
        }
        D3DDECLTYPE_D3DCOLOR => {
            *dst.offset(0 as isize) =
                simple_round(scale_clamp_ubyten((*src).z)) as BYTE;
            *dst.offset(1 as isize) =
                simple_round(scale_clamp_ubyten((*src).y)) as BYTE;
            *dst.offset(2 as isize) =
                simple_round(scale_clamp_ubyten((*src).x)) as BYTE;
            *dst.offset(3 as isize) =
                simple_round(scale_clamp_ubyten((*src).w)) as BYTE;
        }
        D3DDECLTYPE_UBYTE4 => {
            *dst.offset(0 as isize) = (if (*src).x < 0.0f32 {
                0 as BYTE
            } else {
                simple_round((*src).x) as BYTE
            }) as BYTE;
            *dst.offset(1 as isize) = (if (*src).y < 0.0f32 {
                0 as BYTE
            } else {
                simple_round((*src).y) as BYTE
            }) as BYTE;
            *dst.offset(2 as isize) = (if (*src).z < 0.0f32 {
                0 as BYTE
            } else {
                simple_round((*src).z) as BYTE
            }) as BYTE;
            *dst.offset(3 as isize) = (if (*src).w < 0.0f32 {
                0 as BYTE
            } else {
                simple_round((*src).w) as BYTE
            }) as BYTE;
        }
        D3DDECLTYPE_SHORT2 => {
            let dst_ptr: *mut SHORT = dst as *mut SHORT;
            *dst_ptr.offset(0 as isize) =
                simple_round((*src).x) as SHORT;
            *dst_ptr.offset(1 as isize) =
                simple_round((*src).y) as SHORT;
        }
        D3DDECLTYPE_SHORT4 => {
            let dst_ptr: *mut SHORT = dst as *mut SHORT;
            *dst_ptr.offset(0 as isize) =
                simple_round((*src).x) as SHORT;
            *dst_ptr.offset(1 as isize) =
                simple_round((*src).y) as SHORT;
            *dst_ptr.offset(2 as isize) =
                simple_round((*src).z) as SHORT;
            *dst_ptr.offset(3 as isize) =
                simple_round((*src).w) as SHORT;
        }
        D3DDECLTYPE_UBYTE4N => {
            *dst.offset(0 as isize) =
                simple_round(scale_clamp_ubyten((*src).x)) as BYTE;
            *dst.offset(1 as isize) =
                simple_round(scale_clamp_ubyten((*src).y)) as BYTE;
            *dst.offset(2 as isize) =
                simple_round(scale_clamp_ubyten((*src).z)) as BYTE;
            *dst.offset(3 as isize) =
                simple_round(scale_clamp_ubyten((*src).w)) as BYTE;
        }
        D3DDECLTYPE_SHORT2N => {
            let dst_ptr: *mut SHORT = dst as *mut SHORT;
            *dst_ptr.offset(0 as isize) =
                simple_round(scale_clamp_shortn((*src).x)) as SHORT;
            *dst_ptr.offset(1 as isize) =
                simple_round(scale_clamp_shortn((*src).y)) as SHORT;
        }
        D3DDECLTYPE_SHORT4N => {
            let dst_ptr: *mut SHORT = dst as *mut SHORT;
            *dst_ptr.offset(0 as isize) =
                simple_round(scale_clamp_shortn((*src).x)) as SHORT;
            *dst_ptr.offset(1 as isize) =
                simple_round(scale_clamp_shortn((*src).y)) as SHORT;
            *dst_ptr.offset(2 as isize) =
                simple_round(scale_clamp_shortn((*src).z)) as SHORT;
            *dst_ptr.offset(3 as isize) =
                simple_round(scale_clamp_shortn((*src).w)) as SHORT;
        }
        D3DDECLTYPE_USHORT2N => {
            let dst_ptr: *mut USHORT = dst as *mut USHORT;
            *dst_ptr.offset(0 as isize) =
                simple_round(scale_clamp_ushortn((*src).x)) as USHORT;
            *dst_ptr.offset(1 as isize) =
                simple_round(scale_clamp_ushortn((*src).y)) as USHORT;
        }
        D3DDECLTYPE_USHORT4N => {
            let dst_ptr: *mut USHORT = dst as *mut USHORT;
            *dst_ptr.offset(0 as isize) =
                simple_round(scale_clamp_ushortn((*src).x)) as USHORT;
            *dst_ptr.offset(1 as isize) =
                simple_round(scale_clamp_ushortn((*src).y)) as USHORT;
            *dst_ptr.offset(2 as isize) =
                simple_round(scale_clamp_ushortn((*src).z)) as USHORT;
            *dst_ptr.offset(3 as isize) =
                simple_round(scale_clamp_ushortn((*src).w)) as USHORT;
        }
        D3DDECLTYPE_FLOAT16_2 => {
            D3DXFloat32To16Array(dst as *mut D3DXFLOAT16, src as *mut FLOAT, 2 as UINT);
        }
        D3DDECLTYPE_FLOAT16_4 => {
            D3DXFloat32To16Array(dst as *mut D3DXFLOAT16, src as *mut FLOAT, 4 as UINT);
        }
        _ => {
            let fresh = fixme_once;
            fixme_once = fixme_once + 1;
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"convert_float4\0" as *const u8 as *const ::core::ffi::c_char,
                        464 as ::core::ffi::c_int,
                        b"Conversion from D3DDECLTYPE_FLOAT4 to %d not implemented.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        type_dst as ::core::ffi::c_uint,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn convert_component(dst: *mut BYTE, src: *mut BYTE, type_dst: D3DDECLTYPE, type_src: D3DDECLTYPE) {
    let mut fixme_once: BOOL = (FALSE) as BOOL;
    match type_src as ::core::ffi::c_uint {
        D3DDECLTYPE_FLOAT1 => {
            let src_ptr: *mut FLOAT = src as *mut FLOAT;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src_ptr,
                y: 0.0f32,
                z: 0.0f32,
                w: 1.0f32,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_FLOAT2 => {
            let src_ptr: *mut D3DXVECTOR2 = src as *mut D3DXVECTOR2;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: (*src_ptr).x,
                y: (*src_ptr).y,
                z: 0.0f32,
                w: 1.0f32,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_FLOAT3 => {
            let src_ptr: *mut D3DXVECTOR3 = src as *mut D3DXVECTOR3;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: (*src_ptr).x,
                y: (*src_ptr).y,
                z: (*src_ptr).z,
                w: 1.0f32,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_FLOAT4 => {
            let src_ptr: *mut D3DXVECTOR4 = src as *mut D3DXVECTOR4;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: (*src_ptr).x,
                y: (*src_ptr).y,
                z: (*src_ptr).z,
                w: (*src_ptr).w,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_D3DCOLOR => {
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src.offset(2 as isize) as FLOAT / UCHAR_MAX as FLOAT,
                y: *src.offset(1 as isize) as FLOAT / UCHAR_MAX as FLOAT,
                z: *src.offset(0 as isize) as FLOAT / UCHAR_MAX as FLOAT,
                w: *src.offset(3 as isize) as FLOAT / UCHAR_MAX as FLOAT,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_UBYTE4 => {
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src.offset(0 as isize) as FLOAT,
                y: *src.offset(1 as isize) as FLOAT,
                z: *src.offset(2 as isize) as FLOAT,
                w: *src.offset(3 as isize) as FLOAT,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_SHORT2 => {
            let src_ptr: *mut SHORT = src as *mut SHORT;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src_ptr.offset(0 as isize) as FLOAT,
                y: *src_ptr.offset(1 as isize) as FLOAT,
                z: 0.0f32,
                w: 1.0f32,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_SHORT4 => {
            let src_ptr: *mut SHORT = src as *mut SHORT;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src_ptr.offset(0 as isize) as FLOAT,
                y: *src_ptr.offset(1 as isize) as FLOAT,
                z: *src_ptr.offset(2 as isize) as FLOAT,
                w: *src_ptr.offset(3 as isize) as FLOAT,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_UBYTE4N => {
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src.offset(0 as isize) as FLOAT / UCHAR_MAX as FLOAT,
                y: *src.offset(1 as isize) as FLOAT / UCHAR_MAX as FLOAT,
                z: *src.offset(2 as isize) as FLOAT / UCHAR_MAX as FLOAT,
                w: *src.offset(3 as isize) as FLOAT / UCHAR_MAX as FLOAT,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_SHORT2N => {
            let src_ptr: *mut SHORT = src as *mut SHORT;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src_ptr.offset(0 as isize) as FLOAT / SHRT_MAX as FLOAT,
                y: *src_ptr.offset(1 as isize) as FLOAT / SHRT_MAX as FLOAT,
                z: 0.0f32,
                w: 1.0f32,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_SHORT4N => {
            let src_ptr: *mut SHORT = src as *mut SHORT;
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: *src_ptr.offset(0 as isize) as FLOAT / SHRT_MAX as FLOAT,
                y: *src_ptr.offset(1 as isize) as FLOAT / SHRT_MAX as FLOAT,
                z: *src_ptr.offset(2 as isize) as FLOAT / SHRT_MAX as FLOAT,
                w: *src_ptr.offset(3 as isize) as FLOAT / SHRT_MAX as FLOAT,
            };
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_FLOAT16_2 => {
            let mut src_float4: D3DXVECTOR4 = D3DXVECTOR4 {
                x: 0.0f32,
                y: 0.0f32,
                z: 0.0f32,
                w: 1.0f32,
            };
            D3DXFloat16To32Array(
                core::ptr::addr_of_mut!(src_float4) as *mut FLOAT,
                src as *mut D3DXFLOAT16,
                2 as UINT,
            );
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        D3DDECLTYPE_FLOAT16_4 => {
            let mut src_float4: D3DXVECTOR4 = core::mem::zeroed();
            D3DXFloat16To32Array(
                core::ptr::addr_of_mut!(src_float4) as *mut FLOAT,
                src as *mut D3DXFLOAT16,
                4 as UINT,
            );
            convert_float4(dst, core::ptr::addr_of_mut!(src_float4), type_dst);
        }
        _ => {
            let fresh31 = fixme_once;
            fixme_once = fixme_once.wrapping_add(1);
            if fresh31 == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"convert_component\0" as *const u8
                            as *const ::core::ffi::c_char,
                        583 as ::core::ffi::c_int,
                        b"Conversion of D3DDECLTYPE %d to %d not implemented.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        type_src as ::core::ffi::c_uint,
                        type_dst as ::core::ffi::c_uint,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn get_equivalent_declaration_index(orig_declaration: D3DVERTEXELEMENT9, declaration: *mut D3DVERTEXELEMENT9) -> INT {
    let mut i: INT;
    i = 0 as INT;
    while (*declaration.offset(i as isize)).Stream as INT != 0xff as INT {
        if orig_declaration.Usage == (*declaration.offset(i as isize)).Usage
            && orig_declaration.UsageIndex == (*declaration.offset(i as isize)).UsageIndex
        {
            return i;
        }
        i += 1;
    }

    return -(1 as INT);
}
unsafe extern "C" fn convert_vertex_buffer(mesh_dst: *mut ID3DXMesh, mesh_src: *mut ID3DXMesh) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut orig_declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = {
        let mut a: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
        a[0] = D3DDECL_END();
        a
    };
    let mut declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = {
        let mut a: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
        a[0] = D3DDECL_END();
        a
    };
    let mut vb_dst: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut vb_src: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut i: UINT = 0;
    let num_vertices: UINT = (*(*mesh_src).lpVtbl)
        .GetNumVertices
        .unwrap_unchecked()(mesh_src) as UINT;
    let dst_vertex_size: UINT = (*(*mesh_dst).lpVtbl)
        .GetNumBytesPerVertex
        .unwrap_unchecked()(mesh_dst) as UINT;
    let src_vertex_size: UINT = (*(*mesh_src).lpVtbl)
        .GetNumBytesPerVertex
        .unwrap_unchecked()(mesh_src) as UINT;

    hr = (*(*mesh_src).lpVtbl)
        .GetDeclaration
        .unwrap_unchecked()(
        mesh_src,
        &raw mut orig_declaration as *mut D3DVERTEXELEMENT9,
    );
    if hr < 0 {
        return hr;
    }
    hr = (*(*mesh_dst).lpVtbl)
        .GetDeclaration
        .unwrap_unchecked()(
        mesh_dst,
        &raw mut declaration as *mut D3DVERTEXELEMENT9,
    );
    if hr < 0 {
        return hr;
    }

    'cleanup: {
        hr = (*(*mesh_src).lpVtbl)
            .LockVertexBuffer
            .unwrap_unchecked()(
            mesh_src,
            D3DLOCK_READONLY as DWORD,
            &raw mut vb_src as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'cleanup;
        }
        hr = (*(*mesh_dst).lpVtbl)
            .LockVertexBuffer
            .unwrap_unchecked()(
            mesh_dst,
            0 as DWORD,
            &raw mut vb_dst as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'cleanup;
        }

        /* Clear all new fields by clearing the entire vertex buffer. */
        memset(
            vb_dst as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            num_vertices.wrapping_mul(dst_vertex_size) as size_t,
        );

        i = 0 as UINT;
        while orig_declaration[i as usize].Stream as ::core::ffi::c_int
            != 0xff as ::core::ffi::c_int
        {
            let eq_idx: INT = get_equivalent_declaration_index(
                orig_declaration[i as usize],
                &raw mut declaration as *mut D3DVERTEXELEMENT9,
            );

            if eq_idx >= 0 {
                let mut j: UINT = 0;
                j = 0 as UINT;
                while j < num_vertices {
                    let idx_dst: UINT = dst_vertex_size
                        .wrapping_mul(j)
                        .wrapping_add(declaration[eq_idx as usize].Offset as UINT);
                    let idx_src: UINT = src_vertex_size
                        .wrapping_mul(j)
                        .wrapping_add(orig_declaration[i as usize].Offset as UINT);
                    let type_size: UINT =
                        d3dx_decltype_size[orig_declaration[i as usize].Type as usize];

                    if orig_declaration[i as usize].Type as ::core::ffi::c_int
                        == declaration[eq_idx as usize].Type as ::core::ffi::c_int
                    {
                        memcpy(
                            vb_dst.offset(idx_dst as isize) as *mut ::core::ffi::c_void,
                            vb_src.offset(idx_src as isize) as *const ::core::ffi::c_void,
                            type_size as size_t,
                        );
                    } else {
                        convert_component(
                            vb_dst.offset(idx_dst as isize) as *mut BYTE,
                            vb_src.offset(idx_src as isize) as *mut BYTE,
                            declaration[eq_idx as usize].Type as D3DDECLTYPE,
                            orig_declaration[i as usize].Type as D3DDECLTYPE,
                        );
                    }
                    j = j.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }

        hr = D3D_OK;
    }

    if !vb_dst.is_null() {
        (*(*mesh_dst).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(mesh_dst);
    }
    if !vb_src.is_null() {
        (*(*mesh_src).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(mesh_src);
    }

    hr
}
unsafe extern "C" fn declaration_equals(declaration1: *const D3DVERTEXELEMENT9, declaration2: *const D3DVERTEXELEMENT9) -> BOOL {
    let mut size1: UINT = 0;
    let mut size2: UINT = 0;

    while size1 < MAX_FVF_DECL_SIZE && (*declaration1.add(size1 as usize)).Stream != 0xff {
        size1 += 1;
    }
    while size2 < MAX_FVF_DECL_SIZE && (*declaration2.add(size2 as usize)).Stream != 0xff {
        size2 += 1;
    }

    if size1 != size2 {
        return (FALSE) as BOOL;
    }

    if memcmp(
        declaration1 as *const core::ffi::c_void,
        declaration2 as *const core::ffi::c_void,
        (size1 as usize).wrapping_mul(core::mem::size_of::<D3DVERTEXELEMENT9>()),
    ) == 0
    {
        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}

unsafe extern "system" fn d3dx9_mesh_CloneMesh(iface: *mut ID3DXMesh, options: DWORD, declaration: *const D3DVERTEXELEMENT9, device: *mut IDirect3DDevice9, clone_mesh_out: *mut *mut ID3DXMesh) -> HRESULT {
    let This: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut cloned_this: *mut d3dx9_mesh = core::ptr::null_mut();
    let mut clone_mesh: *mut ID3DXMesh = core::ptr::null_mut();
    let mut orig_declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
    orig_declaration[0] = D3DDECL_END();
    let mut data_in: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut data_out: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut vertex_size: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut same_declaration: BOOL = 0;

    if clone_mesh_out.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = (*(*iface).lpVtbl)
        .GetDeclaration
        .unwrap_unchecked()(iface, orig_declaration.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    hr = D3DXCreateMesh(
        (*This).numfaces,
        (*This).numvertices,
        options & !(D3DXMESH_VB_SHARE as DWORD),
        declaration,
        device,
        &raw mut clone_mesh,
    );
    if hr < 0 {
        return hr;
    }

    cloned_this = impl_from_ID3DXMesh(clone_mesh);
    vertex_size = (*(*clone_mesh).lpVtbl)
        .GetNumBytesPerVertex
        .unwrap_unchecked()(clone_mesh);
    same_declaration = declaration_equals(declaration, orig_declaration.as_mut_ptr());

    'body: {
        if options & (D3DXMESH_VB_SHARE as DWORD) != 0 {
            if same_declaration == 0 {
                hr = D3DERR_INVALIDCALL;
                break 'body;
            }
            IDirect3DVertexBuffer9_AddRef((*This).vertex_buffer);
            /* FIXME: refactor to avoid creating a new vertex buffer */
            IDirect3DVertexBuffer9_Release((*cloned_this).vertex_buffer);
            (*cloned_this).vertex_buffer = (*This).vertex_buffer;
        } else if same_declaration != 0 {
            hr = (*(*iface).lpVtbl)
                .LockVertexBuffer
                .unwrap_unchecked()(
                iface,
                D3DLOCK_READONLY as DWORD,
                &raw mut data_in,
            );
            if hr < 0 {
                break 'body;
            }
            hr = (*(*clone_mesh).lpVtbl)
                .LockVertexBuffer
                .unwrap_unchecked()(
                clone_mesh,
                0 as DWORD,
                &raw mut data_out,
            );
            if hr < 0 {
                (*(*iface).lpVtbl)
                    .UnlockVertexBuffer
                    .unwrap_unchecked()(iface);
                break 'body;
            }
            memcpy(
                data_out,
                data_in,
                (*This).numvertices.wrapping_mul(vertex_size) as size_t,
            );
            (*(*clone_mesh).lpVtbl)
                .UnlockVertexBuffer
                .unwrap_unchecked()(clone_mesh);
            (*(*iface).lpVtbl)
                .UnlockVertexBuffer
                .unwrap_unchecked()(iface);
        } else {
            hr = convert_vertex_buffer(clone_mesh, iface);
            if hr < 0 {
                break 'body;
            }
        }

        hr = (*(*iface).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked()(
            iface,
            D3DLOCK_READONLY as DWORD,
            &raw mut data_in,
        );
        if hr < 0 {
            break 'body;
        }
        hr = (*(*clone_mesh).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked()(
            clone_mesh,
            0 as DWORD,
            &raw mut data_out,
        );
        if hr < 0 {
            (*(*iface).lpVtbl)
                .UnlockIndexBuffer
                .unwrap_unchecked()(iface);
            break 'body;
        }
        if (options ^ (*This).options) & (D3DXMESH_32BIT as DWORD) != 0 {
            let mut i: DWORD = 0;
            if options & (D3DXMESH_32BIT as DWORD) != 0 {
                i = 0 as DWORD;
                while i < (*This).numfaces.wrapping_mul(3 as DWORD) {
                    *(data_out as *mut DWORD).offset(i as isize) =
                        *(data_in as *mut WORD).offset(i as isize) as DWORD;
                    i = i.wrapping_add(1);
                }
            } else {
                i = 0 as DWORD;
                while i < (*This).numfaces.wrapping_mul(3 as DWORD) {
                    *(data_out as *mut WORD).offset(i as isize) =
                        *(data_in as *mut DWORD).offset(i as isize) as WORD;
                    i = i.wrapping_add(1);
                }
            }
        } else {
            memcpy(
                data_out,
                data_in,
                (*This).numfaces.wrapping_mul(3 as DWORD).wrapping_mul(
                    (if options & (D3DXMESH_32BIT as DWORD) != 0 {
                        4
                    } else {
                        2
                    }) as DWORD,
                ) as size_t,
            );
        }
        (*(*clone_mesh).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(clone_mesh);
        (*(*iface).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(iface);

        memcpy(
            (*cloned_this).attrib_buffer as *mut core::ffi::c_void,
            (*This).attrib_buffer as *const core::ffi::c_void,
            ((*This).numfaces as size_t).wrapping_mul(core::mem::size_of::<DWORD>() as size_t),
        );

        if (*This).attrib_table_size != 0 {
            (*cloned_this).attrib_table_size = (*This).attrib_table_size;
            (*cloned_this).attrib_table = malloc(
                ((*This).attrib_table_size as size_t)
                    .wrapping_mul(core::mem::size_of::<D3DXATTRIBUTERANGE>() as size_t),
            ) as *mut D3DXATTRIBUTERANGE;
            if (*cloned_this).attrib_table.is_null() {
                hr = E_OUTOFMEMORY;
                break 'body;
            }
            memcpy(
                (*cloned_this).attrib_table as *mut core::ffi::c_void,
                (*This).attrib_table as *const core::ffi::c_void,
                ((*This).attrib_table_size as size_t)
                    .wrapping_mul(core::mem::size_of::<D3DXATTRIBUTERANGE>() as size_t),
            );
        }

        *clone_mesh_out = clone_mesh;

        return D3D_OK;
    }
    IUnknown_Release(clone_mesh);
    return hr;
}

unsafe extern "system" fn d3dx9_mesh_GetVertexBuffer(iface: *mut ID3DXMesh, vertex_buffer: *mut *mut IDirect3DVertexBuffer9) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    if vertex_buffer.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *vertex_buffer = (*mesh).vertex_buffer;
    IDirect3DVertexBuffer9_AddRef((*mesh).vertex_buffer);
    D3D_OK
}

unsafe extern "system" fn d3dx9_mesh_GetIndexBuffer(
    iface: *mut ID3DXMesh,
    index_buffer: *mut *mut IDirect3DIndexBuffer9,
) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    if index_buffer.is_null() {
        return D3DERR_INVALIDCALL;
    }
    *index_buffer = (*mesh).index_buffer;
    IDirect3DIndexBuffer9_AddRef((*mesh).index_buffer);
    return D3D_OK;
}
unsafe extern "system" fn d3dx9_mesh_LockVertexBuffer(iface: *mut ID3DXMesh, flags: DWORD, data: *mut *mut core::ffi::c_void) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    IDirect3DVertexBuffer9_Lock((*mesh).vertex_buffer, 0, 0, data, flags)
}
unsafe extern "system" fn d3dx9_mesh_UnlockVertexBuffer(iface: *mut ID3DXMesh) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    IDirect3DVertexBuffer9_Unlock((*mesh).vertex_buffer)
}

unsafe extern "system" fn d3dx9_mesh_LockIndexBuffer(iface: *mut ID3DXMesh, flags: DWORD, data: *mut *mut core::ffi::c_void) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    IDirect3DIndexBuffer9_Lock((*mesh).index_buffer, 0, 0, data, flags)
}
unsafe extern "system" fn d3dx9_mesh_UnlockIndexBuffer(iface: *mut ID3DXMesh) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    IDirect3DIndexBuffer9_Unlock((*mesh).index_buffer)
}
unsafe extern "system" fn d3dx9_mesh_GetAttributeTable(iface: *mut ID3DXMesh, attrib_table: *mut D3DXATTRIBUTERANGE, attrib_table_size: *mut DWORD) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    if !attrib_table_size.is_null() {
        *attrib_table_size = (*mesh).attrib_table_size;
    }

    if !attrib_table.is_null() {
        memcpy(
            attrib_table as *mut core::ffi::c_void,
            (*mesh).attrib_table as *const core::ffi::c_void,
            (*mesh).attrib_table_size as usize * core::mem::size_of::<D3DXATTRIBUTERANGE>(),
        );
    }

    return D3D_OK;
}
unsafe extern "C" fn init_edge_face_map(edge_face_map: *mut edge_face_map, index_buffer: *const DWORD, point_reps: *const DWORD, num_faces: DWORD) -> HRESULT {
    let mut face: DWORD = 0;
    let mut edge: DWORD = 0;
    let mut i: DWORD = 0;
    (*edge_face_map).lists = malloc(
        ((3 as DWORD).wrapping_mul(num_faces) as usize)
            .wrapping_mul(core::mem::size_of::<list>()),
    ) as *mut list;
    if (*edge_face_map).lists.is_null() {
        return E_OUTOFMEMORY;
    }
    (*edge_face_map).entries = malloc(
        ((3 as DWORD).wrapping_mul(num_faces) as usize)
            .wrapping_mul(core::mem::size_of::<edge_face>()),
    ) as *mut edge_face;
    if (*edge_face_map).entries.is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0 as DWORD;
    while i < (3 as DWORD).wrapping_mul(num_faces) {
        list_init((*edge_face_map).lists.add(i as usize) as *mut list);
        i = i.wrapping_add(1);
    }

    face = 0 as DWORD;
    while face < num_faces {
        edge = 0 as DWORD;
        while edge < 3 as DWORD {
            let mut v1: DWORD = *index_buffer.add(
                (3 as DWORD).wrapping_mul(face).wrapping_add(edge) as usize,
            );
            let mut v2: DWORD = *index_buffer.add(
                (3 as DWORD)
                    .wrapping_mul(face)
                    .wrapping_add(edge.wrapping_add(1 as DWORD)
                        .wrapping_rem(3 as DWORD)) as usize,
            );
            let mut new_v1: DWORD = *point_reps.add(v1 as usize);
            let mut new_v2: DWORD = *point_reps.add(v2 as usize);

            if v1 != v2 {
                i = (3 as DWORD).wrapping_mul(face).wrapping_add(edge);
                (*(*edge_face_map).entries.add(i as usize)).v2 = new_v2;
                (*(*edge_face_map).entries.add(i as usize)).face = face;
                list_add_head(
                    (*edge_face_map).lists.add(new_v1 as usize) as *mut list,
                    core::ptr::addr_of_mut!((*(*edge_face_map).entries.add(i as usize)).entry),
                );
            }
            edge = edge.wrapping_add(1);
        }
        face = face.wrapping_add(1);
    }

    return D3D_OK;
}
unsafe extern "C" fn find_adjacent_face(
    edge_face_map: *mut edge_face_map,
    vertex1: DWORD,
    vertex2: DWORD,
    num_faces: DWORD,
) -> DWORD {
    let head: *mut list = (*edge_face_map).lists.offset(vertex2 as isize);
    let mut cur: *mut list = (*head).next;
    while cur != head {
        let edge_face_ptr: *mut edge_face =
            (cur as *mut u8).sub(core::mem::offset_of!(edge_face, entry)) as *mut edge_face;
        if (*edge_face_ptr).v2 == vertex1 {
            return (*edge_face_ptr).face;
        }
        cur = (*cur).next;
    }
    (0 as DWORD).wrapping_sub(1 as DWORD)
}
unsafe extern "C" fn generate_identity_point_reps(num_vertices: DWORD) -> *mut DWORD {
    let mut id_point_reps: *mut DWORD;
    let mut i: DWORD;
    id_point_reps = malloc((num_vertices as usize).wrapping_mul(core::mem::size_of::<DWORD>())) as *mut DWORD;
    if id_point_reps.is_null() {
        return core::ptr::null_mut();
    }
    i = 0;
    while i < num_vertices {
        *id_point_reps.add(i as usize) = i;
        i = i.wrapping_add(1);
    }
    id_point_reps
}
unsafe extern "system" fn d3dx9_mesh_ConvertPointRepsToAdjacency(
    iface: *mut ID3DXMesh,
    point_reps: *const DWORD,
    adjacency: *mut DWORD,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let num_faces: DWORD = (*(*iface).lpVtbl)
        .GetNumFaces
        .unwrap_unchecked()(iface);
    let num_vertices: DWORD = (*(*iface).lpVtbl)
        .GetNumVertices
        .unwrap_unchecked()(iface);
    let options: DWORD = (*(*iface).lpVtbl)
        .GetOptions
        .unwrap_unchecked()(iface);
    let indices_are_16_bit: BOOL = ((options & D3DXMESH_32BIT) == 0) as BOOL;
    let mut ib: *mut DWORD = core::ptr::null_mut();
    let mut ib_ptr: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut face: DWORD = 0;
    let mut edge: DWORD = 0;
    let mut edge_face_map: edge_face_map = edge_face_map {
        lists: core::ptr::null_mut(),
        entries: core::ptr::null_mut(),
    };
    let mut point_reps_ptr: *const DWORD = core::ptr::null();
    let mut id_point_reps: *mut DWORD = core::ptr::null_mut();

    if adjacency.is_null() {
        return D3DERR_INVALIDCALL;
    }

    'body: {
        if point_reps.is_null() {
            id_point_reps = generate_identity_point_reps(num_vertices);
            if id_point_reps.is_null() {
                hr = E_OUTOFMEMORY;
                break 'body;
            }
            point_reps_ptr = id_point_reps;
        } else {
            point_reps_ptr = point_reps;
        }

        hr = (*(*iface).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked()(
            iface,
            D3DLOCK_READONLY,
            &raw mut ib_ptr,
        );
        if hr < 0 {
            break 'body;
        }

        if indices_are_16_bit != 0 {
            let mut i: DWORD = 0;
            let ib_16bit: *mut WORD = ib_ptr as *mut WORD;
            ib = malloc(
                (3 * num_faces) as size_t
                    * core::mem::size_of::<DWORD>() as size_t,
            ) as *mut DWORD;
            if ib.is_null() {
                hr = E_OUTOFMEMORY;
                break 'body;
            }
            i = 0;
            while i < 3 * num_faces {
                *ib.offset(i as isize) = *ib_16bit.offset(i as isize) as DWORD;
                i = i.wrapping_add(1);
            }
        } else {
            ib = ib_ptr as *mut DWORD;
        }

        hr = init_edge_face_map(&raw mut edge_face_map, ib, point_reps_ptr, num_faces);
        if hr < 0 {
            break 'body;
        }

        face = 0;
        while face < num_faces {
            edge = 0;
            while edge < 3 {
                let v1: DWORD = *ib.offset((3 * face + edge) as isize);
                let v2: DWORD = *ib.offset(
                    (3 * face
                        + (edge + 1) % 3) as isize,
                );
                let new_v1: DWORD = *point_reps_ptr.offset(v1 as isize);
                let new_v2: DWORD = *point_reps_ptr.offset(v2 as isize);
                let adj_face: DWORD;

                adj_face = find_adjacent_face(&raw mut edge_face_map, new_v1, new_v2, num_faces);
                *adjacency.offset((3 * face + edge) as isize) = adj_face;
                edge = edge.wrapping_add(1);
            }
            face = face.wrapping_add(1);
        }

        hr = D3D_OK;
    }

    free(id_point_reps as *mut core::ffi::c_void);
    if indices_are_16_bit != 0 {
        free(ib as *mut core::ffi::c_void);
    }
    free(edge_face_map.lists as *mut core::ffi::c_void);
    free(edge_face_map.entries as *mut core::ffi::c_void);
    if !ib_ptr.is_null() {
        (*(*iface).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(iface);
    }
    hr
}
unsafe extern "C" fn propagate_face_vertices(
    adjacency: *const DWORD,
    point_reps: *mut DWORD,
    indices: *const uint32_t,
    new_indices: *mut uint32_t,
    face_idx: core::ffi::c_uint,
    face_count: core::ffi::c_uint,
) -> HRESULT {
    let mut face_base: core::ffi::c_uint = (3 as core::ffi::c_uint).wrapping_mul(face_idx);
    let mut edge: core::ffi::c_uint = 0;
    let mut opp_edge: core::ffi::c_uint = 0;
    edge = 0 as core::ffi::c_uint;
    while edge < 3 as core::ffi::c_uint {
        let adj_face: core::ffi::c_uint =
            *adjacency.add(face_base.wrapping_add(edge) as usize) as core::ffi::c_uint;
        let mut adj_face_base: core::ffi::c_uint = 0;
        let mut i: core::ffi::c_uint = 0;
        if !(adj_face == !(0 as core::ffi::c_uint)) {
            if adj_face >= face_count {
                if ((*__wine_dbch___default).flags as core::ffi::c_int
                    & ((1 as core::ffi::c_int) << (__WINE_DBCL_WARN as core::ffi::c_int)))
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const core::ffi::c_char,
                        b"propagate_face_vertices\0" as *const u8 as *const core::ffi::c_char,
                        1071 as core::ffi::c_int,
                        b"Index out of bounds. Got %u, expected less than %u.\n\0" as *const u8
                            as *const core::ffi::c_char,
                        adj_face,
                        face_count,
                    );
                }
                return D3DERR_INVALIDCALL;
            }
            adj_face_base = (3 as core::ffi::c_uint).wrapping_mul(adj_face);
            opp_edge = 0 as core::ffi::c_uint;
            while opp_edge < 3 as core::ffi::c_uint {
                let opp_edge_index: core::ffi::c_uint = adj_face_base.wrapping_add(opp_edge);
                if *adjacency.add(opp_edge_index as usize) == face_idx {
                    break;
                }
                opp_edge = opp_edge.wrapping_add(1);
            }
            i = 0 as core::ffi::c_uint;
            while i < 2 as core::ffi::c_uint {
                let from: core::ffi::c_uint = face_base.wrapping_add(
                    edge.wrapping_add(
                        (1 as core::ffi::c_uint).wrapping_sub(i),
                    )
                    .wrapping_rem(3 as core::ffi::c_uint),
                );
                let to: core::ffi::c_uint = adj_face_base.wrapping_add(
                    opp_edge
                        .wrapping_add(i)
                        .wrapping_rem(3 as core::ffi::c_uint),
                );
                if *new_indices.add(to as usize) > *new_indices.add(from as usize) {
                    *new_indices.add(to as usize) = *new_indices.add(from as usize);
                    *point_reps.add(*indices.add(to as usize) as usize) =
                        *new_indices.add(from as usize) as DWORD;
                }
                i = i.wrapping_add(1);
            }
        }
        edge = edge.wrapping_add(1);
    }
    return D3D_OK;
}
unsafe extern "system" fn d3dx9_mesh_ConvertAdjacencyToPointReps(
    iface: *mut ID3DXMesh,
    adjacency: *const DWORD,
    point_reps: *mut DWORD,
) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut indices_16bit: *mut uint16_t = core::ptr::null_mut();
    let mut new_indices: *mut uint32_t = core::ptr::null_mut();
    let mut indices: *mut uint32_t = core::ptr::null_mut();
    let mut face: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    if adjacency.is_null() {
        WARN!(b"NULL adjacency.\n\0".as_ptr() as *const core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    if point_reps.is_null() {
        WARN!(b"NULL point_reps.\n\0".as_ptr() as *const core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    if (*mesh).numfaces == 0 {
        ERR!(b"Number of faces was zero.\n\0".as_ptr() as *const core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    new_indices = malloc(
        (3 * (*mesh).numfaces as usize * core::mem::size_of::<uint32_t>()),
    ) as *mut uint32_t;
    if new_indices.is_null() {
        return E_OUTOFMEMORY;
    }

    'cleanup: {
        if ((*mesh).options & D3DXMESH_32BIT) != 0 {
            hr = (*(*iface).lpVtbl)
                .LockIndexBuffer
                .unwrap_unchecked()(
                iface,
                D3DLOCK_READONLY,
                core::ptr::addr_of_mut!(indices) as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                break 'cleanup;
            }
            memcpy(
                new_indices as *mut core::ffi::c_void,
                indices as *const core::ffi::c_void,
                (3 * (*mesh).numfaces as usize * core::mem::size_of::<uint32_t>()),
            );
        } else {
            hr = (*(*iface).lpVtbl)
                .LockIndexBuffer
                .unwrap_unchecked()(
                iface,
                D3DLOCK_READONLY,
                core::ptr::addr_of_mut!(indices_16bit) as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                break 'cleanup;
            }

            indices = malloc(
                (3 * (*mesh).numfaces as usize * core::mem::size_of::<uint32_t>()),
            ) as *mut uint32_t;
            if indices.is_null() {
                hr = E_OUTOFMEMORY;
                break 'cleanup;
            }
            i = 0;
            while i < 3 * (*mesh).numfaces {
                *new_indices.add(i as usize) = *indices_16bit.add(i as usize) as uint32_t;
                *indices.add(i as usize) = *indices_16bit.add(i as usize) as uint32_t;
                i += 1;
            }
        }

        i = 0;
        while i < (*mesh).numvertices {
            *point_reps.add(i as usize) = i;
            i += 1;
        }

        face = 0;
        while face < (*mesh).numfaces {
            hr = propagate_face_vertices(
                adjacency,
                point_reps,
                indices,
                new_indices,
                face,
                (*mesh).numfaces,
            );
            if hr < 0 {
                break 'cleanup;
            }
            face += 1;
        }

        face = 0;
        while face < (*mesh).numfaces {
            hr = propagate_face_vertices(
                adjacency,
                point_reps,
                indices,
                new_indices,
                ((*mesh).numfaces - 1) - face,
                (*mesh).numfaces,
            );
            if hr < 0 {
                break 'cleanup;
            }
            face += 1;
        }

        hr = D3D_OK;
    }

    if ((*mesh).options & D3DXMESH_32BIT) != 0 {
        if !indices.is_null() {
            (*(*iface).lpVtbl)
                .UnlockIndexBuffer
                .unwrap_unchecked()(iface);
        }
    } else {
        if !indices_16bit.is_null() {
            (*(*iface).lpVtbl)
                .UnlockIndexBuffer
                .unwrap_unchecked()(iface);
        }
        free(indices as *mut core::ffi::c_void);
    }
    free(new_indices as *mut core::ffi::c_void);
    hr
}

unsafe extern "C" fn compare_vertex_keys(
    a: *const ::core::ffi::c_void,
    b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let left: *const vertex_metadata = a as *const vertex_metadata;
    let right: *const vertex_metadata = b as *const vertex_metadata;
    if (*left).key == (*right).key {
        return 0;
    }
    return if (*left).key < (*right).key {
        -1
    } else {
        1
    };
}

unsafe extern "system" fn d3dx9_mesh_GenerateAdjacency(
    iface: *mut ID3DXMesh,
    epsilon: f32,
    adjacency: *mut DWORD,
) -> HRESULT {
    let This: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut hr: HRESULT = 0;
    let mut vertices: *mut BYTE = core::ptr::null_mut();
    let mut indices: *const DWORD = core::ptr::null();
    let mut vertex_size: DWORD = 0;
    let mut buffer_size: DWORD = 0;
    let mut sorted_vertices: *mut vertex_metadata = core::ptr::null_mut();
    let mut shared_indices: *mut DWORD = core::ptr::null_mut();
    let epsilon_sq: FLOAT = epsilon * epsilon;
    let mut i: DWORD = 0;

    if adjacency.is_null() {
        return D3DERR_INVALIDCALL;
    }

    buffer_size = (*This)
        .numfaces
        .wrapping_mul(3)
        .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD)
        .wrapping_add(
            (*This)
                .numvertices
                .wrapping_mul(core::mem::size_of::<vertex_metadata>() as DWORD),
        );
    if ((*This).options & D3DXMESH_32BIT) == 0 {
        buffer_size = buffer_size.wrapping_add(
            (*This)
                .numfaces
                .wrapping_mul(3)
                .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
        );
    }
    shared_indices = malloc(buffer_size as usize) as *mut DWORD;
    if shared_indices.is_null() {
        return E_OUTOFMEMORY;
    }
    sorted_vertices = shared_indices
        .add((*This).numfaces.wrapping_mul(3) as usize)
        as *mut vertex_metadata;

    'cleanup: {
        hr = ((*(*iface).lpVtbl).LockVertexBuffer.unwrap_unchecked())(
            iface,
            D3DLOCK_READONLY,
            core::ptr::addr_of_mut!(vertices) as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'cleanup;
        }
        hr = ((*(*iface).lpVtbl).LockIndexBuffer.unwrap_unchecked())(
            iface,
            D3DLOCK_READONLY,
            core::ptr::addr_of_mut!(indices) as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'cleanup;
        }

        if ((*This).options & D3DXMESH_32BIT) == 0 {
            let mut word_indices: *const WORD =
                indices as *const WORD;
            let mut dword_indices: *mut DWORD =
                sorted_vertices.add((*This).numvertices as usize) as *mut DWORD;
            indices = dword_indices as *const DWORD;
            i = 0;
            while i < (*This).numfaces.wrapping_mul(3) {
                *dword_indices = *word_indices as DWORD;
                dword_indices = dword_indices.add(1);
                word_indices = word_indices.add(1);
                i = i.wrapping_add(1);
            }
        }

        vertex_size = ((*(*iface).lpVtbl).GetNumBytesPerVertex.unwrap_unchecked())(iface);
        i = 0;
        while i < (*This).numvertices {
            let vertex: *mut D3DXVECTOR3 =
                vertices.add(vertex_size.wrapping_mul(i) as usize) as *mut D3DXVECTOR3;
            (*sorted_vertices.add(i as usize)).first_shared_index =
                0u32.wrapping_sub(1);
            (*sorted_vertices.add(i as usize)).key =
                (*vertex).x + (*vertex).y + (*vertex).z;
            (*sorted_vertices.add(i as usize)).vertex_index = i;
            i = i.wrapping_add(1);
        }
        i = 0;
        while i < (*This).numfaces.wrapping_mul(3) {
            let first_shared_index: *mut DWORD = core::ptr::addr_of_mut!(
                (*sorted_vertices.add(*indices.add(i as usize) as usize)).first_shared_index
            );
            *shared_indices.add(i as usize) = *first_shared_index;
            *first_shared_index = i;
            *adjacency.add(i as usize) = 0u32.wrapping_sub(1);
            i = i.wrapping_add(1);
        }
        qsort(
            sorted_vertices as *mut ::core::ffi::c_void,
            (*This).numvertices as usize,
            core::mem::size_of::<vertex_metadata>(),
            Some(compare_vertex_keys
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int),
        );

        i = 0;
        while i < (*This).numvertices {
            let sorted_vertex_a: *mut vertex_metadata = sorted_vertices.add(i as usize);
            let vertex_a: *mut D3DXVECTOR3 = vertices
                .add((*sorted_vertex_a).vertex_index.wrapping_mul(vertex_size) as usize)
                as *mut D3DXVECTOR3;
            let mut shared_index_a: DWORD = (*sorted_vertex_a).first_shared_index;

            while shared_index_a != 0u32.wrapping_sub(1) {
                let mut j: DWORD = i;
                let mut shared_index_b: DWORD = *shared_indices.add(shared_index_a as usize);
                let mut sorted_vertex_b: *mut vertex_metadata = sorted_vertex_a;

                loop {
                    while shared_index_b != 0u32.wrapping_sub(1) {
                        let base_a: DWORD = shared_index_a
                            .wrapping_div(3)
                            .wrapping_mul(3);
                        let base_b: DWORD = shared_index_b
                            .wrapping_div(3)
                            .wrapping_mul(3);
                        let mut adjacent: BOOL = (FALSE) as BOOL;
                        let mut k: ::core::ffi::c_int;

                        k = 0;
                        while k < 3 {
                            if *adjacency.add(base_b.wrapping_add(k as DWORD) as usize)
                                == shared_index_a.wrapping_div(3)
                            {
                                adjacent = (TRUE) as BOOL;
                                break;
                            }
                            k += 1;
                        }
                        if adjacent == 0 {
                            k = 1;
                            while k <= 2 {
                                let vertex_index_a: DWORD = base_a.wrapping_add(
                                    shared_index_a
                                        .wrapping_add(k as DWORD)
                                        .wrapping_rem(3),
                                );
                                let vertex_index_b: DWORD = base_b.wrapping_add(
                                    shared_index_b
                                        .wrapping_add((3 - k) as DWORD)
                                        .wrapping_rem(3),
                                );
                                adjacent = (*indices.add(vertex_index_a as usize)
                                    == *indices.add(vertex_index_b as usize))
                                    as BOOL;
                                if adjacent == 0 && epsilon >= 0.0 {
                                    let mut delta: D3DXVECTOR3 = D3DXVECTOR3 {
                                        x: 0.0,
                                        y: 0.0,
                                        z: 0.0,
                                    };
                                    let length_sq: FLOAT;
                                    D3DXVec3Subtract(
                                        &mut delta,
                                        vertices.add(
                                            (*indices.add(vertex_index_a as usize))
                                                .wrapping_mul(vertex_size)
                                                as usize,
                                        ) as *mut D3DXVECTOR3,
                                        vertices.add(
                                            (*indices.add(vertex_index_b as usize))
                                                .wrapping_mul(vertex_size)
                                                as usize,
                                        ) as *mut D3DXVECTOR3,
                                    );
                                    length_sq = D3DXVec3LengthSq(&mut delta);
                                    adjacent = (if epsilon == 0.0 {
                                        length_sq == 0.0
                                    } else {
                                        length_sq < epsilon_sq
                                    }) as BOOL;
                                }
                                if adjacent != 0 {
                                    let adj_a: DWORD = base_a
                                        .wrapping_add(2)
                                        .wrapping_sub(
                                            vertex_index_a
                                                .wrapping_add(shared_index_a)
                                                .wrapping_add(1)
                                                .wrapping_rem(3),
                                        );
                                    let adj_b: DWORD = base_b
                                        .wrapping_add(2)
                                        .wrapping_sub(
                                            vertex_index_b
                                                .wrapping_add(shared_index_b)
                                                .wrapping_add(1)
                                                .wrapping_rem(3),
                                        );
                                    if *adjacency.add(adj_a as usize)
                                        == 0u32.wrapping_sub(1)
                                        && *adjacency.add(adj_b as usize)
                                            == 0u32.wrapping_sub(1)
                                    {
                                        *adjacency.add(adj_a as usize) =
                                            base_b.wrapping_div(3);
                                        *adjacency.add(adj_b as usize) =
                                            base_a.wrapping_div(3);
                                        break;
                                    }
                                }
                                k += 1;
                            }
                        }

                        shared_index_b = *shared_indices.add(shared_index_b as usize);
                    }

                    loop {
                        j = j.wrapping_add(1);
                        if !(j < (*This).numvertices) {
                            break;
                        }
                        sorted_vertex_b = sorted_vertex_b.add(1);
                        if (*sorted_vertex_b).key - (*sorted_vertex_a).key > epsilon * 3.0 {
                            j = (*This).numvertices;
                            break;
                        }
                        let vertex_b: *mut D3DXVECTOR3 = vertices
                            .add((*sorted_vertex_b).vertex_index.wrapping_mul(vertex_size) as usize)
                            as *mut D3DXVECTOR3;
                        if fabsf((*vertex_a).x - (*vertex_b).x) <= epsilon
                            && fabsf((*vertex_a).y - (*vertex_b).y) <= epsilon
                            && fabsf((*vertex_a).z - (*vertex_b).z) <= epsilon
                        {
                            break;
                        }
                    }
                    if j >= (*This).numvertices {
                        break;
                    }
                    shared_index_b = (*sorted_vertex_b).first_shared_index;
                }

                (*sorted_vertex_a).first_shared_index =
                    *shared_indices.add((*sorted_vertex_a).first_shared_index as usize);
                shared_index_a = (*sorted_vertex_a).first_shared_index;
            }
            i = i.wrapping_add(1);
        }

        hr = D3D_OK;
    }

    if !indices.is_null() {
        ((*(*iface).lpVtbl).UnlockIndexBuffer.unwrap_unchecked())(iface);
    }
    if !vertices.is_null() {
        ((*(*iface).lpVtbl).UnlockVertexBuffer.unwrap_unchecked())(iface);
    }
    free(shared_indices as *mut ::core::ffi::c_void);
    return hr;
}
unsafe extern "system" fn d3dx9_mesh_UpdateSemantics(iface: *mut ID3DXMesh, declaration: *mut D3DVERTEXELEMENT9) -> HRESULT {
    let This: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut hr: HRESULT;
    let mut vertex_declaration_size: UINT;
    let mut i: ::core::ffi::c_int;

    if declaration.is_null() {
        WARN!(b"Invalid declaration. Can't use NULL declaration.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL as HRESULT;
    }

    vertex_declaration_size = D3DXGetDeclVertexSize(
        declaration as *const D3DVERTEXELEMENT9,
        (*declaration.offset(0 as isize)).Stream as DWORD,
    );
    if vertex_declaration_size != (*This).vertex_declaration_size {
        WARN!(b"Invalid declaration. New vertex size does not match the original vertex size.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL as HRESULT;
    }

    i = 0 as ::core::ffi::c_int;
    while i < (MAX_FVF_DECL_SIZE) as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).Stream as ::core::ffi::c_int
            != (0xff) as ::core::ffi::c_int
    {
        if (*declaration.offset(i as isize)).Stream as ::core::ffi::c_int
            != (0) as ::core::ffi::c_int
        {
            WARN!(b"Invalid declaration. New declaration contains non-zero Stream value.\n\0".as_ptr() as *const ::core::ffi::c_char);
            return D3DERR_INVALIDCALL as HRESULT;
        }
        i += 1;
    }
    if i >= (MAX_FVF_DECL_SIZE) as ::core::ffi::c_int {
        WARN!(b"Declaration is too long, ignoring.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3D_OK as HRESULT;
    }

    (*This).num_elem = (i + (1) as ::core::ffi::c_int) as UINT;
    copy_declaration(
        core::ptr::addr_of_mut!((*This).cached_declaration) as *mut D3DVERTEXELEMENT9,
        declaration as *const D3DVERTEXELEMENT9,
        (*This).num_elem,
    );

    if !(*This).vertex_declaration.is_null() {
        IDirect3DVertexDeclaration9_Release((*This).vertex_declaration);
    }

    hr = IDirect3DDevice9_CreateVertexDeclaration(
        (*This).device,
        declaration as *const D3DVERTEXELEMENT9,
        core::ptr::addr_of_mut!((*This).vertex_declaration),
    );
    if hr < (0) as HRESULT {
        WARN!(b"Using invalid declaration. Calls to DrawSubset will fail.\n\0".as_ptr() as *const ::core::ffi::c_char);
        (*This).vertex_declaration = core::ptr::null_mut();
    }

    return D3D_OK as HRESULT;
}

unsafe extern "system" fn d3dx9_mesh_LockAttributeBuffer(iface: *mut ID3DXMesh, flags: DWORD, data: *mut *mut DWORD) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);

    InterlockedIncrement(core::ptr::addr_of_mut!((*mesh).attrib_buffer_lock_count));

    if flags & D3DLOCK_READONLY == 0 {
        let attrib_table: *mut D3DXATTRIBUTERANGE = (*mesh).attrib_table;
        (*mesh).attrib_table_size = 0;
        (*mesh).attrib_table = core::ptr::null_mut();
        free(attrib_table as *mut core::ffi::c_void);
    }

    *data = (*mesh).attrib_buffer;

    D3D_OK
}
unsafe extern "system" fn d3dx9_mesh_UnlockAttributeBuffer(iface: *mut ID3DXMesh) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut lock_count: core::ffi::c_int;

    lock_count = InterlockedDecrement(core::ptr::addr_of_mut!((*mesh).attrib_buffer_lock_count)) as core::ffi::c_int;
    if lock_count < 0 {
        InterlockedIncrement(core::ptr::addr_of_mut!((*mesh).attrib_buffer_lock_count));
        return D3DERR_INVALIDCALL;
    }

    D3D_OK
}

unsafe extern "system" fn d3dx9_mesh_Optimize(
    iface: *mut ID3DXMesh,
    flags: DWORD,
    adjacency_in: *const DWORD,
    adjacency_out: *mut DWORD,
    face_remap: *mut DWORD,
    vertex_remap: *mut *mut ID3DXBuffer,
    opt_mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut hr: HRESULT;
    let mut declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = {
        let mut d: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
        d[0] = D3DDECL_END();
        d
    };
    let mut optimized_mesh: *mut ID3DXMesh;

    if opt_mesh.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = (*(*iface).lpVtbl)
        .GetDeclaration
        .unwrap_unchecked()(
        iface, &raw mut declaration as *mut D3DVERTEXELEMENT9
    );
    if hr < 0 {
        return hr;
    }

    hr = (*(*iface).lpVtbl)
        .CloneMesh
        .unwrap_unchecked()(
        iface,
        (*mesh).options,
        &raw mut declaration as *mut D3DVERTEXELEMENT9,
        (*mesh).device as *mut IDirect3DDevice9,
        &raw mut optimized_mesh,
    );
    if hr < 0 {
        return hr;
    }

    hr = (*(*optimized_mesh).lpVtbl)
        .OptimizeInplace
        .unwrap_unchecked()(
        optimized_mesh,
        flags,
        adjacency_in,
        adjacency_out,
        face_remap,
        vertex_remap,
    );
    if hr >= 0 {
        *opt_mesh = optimized_mesh;
    } else {
        IUnknown_Release(optimized_mesh);
    }
    return hr;
}
unsafe extern "C" fn compact_mesh(
    This: *mut d3dx9_mesh,
    indices: *mut DWORD,
    new_num_vertices: *mut DWORD,
    vertex_remap: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut vertex_remap_ptr: *mut DWORD;
    let mut num_used_vertices: DWORD;
    let mut i: DWORD;

    hr = D3DXCreateBuffer(
        (*This).numvertices.wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
        vertex_remap,
    );
    if hr < 0 {
        return hr;
    }
    vertex_remap_ptr = ID3DXBuffer_GetBufferPointer(*vertex_remap) as *mut DWORD;

    i = 0 as DWORD;
    while i < (*This).numfaces.wrapping_mul(3 as DWORD) {
        *vertex_remap_ptr.add(*indices.add(i as usize) as usize) = 1 as DWORD;
        i = i.wrapping_add(1);
    }

    /* create old->new vertex mapping */
    num_used_vertices = 0 as DWORD;
    i = 0 as DWORD;
    while i < (*This).numvertices {
        if *vertex_remap_ptr.add(i as usize) != 0 {
            *vertex_remap_ptr.add(i as usize) = num_used_vertices;
            num_used_vertices = num_used_vertices.wrapping_add(1);
        } else {
            *vertex_remap_ptr.add(i as usize) =
                (0 as DWORD).wrapping_sub(1 as DWORD);
        }
        i = i.wrapping_add(1);
    }

    /* convert indices */
    i = 0 as DWORD;
    while i < (*This).numfaces.wrapping_mul(3 as DWORD) {
        *indices.add(i as usize) = *vertex_remap_ptr.add(*indices.add(i as usize) as usize);
        i = i.wrapping_add(1);
    }

    /* create new->old vertex mapping */
    num_used_vertices = 0 as DWORD;
    i = 0 as DWORD;
    while i < (*This).numvertices {
        if *vertex_remap_ptr.add(i as usize)
            != (0 as DWORD).wrapping_sub(1 as DWORD)
        {
            *vertex_remap_ptr.add(num_used_vertices as usize) = i;
            num_used_vertices = num_used_vertices.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    i = num_used_vertices;
    while i < (*This).numvertices {
        *vertex_remap_ptr.add(i as usize) =
            (0 as DWORD).wrapping_sub(1 as DWORD);
        i = i.wrapping_add(1);
    }

    *new_num_vertices = num_used_vertices;

    return D3D_OK;
}
unsafe extern "C" fn count_attributes(attrib_buffer: *const DWORD, numfaces: DWORD) -> DWORD {
    let mut last_attribute: DWORD = *attrib_buffer.add(0 as usize);
    let mut attrib_table_size: DWORD = 1;
    let mut i: DWORD;
    i = 1;
    while i < numfaces {
        if *attrib_buffer.add(i as usize) != last_attribute {
            last_attribute = *attrib_buffer.add(i as usize);
            attrib_table_size = attrib_table_size.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    attrib_table_size
}
unsafe extern "C" fn fill_attribute_table(attrib_buffer: *mut DWORD, numfaces: DWORD, indices: *mut core::ffi::c_void, is_32bit_indices: BOOL, attrib_table: *mut D3DXATTRIBUTERANGE) {
    let mut attrib_table_size: DWORD = 0 as DWORD;
    let mut last_attribute: DWORD = *attrib_buffer.offset(0 as isize);
    let mut min_vertex: DWORD = 0;
    let mut max_vertex: DWORD = 0;
    let mut i: DWORD = 0;
    (*attrib_table.offset(0 as isize)).AttribId = last_attribute;
    (*attrib_table.offset(0 as isize)).FaceStart = 0 as DWORD;
    min_vertex = (1 as DWORD).wrapping_neg();
    max_vertex = 0 as DWORD;
    i = 0 as DWORD;
    while i < numfaces {
        let mut j: DWORD = 0;
        if *attrib_buffer.offset(i as isize) != last_attribute {
            last_attribute = *attrib_buffer.offset(i as isize);
            (*attrib_table.offset(attrib_table_size as isize)).FaceCount =
                i.wrapping_sub((*attrib_table.offset(attrib_table_size as isize)).FaceStart);
            (*attrib_table.offset(attrib_table_size as isize)).VertexStart = min_vertex;
            (*attrib_table.offset(attrib_table_size as isize)).VertexCount =
                max_vertex.wrapping_sub(min_vertex).wrapping_add(1 as DWORD);
            attrib_table_size = attrib_table_size.wrapping_add(1);
            (*attrib_table.offset(attrib_table_size as isize)).AttribId =
                *attrib_buffer.offset(i as isize);
            (*attrib_table.offset(attrib_table_size as isize)).FaceStart = i;
            min_vertex = (1 as DWORD).wrapping_neg();
            max_vertex = 0 as DWORD;
        }
        j = 0 as DWORD;
        while j < 3 as DWORD {
            let vertex_index: DWORD = if is_32bit_indices != 0 {
                *(indices as *mut DWORD).offset(i.wrapping_mul(3 as DWORD).wrapping_add(j) as isize)
            } else {
                *(indices as *mut WORD).offset(i.wrapping_mul(3 as DWORD).wrapping_add(j) as isize) as DWORD
            };
            if vertex_index < min_vertex {
                min_vertex = vertex_index;
            }
            if vertex_index > max_vertex {
                max_vertex = vertex_index;
            }
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    (*attrib_table.offset(attrib_table_size as isize)).FaceCount =
        i.wrapping_sub((*attrib_table.offset(attrib_table_size as isize)).FaceStart);
    (*attrib_table.offset(attrib_table_size as isize)).VertexStart = min_vertex;
    (*attrib_table.offset(attrib_table_size as isize)).VertexCount =
        max_vertex.wrapping_sub(min_vertex).wrapping_add(1 as DWORD);
    attrib_table_size = attrib_table_size.wrapping_add(1);
}

unsafe extern "C" fn attrib_entry_compare(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let ptr_a: *const DWORD = *(a as *const *const DWORD);
    let ptr_b: *const DWORD = *(b as *const *const DWORD);
    let mut delta: core::ffi::c_int = (*ptr_a).wrapping_sub(*ptr_b) as core::ffi::c_int;
    if delta != 0 {
        return delta;
    }
    delta = ptr_a.offset_from(ptr_b) as core::ffi::c_int;
    delta
}
unsafe extern "C" fn remap_faces_for_attrsort(This: *mut d3dx9_mesh, indices: *const DWORD, attrib_buffer: *mut DWORD, sorted_attrib_buffer: *mut *mut DWORD, face_remap: *mut *mut DWORD) -> HRESULT {
    let mut sorted_attrib_ptr_buffer: *mut *mut DWORD = core::ptr::null_mut();
    let mut i: DWORD;

    sorted_attrib_ptr_buffer = malloc((*This).numfaces as usize * core::mem::size_of::<*mut DWORD>()) as *mut *mut DWORD;
    if sorted_attrib_ptr_buffer.is_null() {
        return E_OUTOFMEMORY;
    }

    *face_remap = malloc((*This).numfaces as usize * core::mem::size_of::<DWORD>()) as *mut DWORD;
    if (*face_remap).is_null() {
        free(sorted_attrib_ptr_buffer as *mut core::ffi::c_void);
        return E_OUTOFMEMORY;
    }

    i = 0;
    while i < (*This).numfaces {
        *sorted_attrib_ptr_buffer.offset(i as isize) = attrib_buffer.offset(i as isize);
        i = i.wrapping_add(1);
    }

    qsort(
        sorted_attrib_ptr_buffer as *mut core::ffi::c_void,
        (*This).numfaces as usize,
        core::mem::size_of::<*mut DWORD>(),
        Some(attrib_entry_compare as unsafe extern "C" fn(*const core::ffi::c_void, *const core::ffi::c_void) -> core::ffi::c_int),
    );

    i = 0;
    while i < (*This).numfaces {
        let old_face: DWORD = (*sorted_attrib_ptr_buffer.offset(i as isize)).offset_from(attrib_buffer) as DWORD;
        *(*face_remap).offset(old_face as isize) = i;
        i = i.wrapping_add(1);
    }

    *sorted_attrib_buffer = sorted_attrib_ptr_buffer as *mut DWORD;
    i = 0;
    while i < (*This).numfaces {
        *(*sorted_attrib_buffer).offset(*(*face_remap).offset(i as isize) as isize) = *attrib_buffer.offset(i as isize);
        i = i.wrapping_add(1);
    }

    D3D_OK
}
unsafe extern "C" fn adjacency_remap(face_remap: *mut DWORD, index: DWORD) -> DWORD {
    if index == 0xffffffff {
        return index;
    }
    *face_remap.add(index as usize)
}

unsafe extern "system" fn d3dx9_mesh_OptimizeInplace(iface: *mut ID3DXMesh, flags: DWORD, adjacency_in: *const DWORD, adjacency_out: *mut DWORD, face_remap_out: *mut DWORD, vertex_remap_out: *mut *mut ID3DXBuffer) -> HRESULT {
    let This: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut indices: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut attrib_buffer: *mut DWORD = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut vertex_remap: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut face_remap: *mut DWORD = core::ptr::null_mut();
    let mut dword_indices: *mut DWORD = core::ptr::null_mut();
    let mut new_num_vertices: DWORD = 0;
    let mut new_num_alloc_vertices: DWORD = 0;
    let mut vertex_buffer: *mut IDirect3DVertexBuffer9 = core::ptr::null_mut();
    let mut sorted_attrib_buffer: *mut DWORD = core::ptr::null_mut();
    let mut i: DWORD = 0;

    if flags == 0 {
        return D3DERR_INVALIDCALL;
    }
    if adjacency_in.is_null() && (flags & (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER)) != 0 {
        return D3DERR_INVALIDCALL;
    }
    if (flags & (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER)) == (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER) {
        return D3DERR_INVALIDCALL;
    }

    if (flags & (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER)) != 0 {
        if (flags & D3DXMESHOPT_VERTEXCACHE) != 0 {
            FIXME!(b"D3DXMESHOPT_VERTEXCACHE not implemented.\n\0".as_ptr() as *const core::ffi::c_char);
        }
        if (flags & D3DXMESHOPT_STRIPREORDER) != 0 {
            FIXME!(b"D3DXMESHOPT_STRIPREORDER not implemented.\n\0".as_ptr() as *const core::ffi::c_char);
        }
        return E_NOTIMPL;
    }

    dword_indices = malloc(
        ((*This).numfaces.wrapping_mul(3) as usize)
            .wrapping_mul(core::mem::size_of::<DWORD>()),
    ) as *mut DWORD;
    if dword_indices.is_null() {
        return E_OUTOFMEMORY;
    }

    'cleanup: {
        hr = (*(*iface).lpVtbl).LockIndexBuffer.unwrap_unchecked()(iface, 0, &raw mut indices);
        if hr < 0 {
            break 'cleanup;
        }

        if ((*This).options & D3DXMESH_32BIT) != 0 {
            memcpy(
                dword_indices as *mut core::ffi::c_void,
                indices,
                ((*This).numfaces.wrapping_mul(3) as usize)
                    .wrapping_mul(core::mem::size_of::<DWORD>()),
            );
        } else {
            let mut word_indices: *mut WORD = indices as *mut WORD;
            i = 0;
            while i < (*This).numfaces.wrapping_mul(3) {
                *dword_indices.offset(i as isize) = *word_indices as DWORD;
                word_indices = word_indices.offset(1);
                i = i.wrapping_add(1);
            }
        }

        if (flags & (D3DXMESHOPT_COMPACT | D3DXMESHOPT_IGNOREVERTS | D3DXMESHOPT_ATTRSORT)) == D3DXMESHOPT_COMPACT {
            new_num_alloc_vertices = (*This).numvertices;
            hr = compact_mesh(This, dword_indices, &raw mut new_num_vertices, &raw mut vertex_remap);
            if hr < 0 {
                break 'cleanup;
            }
        } else if (flags & D3DXMESHOPT_ATTRSORT) != 0 {
            if (flags & D3DXMESHOPT_IGNOREVERTS) == 0 {
                FIXME!(b"D3DXMESHOPT_ATTRSORT vertex reordering not implemented.\n\0".as_ptr() as *const core::ffi::c_char);
            }

            hr = (*(*iface).lpVtbl).LockAttributeBuffer.unwrap_unchecked()(iface, 0, &raw mut attrib_buffer);
            if hr < 0 {
                break 'cleanup;
            }

            hr = remap_faces_for_attrsort(This, dword_indices, attrib_buffer, &raw mut sorted_attrib_buffer, &raw mut face_remap);
            if hr < 0 {
                break 'cleanup;
            }
        }

        if !vertex_remap.is_null() {
            let mut vertex_desc: D3DVERTEXBUFFER_DESC = core::mem::zeroed();
            let vertex_remap_ptr: *mut DWORD = ID3DXBuffer_GetBufferPointer(vertex_remap) as *mut DWORD;
            let vertex_size: DWORD = (*(*iface).lpVtbl).GetNumBytesPerVertex.unwrap_unchecked()(iface);
            let mut orig_vertices: *mut BYTE = core::ptr::null_mut();
            let mut new_vertices: *mut BYTE = core::ptr::null_mut();

            hr = IDirect3DVertexBuffer9_GetDesc((*This).vertex_buffer, &raw mut vertex_desc);
            if hr < 0 {
                break 'cleanup;
            }

            hr = IDirect3DDevice9_CreateVertexBuffer(
                (*This).device,
                (new_num_alloc_vertices as UINT).wrapping_mul(vertex_size as UINT),
                vertex_desc.Usage,
                (*This).fvf,
                vertex_desc.Pool,
                &raw mut vertex_buffer,
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break 'cleanup;
            }

            hr = IDirect3DVertexBuffer9_Lock(
                (*This).vertex_buffer,
                0,
                0,
                &raw mut orig_vertices as *mut *mut core::ffi::c_void,
                D3DLOCK_READONLY,
            );
            if hr < 0 {
                break 'cleanup;
            }

            hr = IDirect3DVertexBuffer9_Lock(
                vertex_buffer,
                0,
                0,
                &raw mut new_vertices as *mut *mut core::ffi::c_void,
                0,
            );
            if hr < 0 {
                IDirect3DVertexBuffer9_Unlock((*This).vertex_buffer);
                break 'cleanup;
            }

            i = 0;
            while i < new_num_vertices {
                memcpy(
                    new_vertices.offset(i.wrapping_mul(vertex_size) as isize) as *mut core::ffi::c_void,
                    orig_vertices.offset((*vertex_remap_ptr.offset(i as isize)).wrapping_mul(vertex_size) as isize)
                        as *const core::ffi::c_void,
                    vertex_size as usize,
                );
                i = i.wrapping_add(1);
            }

            IDirect3DVertexBuffer9_Unlock((*This).vertex_buffer);
            IDirect3DVertexBuffer9_Unlock(vertex_buffer);
        } else if !vertex_remap_out.is_null() {
            let mut vertex_remap_ptr_0: *mut DWORD = core::ptr::null_mut();

            hr = D3DXCreateBuffer(
                (*This).numvertices.wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
                &raw mut vertex_remap,
            );
            if hr < 0 {
                break 'cleanup;
            }
            vertex_remap_ptr_0 = ID3DXBuffer_GetBufferPointer(vertex_remap) as *mut DWORD;
            i = 0;
            while i < (*This).numvertices {
                *vertex_remap_ptr_0 = i;
                vertex_remap_ptr_0 = vertex_remap_ptr_0.offset(1);
                i = i.wrapping_add(1);
            }
        }

        if (flags & D3DXMESHOPT_ATTRSORT) != 0 {
            let mut attrib_table: *mut D3DXATTRIBUTERANGE = core::ptr::null_mut();
            let mut attrib_table_size: DWORD = 0;

            attrib_table_size = count_attributes(sorted_attrib_buffer, (*This).numfaces);
            attrib_table = malloc(
                (attrib_table_size as usize).wrapping_mul(core::mem::size_of::<D3DXATTRIBUTERANGE>()),
            ) as *mut D3DXATTRIBUTERANGE;
            if attrib_table.is_null() {
                hr = E_OUTOFMEMORY;
                break 'cleanup;
            }

            memcpy(
                attrib_buffer as *mut core::ffi::c_void,
                sorted_attrib_buffer as *const core::ffi::c_void,
                ((*This).numfaces as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
            );

            if ((*This).options & D3DXMESH_32BIT) != 0 {
                i = 0;
                while i < (*This).numfaces {
                    memcpy(
                        (indices as *mut DWORD).offset((*face_remap.offset(i as isize)).wrapping_mul(3) as isize)
                            as *mut core::ffi::c_void,
                        dword_indices.offset(i.wrapping_mul(3) as isize) as *const core::ffi::c_void,
                        (3 as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
                    );
                    i = i.wrapping_add(1);
                }
            } else {
                let word_indices: *mut WORD = indices as *mut WORD;
                i = 0;
                while i < (*This).numfaces {
                    let new_pos: DWORD = (*face_remap.offset(i as isize)).wrapping_mul(3);
                    let old_pos: DWORD = i.wrapping_mul(3);
                    *word_indices.offset(new_pos as isize) = *dword_indices.offset(old_pos as isize) as WORD;
                    *word_indices.offset(new_pos.wrapping_add(1) as isize) =
                        *dword_indices.offset(old_pos.wrapping_add(1) as isize) as WORD;
                    *word_indices.offset(new_pos.wrapping_add(2) as isize) =
                        *dword_indices.offset(old_pos.wrapping_add(2) as isize) as WORD;
                    i = i.wrapping_add(1);
                }
            }

            fill_attribute_table(
                attrib_buffer,
                (*This).numfaces,
                indices,
                ((*This).options & D3DXMESH_32BIT) as BOOL,
                attrib_table,
            );

            free((*This).attrib_table as *mut core::ffi::c_void);
            (*This).attrib_table = attrib_table;
            (*This).attrib_table_size = attrib_table_size;
        } else {
            if ((*This).options & D3DXMESH_32BIT) != 0 {
                memcpy(
                    indices,
                    dword_indices as *const core::ffi::c_void,
                    ((*This).numfaces.wrapping_mul(3) as usize)
                        .wrapping_mul(core::mem::size_of::<DWORD>()),
                );
            } else {
                let mut word_indices: *mut WORD = indices as *mut WORD;
                i = 0;
                while i < (*This).numfaces.wrapping_mul(3) {
                    *word_indices = *dword_indices.offset(i as isize) as WORD;
                    word_indices = word_indices.offset(1);
                    i = i.wrapping_add(1);
                }
            }
        }

        if !adjacency_out.is_null() {
            if !face_remap.is_null() {
                i = 0;
                while i < (*This).numfaces {
                    let old_pos: DWORD = i.wrapping_mul(3);
                    let new_pos: DWORD = (*face_remap.offset(i as isize)).wrapping_mul(3);

                    *adjacency_out.offset(new_pos as isize) =
                        adjacency_remap(face_remap, *adjacency_in.offset(old_pos as isize));
                    *adjacency_out.offset(new_pos.wrapping_add(1) as isize) =
                        adjacency_remap(face_remap, *adjacency_in.offset(old_pos.wrapping_add(1) as isize));
                    *adjacency_out.offset(new_pos.wrapping_add(2) as isize) =
                        adjacency_remap(face_remap, *adjacency_in.offset(old_pos.wrapping_add(2) as isize));
                    i = i.wrapping_add(1);
                }
            } else {
                memcpy(
                    adjacency_out as *mut core::ffi::c_void,
                    adjacency_in as *const core::ffi::c_void,
                    ((*This).numfaces.wrapping_mul(3) as usize)
                        .wrapping_mul(core::mem::size_of::<DWORD>()),
                );
            }
        }
        if !face_remap_out.is_null() {
            if !face_remap.is_null() {
                i = 0;
                while i < (*This).numfaces {
                    *face_remap_out.offset(*face_remap.offset(i as isize) as isize) = i;
                    i = i.wrapping_add(1);
                }
            } else {
                i = 0;
                while i < (*This).numfaces {
                    *face_remap_out.offset(i as isize) = i;
                    i = i.wrapping_add(1);
                }
            }
        }
        if !vertex_remap_out.is_null() {
            *vertex_remap_out = vertex_remap;
        }
        vertex_remap = core::ptr::null_mut();

        if !vertex_buffer.is_null() {
            IDirect3DVertexBuffer9_Release((*This).vertex_buffer);
            (*This).vertex_buffer = vertex_buffer;
            vertex_buffer = core::ptr::null_mut();
            (*This).numvertices = new_num_vertices;
        }

        hr = D3D_OK;
    }

    free(sorted_attrib_buffer as *mut core::ffi::c_void);
    free(face_remap as *mut core::ffi::c_void);
    free(dword_indices as *mut core::ffi::c_void);
    if !vertex_remap.is_null() {
        ID3DXBuffer_Release(vertex_remap);
    }
    if !vertex_buffer.is_null() {
        IDirect3DVertexBuffer9_Release(vertex_buffer);
    }
    if !attrib_buffer.is_null() {
        (*(*iface).lpVtbl).UnlockAttributeBuffer.unwrap_unchecked()(iface);
    }
    if !indices.is_null() {
        (*(*iface).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(iface);
    }
    hr
}

unsafe extern "system" fn d3dx9_mesh_SetAttributeTable(
    iface: *mut ID3DXMesh,
    attrib_table: *const D3DXATTRIBUTERANGE,
    attrib_table_size: DWORD,
) -> HRESULT {
    let mesh: *mut d3dx9_mesh = impl_from_ID3DXMesh(iface);
    let mut new_table: *mut D3DXATTRIBUTERANGE = core::ptr::null_mut();

    if attrib_table_size != 0 {
        let size: usize = (attrib_table_size as usize)
            .wrapping_mul(core::mem::size_of::<D3DXATTRIBUTERANGE>());

        new_table = malloc(size) as *mut D3DXATTRIBUTERANGE;
        if new_table.is_null() {
            return E_OUTOFMEMORY;
        }

        CopyMemory!(
            new_table as *mut core::ffi::c_void,
            attrib_table as *const core::ffi::c_void,
            size,
        );
    } else if !attrib_table.is_null() {
        return D3DERR_INVALIDCALL;
    }

    free((*mesh).attrib_table as *mut core::ffi::c_void);
    (*mesh).attrib_table = new_table;
    (*mesh).attrib_table_size = attrib_table_size;

    D3D_OK
}
unsafe extern "C" fn append_decl_element(declaration: *mut D3DVERTEXELEMENT9, idx: *mut UINT, offset: *mut UINT, type_: D3DDECLTYPE, usage: D3DDECLUSAGE, usage_idx: UINT) {
    (*declaration.add(*idx as usize)).Stream = 0 as WORD;
    (*declaration.add(*idx as usize)).Offset = *offset as WORD;
    (*declaration.add(*idx as usize)).Type = type_ as BYTE;
    (*declaration.add(*idx as usize)).Method = D3DDECLMETHOD_DEFAULT as BYTE;
    (*declaration.add(*idx as usize)).Usage = usage as BYTE;
    (*declaration.add(*idx as usize)).UsageIndex = usage_idx as BYTE;
    *offset = (*offset).wrapping_add(d3dx_decltype_size[type_ as usize]);
    *idx = (*idx).wrapping_add(1);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXDeclaratorFromFVF(fvf: DWORD, declaration: *mut D3DVERTEXELEMENT9) -> HRESULT {
    let end_element: D3DVERTEXELEMENT9 = D3DDECL_END();
    let tex_count: DWORD = (fvf & D3DFVF_TEXCOUNT_MASK) >> D3DFVF_TEXCOUNT_SHIFT;
    let mut offset: UINT = 0;
    let mut idx: UINT = 0;
    let mut i: UINT;

    if fvf & (D3DFVF_RESERVED0 | D3DFVF_RESERVED2) != 0 {
        return D3DERR_INVALIDCALL;
    }

    if fvf & D3DFVF_POSITION_MASK != 0 {
        let has_blend: bool = (fvf & D3DFVF_XYZB5) >= D3DFVF_XYZB1;
        let mut blend_count: DWORD = (1 as DWORD).wrapping_add(
            (fvf & D3DFVF_XYZB5).wrapping_sub(D3DFVF_XYZB1) >> 1,
        );
        let has_blend_idx: bool = (fvf & D3DFVF_LASTBETA_D3DCOLOR) != 0 || (fvf & D3DFVF_LASTBETA_UBYTE4) != 0;

        if has_blend_idx {
            blend_count = blend_count.wrapping_sub(1);
        }

        if (fvf & D3DFVF_POSITION_MASK) == D3DFVF_XYZW
            || (has_blend && blend_count > 4)
        {
            return D3DERR_INVALIDCALL;
        }

        if (fvf & D3DFVF_POSITION_MASK) == D3DFVF_XYZRHW {
            append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT4, D3DDECLUSAGE_POSITIONT, 0);
        } else {
            append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_POSITION, 0);
        }

        if has_blend {
            match blend_count {
                0 => {}
                1 => {
                    append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT1, D3DDECLUSAGE_BLENDWEIGHT, 0);
                }
                2 => {
                    append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT2, D3DDECLUSAGE_BLENDWEIGHT, 0);
                }
                3 => {
                    append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_BLENDWEIGHT, 0);
                }
                4 => {
                    append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT4, D3DDECLUSAGE_BLENDWEIGHT, 0);
                }
                _ => {
                    ERR!(b"Invalid blend count %lu.\n\0".as_ptr() as PCHAR, blend_count);
                }
            }

            if has_blend_idx {
                if fvf & D3DFVF_LASTBETA_UBYTE4 != 0 {
                    append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_UBYTE4, D3DDECLUSAGE_BLENDINDICES, 0);
                } else if fvf & D3DFVF_LASTBETA_D3DCOLOR != 0 {
                    append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_D3DCOLOR, D3DDECLUSAGE_BLENDINDICES, 0);
                }
            }
        }
    }

    if fvf & D3DFVF_NORMAL != 0 {
        append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_NORMAL, 0);
    }
    if fvf & D3DFVF_PSIZE != 0 {
        append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT1, D3DDECLUSAGE_PSIZE, 0);
    }
    if fvf & D3DFVF_DIFFUSE != 0 {
        append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_D3DCOLOR, D3DDECLUSAGE_COLOR, 0);
    }
    if fvf & D3DFVF_SPECULAR != 0 {
        append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_D3DCOLOR, D3DDECLUSAGE_COLOR, 1);
    }

    i = 0;
    while i < tex_count {
        match (fvf >> (16 + 2 * i)) & 0x03 {
            D3DFVF_TEXTUREFORMAT1 => {
                append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT1, D3DDECLUSAGE_TEXCOORD, i);
            }
            D3DFVF_TEXTUREFORMAT2 => {
                append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT2, D3DDECLUSAGE_TEXCOORD, i);
            }
            D3DFVF_TEXTUREFORMAT3 => {
                append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_TEXCOORD, i);
            }
            D3DFVF_TEXTUREFORMAT4 => {
                append_decl_element(declaration, &raw mut idx, &raw mut offset, D3DDECLTYPE_FLOAT4, D3DDECLUSAGE_TEXCOORD, i);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }

    *declaration.offset(idx as isize) = end_element;

    return D3D_OK;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXFVFFromDeclarator(
    declaration: *const D3DVERTEXELEMENT9,
    fvf: *mut DWORD,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut texture: ::core::ffi::c_uint;
    let mut offset: ::core::ffi::c_uint;

    *fvf = 0 as DWORD;
    if (*declaration.offset(0 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT3 as ::core::ffi::c_int
        && (*declaration.offset(0 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_POSITION as ::core::ffi::c_int
    {
        if ((*declaration.offset(1 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT4 as ::core::ffi::c_int
            && (*declaration.offset(1 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_BLENDWEIGHT as ::core::ffi::c_int
            && (*declaration.offset(1 as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            && ((*declaration.offset(2 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT1 as ::core::ffi::c_int
                && (*declaration.offset(2 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_BLENDINDICES as ::core::ffi::c_int
                && (*declaration.offset(2 as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
        {
            return D3DERR_INVALIDCALL as HRESULT;
        } else if ((*declaration.offset(1 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_UBYTE4 as ::core::ffi::c_int
            || (*declaration.offset(1 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_D3DCOLOR as ::core::ffi::c_int)
            && (*declaration.offset(1 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_BLENDINDICES as ::core::ffi::c_int
            && (*declaration.offset(1 as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            if (*declaration.offset(1 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_UBYTE4 as ::core::ffi::c_int {
                *fvf |= (D3DFVF_XYZB1 | D3DFVF_LASTBETA_UBYTE4) as DWORD;
            } else {
                *fvf |= (D3DFVF_XYZB1 | D3DFVF_LASTBETA_D3DCOLOR) as DWORD;
            }
            i = 2 as ::core::ffi::c_uint;
        } else if (*declaration.offset(1 as isize)).Type as ::core::ffi::c_int <= D3DDECLTYPE_FLOAT4 as ::core::ffi::c_int
            && (*declaration.offset(1 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_BLENDWEIGHT as ::core::ffi::c_int
            && (*declaration.offset(1 as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
            if ((*declaration.offset(2 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_UBYTE4 as ::core::ffi::c_int
                || (*declaration.offset(2 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_D3DCOLOR as ::core::ffi::c_int)
                && (*declaration.offset(2 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_BLENDINDICES as ::core::ffi::c_int
                && (*declaration.offset(2 as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            {
                if (*declaration.offset(2 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_UBYTE4 as ::core::ffi::c_int {
                    *fvf |= D3DFVF_LASTBETA_UBYTE4 as DWORD;
                } else {
                    *fvf |= D3DFVF_LASTBETA_D3DCOLOR as DWORD;
                }
                match (*declaration.offset(1 as isize)).Type as ::core::ffi::c_int {
                    D3DDECLTYPE_FLOAT1 => { *fvf |= D3DFVF_XYZB2 as DWORD; }
                    D3DDECLTYPE_FLOAT2 => { *fvf |= D3DFVF_XYZB3 as DWORD; }
                    D3DDECLTYPE_FLOAT3 => { *fvf |= D3DFVF_XYZB4 as DWORD; }
                    D3DDECLTYPE_FLOAT4 => { *fvf |= D3DFVF_XYZB5 as DWORD; }
                    _ => {}
                }
                i = 3 as ::core::ffi::c_uint;
            } else {
                match (*declaration.offset(1 as isize)).Type as ::core::ffi::c_int {
                    D3DDECLTYPE_FLOAT1 => { *fvf |= D3DFVF_XYZB1 as DWORD; }
                    D3DDECLTYPE_FLOAT2 => { *fvf |= D3DFVF_XYZB2 as DWORD; }
                    D3DDECLTYPE_FLOAT3 => { *fvf |= D3DFVF_XYZB3 as DWORD; }
                    D3DDECLTYPE_FLOAT4 => { *fvf |= D3DFVF_XYZB4 as DWORD; }
                    _ => {}
                }
                i = 2 as ::core::ffi::c_uint;
            }
        } else {
            *fvf |= D3DFVF_XYZ as DWORD;
            i = 1 as ::core::ffi::c_uint;
        }
    } else if (*declaration.offset(0 as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT4 as ::core::ffi::c_int
        && (*declaration.offset(0 as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_POSITIONT as ::core::ffi::c_int
        && (*declaration.offset(0 as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        *fvf |= D3DFVF_XYZRHW as DWORD;
        i = 1 as ::core::ffi::c_uint;
    }

    if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT3 as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_NORMAL as ::core::ffi::c_int
    {
        *fvf |= D3DFVF_NORMAL as DWORD;
        i = i.wrapping_add(1);
    }
    if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT1 as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_PSIZE as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        *fvf |= D3DFVF_PSIZE as DWORD;
        i = i.wrapping_add(1);
    }
    if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_D3DCOLOR as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_COLOR as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_int == 0 as ::core::ffi::c_int
    {
        *fvf |= D3DFVF_DIFFUSE as DWORD;
        i = i.wrapping_add(1);
    }
    if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_D3DCOLOR as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_COLOR as ::core::ffi::c_int
        && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_int == 1 as ::core::ffi::c_int
    {
        *fvf |= D3DFVF_SPECULAR as DWORD;
        i = i.wrapping_add(1);
    }

    texture = 0 as ::core::ffi::c_uint;
    while texture < D3DDP_MAXTEXCOORD as ::core::ffi::c_uint {
        if (*declaration.offset(i as isize)).Stream as ::core::ffi::c_int == 0xFF as ::core::ffi::c_int {
            break;
        } else if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT1 as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_TEXCOORD as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_uint == texture
        {
            *fvf |= D3DFVF_TEXCOORDSIZE1((*declaration.offset(i as isize)).UsageIndex as DWORD) as DWORD;
        } else if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT2 as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_TEXCOORD as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_uint == texture
        {
            *fvf |= D3DFVF_TEXCOORDSIZE2((*declaration.offset(i as isize)).UsageIndex as DWORD) as DWORD;
        } else if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT3 as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_TEXCOORD as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_uint == texture
        {
            *fvf |= D3DFVF_TEXCOORDSIZE3((*declaration.offset(i as isize)).UsageIndex as DWORD) as DWORD;
        } else if (*declaration.offset(i as isize)).Type as ::core::ffi::c_int == D3DDECLTYPE_FLOAT4 as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).Usage as ::core::ffi::c_int == D3DDECLUSAGE_TEXCOORD as ::core::ffi::c_int
            && (*declaration.offset(i as isize)).UsageIndex as ::core::ffi::c_uint == texture
        {
            *fvf |= D3DFVF_TEXCOORDSIZE4((*declaration.offset(i as isize)).UsageIndex as DWORD) as DWORD;
        } else {
            return D3DERR_INVALIDCALL as HRESULT;
        }
        i = i.wrapping_add(1);
        texture = texture.wrapping_add(1);
    }

    *fvf |= texture << D3DFVF_TEXCOUNT_SHIFT;

    offset = 0 as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while (*declaration.offset(i as isize)).Stream as ::core::ffi::c_int != 0xFF as ::core::ffi::c_int {
        if (*declaration.offset(i as isize)).Offset as ::core::ffi::c_uint != offset {
            return D3DERR_INVALIDCALL as HRESULT;
        }
        offset = offset.wrapping_add(d3dx_decltype_size[(*declaration.offset(i as isize)).Type as usize]);
        i = i.wrapping_add(1);
    }

    return D3D_OK as HRESULT;
}
unsafe extern "C" fn Get_TexCoord_Size_From_FVF(FVF: DWORD, tex_num: ::core::ffi::c_int) -> UINT {
    (((((FVF as UINT) >> (16 + (2 * tex_num))).wrapping_add(1)) & 0x03).wrapping_add(1))
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetFVFVertexSize(FVF: DWORD) -> UINT {
    let mut size: DWORD = 0 as DWORD;
    let mut i: UINT;
    let mut numTextures: UINT =
        ((FVF as UINT & D3DFVF_TEXCOUNT_MASK as UINT) >> D3DFVF_TEXCOUNT_SHIFT) as UINT;

    if (FVF as DWORD & D3DFVF_NORMAL as DWORD) != 0 {
        size = size.wrapping_add(::core::mem::size_of::<D3DXVECTOR3>() as DWORD);
    }
    if (FVF as DWORD & D3DFVF_DIFFUSE as DWORD) != 0 {
        size = size.wrapping_add(::core::mem::size_of::<DWORD>() as DWORD);
    }
    if (FVF as DWORD & D3DFVF_SPECULAR as DWORD) != 0 {
        size = size.wrapping_add(::core::mem::size_of::<DWORD>() as DWORD);
    }
    if (FVF as DWORD & D3DFVF_PSIZE as DWORD) != 0 {
        size = size.wrapping_add(::core::mem::size_of::<DWORD>() as DWORD);
    }

    match (FVF as DWORD & D3DFVF_POSITION_MASK as DWORD) {
        D3DFVF_XYZ => {
            size = size.wrapping_add(::core::mem::size_of::<D3DXVECTOR3>() as DWORD);
        }
        D3DFVF_XYZRHW => {
            size = size.wrapping_add(
                (4 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        D3DFVF_XYZB1 => {
            size = size.wrapping_add(
                (4 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        D3DFVF_XYZB2 => {
            size = size.wrapping_add(
                (5 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        D3DFVF_XYZB3 => {
            size = size.wrapping_add(
                (6 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        D3DFVF_XYZB4 => {
            size = size.wrapping_add(
                (7 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        D3DFVF_XYZB5 => {
            size = size.wrapping_add(
                (8 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        D3DFVF_XYZW => {
            size = size.wrapping_add(
                (4 as DWORD)
                    .wrapping_mul(::core::mem::size_of::<FLOAT>() as DWORD),
            );
        }
        _ => {}
    }

    i = 0 as UINT;
    while i < numTextures {
        size = size.wrapping_add(
            ((Get_TexCoord_Size_From_FVF(FVF, i as ::core::ffi::c_int) as UINT)
                .wrapping_mul(::core::mem::size_of::<FLOAT>() as UINT))
                as DWORD,
        );
        i = i.wrapping_add(1);
    }

    return size as UINT;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetDeclVertexSize(decl: *const D3DVERTEXELEMENT9, stream_idx: DWORD) -> UINT {
    let mut element: *const D3DVERTEXELEMENT9 = core::ptr::null();
    let mut size: UINT = 0;

    if decl.is_null() {
        return 0;
    }

    element = decl;
    while (*element).Stream as UINT != 0xff {
        let mut type_size: UINT = 0;

        if (*element).Stream as DWORD == stream_idx {
            if (*element).Type as usize >= ARRAY_SIZE!(d3dx_decltype_size) as usize {
            } else {
                type_size = d3dx_decltype_size[(*element).Type as usize] as UINT;
                if ((*element).Offset as UINT) + type_size > size {
                    size = ((*element).Offset as UINT) + type_size;
                }
            }
        }

        element = element.add(1);
    }

    size
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetDeclLength(decl: *const D3DVERTEXELEMENT9) -> UINT {
    let mut element: *const D3DVERTEXELEMENT9;
    element = decl;
    while (*element).Stream != 0xff {
        element = element.add(1);
    }
    element.offset_from(decl) as UINT
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateMesh(
    numfaces: DWORD,
    numvertices: DWORD,
    options: DWORD,
    declaration: *const D3DVERTEXELEMENT9,
    device: *mut IDirect3DDevice9,
    mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut fvf: DWORD = 0;
    let mut vertex_declaration: *mut IDirect3DVertexDeclaration9 = core::ptr::null_mut();
    let mut vertex_declaration_size: UINT = 0;
    let mut num_elem: UINT = 0;
    let mut vertex_buffer: *mut IDirect3DVertexBuffer9 = core::ptr::null_mut();
    let mut index_buffer: *mut IDirect3DIndexBuffer9 = core::ptr::null_mut();
    let mut attrib_buffer: *mut DWORD = core::ptr::null_mut();
    let mut object: *mut d3dx9_mesh = core::ptr::null_mut();
    let mut index_usage: DWORD = 0;
    let mut index_pool: D3DPOOL = D3DPOOL_DEFAULT;
    let mut index_format: D3DFORMAT = D3DFMT_INDEX16;
    let mut vertex_usage: DWORD = 0;
    let mut vertex_pool: D3DPOOL = D3DPOOL_DEFAULT;
    let mut i: i32;

    if numfaces == 0
        || numvertices == 0
        || declaration.is_null()
        || device.is_null()
        || mesh.is_null()
        || (options & (D3DXMESH_VB_SHARE | D3DXMESH_USEHWONLY | 0xfffe0000)) != 0
    {
        return D3DERR_INVALIDCALL;
    }
    i = 0;
    while i < MAX_FVF_DECL_SIZE - 1
        && (*declaration.offset(i as isize)).Stream != 0xff
    {
        if (*declaration.offset(i as isize)).Stream != 0 {
            return D3DERR_INVALIDCALL;
        }
        i += 1;
    }
    num_elem = (i + 1) as UINT;
    if num_elem >= MAX_FVF_DECL_SIZE as UINT {
        WARN!(b"Declaration is too long.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    if (options & D3DXMESH_32BIT) != 0 {
        index_format = D3DFMT_INDEX32;
    }

    if (options & D3DXMESH_DONOTCLIP) != 0 {
        index_usage |= D3DUSAGE_DONOTCLIP;
        vertex_usage |= D3DUSAGE_DONOTCLIP;
    }
    if (options & D3DXMESH_POINTS) != 0 {
        index_usage |= D3DUSAGE_POINTS;
        vertex_usage |= D3DUSAGE_POINTS;
    }
    if (options & D3DXMESH_RTPATCHES) != 0 {
        index_usage |= D3DUSAGE_RTPATCHES;
        vertex_usage |= D3DUSAGE_RTPATCHES;
    }
    if (options & D3DXMESH_NPATCHES) != 0 {
        index_usage |= D3DUSAGE_NPATCHES;
        vertex_usage |= D3DUSAGE_NPATCHES;
    }

    if (options & D3DXMESH_VB_SYSTEMMEM) != 0 {
        vertex_pool = D3DPOOL_SYSTEMMEM;
    } else if (options & D3DXMESH_VB_MANAGED) != 0 {
        vertex_pool = D3DPOOL_MANAGED;
    }

    if (options & D3DXMESH_VB_WRITEONLY) != 0 {
        vertex_usage |= D3DUSAGE_WRITEONLY;
    }
    if (options & D3DXMESH_VB_DYNAMIC) != 0 {
        vertex_usage |= D3DUSAGE_DYNAMIC;
    }
    if (options & D3DXMESH_VB_SOFTWAREPROCESSING) != 0 {
        vertex_usage |= D3DUSAGE_SOFTWAREPROCESSING;
    }

    if (options & D3DXMESH_IB_SYSTEMMEM) != 0 {
        index_pool = D3DPOOL_SYSTEMMEM;
    } else if (options & D3DXMESH_IB_MANAGED) != 0 {
        index_pool = D3DPOOL_MANAGED;
    }

    if (options & D3DXMESH_IB_WRITEONLY) != 0 {
        index_usage |= D3DUSAGE_WRITEONLY;
    }
    if (options & D3DXMESH_IB_DYNAMIC) != 0 {
        index_usage |= D3DUSAGE_DYNAMIC;
    }
    if (options & D3DXMESH_IB_SOFTWAREPROCESSING) != 0 {
        index_usage |= D3DUSAGE_SOFTWAREPROCESSING;
    }

    hr = D3DXFVFFromDeclarator(declaration, &raw mut fvf);
    if hr != D3D_OK {
        fvf = 0;
    }

    hr = IDirect3DDevice9_CreateVertexDeclaration(device, declaration, &raw mut vertex_declaration);
    if hr < 0 {
        WARN!(b"Failed to create vertex declaration, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }
    vertex_declaration_size = D3DXGetDeclVertexSize(
        declaration,
        (*declaration.offset(0 as isize)).Stream as DWORD,
    );

    hr = IDirect3DDevice9_CreateVertexBuffer(
        device,
        (numvertices as UINT).wrapping_mul(vertex_declaration_size),
        vertex_usage,
        fvf,
        vertex_pool,
        &raw mut vertex_buffer,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        WARN!(b"Failed to create vertex buffer, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        IDirect3DVertexDeclaration9_Release(vertex_declaration);
        return hr;
    }

    hr = IDirect3DDevice9_CreateIndexBuffer(
        device,
        (numfaces as UINT)
            .wrapping_mul(3 as UINT)
            .wrapping_mul(
                (if index_format == D3DFMT_INDEX16 {
                    2
                } else {
                    4
                }) as UINT,
            ),
        index_usage,
        index_format,
        index_pool,
        &raw mut index_buffer,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        WARN!(b"Failed to create index buffer, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        IDirect3DVertexBuffer9_Release(vertex_buffer);
        IDirect3DVertexDeclaration9_Release(vertex_declaration);
        return hr;
    }

    attrib_buffer = calloc(numfaces as size_t, core::mem::size_of::<DWORD>() as size_t)
        as *mut DWORD;
    object = calloc(
        1 as size_t,
        core::mem::size_of::<d3dx9_mesh>() as size_t,
    ) as *mut d3dx9_mesh;
    if object.is_null() || attrib_buffer.is_null() {
        free(object as *mut core::ffi::c_void);
        free(attrib_buffer as *mut core::ffi::c_void);
        IDirect3DIndexBuffer9_Release(index_buffer);
        IDirect3DVertexBuffer9_Release(vertex_buffer);
        IDirect3DVertexDeclaration9_Release(vertex_declaration);
        *mesh = core::ptr::null_mut();
        return E_OUTOFMEMORY;
    }
    (*object).ID3DXMesh_iface.lpVtbl = &raw const D3DXMesh_Vtbl as *const ID3DXMeshVtbl;
    (*object).ref_ = 1;

    (*object).numfaces = numfaces;
    (*object).numvertices = numvertices;
    (*object).options = options;
    (*object).fvf = fvf;
    (*object).device = device;
    IDirect3DDevice9_AddRef(device);

    copy_declaration(
        &raw mut (*object).cached_declaration as *mut D3DVERTEXELEMENT9,
        declaration,
        num_elem,
    );
    (*object).vertex_declaration = vertex_declaration;
    (*object).vertex_declaration_size = vertex_declaration_size;
    (*object).num_elem = num_elem;
    (*object).vertex_buffer = vertex_buffer;
    (*object).index_buffer = index_buffer;
    (*object).attrib_buffer = attrib_buffer;

    *mesh = &raw mut (*object).ID3DXMesh_iface as *mut ID3DXMesh;

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateMeshFVF(
    face_count: DWORD,
    vertex_count: DWORD,
    options: DWORD,
    fvf: DWORD,
    device: *mut IDirect3DDevice9,
    mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();

    hr = D3DXDeclaratorFromFVF(fvf, declaration.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    return D3DXCreateMesh(face_count, vertex_count, options, declaration.as_mut_ptr(), device, mesh);
}
unsafe extern "C" fn parse_texture_filename(filedata: *mut ID3DXFileData, filename_out: *mut *mut core::ffi::c_char) -> HRESULT {
    let mut hr: HRESULT;
    let mut data_size: SIZE_T = 0;
    let mut data: *mut BYTE = core::ptr::null_mut();
    let mut filename_in: *mut core::ffi::c_char;

    free(*filename_out as *mut core::ffi::c_void);
    *filename_out = core::ptr::null_mut();

    hr = (*(*filedata).lpVtbl).Lock.unwrap_unchecked()(
        filedata,
        &mut data_size,
        &mut data as *mut *mut BYTE as *mut *const core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    if (data_size as usize) < core::mem::size_of::<*mut core::ffi::c_char>() {
        WARN!(
            b"Truncated data (%Iu bytes).\n\0".as_ptr() as *const core::ffi::c_char,
            data_size,
        );
        (*(*filedata).lpVtbl).Unlock.unwrap_unchecked()(filedata);
        return E_FAIL;
    }
    filename_in = *(data as *mut *mut core::ffi::c_char);

    *filename_out = strdup(filename_in);
    if (*filename_out).is_null() {
        (*(*filedata).lpVtbl).Unlock.unwrap_unchecked()(filedata);
        return E_OUTOFMEMORY;
    }

    (*(*filedata).lpVtbl).Unlock.unwrap_unchecked()(filedata);

    D3D_OK
}
unsafe extern "C" fn parse_material(filedata: *mut ID3DXFileData, material: *mut D3DXMATERIAL) -> HRESULT {
    let mut hr: HRESULT;
    let mut data_size: SIZE_T;
    let mut data: *const BYTE;
    let mut type_: GUID = core::mem::zeroed();
    let mut child: *mut ID3DXFileData = core::ptr::null_mut();
    let mut i: SIZE_T;
    let mut nb_children: SIZE_T = 0;

    (*material).pTextureFilename = core::ptr::null_mut();

    data = core::ptr::null();
    data_size = 0;
    hr = ((*(*filedata).lpVtbl).Lock).unwrap_unchecked()(
        filedata,
        &raw mut data_size,
        &raw mut data as *mut *const core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    if data_size as usize
        != (core::mem::size_of::<f32>() as usize).wrapping_mul(11 as usize)
    {
        WARN!(
            b"Incorrect data size (%Id bytes).\n\0".as_ptr() as PCHAR,
            data_size,
        );
        ((*(*filedata).lpVtbl).Unlock).unwrap_unchecked()(filedata);
        return E_FAIL;
    }

    memcpy(
        &raw mut (*material).MatD3D.Diffuse as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        core::mem::size_of::<D3DCOLORVALUE>() as size_t,
    );
    data = data.offset(core::mem::size_of::<D3DCOLORVALUE>() as usize as isize);
    (*material).MatD3D.Power = *(data as *const FLOAT);
    data = data.offset(core::mem::size_of::<FLOAT>() as usize as isize);
    memcpy(
        &raw mut (*material).MatD3D.Specular as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        (core::mem::size_of::<FLOAT>() as size_t).wrapping_mul(3 as size_t),
    );
    (*material).MatD3D.Specular.a = 1.0;
    data = data.offset(
        (3 as usize).wrapping_mul(core::mem::size_of::<FLOAT>()) as isize,
    );
    memcpy(
        &raw mut (*material).MatD3D.Emissive as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        (core::mem::size_of::<FLOAT>() as size_t).wrapping_mul(3 as size_t),
    );
    (*material).MatD3D.Emissive.a = 1.0;
    (*material).MatD3D.Ambient.r = 0.0;
    (*material).MatD3D.Ambient.g = 0.0;
    (*material).MatD3D.Ambient.b = 0.0;
    (*material).MatD3D.Ambient.a = 1.0;

    ((*(*filedata).lpVtbl).Unlock).unwrap_unchecked()(filedata);

    hr = ((*(*filedata).lpVtbl).GetChildren).unwrap_unchecked()(
        filedata,
        &raw mut nb_children,
    );
    if hr < 0 {
        return hr;
    }

    'err: {
        i = 0 as SIZE_T;
        while i < nb_children {
            hr = ((*(*filedata).lpVtbl).GetChild).unwrap_unchecked()(
                filedata,
                i,
                &raw mut child,
            );
            if hr < 0 {
                return hr;
            }
            hr = ((*(*child).lpVtbl).GetType).unwrap_unchecked()(
                child,
                &raw mut type_,
            );
            if hr < 0 {
                break 'err;
            }

            if IsEqualGUID!(&raw mut type_, &raw const TID_D3DRMTextureFilename) != false {
                hr = parse_texture_filename(child, &raw mut (*material).pTextureFilename);
                if hr < 0 {
                    break 'err;
                }
            }
            IUnknown_Release(child);
            i = i.wrapping_add(1);
        }
        return D3D_OK;
    }

    IUnknown_Release(child);
    return hr;
}
unsafe extern "C" fn destroy_materials(mesh: *mut mesh_data) {
    let mut i: core::ffi::c_uint = 0;
    while i < (*mesh).num_materials {
        free((*(*mesh).materials.add(i as usize)).pTextureFilename as *mut core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    free((*mesh).materials as *mut core::ffi::c_void);
    free((*mesh).material_indices as *mut core::ffi::c_void);
    (*mesh).num_materials = 0;
    (*mesh).materials = core::ptr::null_mut();
    (*mesh).material_indices = core::ptr::null_mut();
}
unsafe extern "C" fn parse_material_list(filedata: *mut ID3DXFileData, mesh: *mut mesh_data, flags: DWORD) -> HRESULT {
    let mut child: *mut ID3DXFileData = core::ptr::null_mut();
    let mut material_count: u32 = 0;
    let mut in_ptr: *const u32 = core::ptr::null();
    let mut nb_children: SIZE_T = 0;
    let mut data_size: SIZE_T = 0;
    let mut data: *const core::ffi::c_void = core::ptr::null();
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;
    let mut type_: GUID = core::mem::zeroed();

    if (flags & PROVIDE_MATERIALS) == 0 {
        return S_OK;
    }

    destroy_materials(mesh);

    hr = (*(*filedata).lpVtbl)
        .Lock
        .unwrap_unchecked()(filedata, &raw mut data_size, &raw mut data);
    if hr < 0 {
        return hr;
    }

    'end: {
        in_ptr = data as *const u32;
        hr = E_FAIL;

        if (data_size as usize) < core::mem::size_of::<u32>() {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }
        material_count = *in_ptr;
        in_ptr = in_ptr.add(1);
        if material_count == 0 {
            hr = D3D_OK;
            break 'end;
        }

        if (data_size as usize) < (2 as usize) * core::mem::size_of::<u32>() {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }
        let face_count_field = *in_ptr;
        in_ptr = in_ptr.add(1);
        if face_count_field != (*mesh).num_poly_faces {
            WARN!(
                b"Number of material face indices (%u) doesn't match number of faces (%u).\n\0".as_ptr() as PCHAR,
                *in_ptr.sub(1 as usize),
                (*mesh).num_poly_faces,
            );
            break 'end;
        }
        if (data_size as usize)
            < (2 as usize) * core::mem::size_of::<u32>()
                + ((*mesh).num_poly_faces as usize) * core::mem::size_of::<u32>()
        {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }
        i = 0;
        while i < (*mesh).num_poly_faces {
            let face_material = *in_ptr;
            in_ptr = in_ptr.add(1);
            if face_material >= material_count {
                WARN!(
                    b"Face %u: reference to undefined material %u (only %u materials).\n\0".as_ptr() as PCHAR,
                    i,
                    *in_ptr.sub(1 as usize),
                    material_count,
                );
                break 'end;
            }
            i += 1;
        }

        (*mesh).materials = malloc(
            (material_count as usize) * core::mem::size_of::<D3DXMATERIAL>(),
        ) as *mut D3DXMATERIAL;
        (*mesh).material_indices = malloc(
            ((*mesh).num_poly_faces as usize) * core::mem::size_of::<DWORD>(),
        ) as *mut DWORD;
        if (*mesh).materials.is_null() || (*mesh).material_indices.is_null() {
            hr = E_OUTOFMEMORY;
            break 'end;
        }
        memcpy(
            (*mesh).material_indices as *mut core::ffi::c_void,
            (data as *const u32).add(2 as usize) as *const core::ffi::c_void,
            ((*mesh).num_poly_faces as usize) * core::mem::size_of::<u32>(),
        );

        hr = (*(*filedata).lpVtbl)
            .GetChildren
            .unwrap_unchecked()(filedata, &raw mut nb_children);
        if hr < 0 {
            break 'end;
        }

        i = 0;
        while (i as SIZE_T) < nb_children {
            hr = (*(*filedata).lpVtbl)
                .GetChild
                .unwrap_unchecked()(filedata, i as SIZE_T, &raw mut child);
            if hr < 0 {
                break 'end;
            }
            hr = (*(*child).lpVtbl)
                .GetType
                .unwrap_unchecked()(child, &raw mut type_);
            if hr < 0 {
                break 'end;
            }

            if IsEqualGUID!(&type_, &TID_D3DRMMaterial) != false {
                if (*mesh).num_materials >= material_count {
                    WARN!(
                        b"%u materials defined, only %u declared.\n\0".as_ptr() as PCHAR,
                        (*mesh).num_materials,
                        material_count,
                    );
                    hr = E_FAIL;
                    break 'end;
                }
                let idx = (*mesh).num_materials;
                (*mesh).num_materials += 1;
                hr = parse_material(child, (*mesh).materials.add(idx as usize));
                if hr < 0 {
                    break 'end;
                }
            }

            IUnknown_Release(child);
            child = core::ptr::null_mut();
            i += 1;
        }
        if material_count != (*mesh).num_materials {
            WARN!(
                b"Only %u of %u materials defined.\n\0".as_ptr() as PCHAR,
                material_count,
                (*mesh).num_materials,
            );
            hr = E_FAIL;
        }
    }

    if !child.is_null() {
        IUnknown_Release(child);
    }
    (*(*filedata).lpVtbl)
        .Unlock
        .unwrap_unchecked()(filedata);
    hr
}
unsafe extern "C" fn parse_texture_coords(filedata: *mut ID3DXFileData, mesh: *mut mesh_data, flags: DWORD) -> HRESULT {
    let mut data: *const uint32_t = core::ptr::null();
    let mut data_size: SIZE_T = 0;
    let mut hr: HRESULT = 0;

    free((*mesh).tex_coords as *mut core::ffi::c_void);
    (*mesh).tex_coords = core::ptr::null_mut();

    hr = ((*(*filedata).lpVtbl).Lock.unwrap_unchecked())(
        filedata,
        &mut data_size,
        &mut data as *mut *const uint32_t as *mut *const core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    'end: {
        hr = E_FAIL;

        if (data_size as usize) < core::mem::size_of::<uint32_t>() {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }
        if *data != (*mesh).num_vertices {
            WARN!(
                b"Number of texture coordinates (%u) doesn't match number of vertices (%u).\n\0".as_ptr() as PCHAR,
                *data,
                (*mesh).num_vertices,
            );
            break 'end;
        }
        data = data.offset(1);
        if (data_size as usize)
            < (core::mem::size_of::<uint32_t>()).wrapping_add(
                ((*mesh).num_vertices as usize).wrapping_mul(core::mem::size_of::<D3DXVECTOR2>()),
            )
        {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }

        (*mesh).tex_coords = malloc(
            ((*mesh).num_vertices as usize).wrapping_mul(core::mem::size_of::<D3DXVECTOR2>()),
        ) as *mut D3DXVECTOR2;
        if (*mesh).tex_coords.is_null() {
            hr = E_OUTOFMEMORY;
            break 'end;
        }
        memcpy(
            (*mesh).tex_coords as *mut core::ffi::c_void,
            data as *const core::ffi::c_void,
            ((*mesh).num_vertices as usize).wrapping_mul(core::mem::size_of::<D3DXVECTOR2>()),
        );

        (*mesh).fvf |= D3DFVF_TEX1;

        hr = D3D_OK;
    }

    ((*(*filedata).lpVtbl).Unlock.unwrap_unchecked())(filedata);
    let _ = flags;
    hr
}
unsafe extern "C" fn parse_vertex_colors(filedata: *mut ID3DXFileData, mesh: *mut mesh_data, flags: DWORD) -> HRESULT {
    let mut color_count: core::ffi::c_uint = 0;
    let mut i: core::ffi::c_uint = 0;
    let mut data: *const uint32_t = core::ptr::null();
    let mut data_size: SIZE_T = 0;
    let mut hr: HRESULT;

    free((*mesh).vertex_colors as *mut core::ffi::c_void);
    (*mesh).vertex_colors = core::ptr::null_mut();

    hr = ((*(*filedata).lpVtbl).Lock.unwrap_unchecked())(
        filedata,
        &raw mut data_size,
        &raw mut data as *mut *const core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    hr = E_FAIL;

    'end: {
        if data_size < core::mem::size_of::<uint32_t>() as SIZE_T {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }
        color_count = *data;
        data = data.add(1);
        if (data_size as usize)
            < core::mem::size_of::<uint32_t>().wrapping_add(
                (color_count as usize).wrapping_mul(
                    core::mem::size_of::<uint32_t>()
                        .wrapping_add(core::mem::size_of::<D3DCOLORVALUE>()),
                ),
            )
        {
            WARN!(b"Truncated data (%Id bytes).\n\0".as_ptr() as PCHAR, data_size);
            break 'end;
        }

        (*mesh).vertex_colors = malloc(
            ((*mesh).num_vertices as usize).wrapping_mul(core::mem::size_of::<DWORD>()),
        ) as *mut DWORD;
        if (*mesh).vertex_colors.is_null() {
            hr = E_OUTOFMEMORY;
            break 'end;
        }

        i = 0;
        while i < (*mesh).num_vertices {
            *(*mesh).vertex_colors.add(i as usize) = D3DCOLOR_ARGB(
                0,
                0xff,
                0xff,
                0xff,
            );
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < color_count {
            let mut color: D3DCOLORVALUE = D3DCOLORVALUE {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            };
            let index: core::ffi::c_uint = *data;

            data = data.add(1);
            if index >= (*mesh).num_vertices {
                WARN!(
                    b"Vertex color %u references undefined vertex %u (only %u vertices).\n\0"
                        .as_ptr() as PCHAR,
                    i,
                    index,
                    (*mesh).num_vertices,
                );
                break 'end;
            }
            memcpy(
                &raw mut color as *mut core::ffi::c_void,
                data as *const core::ffi::c_void,
                core::mem::size_of::<D3DCOLORVALUE>() as usize,
            );
            data = data.add(core::mem::size_of::<D3DCOLORVALUE>() / core::mem::size_of::<uint32_t>());
            color.r = min(1.0f32, max(0.0f32, color.r));
            color.g = min(1.0f32, max(0.0f32, color.g));
            color.b = min(1.0f32, max(0.0f32, color.b));
            color.a = min(1.0f32, max(0.0f32, color.a));
            *(*mesh).vertex_colors.add(index as usize) = D3DCOLOR_ARGB(
                (color.a * 255.0f32 + 0.5f32) as BYTE,
                (color.r * 255.0f32 + 0.5f32) as BYTE,
                (color.g * 255.0f32 + 0.5f32) as BYTE,
                (color.b * 255.0f32 + 0.5f32) as BYTE,
            );
            i = i.wrapping_add(1);
        }

        (*mesh).fvf |= D3DFVF_DIFFUSE;

        hr = D3D_OK;
    }

    (*(*filedata).lpVtbl).Unlock.unwrap_unchecked()(filedata);
    hr
}
unsafe extern "C" fn parse_normals(filedata: *mut ID3DXFileData, mesh: *mut mesh_data, flags: DWORD) -> HRESULT {
    let num_face_indices: ::core::ffi::c_uint = (*mesh)
        .num_poly_faces
        .wrapping_mul(2 as ::core::ffi::c_uint)
        .wrapping_add((*mesh).num_tri_faces);
    let mut index_out_ptr: *mut DWORD = ::core::ptr::null_mut::<DWORD>();
    let mut data_size: SIZE_T = 0;
    let mut data: *const BYTE = ::core::ptr::null::<BYTE>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    free((*mesh).normals as *mut ::core::ffi::c_void);
    (*mesh).num_normals = 0 as ::core::ffi::c_uint;
    (*mesh).normals = ::core::ptr::null_mut::<D3DXVECTOR3>();
    (*mesh).normal_indices = ::core::ptr::null_mut::<DWORD>();
    (*mesh).fvf |= D3DFVF_NORMAL as DWORD;

    hr = (*(*filedata).lpVtbl)
        .Lock
        .unwrap_unchecked()(
        filedata,
        &raw mut data_size,
        &raw mut data as *mut *const ::core::ffi::c_void,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    'end: {
        hr = E_FAIL as HRESULT;

        if (data_size as usize)
            < (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul(2 as usize)
        {
            WARN!(
                b"Truncated data (%Id bytes).\n\0".as_ptr() as *const ::core::ffi::c_char,
                data_size,
            );
            break 'end;
        }
        (*mesh).num_normals = *(data as *mut uint32_t) as ::core::ffi::c_uint;
        data = data.offset(::core::mem::size_of::<uint32_t>() as usize as isize);
        if (data_size as usize)
            < (::core::mem::size_of::<uint32_t>() as usize)
                .wrapping_mul(2 as usize)
                .wrapping_add(
                    ((*mesh).num_normals as usize)
                        .wrapping_mul(::core::mem::size_of::<D3DXVECTOR3>() as usize),
                )
                .wrapping_add(
                    ((*mesh).num_poly_faces as usize)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize),
                )
                .wrapping_add(
                    (num_face_indices as usize)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>() as usize),
                )
        {
            WARN!(
                b"Truncated data (%Id bytes).\n\0".as_ptr() as *const ::core::ffi::c_char,
                data_size,
            );
            break 'end;
        }

        (*mesh).normals = malloc(
            ((*mesh).num_normals as usize).wrapping_mul(core::mem::size_of::<D3DXVECTOR3>() as usize),
        ) as *mut D3DXVECTOR3;
        (*mesh).normal_indices = malloc(
            (num_face_indices as usize)
                .wrapping_mul(::core::mem::size_of::<DWORD>() as usize),
        ) as *mut DWORD;
        if (*mesh).normals.is_null() || (*mesh).normal_indices.is_null() {
            hr = E_OUTOFMEMORY as HRESULT;
            break 'end;
        }

        memcpy(
            (*mesh).normals as *mut ::core::ffi::c_void,
            data as *const ::core::ffi::c_void,
            ((*mesh).num_normals as usize).wrapping_mul(core::mem::size_of::<D3DXVECTOR3>() as usize),
        );
        data = data.offset(
            ((*mesh).num_normals as usize).wrapping_mul(core::mem::size_of::<D3DXVECTOR3>() as usize)
                as isize,
        );
        i = 0 as ::core::ffi::c_uint;
        while i < (*mesh).num_normals {
            D3DXVec3Normalize(
                (*mesh).normals.offset(i as isize) as *mut D3DXVECTOR3,
                (*mesh).normals.offset(i as isize) as *mut D3DXVECTOR3,
            );
            i = i.wrapping_add(1);
        }

        if *(data as *mut uint32_t) != (*mesh).num_poly_faces as uint32_t {
            WARN!(
                b"Number of face normals (%u) doesn't match number of faces (%u).\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                *(data as *mut uint32_t),
                (*mesh).num_poly_faces,
            );
            break 'end;
        }
        data = data.offset(::core::mem::size_of::<uint32_t>() as usize as isize);
        index_out_ptr = (*mesh).normal_indices;
        i = 0 as ::core::ffi::c_uint;
        while i < (*mesh).num_poly_faces {
            let count: ::core::ffi::c_uint = *(data as *mut uint32_t);
            let mut j: ::core::ffi::c_uint = 0;

            if count
                != (*(*mesh).num_tri_per_face.offset(i as isize))
                    .wrapping_add(2 as ::core::ffi::c_uint)
            {
                WARN!(
                    b"Face %u: number of normals (%u) doesn't match number of vertices (%u).\n\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    i,
                    count,
                    (*(*mesh).num_tri_per_face.offset(i as isize))
                        .wrapping_add(2 as ::core::ffi::c_uint),
                );
                break 'end;
            }
            data = data.offset(::core::mem::size_of::<uint32_t>() as usize as isize);

            j = 0 as ::core::ffi::c_uint;
            while j < count {
                let normal_index: uint32_t = *(data as *mut uint32_t);

                if normal_index >= (*mesh).num_normals as uint32_t {
                    WARN!(
                        b"Face %u, normal index %u: reference to undefined normal %u (only %u normals).\n\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        i,
                        j,
                        normal_index,
                        (*mesh).num_normals,
                    );
                    break 'end;
                }
                *index_out_ptr = normal_index as DWORD;
                index_out_ptr = index_out_ptr.offset(1);
                data = data.offset(::core::mem::size_of::<uint32_t>() as usize as isize);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        hr = D3D_OK as HRESULT;
    }

    (*(*filedata).lpVtbl)
        .Unlock
        .unwrap_unchecked()(filedata);
    return hr;
}
unsafe extern "C" fn parse_skin_mesh_header(filedata: *mut ID3DXFileData, mesh_data: *mut mesh_data, flags: DWORD) -> HRESULT {
    let mut data: *const BYTE = core::ptr::null();
    let mut data_size: SIZE_T = 0;
    let mut hr: HRESULT;

    if (flags & PROVIDE_SKININFO) == 0 {
        return S_OK;
    }

    if !(*mesh_data).skin_info.is_null() {
        WARN!("Skin mesh header already encountered\n");
        return E_FAIL;
    }

    hr = (((*(*filedata).lpVtbl).Lock).unwrap_unchecked())(
        filedata,
        core::ptr::addr_of_mut!(data_size),
        &mut data as *mut *const BYTE as *mut *const core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    if data_size < ((core::mem::size_of::<WORD>() * 3 as usize)) as _ {
        WARN!("Truncated data (%Id bytes).\n", data_size);
        (((*(*filedata).lpVtbl).Unlock).unwrap_unchecked())(filedata);
        return E_FAIL;
    }

    data = data.add(2 as usize * core::mem::size_of::<WORD>());
    (*mesh_data).bone_count = *(data as *const WORD) as core::ffi::c_uint;
    hr = D3DXCreateSkinInfoFVF(
        (*mesh_data).num_vertices as DWORD,
        (*mesh_data).fvf,
        (*mesh_data).bone_count as DWORD,
        core::ptr::addr_of_mut!((*mesh_data).skin_info),
    );

    hr
}
unsafe extern "C" fn parse_skin_weights_info(
    filedata: *mut ID3DXFileData,
    mesh_data: *mut mesh_data,
    flags: DWORD,
) -> HRESULT {
    let index: ::core::ffi::c_uint = (*mesh_data).skin_weights_info_count;
    let mut influence_count: uint32_t = 0;
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null();
    let mut data: *const BYTE = ::core::ptr::null();
    let mut data_size: SIZE_T = 0;
    let mut hr: HRESULT;

    if (flags & PROVIDE_SKININFO) == 0 {
        return S_OK;
    }

    if (*mesh_data).skin_info.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl,
                __dbch,
                b"dll/directx/wine/d3dx9_36/mesh.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_skin_weights_info\0" as *const u8 as *const ::core::ffi::c_char,
                2992 as ::core::ffi::c_int,
                b"Skin weights found but skin mesh header not encountered yet.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
        return E_FAIL;
    }

    hr = (*(*filedata).lpVtbl)
        .Lock
        .unwrap_unchecked()(
        filedata,
        &raw mut data_size,
        &raw mut data as *mut *const ::core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    if (data_size as usize)
        < (::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
            .wrapping_add(::core::mem::size_of::<uint32_t>() as usize)
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/directx/wine/d3dx9_36/mesh.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_skin_weights_info\0" as *const u8 as *const ::core::ffi::c_char,
                3001 as ::core::ffi::c_int,
                b"Truncated data (%Id bytes).\n\0" as *const u8 as *const ::core::ffi::c_char,
                data_size,
            );
        }
        (*(*filedata).lpVtbl)
            .Unlock
            .unwrap_unchecked()(filedata);
        return E_FAIL;
    }

    name = *(data as *const *const ::core::ffi::c_char);
    data = data.add(::core::mem::size_of::<*const ::core::ffi::c_char>());

    influence_count = *(data as *const uint32_t);
    data = data.add(::core::mem::size_of::<uint32_t>());

    if (data_size as usize)
        < (::core::mem::size_of::<*const ::core::ffi::c_char>() as usize)
            .wrapping_add(::core::mem::size_of::<uint32_t>() as usize)
            .wrapping_add(
                (influence_count as usize).wrapping_mul(
                    (::core::mem::size_of::<uint32_t>() as usize)
                        .wrapping_add(::core::mem::size_of::<::core::ffi::c_float>() as usize),
                ),
            )
            .wrapping_add(
                (16 as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>() as usize),
            )
    {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_2: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_2: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_2,
                __dbch_2,
                b"dll/directx/wine/d3dx9_36/mesh.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"parse_skin_weights_info\0" as *const u8 as *const ::core::ffi::c_char,
                3017 as ::core::ffi::c_int,
                b"Truncated data (%Id bytes).\n\0" as *const u8 as *const ::core::ffi::c_char,
                data_size,
            );
        }
        (*(*filedata).lpVtbl)
            .Unlock
            .unwrap_unchecked()(filedata);
        return E_FAIL;
    }

    hr = (*(*(*mesh_data).skin_info).lpVtbl)
        .SetBoneName
        .unwrap_unchecked()(
        (*mesh_data).skin_info as *mut ID3DXSkinInfo,
        index as DWORD,
        name,
    );
    if hr >= 0 {
        hr = (*(*(*mesh_data).skin_info).lpVtbl)
            .SetBoneInfluence
            .unwrap_unchecked()(
            (*mesh_data).skin_info as *mut ID3DXSkinInfo,
            index as DWORD,
            influence_count as DWORD,
            data as *const DWORD,
            data.add((influence_count as usize).wrapping_mul(::core::mem::size_of::<uint32_t>()))
                as *const FLOAT,
        );
    }
    if hr >= 0 {
        hr = (*(*(*mesh_data).skin_info).lpVtbl)
            .SetBoneOffsetMatrix
            .unwrap_unchecked()(
            (*mesh_data).skin_info as *mut ID3DXSkinInfo,
            index as DWORD,
            data.add(
                (influence_count as usize).wrapping_mul(
                    (::core::mem::size_of::<uint32_t>() as usize)
                        .wrapping_add(::core::mem::size_of::<::core::ffi::c_float>() as usize),
                ),
            ) as *const D3DMATRIX,
        );
    }

    if hr >= 0 {
        (*mesh_data).skin_weights_info_count = (*mesh_data).skin_weights_info_count.wrapping_add(1);
    }
    return hr;
}
unsafe extern "C" fn mesh_get_parse_func(type_0: *const GUID) -> mesh_parse_func {
    let funcs: [(*const GUID, mesh_parse_func); 6] = [
        (&raw const TID_D3DRMMeshNormals, Some(parse_normals)),
        (&raw const TID_D3DRMMeshVertexColors, Some(parse_vertex_colors)),
        (&raw const TID_D3DRMMeshTextureCoords, Some(parse_texture_coords)),
        (&raw const TID_D3DRMMeshMaterialList, Some(parse_material_list)),
        (&raw const DXFILEOBJ_XSkinMeshHeader, Some(parse_skin_mesh_header)),
        (&raw const DXFILEOBJ_SkinWeights, Some(parse_skin_weights_info)),
    ];
    let mut i: ::core::ffi::c_uint = 0;
    while (i as usize) < ARRAY_SIZE!(funcs) as usize {
        if memcmp(
            type_0 as *const ::core::ffi::c_void,
            funcs[i as usize].0 as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GUID>() as size_t,
        ) == 0
        {
            return funcs[i as usize].1;
        }
        i = i.wrapping_add(1);
    }
    return None;
}
unsafe extern "C" fn parse_mesh(
    filedata: *mut ID3DXFileData,
    mesh_data: *mut mesh_data,
    provide_flags: DWORD,
) -> HRESULT {
    let mut child: *mut ID3DXFileData = core::ptr::null_mut();
    let mut parse_func: mesh_parse_func = None;
    let mut data: *const BYTE = core::ptr::null();
    let mut in_ptr: *const BYTE = core::ptr::null();
    let mut index_out_ptr: *mut DWORD = core::ptr::null_mut();
    let mut child_count: SIZE_T = 0;
    let mut data_size: SIZE_T = 0;
    let mut i: u32 = 0;
    let mut hr: HRESULT = 0;
    let mut type_: GUID = core::mem::zeroed();

    (*mesh_data).skin_weights_info_count = 0 as u32;

    hr = (*(*filedata).lpVtbl).Lock.unwrap_unchecked()(
        filedata,
        &raw mut data_size,
        &raw mut data as *mut *const core::ffi::c_void,
    );
    if hr < 0 {
        return hr;
    }

    in_ptr = data;
    hr = E_FAIL;

    'end: {
        if data_size < (core::mem::size_of::<uint32_t>() * (2 as usize)) as _ {
            WARN!(
                b"Truncated data (%Id bytes).\n\0".as_ptr() as *const core::ffi::c_char,
                data_size,
            );
            break 'end;
        }
        (*mesh_data).num_vertices = core::ptr::read_unaligned(in_ptr as *const uint32_t);
        if data_size
            < (core::mem::size_of::<uint32_t>() * (2 as usize)
                + ((*mesh_data).num_vertices as usize) * (core::mem::size_of::<D3DXVECTOR3>() as usize)) as _
        {
            WARN!(
                b"Truncated data (%Id bytes).\n\0".as_ptr() as *const core::ffi::c_char,
                data_size,
            );
            break 'end;
        }
        in_ptr = in_ptr.add(
            core::mem::size_of::<uint32_t>()
                + ((*mesh_data).num_vertices as usize) * (core::mem::size_of::<D3DXVECTOR3>() as usize),
        );

        (*mesh_data).num_poly_faces = core::ptr::read_unaligned(in_ptr as *const uint32_t);
        in_ptr = in_ptr.add(core::mem::size_of::<uint32_t>());

        (*mesh_data).num_tri_faces = 0 as u32;
        i = 0 as u32;
        while i < (*mesh_data).num_poly_faces {
            let mut poly_vertices_count: u32;
            let mut j: u32;

            if data_size - (((in_ptr.offset_from(data) as usize)) as SIZE_T) < (core::mem::size_of::<uint32_t>()) as _ {
                WARN!(
                    b"Truncated data (%Id bytes).\n\0".as_ptr() as *const core::ffi::c_char,
                    data_size,
                );
                break 'end;
            }
            poly_vertices_count = core::ptr::read_unaligned(in_ptr as *const uint32_t);
            in_ptr = in_ptr.add(core::mem::size_of::<uint32_t>());
            if data_size - (((in_ptr.offset_from(data) as usize)) as SIZE_T)
                < ((poly_vertices_count as usize) * core::mem::size_of::<uint32_t>()) as _
            {
                WARN!(
                    b"Truncated data (%Id bytes).\n\0".as_ptr() as *const core::ffi::c_char,
                    data_size,
                );
                break 'end;
            }
            if poly_vertices_count < (3 as u32) {
                WARN!(
                    b"Face %u has only %u vertices.\n\0".as_ptr() as *const core::ffi::c_char,
                    i,
                    poly_vertices_count,
                );
                break 'end;
            }
            j = 0 as u32;
            while j < poly_vertices_count {
                if core::ptr::read_unaligned(in_ptr as *const uint32_t)
                    >= (*mesh_data).num_vertices
                {
                    WARN!(
                        b"Face %u, index %u: undefined vertex %u (only %u vertices).\n\0"
                            .as_ptr() as *const core::ffi::c_char,
                        i,
                        j,
                        core::ptr::read_unaligned(in_ptr as *const uint32_t),
                        (*mesh_data).num_vertices,
                    );
                    break 'end;
                }
                in_ptr = in_ptr.add(core::mem::size_of::<uint32_t>());
                j = j.wrapping_add(1);
            }
            (*mesh_data).num_tri_faces = (*mesh_data)
                .num_tri_faces
                .wrapping_add(poly_vertices_count.wrapping_sub(2 as u32));
            i = i.wrapping_add(1);
        }

        (*mesh_data).fvf = D3DFVF_XYZ as DWORD;

        (*mesh_data).vertices = malloc(
            ((*mesh_data).num_vertices as usize) * core::mem::size_of::<D3DXVECTOR3>(),
        ) as *mut D3DXVECTOR3;
        (*mesh_data).num_tri_per_face = malloc(
            ((*mesh_data).num_poly_faces as usize) * core::mem::size_of::<u32>(),
        ) as *mut u32;
        (*mesh_data).indices = malloc(
            (((*mesh_data).num_tri_faces as usize)
                + ((*mesh_data).num_poly_faces as usize) * (2 as usize))
                * core::mem::size_of::<DWORD>(),
        ) as *mut DWORD;
        if (*mesh_data).vertices.is_null()
            || (*mesh_data).num_tri_per_face.is_null()
            || (*mesh_data).indices.is_null()
        {
            hr = E_OUTOFMEMORY;
            break 'end;
        }

        in_ptr = data.add(core::mem::size_of::<uint32_t>());
        memcpy(
            (*mesh_data).vertices as *mut core::ffi::c_void,
            in_ptr as *const core::ffi::c_void,
            ((*mesh_data).num_vertices as usize) * (core::mem::size_of::<D3DXVECTOR3>() as usize),
        );
        in_ptr = in_ptr.add(
            ((*mesh_data).num_vertices as usize) * core::mem::size_of::<D3DXVECTOR3>()
                + core::mem::size_of::<uint32_t>(),
        );

        index_out_ptr = (*mesh_data).indices;
        i = 0 as u32;
        while i < (*mesh_data).num_poly_faces {
            let mut count: u32;

            count = core::ptr::read_unaligned(in_ptr as *const uint32_t);
            in_ptr = in_ptr.add(core::mem::size_of::<uint32_t>());
            *(*mesh_data).num_tri_per_face.add(i as usize) =
                count.wrapping_sub(2 as u32);

            while count != 0 {
                count -= 1;
                *index_out_ptr = core::ptr::read_unaligned(in_ptr as *const uint32_t);
                index_out_ptr = index_out_ptr.add(1);
                in_ptr = in_ptr.add(core::mem::size_of::<uint32_t>());
            }
            i = i.wrapping_add(1);
        }

        hr = (*(*filedata).lpVtbl).GetChildren.unwrap_unchecked()(
            filedata,
            &raw mut child_count,
        );
        if hr < 0 {
            break 'end;
        }

        i = 0 as u32;
        while (i as SIZE_T) < child_count {
            hr = (*(*filedata).lpVtbl).GetChild.unwrap_unchecked()(
                filedata,
                i as SIZE_T,
                &raw mut child,
            );
            if hr < 0 {
                break 'end;
            }
            hr = (*(*child).lpVtbl).GetType.unwrap_unchecked()(
                child,
                &raw mut type_,
            );
            if hr < 0 {
                break 'end;
            }

            parse_func = mesh_get_parse_func(&raw mut type_);
            if parse_func.is_some() {
                hr = parse_func.unwrap_unchecked()(child, mesh_data, provide_flags);
            }
            if hr < 0 {
                break 'end;
            }

            IUnknown_Release(child);
            child = core::ptr::null_mut();
            i = i.wrapping_add(1);
        }

        if !(*mesh_data).skin_info.is_null()
            && (*mesh_data).skin_weights_info_count != (*mesh_data).bone_count
        {
            WARN!(
                b"Mismatch between skin weights info count %u and bones count %u from skin mesh header.\n\0"
                    .as_ptr() as *const core::ffi::c_char,
                (*mesh_data).skin_weights_info_count,
                (*mesh_data).bone_count,
            );
            hr = E_FAIL;
            break 'end;
        }

        if (provide_flags & (PROVIDE_SKININFO as DWORD)) != 0
            && (*mesh_data).skin_info.is_null()
        {
            hr = D3DXCreateSkinInfoFVF(
                (*mesh_data).num_vertices as DWORD,
                (*mesh_data).fvf,
                (*mesh_data).bone_count as DWORD,
                &raw mut (*mesh_data).skin_info,
            );
            if hr < 0 {
                break 'end;
            }
        }

        hr = D3D_OK;
    }

    if !child.is_null() {
        IUnknown_Release(child);
    }
    (*(*filedata).lpVtbl).Unlock.unwrap_unchecked()(filedata);
    return hr;
}
unsafe extern "C" fn generate_effects(
    materials: *mut ID3DXBuffer,
    num_materials: DWORD,
    effects: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut effect_ptr: *mut D3DXEFFECTINSTANCE;
    let mut out_ptr: *mut BYTE;
    let mut material_ptr: *const D3DXMATERIAL =
        ID3DXBuffer_GetBufferPointer(materials) as *const D3DXMATERIAL;

    struct MaterialEffect {
        param_name: *const core::ffi::c_char,
        name_size: DWORD,
        num_bytes: DWORD,
        value_offset: DWORD,
    }

    let material_effects: [MaterialEffect; 5] = [
        MaterialEffect {
            param_name: b"Diffuse\0".as_ptr() as *const core::ffi::c_char,
            name_size: 8,
            num_bytes: core::mem::size_of_val(&(*material_ptr).MatD3D.Diffuse) as DWORD,
            value_offset: core::mem::offset_of!(D3DXMATERIAL, MatD3D.Diffuse) as DWORD,
        },
        MaterialEffect {
            param_name: b"Power\0".as_ptr() as *const core::ffi::c_char,
            name_size: 6,
            num_bytes: core::mem::size_of_val(&(*material_ptr).MatD3D.Power) as DWORD,
            value_offset: core::mem::offset_of!(D3DXMATERIAL, MatD3D.Power) as DWORD,
        },
        MaterialEffect {
            param_name: b"Specular\0".as_ptr() as *const core::ffi::c_char,
            name_size: 9,
            num_bytes: core::mem::size_of_val(&(*material_ptr).MatD3D.Specular) as DWORD,
            value_offset: core::mem::offset_of!(D3DXMATERIAL, MatD3D.Specular) as DWORD,
        },
        MaterialEffect {
            param_name: b"Emissive\0".as_ptr() as *const core::ffi::c_char,
            name_size: 9,
            num_bytes: core::mem::size_of_val(&(*material_ptr).MatD3D.Emissive) as DWORD,
            value_offset: core::mem::offset_of!(D3DXMATERIAL, MatD3D.Emissive) as DWORD,
        },
        MaterialEffect {
            param_name: b"Ambient\0".as_ptr() as *const core::ffi::c_char,
            name_size: 8,
            num_bytes: core::mem::size_of_val(&(*material_ptr).MatD3D.Ambient) as DWORD,
            value_offset: core::mem::offset_of!(D3DXMATERIAL, MatD3D.Ambient) as DWORD,
        },
    ];
    static texture_paramname: [u8; 14] = *b"Texture0@Name\0";
    let mut buffer_size: DWORD;
    let mut i: DWORD;

    buffer_size = core::mem::size_of::<D3DXEFFECTINSTANCE>() as DWORD;
    buffer_size = buffer_size.wrapping_add(
        (core::mem::size_of::<D3DXEFFECTDEFAULT>() * (ARRAY_SIZE!(material_effects) as usize)) as DWORD,
    );
    i = 0;
    while (i as usize) < (ARRAY_SIZE!(material_effects) as usize) {
        buffer_size = buffer_size.wrapping_add(material_effects[i as usize].name_size);
        buffer_size = buffer_size.wrapping_add(material_effects[i as usize].num_bytes);
        i = i.wrapping_add(1);
    }
    buffer_size = buffer_size.wrapping_mul(num_materials);
    i = 0;
    while i < num_materials {
        if !(*material_ptr.add(i as usize)).pTextureFilename.is_null() {
            buffer_size = buffer_size
                .wrapping_add(core::mem::size_of::<D3DXEFFECTDEFAULT>() as DWORD);
            buffer_size = buffer_size.wrapping_add(core::mem::size_of_val(&texture_paramname) as DWORD);
            buffer_size = buffer_size.wrapping_add(
                (strlen((*material_ptr.add(i as usize)).pTextureFilename) as DWORD)
                    .wrapping_add(1),
            );
        }
        i = i.wrapping_add(1);
    }

    hr = D3DXCreateBuffer(buffer_size, effects);
    if hr < 0 {
        return hr;
    }
    effect_ptr = ID3DXBuffer_GetBufferPointer(*effects) as *mut D3DXEFFECTINSTANCE;
    out_ptr = effect_ptr.add(num_materials as usize) as *mut BYTE;

    i = 0;
    while i < num_materials {
        let mut j: DWORD;
        let mut defaults: *mut D3DXEFFECTDEFAULT = out_ptr as *mut D3DXEFFECTDEFAULT;

        (*effect_ptr).pDefaults = defaults;
        (*effect_ptr).NumDefaults = if !(*material_ptr).pTextureFilename.is_null() {
            6
        } else {
            5
        };
        out_ptr = (*effect_ptr).pDefaults.add((*effect_ptr).NumDefaults as usize) as *mut BYTE;

        j = 0;
        while (j as usize) < (ARRAY_SIZE!(material_effects) as usize) {
            (*defaults).pParamName = out_ptr as *mut core::ffi::c_char;
            strcpy(
                (*defaults).pParamName,
                material_effects[j as usize].param_name,
            );
            (*defaults).pValue = (*defaults)
                .pParamName
                .add(material_effects[j as usize].name_size as usize)
                as *mut core::ffi::c_void;
            (*defaults).Type = D3DXEDT_FLOATS;
            (*defaults).NumBytes = material_effects[j as usize].num_bytes;
            memcpy(
                (*defaults).pValue,
                (material_ptr as *const BYTE).add(material_effects[j as usize].value_offset as usize)
                    as *const core::ffi::c_void,
                (*defaults).NumBytes as usize,
            );
            out_ptr = ((*defaults).pValue as *mut BYTE).add((*defaults).NumBytes as usize);
            defaults = defaults.add(1);
            j = j.wrapping_add(1);
        }

        if !(*material_ptr).pTextureFilename.is_null() {
            (*defaults).pParamName = out_ptr as *mut core::ffi::c_char;
            strcpy(
                (*defaults).pParamName,
                texture_paramname.as_ptr() as *const core::ffi::c_char,
            );
            (*defaults).pValue = (*defaults)
                .pParamName
                .add(core::mem::size_of_val(&texture_paramname))
                as *mut core::ffi::c_void;
            (*defaults).Type = D3DXEDT_STRING;
            (*defaults).NumBytes = (strlen((*material_ptr).pTextureFilename)
                as DWORD)
                .wrapping_add(1);
            strcpy(
                (*defaults).pValue as *mut core::ffi::c_char,
                (*material_ptr).pTextureFilename,
            );
            out_ptr = ((*defaults).pValue as *mut BYTE).add((*defaults).NumBytes as usize);
        }
        material_ptr = material_ptr.add(1);
        effect_ptr = effect_ptr.add(1);
        i = i.wrapping_add(1);
    }
    assert!(
        out_ptr.offset_from(ID3DXBuffer_GetBufferPointer(*effects) as *mut BYTE) as i64
            == buffer_size as i64
    );

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSkinMeshFromXof(
    filedata: *mut ID3DXFileData,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    adjacency_out: *mut *mut ID3DXBuffer,
    materials_out: *mut *mut ID3DXBuffer,
    effects_out: *mut *mut ID3DXBuffer,
    num_materials_out: *mut DWORD,
    skin_info_out: *mut *mut ID3DXSkinInfo,
    mesh_out: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut index_in_ptr: *mut DWORD = core::ptr::null_mut();
    let mut mesh_data: mesh_data = core::mem::zeroed();
    let mut total_vertices: DWORD = 0;
    let mut d3dxmesh: *mut ID3DXMesh = core::ptr::null_mut();
    let mut adjacency: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut materials: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut effects: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut duplications: *mut vertex_duplication = core::ptr::null_mut();
    let mut i: DWORD = 0;
    let mut vertices: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut indices: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut out_ptr: *mut BYTE = core::ptr::null_mut();
    let mut provide_flags: DWORD = 0;

    ZeroMemory!(
        &raw mut mesh_data as *mut core::ffi::c_void,
        core::mem::size_of::<mesh_data>(),
    );

    if !num_materials_out.is_null() || !materials_out.is_null() || !effects_out.is_null() {
        provide_flags |= PROVIDE_MATERIALS;
    }
    if !skin_info_out.is_null() {
        provide_flags |= PROVIDE_SKININFO;
    }

    'cleanup: {
        hr = parse_mesh(filedata, &raw mut mesh_data, provide_flags);
        if hr < 0 {
            break 'cleanup;
        }

        if mesh_data.num_vertices == 0 {
            if !adjacency_out.is_null() {
                *adjacency_out = core::ptr::null_mut();
            }
            if !materials_out.is_null() {
                *materials_out = core::ptr::null_mut();
            }
            if !effects_out.is_null() {
                *effects_out = core::ptr::null_mut();
            }
            *mesh_out = core::ptr::null_mut();
            hr = D3D_OK;
            break 'cleanup;
        }

        total_vertices = mesh_data.num_vertices;
        if (mesh_data.fvf & D3DFVF_NORMAL) != 0 {
            let num_face_indices: DWORD = mesh_data
                .num_poly_faces
                .wrapping_mul(2)
                .wrapping_add(mesh_data.num_tri_faces);
            duplications = malloc(
                (mesh_data.num_vertices.wrapping_add(num_face_indices) as usize)
                    .wrapping_mul(core::mem::size_of::<vertex_duplication>()),
            ) as *mut vertex_duplication;
            if duplications.is_null() {
                hr = E_OUTOFMEMORY;
                break 'cleanup;
            }
            i = 0;
            while i < total_vertices {
                (*duplications.add(i as usize)).normal_index =
                    (0 as DWORD).wrapping_sub(1 as DWORD);
                list_init(&raw mut (*duplications.add(i as usize)).entry);
                i = i.wrapping_add(1);
            }
            i = 0;
            while i < num_face_indices {
                let vertex_index: DWORD = *mesh_data.indices.add(i as usize);
                let normal_index: DWORD = *mesh_data.normal_indices.add(i as usize);
                let mut dup_ptr: *mut vertex_duplication = duplications.add(vertex_index as usize);

                if (*dup_ptr).normal_index
                    == (0 as DWORD).wrapping_sub(1 as DWORD)
                {
                    (*dup_ptr).normal_index = normal_index;
                } else {
                    let new_normal: *mut D3DXVECTOR3 =
                        mesh_data.normals.add(normal_index as usize);
                    let dup_list: *mut LIST_ENTRY = &raw mut (*dup_ptr).entry;
                    loop {
                        let cur_normal: *mut D3DXVECTOR3 =
                            mesh_data.normals.add((*dup_ptr).normal_index as usize);
                        if (*new_normal).x == (*cur_normal).x
                            && (*new_normal).y == (*cur_normal).y
                            && (*new_normal).z == (*cur_normal).z
                        {
                            *mesh_data.indices.add(i as usize) =
                                dup_ptr.offset_from(duplications) as DWORD;
                            break;
                        } else if list_next(dup_list, &raw mut (*dup_ptr).entry)
                            .is_null()
                        {
                            let fresh = total_vertices;
                            total_vertices = total_vertices.wrapping_add(1);
                            dup_ptr = duplications.add(fresh as usize);
                            (*dup_ptr).normal_index = normal_index;
                            list_add_tail(dup_list, &raw mut (*dup_ptr).entry);
                            *mesh_data.indices.add(i as usize) =
                                dup_ptr.offset_from(duplications) as DWORD;
                            break;
                        } else {
                            let next = list_next(dup_list, &raw mut (*dup_ptr).entry);
                            dup_ptr = (next as *mut u8)
                                .sub(core::mem::offset_of!(vertex_duplication, entry))
                                as *mut vertex_duplication;
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }

        hr = D3DXCreateMeshFVF(
            mesh_data.num_tri_faces,
            total_vertices,
            options,
            mesh_data.fvf,
            device,
            &raw mut d3dxmesh,
        );
        if hr < 0 {
            break 'cleanup;
        }

        hr = ((*(*d3dxmesh).lpVtbl)
            .LockVertexBuffer
            .unwrap_unchecked())(
            d3dxmesh,
            0,
            &raw mut vertices,
        );
        if hr < 0 {
            break 'cleanup;
        }

        out_ptr = vertices as *mut BYTE;
        i = 0;
        while i < mesh_data.num_vertices {
            *(out_ptr as *mut D3DXVECTOR3) = *mesh_data.vertices.add(i as usize);
            out_ptr = out_ptr.add(core::mem::size_of::<D3DXVECTOR3>() as usize);
            if (mesh_data.fvf & D3DFVF_NORMAL) != 0 {
                if (*duplications.add(i as usize)).normal_index
                    == (0 as DWORD).wrapping_sub(1 as DWORD)
                {
                    ZeroMemory!(out_ptr as *mut core::ffi::c_void, core::mem::size_of::<D3DXVECTOR3>() as usize);
                } else {
                    *(out_ptr as *mut D3DXVECTOR3) = *mesh_data
                        .normals
                        .add((*duplications.add(i as usize)).normal_index as usize);
                }
                out_ptr = out_ptr.add(core::mem::size_of::<D3DXVECTOR3>() as usize);
            }
            if (mesh_data.fvf & D3DFVF_DIFFUSE) != 0 {
                *(out_ptr as *mut DWORD) = *mesh_data.vertex_colors.add(i as usize);
                out_ptr = out_ptr.add(core::mem::size_of::<DWORD>());
            }
            if (mesh_data.fvf & D3DFVF_TEX1) != 0 {
                *(out_ptr as *mut D3DXVECTOR2) = *mesh_data.tex_coords.add(i as usize);
                out_ptr = out_ptr.add(core::mem::size_of::<D3DXVECTOR2>() as usize);
            }
            i = i.wrapping_add(1);
        }

        if (mesh_data.fvf & D3DFVF_NORMAL) != 0 {
            let vertex_size: DWORD = D3DXGetFVFVertexSize(mesh_data.fvf) as DWORD;
            out_ptr = vertices as *mut BYTE;
            i = 0;
            while i < mesh_data.num_vertices {
                let list_head: *mut LIST_ENTRY = &raw mut (*duplications.add(i as usize)).entry;
                let mut dup_ptr: *mut vertex_duplication = ((*list_head).next as *mut u8)
                    .sub(core::mem::offset_of!(vertex_duplication, entry))
                    as *mut vertex_duplication;
                while &raw mut (*dup_ptr).entry != list_head {
                    let j: core::ffi::c_int = dup_ptr.offset_from(duplications) as core::ffi::c_int;
                    let mut dest_vertex: *mut BYTE =
                        (vertices as *mut BYTE).add((j as DWORD).wrapping_mul(vertex_size) as usize);

                    memcpy(
                        dest_vertex as *mut core::ffi::c_void,
                        out_ptr as *const core::ffi::c_void,
                        vertex_size as usize,
                    );
                    dest_vertex = dest_vertex.add(core::mem::size_of::<D3DXVECTOR3>() as usize);
                    *(dest_vertex as *mut D3DXVECTOR3) =
                        *mesh_data.normals.add((*dup_ptr).normal_index as usize);

                    dup_ptr = ((*dup_ptr).entry.next as *mut u8)
                        .sub(core::mem::offset_of!(vertex_duplication, entry))
                        as *mut vertex_duplication;
                }
                out_ptr = out_ptr.add(vertex_size as usize);
                i = i.wrapping_add(1);
            }
        }
        ((*(*d3dxmesh).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked())(d3dxmesh);

        hr = ((*(*d3dxmesh).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked())(
            d3dxmesh,
            0,
            &raw mut indices,
        );
        if hr < 0 {
            break 'cleanup;
        }

        index_in_ptr = mesh_data.indices;
        if (options & D3DXMESH_32BIT) != 0 {
            let mut dword_indices: *mut DWORD = indices as *mut DWORD;
            i = 0;
            while i < mesh_data.num_poly_faces {
                let mut count: DWORD = *mesh_data.num_tri_per_face.add(i as usize);
                let first_index: WORD = *index_in_ptr as WORD;
                index_in_ptr = index_in_ptr.add(1);
                while count != 0 {
                    count = count.wrapping_sub(1);
                    *dword_indices = first_index as DWORD;
                    dword_indices = dword_indices.add(1);
                    *dword_indices = *index_in_ptr;
                    index_in_ptr = index_in_ptr.add(1);
                    dword_indices = dword_indices.add(1);
                    *dword_indices = *index_in_ptr;
                    dword_indices = dword_indices.add(1);
                }
                index_in_ptr = index_in_ptr.add(1);
                i = i.wrapping_add(1);
            }
        } else {
            let mut word_indices: *mut WORD = indices as *mut WORD;
            i = 0;
            while i < mesh_data.num_poly_faces {
                let mut count: DWORD = *mesh_data.num_tri_per_face.add(i as usize);
                let first_index: WORD = *index_in_ptr as WORD;
                index_in_ptr = index_in_ptr.add(1);
                while count != 0 {
                    count = count.wrapping_sub(1);
                    *word_indices = first_index;
                    word_indices = word_indices.add(1);
                    *word_indices = *index_in_ptr as WORD;
                    index_in_ptr = index_in_ptr.add(1);
                    word_indices = word_indices.add(1);
                    *word_indices = *index_in_ptr as WORD;
                    word_indices = word_indices.add(1);
                }
                index_in_ptr = index_in_ptr.add(1);
                i = i.wrapping_add(1);
            }
        }
        ((*(*d3dxmesh).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked())(d3dxmesh);

        if !mesh_data.material_indices.is_null() {
            let mut attrib_buffer: *mut DWORD = core::ptr::null_mut();
            hr = ((*(*d3dxmesh).lpVtbl)
                .LockAttributeBuffer
                .unwrap_unchecked())(
                d3dxmesh,
                0,
                &raw mut attrib_buffer,
            );
            if hr < 0 {
                break 'cleanup;
            }
            i = 0;
            while i < mesh_data.num_poly_faces {
                let mut count: DWORD = *mesh_data.num_tri_per_face.add(i as usize);
                while count != 0 {
                    count = count.wrapping_sub(1);
                    *attrib_buffer = *mesh_data.material_indices.add(i as usize);
                    attrib_buffer = attrib_buffer.add(1);
                }
                i = i.wrapping_add(1);
            }
            ((*(*d3dxmesh).lpVtbl)
                .UnlockAttributeBuffer
                .unwrap_unchecked())(d3dxmesh);

            hr = ((*(*d3dxmesh).lpVtbl)
                .OptimizeInplace
                .unwrap_unchecked())(
                d3dxmesh,
                (D3DXMESHOPT_ATTRSORT | D3DXMESHOPT_IGNOREVERTS | D3DXMESHOPT_DONOTSPLIT) as DWORD,
                core::ptr::null(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break 'cleanup;
            }
        }

        if mesh_data.num_materials != 0 && (!materials_out.is_null() || !effects_out.is_null()) {
            let mut buffer_size: DWORD = (mesh_data.num_materials as usize)
                .wrapping_mul(core::mem::size_of::<D3DXMATERIAL>() as usize) as DWORD;
            let mut strings_out_ptr: *mut core::ffi::c_char;
            let mut materials_ptr: *mut D3DXMATERIAL;

            i = 0;
            while i < mesh_data.num_materials {
                if !(*mesh_data.materials.add(i as usize)).pTextureFilename.is_null() {
                    buffer_size = buffer_size.wrapping_add(
                        (strlen((*mesh_data.materials.add(i as usize)).pTextureFilename)
                            as DWORD)
                            .wrapping_add(1 as DWORD),
                    );
                }
                i = i.wrapping_add(1);
            }

            hr = D3DXCreateBuffer(buffer_size, &raw mut materials);
            if hr < 0 {
                break 'cleanup;
            }

            materials_ptr = ID3DXBuffer_GetBufferPointer(materials) as *mut D3DXMATERIAL;
            memcpy(
                materials_ptr as *mut core::ffi::c_void,
                mesh_data.materials as *const core::ffi::c_void,
                (mesh_data.num_materials as usize).wrapping_mul(core::mem::size_of::<D3DXMATERIAL>() as usize),
            );
            strings_out_ptr =
                materials_ptr.add(mesh_data.num_materials as usize) as *mut core::ffi::c_char;
            i = 0;
            while i < mesh_data.num_materials {
                if !(*materials_ptr.add(i as usize)).pTextureFilename.is_null() {
                    strcpy(
                        strings_out_ptr,
                        (*mesh_data.materials.add(i as usize)).pTextureFilename,
                    );
                    (*materials_ptr.add(i as usize)).pTextureFilename = strings_out_ptr;
                    strings_out_ptr = strings_out_ptr.add(
                        strlen((*mesh_data.materials.add(i as usize)).pTextureFilename)
                            .wrapping_add(1 as usize),
                    );
                }
                i = i.wrapping_add(1);
            }
        }

        if mesh_data.num_materials != 0 && !effects_out.is_null() {
            hr = generate_effects(materials, mesh_data.num_materials, &raw mut effects);
            if hr < 0 {
                break 'cleanup;
            }

            if materials_out.is_null() {
                ID3DXBuffer_Release(materials);
                materials = core::ptr::null_mut();
            }
        }

        if !adjacency_out.is_null() {
            hr = D3DXCreateBuffer(
                mesh_data
                    .num_tri_faces
                    .wrapping_mul(3 as DWORD)
                    .wrapping_mul(core::mem::size_of::<DWORD>() as DWORD),
                &raw mut adjacency,
            );
            if hr < 0 {
                break 'cleanup;
            }
            hr = ((*(*d3dxmesh).lpVtbl)
                .GenerateAdjacency
                .unwrap_unchecked())(
                d3dxmesh,
                0.0f32,
                ID3DXBuffer_GetBufferPointer(adjacency) as *mut DWORD,
            );
            if hr < 0 {
                break 'cleanup;
            }
        }

        *mesh_out = d3dxmesh;
        if !adjacency_out.is_null() {
            *adjacency_out = adjacency;
        }
        if !num_materials_out.is_null() {
            *num_materials_out = mesh_data.num_materials;
        }
        if !materials_out.is_null() {
            *materials_out = materials;
        }
        if !effects_out.is_null() {
            *effects_out = effects;
        }
        if !skin_info_out.is_null() {
            *skin_info_out = mesh_data.skin_info;
        }

        hr = D3D_OK;
    }

    if hr < 0 {
        if !d3dxmesh.is_null() {
            IUnknown_Release(d3dxmesh);
        }
        if !adjacency.is_null() {
            ID3DXBuffer_Release(adjacency);
        }
        if !materials.is_null() {
            ID3DXBuffer_Release(materials);
        }
        if !effects.is_null() {
            ID3DXBuffer_Release(effects);
        }
        if !mesh_data.skin_info.is_null() {
            ((*(*mesh_data.skin_info).lpVtbl)
                .Release
                .unwrap_unchecked())(mesh_data.skin_info);
        }
        if !skin_info_out.is_null() {
            *skin_info_out = core::ptr::null_mut();
        }
    }
    free(mesh_data.vertices as *mut core::ffi::c_void);
    free(mesh_data.num_tri_per_face as *mut core::ffi::c_void);
    free(mesh_data.indices as *mut core::ffi::c_void);
    free(mesh_data.normals as *mut core::ffi::c_void);
    free(mesh_data.normal_indices as *mut core::ffi::c_void);
    destroy_materials(&raw mut mesh_data);
    free(mesh_data.tex_coords as *mut core::ffi::c_void);
    free(mesh_data.vertex_colors as *mut core::ffi::c_void);
    free(duplications as *mut core::ffi::c_void);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshHierarchyFromXA(
    filename: *const ::core::ffi::c_char,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    alloc_hier: *mut ID3DXAllocateHierarchy,
    load_user_data: *mut ID3DXLoadUserData,
    frame_hierarchy: *mut *mut D3DXFRAME,
    anim_controller: *mut *mut ID3DXAnimationController,
) -> HRESULT {
    let mut filenameW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT = 0;
    let mut len: ::core::ffi::c_int = 0;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/mesh.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"D3DXLoadMeshHierarchyFromXA\0" as *const u8 as *const ::core::ffi::c_char,
            3588 as ::core::ffi::c_int,
            b"filename %s, options %#lx, device %p, alloc_hier %p, load_user_data %p, frame_hierarchy %p, anim_controller %p.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            debugstr_a(filename),
            options,
            device,
            alloc_hier,
            load_user_data,
            frame_hierarchy,
            anim_controller,
        );
    }
    if filename.is_null() {
        return D3DERR_INVALIDCALL;
    }
    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    filenameW = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filenameW.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as ::core::ffi::c_int),
        filenameW as LPWSTR,
        len,
    );

    hr = D3DXLoadMeshHierarchyFromXW(
        filenameW,
        options,
        device,
        alloc_hier,
        load_user_data,
        frame_hierarchy,
        anim_controller,
    );
    free(filenameW as *mut ::core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshHierarchyFromXW(
    filename: *const WCHAR,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    alloc_hier: *mut ID3DXAllocateHierarchy,
    load_user_data: *mut ID3DXLoadUserData,
    frame_hierarchy: *mut *mut D3DXFRAME,
    anim_controller: *mut *mut ID3DXAnimationController,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/mesh.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"D3DXLoadMeshHierarchyFromXW\0" as *const u8 as *const core::ffi::c_char,
            3616 as core::ffi::c_int,
            b"filename %s, options %#lx, device %p, alloc_hier %p, load_user_data %p, frame_hierarchy %p, anim_controller %p.\n\0"
                as *const u8 as *const core::ffi::c_char,
            debugstr_w(filename),
            options,
            device,
            alloc_hier,
            load_user_data,
            frame_hierarchy,
            anim_controller,
        );
    }
    if filename.is_null() {
        return D3DERR_INVALIDCALL;
    }
    hr = map_view_of_file(filename, &raw mut buffer, &raw mut size);
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }
    hr = D3DXLoadMeshHierarchyFromXInMemory(
        buffer,
        size,
        options,
        device,
        alloc_hier,
        load_user_data,
        frame_hierarchy,
        anim_controller,
    );
    UnmapViewOfFile(buffer as LPCVOID);
    return hr;
}
unsafe extern "C" fn filedata_get_name(filedata: *mut ID3DXFileData, name: *mut *mut ::core::ffi::c_char) -> HRESULT {
    let mut hr: HRESULT;
    let mut name_len: SIZE_T = 0;
    hr = ((*(*filedata).lpVtbl).GetName.unwrap_unchecked())(
        filedata,
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!(name_len),
    );
    if hr < 0 {
        return hr;
    }
    if name_len == 0 {
        name_len += 1;
    }
    *name = malloc(name_len as usize) as *mut ::core::ffi::c_char;
    if (*name).is_null() {
        return E_OUTOFMEMORY;
    }
    hr = ((*(*filedata).lpVtbl).GetName.unwrap_unchecked())(
        filedata,
        *name,
        core::ptr::addr_of_mut!(name_len),
    );
    if hr < 0 {
        free(*name as *mut ::core::ffi::c_void);
        *name = core::ptr::null_mut();
    } else if name_len == 0 {
        *(*name).offset(0 as isize) = 0 as ::core::ffi::c_char;
    }
    hr
}
unsafe extern "C" fn load_mesh_container(
    filedata: *mut ID3DXFileData,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    alloc_hier: *mut ID3DXAllocateHierarchy,
    mesh_container: *mut *mut D3DXMESHCONTAINER,
    load_user_data: *mut ID3DXLoadUserData,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut adjacency: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut materials: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut effects: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut skin_info: *mut ID3DXSkinInfo = core::ptr::null_mut();
    let mut mesh_data: D3DXMESHDATA = core::mem::zeroed();
    let mut num_materials: DWORD = 0 as DWORD;
    let mut name: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut child_count: SIZE_T = 0;
    let mut child: *mut ID3DXFileData = core::ptr::null_mut();
    let mut type_0: GUID = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;

    mesh_data.Type = D3DXMESHTYPE_MESH as D3DXMESHDATATYPE;
    mesh_data.__bindgen_anon_1.pMesh = core::ptr::null_mut();

    hr = D3DXLoadSkinMeshFromXof(
        filedata,
        options,
        device,
        core::ptr::addr_of_mut!(adjacency),
        core::ptr::addr_of_mut!(materials),
        core::ptr::addr_of_mut!(effects),
        core::ptr::addr_of_mut!(num_materials),
        core::ptr::addr_of_mut!(skin_info),
        core::ptr::addr_of_mut!(mesh_data.__bindgen_anon_1.pMesh),
    );
    if hr < 0 {
        return hr;
    }

    'body: {
        hr = filedata_get_name(filedata, core::ptr::addr_of_mut!(name));
        if hr < 0 {
            break 'body;
        }

        if mesh_data.__bindgen_anon_1.pMesh.is_null() {
            break 'body;
        }
        hr = (*(*alloc_hier).lpVtbl)
            .CreateMeshContainer
            .unwrap_unchecked()(
            alloc_hier,
            name,
            core::ptr::addr_of_mut!(mesh_data),
            (if !materials.is_null() {
                ID3DXBuffer_GetBufferPointer(materials)
            } else {
                core::ptr::null_mut()
            }) as *const D3DXMATERIAL,
            (if !effects.is_null() {
                ID3DXBuffer_GetBufferPointer(effects)
            } else {
                core::ptr::null_mut()
            }) as *const D3DXEFFECTINSTANCE,
            num_materials,
            (if !adjacency.is_null() {
                ID3DXBuffer_GetBufferPointer(adjacency)
            } else {
                core::ptr::null_mut()
            }) as *const DWORD,
            skin_info,
            mesh_container,
        );
        if hr < 0 || load_user_data.is_null() {
            break 'body;
        }

        hr = (*(*filedata).lpVtbl)
            .GetChildren
            .unwrap_unchecked()(
            filedata,
            core::ptr::addr_of_mut!(child_count),
        );
        if hr < 0 {
            break 'body;
        }

        i = 0 as ::core::ffi::c_uint;
        while (i as SIZE_T) < child_count {
            hr = (*(*filedata).lpVtbl)
                .GetChild
                .unwrap_unchecked()(
                filedata,
                i as SIZE_T,
                core::ptr::addr_of_mut!(child),
            );
            if hr < 0 {
                break 'body;
            }
            hr = (*(*child).lpVtbl)
                .GetType
                .unwrap_unchecked()(
                child,
                core::ptr::addr_of_mut!(type_0),
            );
            if hr < 0 {
                break 'body;
            }

            if mesh_get_parse_func(core::ptr::addr_of_mut!(type_0)).is_none() && {
                hr = (*(*load_user_data).lpVtbl)
                    .LoadMeshChildData
                    .unwrap_unchecked()(
                    load_user_data,
                    *mesh_container,
                    child,
                );
                hr < 0
            } {
                break 'body;
            }

            IUnknown_Release(child);
            child = core::ptr::null_mut();
            i = i.wrapping_add(1);
        }
    }

    if !child.is_null() {
        IUnknown_Release(child);
    }
    if !materials.is_null() {
        ID3DXBuffer_Release(materials);
    }
    if !effects.is_null() {
        ID3DXBuffer_Release(effects);
    }
    if !adjacency.is_null() {
        ID3DXBuffer_Release(adjacency);
    }
    if !skin_info.is_null() {
        IUnknown_Release(skin_info);
    }
    if !mesh_data.__bindgen_anon_1.pMesh.is_null() {
        IUnknown_Release(mesh_data.__bindgen_anon_1.pMesh);
    }
    free(name as *mut ::core::ffi::c_void);
    hr
}
unsafe extern "C" fn parse_transform_matrix(filedata: *mut ID3DXFileData, transform: *mut D3DXMATRIX) -> HRESULT {
    let mut data_size: SIZE_T = 0;
    let mut data: *const BYTE = core::ptr::null::<BYTE>();
    let mut hr: HRESULT;

    hr = (*(*filedata).lpVtbl)
        .Lock
        .unwrap_unchecked()(
        filedata,
        &mut data_size,
        &mut data as *mut *const BYTE as *mut *const core::ffi::c_void,
    );
    if (hr) < 0 {
        return hr;
    }

    if data_size as usize != core::mem::size_of::<D3DXMATRIX>() {
        WARN!("Incorrect data size (%Id bytes).\n", data_size);
        (*(*filedata).lpVtbl)
            .Unlock
            .unwrap_unchecked()(filedata);
        return E_FAIL;
    }

    memcpy(
        transform as *mut core::ffi::c_void,
        data as *const core::ffi::c_void,
        core::mem::size_of::<D3DXMATRIX>() as usize,
    );

    (*(*filedata).lpVtbl)
        .Unlock
        .unwrap_unchecked()(filedata);
    return D3D_OK;
}
unsafe extern "C" fn load_frame(
    filedata: *mut ID3DXFileData,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    alloc_hier: *mut ID3DXAllocateHierarchy,
    frame_out: *mut *mut D3DXFRAME,
    load_user_data: *mut ID3DXLoadUserData,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut type_: GUID = core::mem::zeroed();
    let mut child: *mut ID3DXFileData = core::ptr::null_mut();
    let mut name: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut frame: *mut D3DXFRAME = core::ptr::null_mut();
    let mut next_container: *mut *mut D3DXMESHCONTAINER = core::ptr::null_mut();
    let mut next_child: *mut *mut D3DXFRAME = core::ptr::null_mut();
    let mut i: SIZE_T;
    let mut nb_children: SIZE_T = 0;

    hr = filedata_get_name(filedata, &mut name);
    if hr < 0 {
        return hr;
    }

    hr = (*(*alloc_hier).lpVtbl)
        .CreateFrame
        .unwrap_unchecked()(alloc_hier, name, frame_out);
    free(name as *mut ::core::ffi::c_void);
    if hr < 0 {
        return E_FAIL;
    }

    frame = *frame_out;
    D3DXMatrixIdentity(core::ptr::addr_of_mut!((*frame).TransformationMatrix));
    next_child = core::ptr::addr_of_mut!((*frame).pFrameFirstChild);
    next_container = core::ptr::addr_of_mut!((*frame).pMeshContainer);

    hr = (*(*filedata).lpVtbl)
        .GetChildren
        .unwrap_unchecked()(filedata, &mut nb_children);
    if hr < 0 {
        return hr;
    }

    i = 0;
    let result: HRESULT = 'err: {
        while i < nb_children {
            hr = (*(*filedata).lpVtbl)
                .GetChild
                .unwrap_unchecked()(filedata, i, &mut child);
            if hr < 0 {
                return hr;
            }
            hr = (*(*child).lpVtbl)
                .GetType
                .unwrap_unchecked()(child, &mut type_);
            if hr < 0 {
                break 'err hr;
            }

            if IsEqualGUID!(&type_, &TID_D3DRMMesh) {
                hr = load_mesh_container(
                    child,
                    options,
                    device,
                    alloc_hier,
                    next_container,
                    load_user_data,
                );
                if hr >= 0 {
                    next_container = core::ptr::addr_of_mut!((**next_container).pNextMeshContainer);
                }
            } else if IsEqualGUID!(&type_, &TID_D3DRMFrameTransformMatrix) {
                hr = parse_transform_matrix(
                    child,
                    core::ptr::addr_of_mut!((*frame).TransformationMatrix),
                );
            } else if IsEqualGUID!(&type_, &TID_D3DRMFrame) {
                hr = load_frame(
                    child,
                    options,
                    device,
                    alloc_hier,
                    next_child,
                    load_user_data,
                );
                if hr >= 0 {
                    next_child = core::ptr::addr_of_mut!((**next_child).pFrameSibling);
                }
            } else if !load_user_data.is_null() {
                hr = (*(*load_user_data).lpVtbl)
                    .LoadFrameChildData
                    .unwrap_unchecked()(load_user_data, frame, child);
            }
            if hr < 0 {
                break 'err hr;
            }

            IUnknown_Release(child);
            i += 1;
        }
        return D3D_OK;
    };

    IUnknown_Release(child);
    result
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshHierarchyFromXInMemory(
    memory: *const core::ffi::c_void,
    memory_size: DWORD,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    alloc_hier: *mut ID3DXAllocateHierarchy,
    load_user_data: *mut ID3DXLoadUserData,
    frame_hierarchy: *mut *mut D3DXFRAME,
    anim_controller: *mut *mut ID3DXAnimationController,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut d3dxfile: *mut ID3DXFile = core::ptr::null_mut();
    let mut enumobj: *mut ID3DXFileEnumObject = core::ptr::null_mut();
    let mut filedata: *mut ID3DXFileData = core::ptr::null_mut();
    let mut source: D3DXF_FILELOADMEMORY = core::mem::zeroed();
    let mut first_frame: *mut D3DXFRAME = core::ptr::null_mut();
    let mut next_frame: *mut *mut D3DXFRAME = &raw mut first_frame;
    let mut i: SIZE_T = 0;
    let mut nb_children: SIZE_T = 0;
    let mut guid: GUID = core::mem::zeroed();

    if memory.is_null()
        || memory_size == 0
        || device.is_null()
        || frame_hierarchy.is_null()
        || alloc_hier.is_null()
    {
        return D3DERR_INVALIDCALL;
    }

    'body: {
        hr = D3DXFileCreate(&raw mut d3dxfile);
        if hr < 0 {
            break 'body;
        }

        hr = ((*(*d3dxfile).lpVtbl).RegisterTemplates.unwrap_unchecked())(
            d3dxfile,
            D3DRM_XTEMPLATES,
            (D3DRM_XTEMPLATE_BYTES as _),
        );
        if hr < 0 {
            break 'body;
        }

        source.lpMemory = memory as *mut core::ffi::c_void;
        source.dSize = memory_size as SIZE_T;
        hr = ((*(*d3dxfile).lpVtbl).CreateEnumObject.unwrap_unchecked())(
            d3dxfile,
            &raw mut source as *const core::ffi::c_void,
            D3DXF_FILELOAD_FROMMEMORY,
            &raw mut enumobj,
        );
        if hr < 0 {
            break 'body;
        }

        hr = ((*(*enumobj).lpVtbl).GetChildren.unwrap_unchecked())(enumobj, &raw mut nb_children);
        if hr < 0 {
            break 'body;
        }

        i = 0;
        while i < nb_children {
            hr = ((*(*enumobj).lpVtbl).GetChild.unwrap_unchecked())(enumobj, i, &raw mut filedata);
            if hr < 0 {
                break 'body;
            }

            hr = ((*(*filedata).lpVtbl).GetType.unwrap_unchecked())(filedata, &raw mut guid);
            if hr >= 0 {
                if IsEqualGUID!(&raw mut guid, &raw const TID_D3DRMMesh) {
                    hr = ((*(*alloc_hier).lpVtbl).CreateFrame.unwrap_unchecked())(
                        alloc_hier,
                        core::ptr::null_mut(),
                        next_frame,
                    );
                    if hr < 0 {
                        hr = E_FAIL;
                        break 'body;
                    }

                    D3DXMatrixIdentity(&raw mut (**next_frame).TransformationMatrix);

                    hr = load_mesh_container(
                        filedata,
                        options,
                        device,
                        alloc_hier,
                        &raw mut (**next_frame).pMeshContainer,
                        load_user_data,
                    );
                    if hr < 0 {
                        break 'body;
                    }
                } else if IsEqualGUID!(&raw mut guid, &raw const TID_D3DRMFrame) {
                    hr = load_frame(
                        filedata,
                        options,
                        device,
                        alloc_hier,
                        next_frame,
                        load_user_data,
                    );
                    if hr < 0 {
                        break 'body;
                    }
                } else if !load_user_data.is_null() {
                    hr = ((*(*load_user_data).lpVtbl).LoadTopLevelData.unwrap_unchecked())(
                        load_user_data,
                        filedata,
                    );
                }
                while !(*next_frame).is_null() {
                    next_frame = &raw mut (**next_frame).pFrameSibling as *mut *mut D3DXFRAME;
                }
            }

            ((*(*filedata).lpVtbl).Release.unwrap_unchecked())(filedata);
            filedata = core::ptr::null_mut();
            if hr < 0 {
                break 'body;
            }
            i = i.wrapping_add(1);
        }

        if first_frame.is_null() {
            hr = E_FAIL;
        } else if !(*first_frame).pFrameSibling.is_null() {
            let mut root_frame: *mut D3DXFRAME = core::ptr::null_mut();
            hr = ((*(*alloc_hier).lpVtbl).CreateFrame.unwrap_unchecked())(
                alloc_hier,
                core::ptr::null_mut(),
                &raw mut root_frame,
            );
            if hr < 0 {
                hr = E_FAIL;
                break 'body;
            }
            D3DXMatrixIdentity(&raw mut (*root_frame).TransformationMatrix);
            (*root_frame).pFrameFirstChild = first_frame;
            *frame_hierarchy = root_frame;
            hr = D3D_OK;
        } else {
            *frame_hierarchy = first_frame;
            hr = D3D_OK;
        }

        if !anim_controller.is_null() {
            *anim_controller = core::ptr::null_mut();
        }
    }

    if hr < 0 && !first_frame.is_null() {
        D3DXFrameDestroy(first_frame, alloc_hier);
    }
    if !filedata.is_null() {
        ((*(*filedata).lpVtbl).Release.unwrap_unchecked())(filedata);
    }
    if !enumobj.is_null() {
        ((*(*enumobj).lpVtbl).Release.unwrap_unchecked())(enumobj);
    }
    if !d3dxfile.is_null() {
        ((*(*d3dxfile).lpVtbl).Release.unwrap_unchecked())(d3dxfile);
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCleanMesh(
    clean_type: D3DXCLEANTYPE,
    mesh_in: *mut ID3DXMesh,
    adjacency_in: *const DWORD,
    mesh_out: *mut *mut ID3DXMesh,
    adjacency_out: *mut DWORD,
    errors_and_warnings: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("(%u, %p, %p, %p, %p, %p)\n", clean_type, mesh_in, adjacency_in, mesh_out, adjacency_out, errors_and_warnings);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFrameDestroy(
    frame: *mut D3DXFRAME,
    alloc_hier: *mut ID3DXAllocateHierarchy,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut last: BOOL = (FALSE) as BOOL;

    if frame.is_null() || alloc_hier.is_null() {
        return D3DERR_INVALIDCALL;
    }

    while last == 0 {
        let mut container: *mut D3DXMESHCONTAINER;
        let mut current_frame: *mut D3DXFRAME;

        if !(*frame).pFrameSibling.is_null() {
            current_frame = (*frame).pFrameSibling as *mut D3DXFRAME;
            (*frame).pFrameSibling = (*current_frame).pFrameSibling;
            (*current_frame).pFrameSibling = core::ptr::null_mut();
        } else {
            current_frame = frame;
            last = (TRUE) as BOOL;
        }

        if !(*current_frame).pFrameFirstChild.is_null() {
            hr = D3DXFrameDestroy(
                (*current_frame).pFrameFirstChild as *mut D3DXFRAME,
                alloc_hier,
            );
            if hr < 0 {
                return hr;
            }
            (*current_frame).pFrameFirstChild = core::ptr::null_mut();
        }

        container = (*current_frame).pMeshContainer as *mut D3DXMESHCONTAINER;
        while !container.is_null() {
            let next_container: *mut D3DXMESHCONTAINER =
                (*container).pNextMeshContainer as *mut D3DXMESHCONTAINER;
            hr = (*(*alloc_hier).lpVtbl)
                .DestroyMeshContainer
                .unwrap_unchecked()(
                alloc_hier,
                container as LPD3DXMESHCONTAINER,
            );
            if hr < 0 {
                return hr;
            }
            container = next_container;
        }

        hr = (*(*alloc_hier).lpVtbl)
            .DestroyFrame
            .unwrap_unchecked()(
            alloc_hier,
            current_frame as LPD3DXFRAME,
        );
        if hr < 0 {
            return hr;
        }
    }
    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshFromXA(
    filename: *const core::ffi::c_char,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    adjacency: *mut *mut ID3DXBuffer,
    materials: *mut *mut ID3DXBuffer,
    effect_instances: *mut *mut ID3DXBuffer,
    num_materials: *mut DWORD,
    mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut filenameW: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut len: core::ffi::c_int;

    if filename.is_null() {
        return D3DERR_INVALIDCALL as HRESULT;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    );
    filenameW = malloc(
        (len as usize).wrapping_mul(core::mem::size_of::<WCHAR>()),
    ) as *mut WCHAR;
    if filenameW.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as core::ffi::c_int),
        filenameW as LPWSTR,
        len,
    );

    hr = D3DXLoadMeshFromXW(
        filenameW,
        options,
        device,
        adjacency,
        materials,
        effect_instances,
        num_materials,
        mesh,
    );
    free(filenameW as *mut core::ffi::c_void);

    return hr;
}
#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshFromXW(
    filename: *const WCHAR,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    adjacency: *mut *mut ID3DXBuffer,
    materials: *mut *mut ID3DXBuffer,
    effect_instances: *mut *mut ID3DXBuffer,
    num_materials: *mut DWORD,
    mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut size: DWORD = 0;

    if filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = map_view_of_file(filename, core::ptr::addr_of_mut!(buffer), core::ptr::addr_of_mut!(size));
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXLoadMeshFromXInMemory(
        buffer,
        size,
        options,
        device,
        adjacency,
        materials,
        effect_instances,
        num_materials,
        mesh,
    );

    UnmapViewOfFile(buffer as LPCVOID);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshFromXResource(
    module: HMODULE,
    name: *const core::ffi::c_char,
    type_: *const core::ffi::c_char,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    adjacency: *mut *mut ID3DXBuffer,
    materials: *mut *mut ID3DXBuffer,
    effect_instances: *mut *mut ID3DXBuffer,
    num_materials: *mut DWORD,
    mesh: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut resinfo: HRSRC;
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    resinfo = FindResourceA(module, name as LPCSTR, type_ as LPCSTR);
    if resinfo.is_null() {
        return D3DXERR_INVALIDDATA;
    }

    hr = load_resource_into_memory(module, resinfo, &raw mut buffer, &raw mut size);
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    return D3DXLoadMeshFromXInMemory(
        buffer,
        size,
        options,
        device,
        adjacency,
        materials,
        effect_instances,
        num_materials,
        mesh,
    );
}
unsafe extern "C" fn parse_frame(
    filedata: *mut ID3DXFileData,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    parent_transform: *const D3DXMATRIX,
    container_list: *mut list,
    provide_flags: DWORD,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut transform: D3DXMATRIX = *parent_transform;
    let mut child: *mut ID3DXFileData = core::ptr::null_mut();
    let mut type_: GUID = core::mem::zeroed();
    let mut i: SIZE_T = 0;
    let mut nb_children: SIZE_T = 0;

    hr = (*(*filedata).lpVtbl)
        .GetChildren
        .unwrap_unchecked()(filedata, &mut nb_children);
    if hr < 0 {
        return hr;
    }

    i = 0;
    let failed: bool = 'body: {
        while i < nb_children {
            hr = (*(*filedata).lpVtbl)
                .GetChild
                .unwrap_unchecked()(filedata, i, &mut child);
            if hr < 0 {
                return hr;
            }
            hr = (*(*child).lpVtbl)
                .GetType
                .unwrap_unchecked()(child, &mut type_);
            if hr < 0 {
                break 'body true;
            }

            if IsEqualGUID!(&type_, &TID_D3DRMMesh) {
                let container: *mut mesh_container =
                    calloc(1, core::mem::size_of::<mesh_container>())
                        as *mut mesh_container;
                if container.is_null() {
                    hr = E_OUTOFMEMORY;
                    break 'body true;
                }

                hr = D3DXLoadSkinMeshFromXof(
                    child,
                    options,
                    device,
                    if (provide_flags & PROVIDE_ADJACENCY) != 0 {
                        core::ptr::addr_of_mut!((*container).adjacency)
                    } else {
                        core::ptr::null_mut()
                    },
                    if (provide_flags & PROVIDE_MATERIALS) != 0 {
                        core::ptr::addr_of_mut!((*container).materials)
                    } else {
                        core::ptr::null_mut()
                    },
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!((*container).num_materials),
                    core::ptr::null_mut(),
                    core::ptr::addr_of_mut!((*container).mesh),
                );

                if !(*container).mesh.is_null() {
                    list_add_tail(container_list, core::ptr::addr_of_mut!((*container).entry));
                    (*container).transform = transform;
                } else {
                    free(container as *mut core::ffi::c_void);
                }
            } else if IsEqualGUID!(&type_, &TID_D3DRMFrameTransformMatrix) {
                let mut new_transform: D3DXMATRIX = core::mem::zeroed();
                hr = parse_transform_matrix(child, core::ptr::addr_of_mut!(new_transform));
                D3DXMatrixMultiply(
                    core::ptr::addr_of_mut!(transform),
                    core::ptr::addr_of!(transform),
                    core::ptr::addr_of_mut!(new_transform),
                );
            } else if IsEqualGUID!(&type_, &TID_D3DRMFrame) {
                hr = parse_frame(
                    child,
                    options,
                    device,
                    core::ptr::addr_of!(transform),
                    container_list,
                    provide_flags,
                );
            }

            if hr < 0 {
                break 'body true;
            }

            IUnknown_Release(child);
            i = i.wrapping_add(1);
        }
        return D3D_OK;
    };

    if failed {
        IUnknown_Release(child);
        return hr;
    }
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadMeshFromXInMemory(
    memory: *const core::ffi::c_void,
    memory_size: DWORD,
    options: DWORD,
    device: *mut IDirect3DDevice9,
    adjacency_out: *mut *mut ID3DXBuffer,
    materials_out: *mut *mut ID3DXBuffer,
    effects_out: *mut *mut ID3DXBuffer,
    num_materials_out: *mut DWORD,
    mesh_out: *mut *mut ID3DXMesh,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut d3dxfile: *mut ID3DXFile = core::ptr::null_mut();
    let mut enumobj: *mut ID3DXFileEnumObject = core::ptr::null_mut();
    let mut filedata: *mut ID3DXFileData = core::ptr::null_mut();
    let mut source: D3DXF_FILELOADMEMORY = core::mem::zeroed();
    let mut materials: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut effects: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut adjacency: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut container_list: list = list {
        next: core::ptr::null_mut(),
        prev: core::ptr::null_mut(),
    };
    LIST_INIT(&raw mut container_list);
    let mut container_ptr: *mut mesh_container = core::ptr::null_mut();
    let mut next_container_ptr: *mut mesh_container = core::ptr::null_mut();
    let mut num_materials: DWORD = 0;
    let mut num_faces: DWORD = 0;
    let mut num_vertices: DWORD = 0;
    let mut identity: D3DXMATRIX = core::mem::zeroed();
    let mut provide_flags: DWORD = 0;
    let mut fvf: DWORD = 0;
    let mut concat_mesh: *mut ID3DXMesh = core::ptr::null_mut();
    let mut concat_decl: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
    let mut concat_vertices: *mut BYTE = core::ptr::null_mut();
    let mut concat_indices: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut index_offset: DWORD = 0;
    let mut concat_vertex_size: DWORD = 0;
    let mut i: SIZE_T = 0;
    let mut nb_children: SIZE_T = 0;
    let mut guid: GUID = core::mem::zeroed();

    if memory.is_null() || memory_size == 0 || device.is_null() || mesh_out.is_null() {
        return D3DERR_INVALIDCALL;
    }

    'body: {
        hr = D3DXFileCreate(&raw mut d3dxfile);
        if hr < 0 {
            break 'body;
        }

        hr = (*(*d3dxfile).lpVtbl).RegisterTemplates.unwrap_unchecked()(
            d3dxfile,
            D3DRM_XTEMPLATES,
            D3DRM_XTEMPLATE_BYTES as SIZE_T,
        );
        if hr < 0 {
            break 'body;
        }

        source.lpMemory = memory;
        source.dSize = memory_size as SIZE_T;
        hr = (*(*d3dxfile).lpVtbl).CreateEnumObject.unwrap_unchecked()(
            d3dxfile,
            &raw mut source as *const core::ffi::c_void,
            D3DXF_FILELOAD_FROMMEMORY as D3DXF_FILELOADOPTIONS,
            &raw mut enumobj,
        );
        if hr < 0 {
            break 'body;
        }

        D3DXMatrixIdentity(&raw mut identity);
        if !adjacency_out.is_null() {
            provide_flags |= PROVIDE_ADJACENCY;
        }
        if !materials_out.is_null() || !effects_out.is_null() {
            provide_flags |= PROVIDE_MATERIALS;
        }

        hr = (*(*enumobj).lpVtbl).GetChildren.unwrap_unchecked()(
            enumobj,
            &raw mut nb_children,
        );
        if hr < 0 {
            break 'body;
        }

        i = 0;
        while i < nb_children {
            hr = (*(*enumobj).lpVtbl).GetChild.unwrap_unchecked()(
                enumobj,
                i,
                &raw mut filedata,
            );
            if hr < 0 {
                break 'body;
            }

            hr = (*(*filedata).lpVtbl).GetType.unwrap_unchecked()(
                filedata,
                &raw mut guid,
            );
            if hr >= 0 {
                if IsEqualGUID!(&raw mut guid, &raw const TID_D3DRMMesh) != false {
                    container_ptr = calloc(
                        1 as size_t,
                        core::mem::size_of::<mesh_container>() as size_t,
                    ) as *mut mesh_container;
                    if container_ptr.is_null() {
                        hr = E_OUTOFMEMORY;
                        break 'body;
                    }

                    hr = D3DXLoadSkinMeshFromXof(
                        filedata,
                        options,
                        device,
                        if (provide_flags & PROVIDE_ADJACENCY) != 0 {
                            &raw mut (*container_ptr).adjacency
                        } else {
                            core::ptr::null_mut()
                        },
                        if (provide_flags & PROVIDE_MATERIALS) != 0 {
                            &raw mut (*container_ptr).materials
                        } else {
                            core::ptr::null_mut()
                        },
                        core::ptr::null_mut(),
                        &raw mut (*container_ptr).num_materials,
                        core::ptr::null_mut(),
                        &raw mut (*container_ptr).mesh,
                    );
                    if !(*container_ptr).mesh.is_null() {
                        list_add_tail(
                            &raw mut container_list,
                            &raw mut (*container_ptr).entry,
                        );
                        D3DXMatrixIdentity(&raw mut (*container_ptr).transform);
                    } else {
                        free(container_ptr as *mut core::ffi::c_void);
                    }
                } else if IsEqualGUID!(&raw mut guid, &raw const TID_D3DRMFrame) != false {
                    hr = parse_frame(
                        filedata,
                        options,
                        device,
                        &raw mut identity,
                        &raw mut container_list,
                        provide_flags,
                    );
                }
                if hr < 0 {
                    break 'body;
                }
            }
            (*(*filedata).lpVtbl).Release.unwrap_unchecked()(filedata);
            filedata = core::ptr::null_mut();
            if hr < 0 {
                break 'body;
            }
            i = i.wrapping_add(1);
        }

        (*(*enumobj).lpVtbl).Release.unwrap_unchecked()(enumobj);
        enumobj = core::ptr::null_mut();
        (*(*d3dxfile).lpVtbl).Release.unwrap_unchecked()(d3dxfile);
        d3dxfile = core::ptr::null_mut();

        if list_empty(&raw mut container_list) != 0 {
            hr = E_FAIL;
            break 'body;
        }

        fvf = D3DFVF_XYZ;
        num_faces = 0;
        num_vertices = 0;
        num_materials = 0;
        container_ptr = (container_list.next as *mut u8)
            .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
        while &raw mut (*container_ptr).entry != &raw mut container_list {
            let mesh: *mut ID3DXMesh = (*container_ptr).mesh;
            fvf |= (*(*mesh).lpVtbl).GetFVF.unwrap_unchecked()(mesh);
            num_faces = num_faces.wrapping_add(
                (*(*mesh).lpVtbl).GetNumFaces.unwrap_unchecked()(mesh),
            );
            num_vertices = num_vertices.wrapping_add(
                (*(*mesh).lpVtbl).GetNumVertices.unwrap_unchecked()(mesh),
            );
            num_materials = num_materials.wrapping_add((*container_ptr).num_materials);
            container_ptr = ((*container_ptr).entry.next as *mut u8)
                .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
        }

        hr = D3DXCreateMeshFVF(
            num_faces,
            num_vertices,
            options,
            fvf,
            device,
            &raw mut concat_mesh,
        );
        if hr < 0 {
            break 'body;
        }

        hr = (*(*concat_mesh).lpVtbl).GetDeclaration.unwrap_unchecked()(
            concat_mesh,
            concat_decl.as_mut_ptr(),
        );
        if hr < 0 {
            break 'body;
        }

        concat_vertex_size = D3DXGetDeclVertexSize(
            concat_decl.as_mut_ptr(),
            0,
        ) as DWORD;

        hr = (*(*concat_mesh).lpVtbl).LockVertexBuffer.unwrap_unchecked()(
            concat_mesh,
            0,
            &raw mut concat_vertices as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            break 'body;
        }

        container_ptr = (container_list.next as *mut u8)
            .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
        while &raw mut (*container_ptr).entry != &raw mut container_list {
            let mut mesh_decl: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
            let mesh: *mut ID3DXMesh = (*container_ptr).mesh;
            let num_mesh_vertices: DWORD =
                (*(*mesh).lpVtbl).GetNumVertices.unwrap_unchecked()(mesh);
            let mut mesh_vertex_size: DWORD = 0;
            let mut mesh_vertices: *const BYTE = core::ptr::null();
            let mut i_0: DWORD = 0;

            hr = (*(*mesh).lpVtbl).GetDeclaration.unwrap_unchecked()(
                mesh,
                mesh_decl.as_mut_ptr(),
            );
            if hr < 0 {
                break 'body;
            }

            mesh_vertex_size = D3DXGetDeclVertexSize(
                mesh_decl.as_ptr(),
                0,
            ) as DWORD;

            hr = (*(*mesh).lpVtbl).LockVertexBuffer.unwrap_unchecked()(
                mesh,
                D3DLOCK_READONLY,
                &raw mut mesh_vertices as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                break 'body;
            }

            i_0 = 0;
            while i_0 < num_mesh_vertices {
                let mut j: core::ffi::c_int;
                let mut k: core::ffi::c_int = 1;

                D3DXVec3TransformCoord(
                    concat_vertices as *mut D3DXVECTOR3,
                    mesh_vertices as *mut D3DXVECTOR3,
                    &raw mut (*container_ptr).transform,
                );
                j = 1;
                while concat_decl[j as usize].Stream as core::ffi::c_int
                    != 0xff as core::ffi::c_int
                {
                    if concat_decl[j as usize].Usage as core::ffi::c_int
                        == mesh_decl[k as usize].Usage as core::ffi::c_int
                        && concat_decl[j as usize].UsageIndex as core::ffi::c_int
                            == mesh_decl[k as usize].UsageIndex as core::ffi::c_int
                    {
                        if concat_decl[j as usize].Usage as core::ffi::c_int
                            == D3DDECLUSAGE_NORMAL as core::ffi::c_int
                        {
                            D3DXVec3TransformCoord(
                                concat_vertices.offset(concat_decl[j as usize].Offset as isize)
                                    as *mut D3DXVECTOR3,
                                mesh_vertices.offset(mesh_decl[k as usize].Offset as isize)
                                    as *mut D3DXVECTOR3,
                                &raw mut (*container_ptr).transform,
                            );
                        } else {
                            memcpy(
                                concat_vertices.offset(concat_decl[j as usize].Offset as isize)
                                    as *mut core::ffi::c_void,
                                mesh_vertices.offset(mesh_decl[k as usize].Offset as isize)
                                    as *const core::ffi::c_void,
                                d3dx_decltype_size[mesh_decl[k as usize].Type as usize] as size_t,
                            );
                        }
                        k += 1;
                    }
                    j += 1;
                }
                mesh_vertices = mesh_vertices.offset(mesh_vertex_size as isize);
                concat_vertices = concat_vertices.offset(concat_vertex_size as isize);
                i_0 = i_0.wrapping_add(1);
            }

            (*(*mesh).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(mesh);
            container_ptr = ((*container_ptr).entry.next as *mut u8)
                .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
        }

        (*(*concat_mesh).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(
            concat_mesh,
        );
        concat_vertices = core::ptr::null_mut();

        hr = (*(*concat_mesh).lpVtbl).LockIndexBuffer.unwrap_unchecked()(
            concat_mesh,
            0,
            &raw mut concat_indices,
        );
        if hr < 0 {
            break 'body;
        }

        index_offset = 0;
        container_ptr = (container_list.next as *mut u8)
            .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
        while &raw mut (*container_ptr).entry != &raw mut container_list {
            let mesh: *mut ID3DXMesh = (*container_ptr).mesh;
            let mut mesh_indices: *const core::ffi::c_void = core::ptr::null();
            let num_mesh_faces: DWORD =
                (*(*mesh).lpVtbl).GetNumFaces.unwrap_unchecked()(mesh);
            let mut i_1: DWORD = 0;

            hr = (*(*mesh).lpVtbl).LockIndexBuffer.unwrap_unchecked()(
                mesh,
                D3DLOCK_READONLY,
                &raw mut mesh_indices as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                break 'body;
            }

            if (options & D3DXMESH_32BIT) != 0 {
                let mut dest: *mut DWORD = concat_indices as *mut DWORD;
                let mut src: *const DWORD = mesh_indices as *const DWORD;
                i_1 = 0;
                while i_1 < num_mesh_faces.wrapping_mul(3) {
                    *dest = index_offset.wrapping_add(*src);
                    dest = dest.add(1);
                    src = src.add(1);
                    i_1 = i_1.wrapping_add(1);
                }
                concat_indices = dest as *mut core::ffi::c_void;
            } else {
                let mut dest: *mut WORD = concat_indices as *mut WORD;
                let mut src: *const WORD = mesh_indices as *const WORD;
                i_1 = 0;
                while i_1 < num_mesh_faces.wrapping_mul(3) {
                    *dest = index_offset.wrapping_add(*src as DWORD) as WORD;
                    dest = dest.add(1);
                    src = src.add(1);
                    i_1 = i_1.wrapping_add(1);
                }
                concat_indices = dest as *mut core::ffi::c_void;
            }
            (*(*mesh).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(mesh);

            index_offset = index_offset.wrapping_add(
                num_mesh_faces.wrapping_mul(3),
            );
            container_ptr = ((*container_ptr).entry.next as *mut u8)
                .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
        }

        (*(*concat_mesh).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(
            concat_mesh,
        );
        concat_indices = core::ptr::null_mut();

        if num_materials != 0 {
            let mut concat_attrib_buffer: *mut DWORD = core::ptr::null_mut();
            let mut offset: DWORD = 0;

            hr = (*(*concat_mesh).lpVtbl).LockAttributeBuffer.unwrap_unchecked()(
                concat_mesh,
                0,
                &raw mut concat_attrib_buffer,
            );
            if hr < 0 {
                break 'body;
            }

            container_ptr = (container_list.next as *mut u8)
                .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
            while &raw mut (*container_ptr).entry != &raw mut container_list {
                let mesh: *mut ID3DXMesh = (*container_ptr).mesh;
                let mut mesh_attrib_buffer: *const DWORD = core::ptr::null();
                let mut count: DWORD =
                    (*(*mesh).lpVtbl).GetNumFaces.unwrap_unchecked()(mesh);

                hr = (*(*mesh).lpVtbl).LockAttributeBuffer.unwrap_unchecked()(
                    mesh,
                    D3DLOCK_READONLY,
                    &raw mut mesh_attrib_buffer as *mut *mut DWORD,
                );
                if hr < 0 {
                    (*(*concat_mesh).lpVtbl).UnlockAttributeBuffer.unwrap_unchecked()(
                        concat_mesh,
                    );
                    break 'body;
                }

                while count != 0 {
                    count = count.wrapping_sub(1);
                    *concat_attrib_buffer = offset.wrapping_add(*mesh_attrib_buffer);
                    concat_attrib_buffer = concat_attrib_buffer.add(1);
                    mesh_attrib_buffer = mesh_attrib_buffer.add(1);
                }

                (*(*mesh).lpVtbl).UnlockAttributeBuffer.unwrap_unchecked()(mesh);
                offset = offset.wrapping_add((*container_ptr).num_materials);
                container_ptr = ((*container_ptr).entry.next as *mut u8)
                    .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
            }
            (*(*concat_mesh).lpVtbl).UnlockAttributeBuffer.unwrap_unchecked()(
                concat_mesh,
            );
        }

        if !materials_out.is_null() || !effects_out.is_null() {
            let mut out_ptr: *mut D3DXMATERIAL = core::ptr::null_mut();
            if num_materials == 0 {
                hr = D3DXCreateBuffer(
                    core::mem::size_of::<D3DXMATERIAL>() as DWORD,
                    &raw mut materials,
                );
                if hr < 0 {
                    break 'body;
                }

                out_ptr = ID3DXBuffer_GetBufferPointer(materials) as *mut D3DXMATERIAL;
                (*out_ptr).MatD3D.Diffuse.r = 0.5f32;
                (*out_ptr).MatD3D.Diffuse.g = 0.5f32;
                (*out_ptr).MatD3D.Diffuse.b = 0.5f32;
                (*out_ptr).MatD3D.Specular.r = 0.5f32;
                (*out_ptr).MatD3D.Specular.g = 0.5f32;
                (*out_ptr).MatD3D.Specular.b = 0.5f32;
            } else {
                let mut buffer_size: DWORD = (num_materials as usize)
                    .wrapping_mul(core::mem::size_of::<D3DXMATERIAL>() as usize)
                    as DWORD;
                let mut strings_out_ptr: *mut core::ffi::c_char = core::ptr::null_mut();

                container_ptr = (container_list.next as *mut u8)
                    .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                while &raw mut (*container_ptr).entry != &raw mut container_list {
                    if !(*container_ptr).materials.is_null() {
                        let mut i_2: DWORD = 0;
                        let mut in_ptr: *const D3DXMATERIAL =
                            ID3DXBuffer_GetBufferPointer((*container_ptr).materials)
                                as *const D3DXMATERIAL;
                        i_2 = 0;
                        while i_2 < (*container_ptr).num_materials {
                            if !(*in_ptr).pTextureFilename.is_null() {
                                buffer_size = buffer_size.wrapping_add(
                                    (strlen((*in_ptr).pTextureFilename) as DWORD)
                                        .wrapping_add(1 as DWORD),
                                );
                            }
                            in_ptr = in_ptr.add(1);
                            i_2 = i_2.wrapping_add(1);
                        }
                    }
                    container_ptr = ((*container_ptr).entry.next as *mut u8)
                        .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                }

                hr = D3DXCreateBuffer(buffer_size, &raw mut materials);
                if hr < 0 {
                    break 'body;
                }
                out_ptr = ID3DXBuffer_GetBufferPointer(materials) as *mut D3DXMATERIAL;
                strings_out_ptr = out_ptr.add(num_materials as usize) as *mut core::ffi::c_char;

                container_ptr = (container_list.next as *mut u8)
                    .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                while &raw mut (*container_ptr).entry != &raw mut container_list {
                    if !(*container_ptr).materials.is_null() {
                        let mut i_3: DWORD = 0;
                        let mut in_ptr_0: *const D3DXMATERIAL =
                            ID3DXBuffer_GetBufferPointer((*container_ptr).materials)
                                as *const D3DXMATERIAL;
                        i_3 = 0;
                        while i_3 < (*container_ptr).num_materials {
                            (*out_ptr).MatD3D = (*in_ptr_0).MatD3D;
                            if !(*in_ptr_0).pTextureFilename.is_null() {
                                (*out_ptr).pTextureFilename = strings_out_ptr;
                                strcpy(
                                    (*out_ptr).pTextureFilename,
                                    (*in_ptr_0).pTextureFilename,
                                );
                                strings_out_ptr = strings_out_ptr.offset(
                                    (strlen((*in_ptr_0).pTextureFilename) as isize)
                                        .wrapping_add(1 as isize),
                                );
                            }
                            in_ptr_0 = in_ptr_0.add(1);
                            out_ptr = out_ptr.add(1);
                            i_3 = i_3.wrapping_add(1);
                        }
                    }
                    container_ptr = ((*container_ptr).entry.next as *mut u8)
                        .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                }
            }
        }

        if num_materials == 0 {
            num_materials = 1;
        }

        if !effects_out.is_null() {
            generate_effects(materials, num_materials, &raw mut effects);
            if materials_out.is_null() {
                ID3DXBuffer_Release(materials);
                materials = core::ptr::null_mut();
            }
        }

        if !adjacency_out.is_null() {
            if list_next(
                &raw mut container_list,
                list_head(&raw mut container_list),
            )
            .is_null()
            {
                container_ptr = (list_head(&raw mut container_list) as *mut u8)
                    .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                adjacency = (*container_ptr).adjacency;
                (*container_ptr).adjacency = core::ptr::null_mut();
            } else {
                let mut offset_0: DWORD = 0;
                let mut out_ptr_0: *mut DWORD = core::ptr::null_mut();

                hr = D3DXCreateBuffer(
                    ((num_faces.wrapping_mul(3) as usize)
                        .wrapping_mul(core::mem::size_of::<DWORD>())) as DWORD,
                    &raw mut adjacency,
                );
                if hr < 0 {
                    break 'body;
                }

                out_ptr_0 = ID3DXBuffer_GetBufferPointer(adjacency) as *mut DWORD;
                container_ptr = (container_list.next as *mut u8)
                    .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                while &raw mut (*container_ptr).entry != &raw mut container_list {
                    let mut i_4: DWORD = 0;
                    let count: DWORD = (3 as DWORD).wrapping_mul(
                        (*(*(*container_ptr).mesh).lpVtbl)
                            .GetNumFaces
                            .unwrap_unchecked()((*container_ptr).mesh),
                    );
                    let mut in_ptr_1: *mut DWORD =
                        ID3DXBuffer_GetBufferPointer((*container_ptr).adjacency) as *mut DWORD;

                    i_4 = 0;
                    while i_4 < count {
                        *out_ptr_0 = offset_0.wrapping_add(*in_ptr_1);
                        out_ptr_0 = out_ptr_0.add(1);
                        in_ptr_1 = in_ptr_1.add(1);
                        i_4 = i_4.wrapping_add(1);
                    }
                    offset_0 = offset_0.wrapping_add(count);
                    container_ptr = ((*container_ptr).entry.next as *mut u8)
                        .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
                }
            }
        }

        *mesh_out = concat_mesh;
        if !adjacency_out.is_null() {
            *adjacency_out = adjacency;
        }
        if !materials_out.is_null() {
            *materials_out = materials;
        }
        if !effects_out.is_null() {
            *effects_out = effects;
        }
        if !num_materials_out.is_null() {
            *num_materials_out = num_materials;
        }

        hr = D3D_OK;
    }

    if !concat_indices.is_null() {
        (*(*concat_mesh).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(
            concat_mesh,
        );
    }
    if !concat_vertices.is_null() {
        (*(*concat_mesh).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(
            concat_mesh,
        );
    }
    if !filedata.is_null() {
        (*(*filedata).lpVtbl).Release.unwrap_unchecked()(filedata);
    }
    if !enumobj.is_null() {
        (*(*enumobj).lpVtbl).Release.unwrap_unchecked()(enumobj);
    }
    if !d3dxfile.is_null() {
        (*(*d3dxfile).lpVtbl).Release.unwrap_unchecked()(d3dxfile);
    }
    if hr < 0 {
        if !concat_mesh.is_null() {
            IUnknown_Release(concat_mesh);
        }
        if !materials.is_null() {
            ID3DXBuffer_Release(materials);
        }
        if !effects.is_null() {
            ID3DXBuffer_Release(effects);
        }
        if !adjacency.is_null() {
            ID3DXBuffer_Release(adjacency);
        }
    }

    container_ptr = (container_list.next as *mut u8)
        .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
    next_container_ptr = ((*container_ptr).entry.next as *mut u8)
        .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
    while &raw mut (*container_ptr).entry != &raw mut container_list {
        if !(*container_ptr).mesh.is_null() {
            IUnknown_Release((*container_ptr).mesh);
        }
        if !(*container_ptr).adjacency.is_null() {
            ID3DXBuffer_Release((*container_ptr).adjacency);
        }
        if !(*container_ptr).materials.is_null() {
            ID3DXBuffer_Release((*container_ptr).materials);
        }
        if !(*container_ptr).effects.is_null() {
            ID3DXBuffer_Release((*container_ptr).effects);
        }
        free(container_ptr as *mut core::ffi::c_void);
        container_ptr = next_container_ptr;
        next_container_ptr = ((*container_ptr).entry.next as *mut u8)
            .sub(core::mem::offset_of!(mesh_container, entry)) as *mut mesh_container;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreatePolygon(
    device: *mut IDirect3DDevice9,
    length: FLOAT,
    sides: UINT,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut polygon: *mut ID3DXMesh = core::ptr::null_mut();
    let mut vertices: *mut vertex = core::ptr::null_mut();
    let mut faces: *mut [WORD; 3] = core::ptr::null_mut();
    let mut adjacency_buf: *mut [DWORD; 3] = core::ptr::null_mut();
    let mut angle: FLOAT;
    let mut scale: FLOAT;
    let mut i: UINT;

    if device.is_null() || length < 0.0f32 || sides < 3 as UINT || mesh.is_null() {
        return D3DERR_INVALIDCALL as HRESULT;
    }

    hr = D3DXCreateMeshFVF(
        sides as DWORD,
        (sides as DWORD).wrapping_add(1 as DWORD),
        D3DXMESH_MANAGED as DWORD,
        (D3DFVF_XYZ | D3DFVF_NORMAL) as DWORD,
        device,
        &raw mut polygon,
    );
    if hr < 0 as HRESULT {
        return hr;
    }

    hr = (*(*polygon).lpVtbl)
        .LockVertexBuffer
        .unwrap_unchecked()(
        polygon,
        0 as DWORD,
        &raw mut vertices as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 as HRESULT {
        (*(*polygon).lpVtbl)
            .Release
            .unwrap_unchecked()(polygon);
        return hr;
    }

    hr = (*(*polygon).lpVtbl)
        .LockIndexBuffer
        .unwrap_unchecked()(
        polygon,
        0 as DWORD,
        &raw mut faces as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 as HRESULT {
        (*(*polygon).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(polygon);
        (*(*polygon).lpVtbl)
            .Release
            .unwrap_unchecked()(polygon);
        return hr;
    }

    angle = (D3DX_PI as FLOAT) / (sides as FLOAT);
    scale = 0.5f32 * length / sinf(angle);
    angle *= 2.0f32;

    (*vertices.offset(0 as isize)).position.x = 0.0f32;
    (*vertices.offset(0 as isize)).position.y = 0.0f32;
    (*vertices.offset(0 as isize)).position.z = 0.0f32;
    (*vertices.offset(0 as isize)).normal.x = 0.0f32;
    (*vertices.offset(0 as isize)).normal.y = 0.0f32;
    (*vertices.offset(0 as isize)).normal.z = 1.0f32;

    i = 0 as UINT;
    while i < sides {
        (*vertices.offset(i.wrapping_add(1 as UINT) as isize)).position.x =
            cosf(angle * i as FLOAT) * scale;
        (*vertices.offset(i.wrapping_add(1 as UINT) as isize)).position.y =
            sinf(angle * i as FLOAT) * scale;
        (*vertices.offset(i.wrapping_add(1 as UINT) as isize)).position.z = 0.0f32;
        (*vertices.offset(i.wrapping_add(1 as UINT) as isize)).normal.x = 0.0f32;
        (*vertices.offset(i.wrapping_add(1 as UINT) as isize)).normal.y = 0.0f32;
        (*vertices.offset(i.wrapping_add(1 as UINT) as isize)).normal.z = 1.0f32;

        (*faces.offset(i as isize))[0 as usize] = 0 as WORD;
        (*faces.offset(i as isize))[1 as usize] =
            i.wrapping_add(1 as UINT) as WORD;
        (*faces.offset(i as isize))[2 as usize] =
            i.wrapping_add(2 as UINT) as WORD;
        i = i.wrapping_add(1);
    }

    (*faces.offset(sides.wrapping_sub(1 as UINT) as isize))
        [2 as usize] = 1 as WORD;

    (*(*polygon).lpVtbl)
        .UnlockVertexBuffer
        .unwrap_unchecked()(polygon);
    (*(*polygon).lpVtbl)
        .UnlockIndexBuffer
        .unwrap_unchecked()(polygon);

    if !adjacency.is_null() {
        hr = D3DXCreateBuffer(
            (sides as usize)
                .wrapping_mul(core::mem::size_of::<DWORD>())
                .wrapping_mul(3 as usize) as DWORD,
            adjacency as *mut *mut ID3DXBuffer,
        );
        if hr < 0 as HRESULT {
            (*(*polygon).lpVtbl)
                .Release
                .unwrap_unchecked()(polygon);
            return hr;
        }

        adjacency_buf = ID3DXBuffer_GetBufferPointer(*adjacency) as *mut _;
        i = 0 as UINT;
        while i < sides {
            (*adjacency_buf.offset(i as isize))[0 as usize] =
                i.wrapping_sub(1 as UINT) as DWORD;
            (*adjacency_buf.offset(i as isize))[1 as usize] =
                !(0 as DWORD);
            (*adjacency_buf.offset(i as isize))[2 as usize] =
                i.wrapping_add(1 as UINT) as DWORD;
            i = i.wrapping_add(1);
        }
        (*adjacency_buf.offset(0 as isize))[0 as usize] =
            sides.wrapping_sub(1 as UINT) as DWORD;
        (*adjacency_buf.offset(sides.wrapping_sub(1 as UINT) as isize))
            [2 as usize] = 0 as DWORD;
    }

    *mesh = polygon as *mut ID3DXMesh;

    return D3D_OK as HRESULT;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateBox(
    device: *mut IDirect3DDevice9,
    width: f32,
    height: f32,
    depth: f32,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut box_0: *mut ID3DXMesh;
    let mut vertices: *mut vertex;
    let mut faces: *mut [WORD; 3];
    let mut adjacency_buf: *mut DWORD;
    let mut i: ::core::ffi::c_uint;
    let mut face: ::core::ffi::c_uint;
    static unit_box: [D3DXVECTOR3; 24] = [
        D3DXVECTOR3 { x: -0.5f32, y: -0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: -0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: 0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: 0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: 0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: 0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: 0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: 0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: 0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: 0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: -0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: -0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: -0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: -0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: -0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: -0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: -0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: -0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: 0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: 0.5f32, z: 0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: -0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: -0.5f32, y: 0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: 0.5f32, z: -0.5f32 },
        D3DXVECTOR3 { x: 0.5f32, y: -0.5f32, z: -0.5f32 },
    ];
    static normals: [D3DXVECTOR3; 6] = [
        D3DXVECTOR3 { x: -1.0f32, y: 0.0f32, z: 0.0f32 },
        D3DXVECTOR3 { x: 0.0f32, y: 1.0f32, z: 0.0f32 },
        D3DXVECTOR3 { x: 1.0f32, y: 0.0f32, z: 0.0f32 },
        D3DXVECTOR3 { x: 0.0f32, y: -1.0f32, z: 0.0f32 },
        D3DXVECTOR3 { x: 0.0f32, y: 0.0f32, z: 1.0f32 },
        D3DXVECTOR3 { x: 0.0f32, y: 0.0f32, z: -1.0f32 },
    ];
    static adjacency_table: [DWORD; 36] = [
        6 as DWORD, 9 as DWORD, 1 as DWORD, 2 as DWORD, 10 as DWORD, 0 as DWORD, 1 as DWORD, 9 as DWORD, 3 as DWORD, 4 as DWORD, 10 as DWORD, 2 as DWORD,
        3 as DWORD, 8 as DWORD, 5 as DWORD, 7 as DWORD, 11 as DWORD, 4 as DWORD, 0 as DWORD, 11 as DWORD, 7 as DWORD, 5 as DWORD, 8 as DWORD, 6 as DWORD,
        7 as DWORD, 4 as DWORD, 9 as DWORD, 2 as DWORD, 0 as DWORD, 8 as DWORD, 1 as DWORD, 3 as DWORD, 11 as DWORD, 5 as DWORD, 6 as DWORD, 10 as DWORD,
    ];

    if device.is_null() || width < 0.0f32 || height < 0.0f32 || depth < 0.0f32 || mesh.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXCreateMeshFVF(
        12 as DWORD,
        24 as DWORD,
        D3DXMESH_MANAGED as DWORD,
        (D3DFVF_XYZ | D3DFVF_NORMAL) as DWORD,
        device,
        &raw mut box_0,
    );
    if hr < 0 {
        return hr;
    }

    hr = (*(*box_0).lpVtbl)
        .LockVertexBuffer
        .unwrap_unchecked()(
        box_0,
        0 as DWORD,
        &raw mut vertices as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        (*(*box_0).lpVtbl)
            .Release
            .unwrap_unchecked()(box_0);
        return hr;
    }

    hr = (*(*box_0).lpVtbl)
        .LockIndexBuffer
        .unwrap_unchecked()(
        box_0,
        0 as DWORD,
        &raw mut faces as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        (*(*box_0).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(box_0);
        (*(*box_0).lpVtbl)
            .Release
            .unwrap_unchecked()(box_0);
        return hr;
    }

    i = 0;
    while i < 24 {
        (*vertices.offset(i as isize)).position.x = width * unit_box[i as usize].x;
        (*vertices.offset(i as isize)).position.y = height * unit_box[i as usize].y;
        (*vertices.offset(i as isize)).position.z = depth * unit_box[i as usize].z;
        (*vertices.offset(i as isize)).normal.x = normals[(i / 4) as usize].x;
        (*vertices.offset(i as isize)).normal.y = normals[(i / 4) as usize].y;
        (*vertices.offset(i as isize)).normal.z = normals[(i / 4) as usize].z;
        i = i.wrapping_add(1);
    }

    face = 0;
    i = 0;
    while i < 12 {
        let fresh_a = face;
        face = face.wrapping_add(1);
        (*faces.offset(i as isize))[0] = fresh_a as WORD;
        let fresh_b = face;
        face = face.wrapping_add(1);
        (*faces.offset(i as isize))[1] = fresh_b as WORD;
        (*faces.offset(i as isize))[2] =
            (if i % 2 != 0 {
                face.wrapping_sub(4)
            } else {
                face
            }) as WORD;
        i = i.wrapping_add(1);
    }

    (*(*box_0).lpVtbl)
        .UnlockIndexBuffer
        .unwrap_unchecked()(box_0);
    (*(*box_0).lpVtbl)
        .UnlockVertexBuffer
        .unwrap_unchecked()(box_0);

    if !adjacency.is_null() {
        hr = D3DXCreateBuffer(
            ::core::mem::size_of::<[DWORD; 36]>() as DWORD,
            adjacency as *mut *mut ID3DXBuffer,
        );
        if hr < 0 {
            (*(*box_0).lpVtbl)
                .Release
                .unwrap_unchecked()(box_0);
            return hr;
        }

        adjacency_buf = ID3DXBuffer_GetBufferPointer(*adjacency) as *mut DWORD;
        memcpy(
            adjacency_buf as *mut ::core::ffi::c_void,
            ::core::ptr::addr_of!(adjacency_table) as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[DWORD; 36]>() as size_t,
        );
    }

    *mesh = box_0 as *mut ID3DXMesh;

    return D3D_OK;
}
unsafe extern "C" fn free_sincos_table(sincos_table: *mut sincos_table) {
    free((*sincos_table).cos as *mut core::ffi::c_void);
    free((*sincos_table).sin as *mut core::ffi::c_void);
}
unsafe extern "C" fn compute_sincos_table(sincos_table: *mut sincos_table, angle_start: f32, angle_step: f32, n: i32) -> BOOL {
    let mut angle: f32;
    let mut i: i32;
    (*sincos_table).sin = malloc((n as usize) * core::mem::size_of::<f32>()) as *mut f32;
    if (*sincos_table).sin.is_null() {
        return (FALSE) as BOOL;
    }
    (*sincos_table).cos = malloc((n as usize) * core::mem::size_of::<f32>()) as *mut f32;
    if (*sincos_table).cos.is_null() {
        free((*sincos_table).sin as *mut core::ffi::c_void);
        return (FALSE) as BOOL;
    }

    angle = angle_start;
    i = 0;
    while i < n {
        *(*sincos_table).sin.offset(i as isize) = sinf(angle);
        *(*sincos_table).cos.offset(i as isize) = cosf(angle);
        angle += angle_step;
        i += 1;
    }

    return (TRUE) as BOOL;
}
unsafe extern "C" fn vertex_index(slices: UINT, slice: i32, stack: i32) -> WORD {
    (stack as UINT)
        .wrapping_mul(slices)
        .wrapping_add(slice as UINT)
        .wrapping_add(1 as UINT) as WORD
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateSphere(
    device: *mut IDirect3DDevice9,
    radius: f32,
    slices: UINT,
    stacks: UINT,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut number_of_vertices: DWORD = 0;
    let mut number_of_faces: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut sphere: *mut ID3DXMesh = core::ptr::null_mut::<ID3DXMesh>();
    let mut vertices: *mut vertex = core::ptr::null_mut::<vertex>();
    let mut faces: *mut face = core::ptr::null_mut::<face>();
    let mut phi_step: f32 = 0.0;
    let mut phi_start: f32 = 0.0;
    let mut phi: sincos_table = sincos_table {
        sin: core::ptr::null_mut::<f32>(),
        cos: core::ptr::null_mut::<f32>(),
    };
    let mut theta_step: f32 = 0.0;
    let mut theta: f32 = 0.0;
    let mut sin_theta: f32 = 0.0;
    let mut cos_theta: f32 = 0.0;
    let mut vertex: DWORD = 0;
    let mut face: DWORD = 0;
    let mut stack: DWORD = 0;
    let mut slice: DWORD = 0;

    if device.is_null()
        || radius < 0.0f32
        || slices < 2 as UINT
        || stacks < 2 as UINT
        || mesh.is_null()
    {
        return D3DERR_INVALIDCALL;
    }

    number_of_vertices = (2 as UINT).wrapping_add(
        slices.wrapping_mul(stacks.wrapping_sub(1 as UINT)),
    ) as DWORD;
    number_of_faces = (2 as UINT).wrapping_mul(slices).wrapping_add(
        stacks
            .wrapping_sub(2 as UINT)
            .wrapping_mul((2 as UINT).wrapping_mul(slices)),
    ) as DWORD;

    hr = D3DXCreateMeshFVF(
        number_of_faces,
        number_of_vertices,
        D3DXMESH_MANAGED as DWORD,
        (D3DFVF_XYZ | D3DFVF_NORMAL) as DWORD,
        device,
        core::ptr::addr_of_mut!(sphere),
    );
    if hr < 0 {
        return hr;
    }

    hr = (*(*sphere).lpVtbl)
        .LockVertexBuffer
        .unwrap_unchecked()(
        sphere,
        0 as DWORD,
        core::ptr::addr_of_mut!(vertices) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        (*(*sphere).lpVtbl)
            .Release
            .unwrap_unchecked()(sphere);
        return hr;
    }

    hr = (*(*sphere).lpVtbl)
        .LockIndexBuffer
        .unwrap_unchecked()(
        sphere,
        0 as DWORD,
        core::ptr::addr_of_mut!(faces) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        (*(*sphere).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(sphere);
        (*(*sphere).lpVtbl)
            .Release
            .unwrap_unchecked()(sphere);
        return hr;
    }

    /* phi = angle on xz plane wrt z axis */
    phi_step = -2.0f32 * D3DX_PI / slices as f32;
    phi_start = D3DX_PI / 2.0f32;

    if compute_sincos_table(core::ptr::addr_of_mut!(phi), phi_start, phi_step, slices as i32) == 0
    {
        (*(*sphere).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(sphere);
        (*(*sphere).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(sphere);
        (*(*sphere).lpVtbl)
            .Release
            .unwrap_unchecked()(sphere);
        return E_OUTOFMEMORY;
    }

    /* theta = angle on xy plane wrt x axis */
    theta_step = (D3DX_PI / stacks as FLOAT) as f32;
    theta = theta_step;

    vertex = 0 as DWORD;
    face = 0 as DWORD;

    (*vertices.offset(vertex as isize)).normal.x = 0.0f32;
    (*vertices.offset(vertex as isize)).normal.y = 0.0f32;
    (*vertices.offset(vertex as isize)).normal.z = 1.0f32;
    (*vertices.offset(vertex as isize)).position.x = 0.0f32;
    (*vertices.offset(vertex as isize)).position.y = 0.0f32;
    (*vertices.offset(vertex as isize)).position.z = radius;
    vertex = vertex.wrapping_add(1);

    stack = 0 as DWORD;
    while stack < stacks.wrapping_sub(1 as UINT) {
        sin_theta = sinf(theta);
        cos_theta = cosf(theta);

        slice = 0 as DWORD;
        while slice < slices {
            (*vertices.offset(vertex as isize)).normal.x =
                sin_theta * *phi.cos.offset(slice as isize);
            (*vertices.offset(vertex as isize)).normal.y =
                sin_theta * *phi.sin.offset(slice as isize);
            (*vertices.offset(vertex as isize)).normal.z = cos_theta;
            (*vertices.offset(vertex as isize)).position.x =
                radius * sin_theta * *phi.cos.offset(slice as isize);
            (*vertices.offset(vertex as isize)).position.y =
                radius * sin_theta * *phi.sin.offset(slice as isize);
            (*vertices.offset(vertex as isize)).position.z = radius * cos_theta;
            vertex = vertex.wrapping_add(1);

            if slice > 0 as DWORD {
                if stack == 0 as DWORD {
                    /* top stack is triangle fan */
                    (*faces.offset(face as isize))[0 as usize] =
                        0 as WORD;
                    (*faces.offset(face as isize))[1 as usize] =
                        slice.wrapping_add(1 as DWORD) as WORD;
                    (*faces.offset(face as isize))[2 as usize] =
                        slice as WORD;
                    face = face.wrapping_add(1);
                } else {
                    /* stacks in between top and bottom are quad strips */
                    (*faces.offset(face as isize))[0 as usize] =
                        vertex_index(
                            slices,
                            slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                            stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                        );
                    (*faces.offset(face as isize))[1 as usize] =
                        vertex_index(
                            slices,
                            slice as ::core::ffi::c_int,
                            stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                        );
                    (*faces.offset(face as isize))[2 as usize] =
                        vertex_index(
                            slices,
                            slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                            stack as ::core::ffi::c_int,
                        );
                    face = face.wrapping_add(1);

                    (*faces.offset(face as isize))[0 as usize] =
                        vertex_index(
                            slices,
                            slice as ::core::ffi::c_int,
                            stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                        );
                    (*faces.offset(face as isize))[1 as usize] =
                        vertex_index(
                            slices,
                            slice as ::core::ffi::c_int,
                            stack as ::core::ffi::c_int,
                        );
                    (*faces.offset(face as isize))[2 as usize] =
                        vertex_index(
                            slices,
                            slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                            stack as ::core::ffi::c_int,
                        );
                    face = face.wrapping_add(1);
                }
            }
            slice = slice.wrapping_add(1);
        }

        theta += theta_step;

        if stack == 0 as DWORD {
            (*faces.offset(face as isize))[0 as usize] =
                0 as WORD;
            (*faces.offset(face as isize))[1 as usize] =
                1 as WORD;
            (*faces.offset(face as isize))[2 as usize] = slice as WORD;
            face = face.wrapping_add(1);
        } else {
            (*faces.offset(face as isize))[0 as usize] =
                vertex_index(
                    slices,
                    slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                    stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                );
            (*faces.offset(face as isize))[1 as usize] =
                vertex_index(
                    slices,
                    0 as ::core::ffi::c_int,
                    stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                );
            (*faces.offset(face as isize))[2 as usize] =
                vertex_index(
                    slices,
                    slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                    stack as ::core::ffi::c_int,
                );
            face = face.wrapping_add(1);

            (*faces.offset(face as isize))[0 as usize] =
                vertex_index(
                    slices,
                    0 as ::core::ffi::c_int,
                    stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                );
            (*faces.offset(face as isize))[1 as usize] =
                vertex_index(
                    slices,
                    0 as ::core::ffi::c_int,
                    stack as ::core::ffi::c_int,
                );
            (*faces.offset(face as isize))[2 as usize] =
                vertex_index(
                    slices,
                    slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                    stack as ::core::ffi::c_int,
                );
            face = face.wrapping_add(1);
        }
        stack = stack.wrapping_add(1);
    }

    (*vertices.offset(vertex as isize)).position.x = 0.0f32;
    (*vertices.offset(vertex as isize)).position.y = 0.0f32;
    (*vertices.offset(vertex as isize)).position.z = -radius;
    (*vertices.offset(vertex as isize)).normal.x = 0.0f32;
    (*vertices.offset(vertex as isize)).normal.y = 0.0f32;
    (*vertices.offset(vertex as isize)).normal.z = -1.0f32;

    /* bottom stack is triangle fan */
    slice = 1 as DWORD;
    while slice < slices {
        (*faces.offset(face as isize))[0 as usize] =
            vertex_index(
                slices,
                slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
                stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
            );
        (*faces.offset(face as isize))[1 as usize] =
            vertex_index(
                slices,
                slice as ::core::ffi::c_int,
                stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
            );
        (*faces.offset(face as isize))[2 as usize] = vertex as WORD;
        face = face.wrapping_add(1);
        slice = slice.wrapping_add(1);
    }

    (*faces.offset(face as isize))[0 as usize] =
        vertex_index(
            slices,
            slice.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
            stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
        );
    (*faces.offset(face as isize))[1 as usize] =
        vertex_index(
            slices,
            0 as ::core::ffi::c_int,
            stack.wrapping_sub(1 as DWORD) as ::core::ffi::c_int,
        );
    (*faces.offset(face as isize))[2 as usize] = vertex as WORD;

    free_sincos_table(core::ptr::addr_of_mut!(phi));
    (*(*sphere).lpVtbl)
        .UnlockIndexBuffer
        .unwrap_unchecked()(sphere);
    (*(*sphere).lpVtbl)
        .UnlockVertexBuffer
        .unwrap_unchecked()(sphere);

    if !adjacency.is_null() {
        hr = D3DXCreateBuffer(
            (number_of_faces as usize)
                .wrapping_mul(core::mem::size_of::<DWORD>())
                .wrapping_mul(3 as usize) as DWORD,
            adjacency,
        );
        if hr < 0 {
            (*(*sphere).lpVtbl)
                .Release
                .unwrap_unchecked()(sphere);
            return hr;
        }

        hr = (*(*sphere).lpVtbl)
            .GenerateAdjacency
            .unwrap_unchecked()(
            sphere,
            0.0f32,
            (*(**adjacency).lpVtbl)
                .GetBufferPointer
                .unwrap_unchecked()(*adjacency) as *mut DWORD,
        );
        if hr < 0 {
            (*(**adjacency).lpVtbl)
                .Release
                .unwrap_unchecked()(*adjacency);
            (*(*sphere).lpVtbl)
                .Release
                .unwrap_unchecked()(sphere);
            return hr;
        }
    }

    *mesh = sphere as *mut ID3DXMesh;

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCylinder(
    device: *mut IDirect3DDevice9,
    radius1: f32,
    radius2: f32,
    length: f32,
    slices: UINT,
    stacks: UINT,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut number_of_vertices: DWORD = 0;
    let mut number_of_faces: DWORD = 0;
    let mut hr: HRESULT = 0;
    let mut cylinder: *mut ID3DXMesh = core::ptr::null_mut();
    let mut vertices: *mut vertex = core::ptr::null_mut();
    let mut faces: *mut face = core::ptr::null_mut();
    let mut theta_step: f32 = 0.0;
    let mut theta_start: f32 = 0.0;
    let mut theta: sincos_table = sincos_table {
        sin: core::ptr::null_mut(),
        cos: core::ptr::null_mut(),
    };
    let mut delta_radius: f32 = 0.0;
    let mut radius: f32 = 0.0;
    let mut radius_step: f32 = 0.0;
    let mut z: f32 = 0.0;
    let mut z_step: f32 = 0.0;
    let mut z_normal: f32 = 0.0;
    let mut vertex: DWORD = 0;
    let mut face: DWORD = 0;
    let mut slice: DWORD = 0;
    let mut stack: DWORD = 0;

    if device.is_null()
        || radius1 < 0.0f32
        || radius2 < 0.0f32
        || length < 0.0f32
        || slices < 2
        || stacks < 1
        || mesh.is_null()
    {
        return D3DERR_INVALIDCALL;
    }

    number_of_vertices = (2 as UINT)
        .wrapping_add(slices.wrapping_mul((3 as UINT).wrapping_add(stacks)))
        as DWORD;
    number_of_faces = (2 as UINT)
        .wrapping_mul(slices)
        .wrapping_add(stacks.wrapping_mul((2 as UINT).wrapping_mul(slices)))
        as DWORD;

    hr = D3DXCreateMeshFVF(
        number_of_faces,
        number_of_vertices,
        D3DXMESH_MANAGED as DWORD,
        (D3DFVF_XYZ as DWORD) | (D3DFVF_NORMAL as DWORD),
        device,
        &raw mut cylinder,
    );
    if hr < 0 {
        return hr;
    }

    hr = (*(*cylinder).lpVtbl).LockVertexBuffer.unwrap_unchecked()(
        cylinder,
        0 as DWORD,
        &raw mut vertices as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        (*(*cylinder).lpVtbl).Release.unwrap_unchecked()(cylinder);
        return hr;
    }

    hr = (*(*cylinder).lpVtbl).LockIndexBuffer.unwrap_unchecked()(
        cylinder,
        0 as DWORD,
        &raw mut faces as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        (*(*cylinder).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(cylinder);
        (*(*cylinder).lpVtbl).Release.unwrap_unchecked()(cylinder);
        return hr;
    }

    /* theta = angle on xy plane wrt x axis */
    theta_step = -2.0f32 * (D3DX_PI as f32) / slices as f32;
    theta_start = (D3DX_PI as f32) / 2.0f32;

    if compute_sincos_table(&raw mut theta, theta_start, theta_step, slices as i32) == 0 {
        (*(*cylinder).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(cylinder);
        (*(*cylinder).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(cylinder);
        (*(*cylinder).lpVtbl).Release.unwrap_unchecked()(cylinder);
        return E_OUTOFMEMORY;
    }

    vertex = 0 as DWORD;
    face = 0 as DWORD;

    delta_radius = radius1 - radius2;
    radius = radius1;
    radius_step = delta_radius / stacks as f32;

    z = -length / (2 as f32);
    z_step = length / stacks as f32;
    z_normal = delta_radius / length;
    if isnan(z_normal as f64) != 0 {
        z_normal = 0.0f32;
    }

    (*vertices.add(vertex as usize)).normal.x = 0.0f32;
    (*vertices.add(vertex as usize)).normal.y = 0.0f32;
    (*vertices.add(vertex as usize)).normal.z = -1.0f32;
    (*vertices.add(vertex as usize)).position.x = 0.0f32;
    (*vertices.add(vertex as usize)).position.y = 0.0f32;
    (*vertices.add(vertex as usize)).position.z = z;
    vertex = vertex.wrapping_add(1);

    slice = 0 as DWORD;
    while slice < slices {
        (*vertices.add(vertex as usize)).normal.x = 0.0f32;
        (*vertices.add(vertex as usize)).normal.y = 0.0f32;
        (*vertices.add(vertex as usize)).normal.z = -1.0f32;
        (*vertices.add(vertex as usize)).position.x = radius * *theta.cos.add(slice as usize);
        (*vertices.add(vertex as usize)).position.y = radius * *theta.sin.add(slice as usize);
        (*vertices.add(vertex as usize)).position.z = z;

        if slice > 0 as DWORD {
            (*faces.add(face as usize))[0 as usize] = 0 as WORD;
            (*faces.add(face as usize))[1 as usize] = slice as WORD;
            (*faces.add(face as usize))[2 as usize] =
                slice.wrapping_add(1 as DWORD) as WORD;
            face = face.wrapping_add(1);
        }
        slice = slice.wrapping_add(1);
        vertex = vertex.wrapping_add(1);
    }

    (*faces.add(face as usize))[0 as usize] = 0 as WORD;
    (*faces.add(face as usize))[1 as usize] = slice as WORD;
    (*faces.add(face as usize))[2 as usize] = 1 as WORD;
    face = face.wrapping_add(1);

    stack = 1 as DWORD;
    while stack <= stacks.wrapping_add(1 as UINT) {
        slice = 0 as DWORD;
        while slice < slices {
            (*vertices.add(vertex as usize)).normal.x = *theta.cos.add(slice as usize);
            (*vertices.add(vertex as usize)).normal.y = *theta.sin.add(slice as usize);
            (*vertices.add(vertex as usize)).normal.z = z_normal;
            D3DXVec3Normalize(
                &raw mut (*vertices.add(vertex as usize)).normal,
                &raw mut (*vertices.add(vertex as usize)).normal,
            );
            (*vertices.add(vertex as usize)).position.x = radius * *theta.cos.add(slice as usize);
            (*vertices.add(vertex as usize)).position.y = radius * *theta.sin.add(slice as usize);
            (*vertices.add(vertex as usize)).position.z = z;

            if stack > 1 as DWORD && slice > 0 as DWORD {
                (*faces.add(face as usize))[0 as usize] = vertex_index(
                    slices,
                    slice.wrapping_sub(1 as DWORD) as i32,
                    stack.wrapping_sub(1 as DWORD) as i32,
                );
                (*faces.add(face as usize))[1 as usize] = vertex_index(
                    slices,
                    slice.wrapping_sub(1 as DWORD) as i32,
                    stack as i32,
                );
                (*faces.add(face as usize))[2 as usize] = vertex_index(
                    slices,
                    slice as i32,
                    stack.wrapping_sub(1 as DWORD) as i32,
                );
                face = face.wrapping_add(1);

                (*faces.add(face as usize))[0 as usize] = vertex_index(
                    slices,
                    slice as i32,
                    stack.wrapping_sub(1 as DWORD) as i32,
                );
                (*faces.add(face as usize))[1 as usize] = vertex_index(
                    slices,
                    slice.wrapping_sub(1 as DWORD) as i32,
                    stack as i32,
                );
                (*faces.add(face as usize))[2 as usize] = vertex_index(
                    slices,
                    slice as i32,
                    stack as i32,
                );
                face = face.wrapping_add(1);
            }

            slice = slice.wrapping_add(1);
            vertex = vertex.wrapping_add(1);
        }

        if stack > 1 as DWORD {
            (*faces.add(face as usize))[0 as usize] = vertex_index(
                slices,
                slice.wrapping_sub(1 as DWORD) as i32,
                stack.wrapping_sub(1 as DWORD) as i32,
            );
            (*faces.add(face as usize))[1 as usize] = vertex_index(
                slices,
                slice.wrapping_sub(1 as DWORD) as i32,
                stack as i32,
            );
            (*faces.add(face as usize))[2 as usize] = vertex_index(
                slices,
                0 as i32,
                stack.wrapping_sub(1 as DWORD) as i32,
            );
            face = face.wrapping_add(1);

            (*faces.add(face as usize))[0 as usize] = vertex_index(
                slices,
                0 as i32,
                stack.wrapping_sub(1 as DWORD) as i32,
            );
            (*faces.add(face as usize))[1 as usize] = vertex_index(
                slices,
                slice.wrapping_sub(1 as DWORD) as i32,
                stack as i32,
            );
            (*faces.add(face as usize))[2 as usize] = vertex_index(
                slices,
                0 as i32,
                stack as i32,
            );
            face = face.wrapping_add(1);
        }

        if stack < stacks.wrapping_add(1 as UINT) {
            z += z_step;
            radius -= radius_step;
        }
        stack = stack.wrapping_add(1);
    }

    slice = 0 as DWORD;
    while slice < slices {
        (*vertices.add(vertex as usize)).normal.x = 0.0f32;
        (*vertices.add(vertex as usize)).normal.y = 0.0f32;
        (*vertices.add(vertex as usize)).normal.z = 1.0f32;
        (*vertices.add(vertex as usize)).position.x = radius * *theta.cos.add(slice as usize);
        (*vertices.add(vertex as usize)).position.y = radius * *theta.sin.add(slice as usize);
        (*vertices.add(vertex as usize)).position.z = z;

        if slice > 0 as DWORD {
            (*faces.add(face as usize))[0 as usize] = vertex_index(
                slices,
                slice.wrapping_sub(1 as DWORD) as i32,
                stack as i32,
            );
            (*faces.add(face as usize))[1 as usize] =
                number_of_vertices.wrapping_sub(1 as DWORD) as WORD;
            (*faces.add(face as usize))[2 as usize] = vertex_index(
                slices,
                slice as i32,
                stack as i32,
            );
            face = face.wrapping_add(1);
        }
        slice = slice.wrapping_add(1);
        vertex = vertex.wrapping_add(1);
    }

    (*vertices.add(vertex as usize)).position.x = 0.0f32;
    (*vertices.add(vertex as usize)).position.y = 0.0f32;
    (*vertices.add(vertex as usize)).position.z = z;
    (*vertices.add(vertex as usize)).normal.x = 0.0f32;
    (*vertices.add(vertex as usize)).normal.y = 0.0f32;
    (*vertices.add(vertex as usize)).normal.z = 1.0f32;

    (*faces.add(face as usize))[0 as usize] = vertex_index(
        slices,
        slice.wrapping_sub(1 as DWORD) as i32,
        stack as i32,
    );
    (*faces.add(face as usize))[1 as usize] =
        number_of_vertices.wrapping_sub(1 as DWORD) as WORD;
    (*faces.add(face as usize))[2 as usize] = vertex_index(
        slices,
        0 as i32,
        stack as i32,
    );

    free_sincos_table(&raw mut theta);
    (*(*cylinder).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(cylinder);
    (*(*cylinder).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(cylinder);

    if !adjacency.is_null() {
        if {
            hr = D3DXCreateBuffer(
                (number_of_faces as usize)
                    .wrapping_mul(core::mem::size_of::<DWORD>())
                    .wrapping_mul(3 as usize) as DWORD,
                adjacency,
            );
            hr
        } < 0
        {
            (*(*cylinder).lpVtbl).Release.unwrap_unchecked()(cylinder);
            return hr;
        }

        hr = (*(*cylinder).lpVtbl).GenerateAdjacency.unwrap_unchecked()(
            cylinder,
            0.0f32,
            (*(**adjacency).lpVtbl).GetBufferPointer.unwrap_unchecked()(*adjacency)
                as *mut DWORD,
        );
        if hr < 0 {
            (*(**adjacency).lpVtbl).Release.unwrap_unchecked()(*adjacency);
            (*(*cylinder).lpVtbl).Release.unwrap_unchecked()(cylinder);
            return hr;
        }
    }

    *mesh = cylinder;

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTeapot(
    device: *mut IDirect3DDevice9,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
) -> HRESULT {
    D3DXCreateSphere(device, 1.0f32, 4, 4, mesh, adjacency)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextA(
    device: *mut IDirect3DDevice9,
    hdc: HDC,
    text: *const CHAR,
    deviation: f32,
    extrusion: f32,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
    glyphmetrics: *mut GLYPHMETRICSFLOAT,
) -> HRESULT {
    let mut textW: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut len: i32;

    if text.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        text as LPCSTR,
        -1,
        core::ptr::null_mut(),
        0,
    );
    textW = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
        as *mut WCHAR;
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        text as LPCSTR,
        -1,
        textW as LPWSTR,
        len,
    );

    hr = D3DXCreateTextW(
        device,
        hdc,
        textW,
        deviation,
        extrusion,
        mesh,
        adjacency,
        glyphmetrics,
    );
    free(textW as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTorus(
    device: *mut IDirect3DDevice9,
    innerradius: f32,
    outerradius: f32,
    sides: UINT,
    rings: UINT,
    mesh: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut torus: *mut ID3DXMesh = core::ptr::null_mut();
    let mut faces: *mut [WORD; 3] = core::ptr::null_mut();
    let mut vertices: *mut vertex = core::ptr::null_mut();
    let mut phi: f32 = 0.0;
    let mut phi_step: f32 = 0.0;
    let mut sin_phi: f32 = 0.0;
    let mut cos_phi: f32 = 0.0;
    let mut theta: f32 = 0.0;
    let mut theta_step: f32 = 0.0;
    let mut sin_theta: f32 = 0.0;
    let mut cos_theta: f32 = 0.0;
    let mut i: UINT;
    let mut j: UINT;
    let mut numvert: UINT;
    let mut numfaces: UINT;

    numvert = sides * rings;
    numfaces = numvert * 2;

    if device.is_null()
        || innerradius < 0.0
        || outerradius < 0.0
        || sides < 3
        || rings < 3
        || mesh.is_null()
    {
        WARN!(b"Invalid arguments.\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXCreateMeshFVF(
        numfaces,
        numvert,
        D3DXMESH_MANAGED,
        D3DFVF_XYZ | D3DFVF_NORMAL,
        device,
        &mut torus,
    );
    if hr < 0 {
        return hr;
    }

    hr = (*(*torus).lpVtbl)
        .LockVertexBuffer
        .unwrap_unchecked()(
        torus,
        0,
        core::ptr::addr_of_mut!(vertices) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        (*(*torus).lpVtbl)
            .Release
            .unwrap_unchecked()(torus);
        return hr;
    }

    hr = (*(*torus).lpVtbl)
        .LockIndexBuffer
        .unwrap_unchecked()(
        torus,
        0,
        core::ptr::addr_of_mut!(faces) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        (*(*torus).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(torus);
        (*(*torus).lpVtbl)
            .Release
            .unwrap_unchecked()(torus);
        return hr;
    }

    phi_step = D3DX_PI / (sides as f32) * 2.0;
    theta_step = D3DX_PI / (rings as f32) * -2.0;

    theta = 0.0;

    i = 0;
    while i < rings {
        phi = 0.0;

        sin_theta = sinf(theta);
        cos_theta = cosf(theta);

        j = 0;
        while j < sides {
            sin_phi = sinf(phi);
            cos_phi = cosf(phi);

            (*vertices.add((i * sides + j) as usize)).position.x =
                (innerradius * cos_phi + outerradius) * cos_theta;
            (*vertices.add((i * sides + j) as usize)).position.y =
                (innerradius * cos_phi + outerradius) * sin_theta;
            (*vertices.add((i * sides + j) as usize)).position.z = innerradius * sin_phi;
            (*vertices.add((i * sides + j) as usize)).normal.x = cos_phi * cos_theta;
            (*vertices.add((i * sides + j) as usize)).normal.y = cos_phi * sin_theta;
            (*vertices.add((i * sides + j) as usize)).normal.z = sin_phi;

            phi += phi_step;
            j += 1;
        }

        theta += theta_step;
        i += 1;
    }

    i = 0;
    while i < numfaces - sides * 2 {
        (*faces.add(i as usize))[0 as usize] = (if i % 2 != 0 {
            i / 2 + sides
        } else {
            i / 2
        }) as WORD;
        (*faces.add(i as usize))[1 as usize] = (if (i / 2 + 1) % sides != 0 {
            i / 2 + 1
        } else {
            i / 2 + 1 - sides
        }) as WORD;
        (*faces.add(i as usize))[2 as usize] = (if (i + 1) % (sides * 2) != 0 {
            (i + 1) / 2 + sides
        } else {
            (i + 1) / 2
        }) as WORD;
        i += 1;
    }

    j = 0;
    while i < numfaces {
        (*faces.add(i as usize))[0 as usize] = (if i % 2 != 0 {
            j / 2
        } else {
            i / 2
        }) as WORD;
        (*faces.add(i as usize))[1 as usize] = (if (i / 2 + 1) % sides != 0 {
            i / 2 + 1
        } else {
            i / 2 + 1 - sides
        }) as WORD;
        (*faces.add(i as usize))[2 as usize] = (if i == numfaces - 1 {
            0
        } else {
            (j + 1) / 2
        }) as WORD;
        i += 1;
        j += 1;
    }

    (*(*torus).lpVtbl)
        .UnlockIndexBuffer
        .unwrap_unchecked()(torus);
    (*(*torus).lpVtbl)
        .UnlockVertexBuffer
        .unwrap_unchecked()(torus);

    if !adjacency.is_null() {
        hr = D3DXCreateBuffer(
            (numfaces as usize * ::core::mem::size_of::<DWORD>() * 3 as usize) as DWORD,
            adjacency,
        );
        if hr < 0 {
            (*(*torus).lpVtbl)
                .Release
                .unwrap_unchecked()(torus);
            return hr;
        }

        hr = (*(*torus).lpVtbl)
            .GenerateAdjacency
            .unwrap_unchecked()(
            torus,
            0.0,
            (*(**adjacency).lpVtbl)
                .GetBufferPointer
                .unwrap_unchecked()(*adjacency) as *mut DWORD,
        );
        if hr < 0 {
            (*(**adjacency).lpVtbl)
                .Release
                .unwrap_unchecked()(*adjacency);
            (*(*torus).lpVtbl)
                .Release
                .unwrap_unchecked()(torus);
            return hr;
        }
    }

    *mesh = torus;

    return D3D_OK;
}
unsafe extern "C" fn reserve(array: *mut dynamic_array, count: core::ffi::c_int, itemsize: core::ffi::c_int) -> BOOL {
    if count > (*array).capacity {
        let new_capacity: core::ffi::c_int = max(if (*array).capacity != 0 { (*array).capacity * 2 } else { 16 }, count);
        let new_buffer: *mut core::ffi::c_void = realloc((*array).items, (new_capacity * itemsize) as usize);
        if new_buffer.is_null() {
            return (FALSE) as BOOL;
        }
        (*array).items = new_buffer;
        (*array).capacity = new_capacity;
    }
    (TRUE as i32)
}
unsafe extern "C" fn add_points(array: *mut outline, num: core::ffi::c_int) -> *mut point2d {
    let mut item: *mut point2d = core::ptr::null_mut();
    if reserve(
        array as *mut dynamic_array,
        (*array).count + num,
        core::mem::size_of_val(&*(*array).items.add(0)) as core::ffi::c_int,
    ) == 0
    {
        return core::ptr::null_mut();
    }
    item = (*array).items.add((*array).count as usize);
    (*array).count += num;
    return item;
}
unsafe extern "C" fn add_outline(array: *mut outline_array) -> *mut outline {
    let mut item: *mut outline;

    if reserve(
        array as *mut dynamic_array,
        (*array).count + 1,
        core::mem::size_of_val(&*(*array).items.add(0 as usize)) as core::ffi::c_int,
    ) == 0
    {
        return core::ptr::null_mut();
    }
    let fresh = (*array).count;
    (*array).count += 1;
    item = (*array).items.add(fresh as usize);
    ZeroMemory!(item as *mut core::ffi::c_void, core::mem::size_of::<outline>());
    item
}
unsafe extern "C" fn add_face(array: *mut face_array) -> *mut face {
    let idx = (*array).count;
    (*array).count = idx + 1;
    (*array).items.add(idx as usize)
}
unsafe extern "C" fn add_triangulation(array: *mut triangulation_array) -> *mut triangulation {
    if reserve(
        array as *mut dynamic_array,
        (*array).count + 1,
        core::mem::size_of_val(&*(*array).items.add(0 as usize)) as core::ffi::c_int,
    ) == 0
    {
        return core::ptr::null_mut();
    }
    let idx = (*array).count;
    (*array).count += 1;
    let item: *mut triangulation = (*array).items.add(idx as usize);
    ZeroMemory!(item as *mut core::ffi::c_void, core::mem::size_of::<triangulation>());
    item
}
unsafe extern "C" fn add_vertex_index(array: *mut word_array, vertex_index: WORD) -> HRESULT {
    if reserve(array as *mut dynamic_array, (*array).count + 1, 0) == 0 {
        return E_OUTOFMEMORY;
    }
    let idx = (*array).count;
    (*array).count = (*array).count + 1;
    *(*array).items.offset(idx as isize) = vertex_index;
    return S_OK;
}
unsafe extern "C" fn convert_fixed_to_float(mut pt: *mut POINTFX, mut count: i32, emsquare: u32) -> *mut D3DXVECTOR2 {
    let ret: *mut D3DXVECTOR2 = pt as *mut D3DXVECTOR2;
    while count != 0 {
        count -= 1;
        let pt_flt: *mut D3DXVECTOR2 = pt as *mut D3DXVECTOR2;
        (*pt_flt).x = (((*pt).x.value as i32 as f32
            + (*pt).x.fract as i32 as f32 / 0x10000 as f32)
            / emsquare as f32) as FLOAT;
        (*pt_flt).y = (((*pt).y.value as i32 as f32
            + (*pt).y.fract as i32 as f32 / 0x10000 as f32)
            / emsquare as f32) as FLOAT;
        pt = pt.add(1);
    }
    ret
}
unsafe extern "C" fn add_bezier_points(outline: *mut outline, p1: *const D3DXVECTOR2, p2: *const D3DXVECTOR2, p3: *const D3DXVECTOR2, max_deviation_sq: core::ffi::c_float) -> HRESULT {
    let mut split1: D3DXVECTOR2 = D3DXVECTOR2 { x: 0.0, y: 0.0 };
    let mut split2: D3DXVECTOR2 = D3DXVECTOR2 { x: 0.0, y: 0.0 };
    let mut middle: D3DXVECTOR2 = core::mem::zeroed();
    let mut vec: D3DXVECTOR2 = core::mem::zeroed();
    let mut deviation_sq: core::ffi::c_float;

    D3DXVec2Scale(
        core::ptr::addr_of_mut!(split1),
        D3DXVec2Add(core::ptr::addr_of_mut!(split1), p1, p2),
        0.5f32,
    );
    D3DXVec2Scale(
        core::ptr::addr_of_mut!(split2),
        D3DXVec2Add(core::ptr::addr_of_mut!(split2), p2, p3),
        0.5f32,
    );
    D3DXVec2Scale(
        core::ptr::addr_of_mut!(middle),
        D3DXVec2Add(
            core::ptr::addr_of_mut!(middle),
            core::ptr::addr_of_mut!(split1),
            core::ptr::addr_of_mut!(split2),
        ),
        0.5f32,
    );

    deviation_sq = D3DXVec2LengthSq(D3DXVec2Subtract(
        core::ptr::addr_of_mut!(vec),
        core::ptr::addr_of_mut!(middle),
        p2,
    )) as core::ffi::c_float;
    if deviation_sq < max_deviation_sq {
        let pt: *mut point2d = add_points(outline, 1);
        if pt.is_null() {
            return E_OUTOFMEMORY;
        }
        (*pt).pos = *p2;
        (*pt).corner = POINTTYPE_CURVE;
    } else {
        let mut hr: HRESULT = add_bezier_points(
            outline,
            p1,
            core::ptr::addr_of_mut!(split1),
            core::ptr::addr_of_mut!(middle),
            max_deviation_sq,
        );
        if hr != S_OK {
            return hr;
        }
        hr = add_bezier_points(
            outline,
            core::ptr::addr_of_mut!(middle),
            core::ptr::addr_of_mut!(split2),
            p3,
            max_deviation_sq,
        );
        if hr != S_OK {
            return hr;
        }
    }

    return S_OK;
}
unsafe extern "C" fn is_direction_similar(dir1: *mut D3DXVECTOR2, dir2: *mut D3DXVECTOR2, cos_theta: f32) -> BOOL {
    return (D3DXVec2Dot(dir1, dir2) > cos_theta) as BOOL;
}
unsafe extern "C" fn unit_vec2(dir: *mut D3DXVECTOR2, pt1: *const D3DXVECTOR2, pt2: *const D3DXVECTOR2) -> *mut D3DXVECTOR2 {
    return D3DXVec2Normalize(dir, D3DXVec2Subtract(dir, pt2, pt1));
}
unsafe extern "C" fn attempt_line_merge(
    outline: *mut outline,
    mut pt_index: ::core::ffi::c_int,
    nextpt: *const D3DXVECTOR2,
    to_curve: BOOL,
    table: *const cos_table,
) -> BOOL {
    let mut curdir: D3DXVECTOR2 = D3DXVECTOR2 { x: 0., y: 0. };
    let mut lastdir: D3DXVECTOR2 = D3DXVECTOR2 { x: 0., y: 0. };
    let mut prevpt: *mut point2d = core::ptr::null_mut::<point2d>();
    let mut pt: *mut point2d = core::ptr::null_mut::<point2d>();
    let mut ret: BOOL = (FALSE) as BOOL;
    pt = (*outline).items.offset(pt_index as isize) as *mut point2d;
    pt_index = (pt_index - 1 + (*outline).count) % (*outline).count;
    prevpt = (*outline).items.offset(pt_index as isize) as *mut point2d;
    if to_curve != 0 {
        (*pt).corner = (if (*pt).corner as ::core::ffi::c_uint
            != POINTTYPE_CORNER as ::core::ffi::c_uint
        {
            POINTTYPE_CURVE_MIDDLE as ::core::ffi::c_int
        } else {
            POINTTYPE_CURVE_START as ::core::ffi::c_int
        }) as pointtype;
    }
    if (*outline).count < 2 {
        return (FALSE) as BOOL;
    }
    unit_vec2(&raw mut lastdir, &raw mut (*prevpt).pos, &raw mut (*pt).pos);
    unit_vec2(&raw mut curdir, &raw mut (*pt).pos, nextpt);
    if is_direction_similar(&raw mut lastdir, &raw mut curdir, (*table).cos_half) != 0 {
        (*outline).count -= 1;
        if (*pt).corner as ::core::ffi::c_uint
            == POINTTYPE_CURVE_END as ::core::ffi::c_uint
        {
            (*prevpt).corner = (*pt).corner;
        }
        if (*prevpt).corner as ::core::ffi::c_uint
            == POINTTYPE_CURVE_END as ::core::ffi::c_uint
            && to_curve != 0
        {
            (*prevpt).corner = POINTTYPE_CURVE_MIDDLE;
        }
        pt = prevpt;
        ret = (TRUE) as BOOL;
        if (*outline).count < 2 {
            return ret;
        }
        pt_index = (pt_index - 1 + (*outline).count) % (*outline).count;
        prevpt = (*outline).items.offset(pt_index as isize) as *mut point2d;
        unit_vec2(&raw mut lastdir, &raw mut (*prevpt).pos, &raw mut (*pt).pos);
        unit_vec2(&raw mut curdir, &raw mut (*pt).pos, nextpt);
    }
    return ret;
}
unsafe extern "C" fn create_outline(
    mut glyph: *mut glyphinfo,
    mut raw_outline: *mut ::core::ffi::c_void,
    mut datasize: ::core::ffi::c_int,
    mut max_deviation_sq: ::core::ffi::c_float,
    mut emsquare: ::core::ffi::c_uint,
    mut cos_table: *const cos_table,
) -> HRESULT {
    let mut header: *mut TTPOLYGONHEADER = raw_outline as *mut TTPOLYGONHEADER;
    while (header as *mut ::core::ffi::c_char)
        < (raw_outline as *mut ::core::ffi::c_char).offset(datasize as isize)
    {
        let mut curve: *mut TTPOLYCURVE =
            header.offset(1 as isize) as *mut TTPOLYCURVE;
        let mut lastpt: *mut point2d = ::core::ptr::null_mut::<point2d>();
        let mut pt: *mut point2d = ::core::ptr::null_mut::<point2d>();
        let mut lastdir: D3DXVECTOR2 = D3DXVECTOR2 { x: 0., y: 0. };
        let mut pt_flt: *mut D3DXVECTOR2 = ::core::ptr::null_mut::<D3DXVECTOR2>();
        let mut j: ::core::ffi::c_int = 0;
        let mut outline: *mut outline = add_outline(&raw mut (*glyph).outlines);
        if outline.is_null() {
            return E_OUTOFMEMORY;
        }
        pt = add_points(outline, 1 as ::core::ffi::c_int);
        if pt.is_null() {
            return E_OUTOFMEMORY;
        }
        pt_flt = convert_fixed_to_float(
            &raw mut (*header).pfxStart,
            1 as ::core::ffi::c_int,
            emsquare,
        );
        (*pt).pos = *pt_flt;
        (*pt).corner = POINTTYPE_CORNER;
        if (*header).dwType != TT_POLYGON_TYPE as DWORD {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/mesh.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"create_outline\0" as *const u8 as *const ::core::ffi::c_char,
                    5533 as ::core::ffi::c_int,
                    b"Unknown header type %lu.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*header).dwType,
                );
            }
        }
        while (curve as *mut ::core::ffi::c_char)
            < (header as *mut ::core::ffi::c_char).offset((*header).cb as isize)
        {
            let mut bezier_start: D3DXVECTOR2 = (*(*outline)
                .items
                .offset(((*outline).count - 1 as ::core::ffi::c_int) as isize))
            .pos;
            let mut to_curve: BOOL = ((*curve).wType as ::core::ffi::c_int
                != TT_PRIM_LINE as ::core::ffi::c_int
                && (*curve).cpfx as ::core::ffi::c_int
                    > 1 as ::core::ffi::c_int)
                as ::core::ffi::c_int as BOOL;
            let mut j2: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            if (*curve).cpfx == 0 {
                curve = (&raw mut (*curve).apfx as *mut POINTFX).offset((*curve).cpfx as isize)
                    as *mut POINTFX as *mut TTPOLYCURVE;
                continue;
            }
            pt_flt = convert_fixed_to_float(
                &raw mut (*curve).apfx as *mut POINTFX,
                (*curve).cpfx as ::core::ffi::c_int,
                emsquare,
            );
            attempt_line_merge(
                outline,
                (*outline).count - 1 as ::core::ffi::c_int,
                pt_flt.offset(0 as isize) as *mut D3DXVECTOR2,
                to_curve,
                cos_table,
            );
            if to_curve != 0 {
                let mut hr: HRESULT = 0;
                let mut count: ::core::ffi::c_int = (*curve).cpfx as ::core::ffi::c_int;
                while count > 2 as ::core::ffi::c_int {
                    let mut bezier_end: D3DXVECTOR2 = D3DXVECTOR2 { x: 0., y: 0. };
                    D3DXVec2Scale(
                        &raw mut bezier_end,
                        D3DXVec2Add(
                            &raw mut bezier_end,
                            pt_flt.offset(j2 as isize) as *mut D3DXVECTOR2,
                            pt_flt.offset(j2.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                                as *mut D3DXVECTOR2,
                        ),
                        0.5f32,
                    );
                    hr = add_bezier_points(
                        outline,
                        &raw mut bezier_start,
                        pt_flt.offset(j2 as isize) as *mut D3DXVECTOR2,
                        &raw mut bezier_end,
                        max_deviation_sq,
                    );
                    if hr != S_OK {
                        return hr;
                    }
                    bezier_start = bezier_end;
                    count -= 1;
                    j2 = j2.wrapping_add(1);
                }
                hr = add_bezier_points(
                    outline,
                    &raw mut bezier_start,
                    pt_flt.offset(j2 as isize) as *mut D3DXVECTOR2,
                    pt_flt.offset(j2.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                        as *mut D3DXVECTOR2,
                    max_deviation_sq,
                );
                if hr != S_OK {
                    return hr;
                }
                pt = add_points(outline, 1 as ::core::ffi::c_int);
                if pt.is_null() {
                    return E_OUTOFMEMORY;
                }
                j2 = j2.wrapping_add(1);
                (*pt).pos = *pt_flt.offset(j2 as isize);
                (*pt).corner = POINTTYPE_CURVE_END;
            } else {
                pt = add_points(outline, (*curve).cpfx as ::core::ffi::c_int);
                if pt.is_null() {
                    return E_OUTOFMEMORY;
                }
                j2 = 0 as ::core::ffi::c_uint;
                while j2 < (*curve).cpfx as ::core::ffi::c_uint {
                    (*pt).pos = *pt_flt.offset(j2 as isize);
                    (*pt).corner = POINTTYPE_CORNER;
                    pt = pt.offset(1);
                    j2 = j2.wrapping_add(1);
                }
            }
            curve = (&raw mut (*curve).apfx as *mut POINTFX).offset((*curve).cpfx as isize)
                as *mut POINTFX as *mut TTPOLYCURVE;
        }
        if (*outline).count >= 3 as ::core::ffi::c_int {
            let mut to_curve_0: BOOL = 0;
            lastpt = (*outline)
                .items
                .offset(((*outline).count - 1 as ::core::ffi::c_int) as isize)
                as *mut point2d;
            pt = (*outline).items.offset(0 as isize) as *mut point2d;
            if (*pt).pos.x == (*lastpt).pos.x && (*pt).pos.y == (*lastpt).pos.y {
                if (*lastpt).corner as ::core::ffi::c_uint
                    == POINTTYPE_CURVE_END as ::core::ffi::c_uint
                {
                    if (*pt).corner as ::core::ffi::c_uint
                        == POINTTYPE_CURVE_START as ::core::ffi::c_uint
                    {
                        (*pt).corner = POINTTYPE_CURVE_MIDDLE;
                    } else {
                        (*pt).corner = POINTTYPE_CURVE_END;
                    }
                }
                (*outline).count -= 1;
            } else {
                attempt_line_merge(
                    outline,
                    (*outline).count - 1 as ::core::ffi::c_int,
                    &raw mut (*pt).pos,
                    FALSE as BOOL,
                    cos_table,
                );
            }
            lastpt = (*outline).items.offset(0 as isize) as *mut point2d;
            to_curve_0 = ((*lastpt).corner as ::core::ffi::c_uint
                != POINTTYPE_CORNER as ::core::ffi::c_uint
                && (*lastpt).corner as ::core::ffi::c_uint
                    != POINTTYPE_CURVE_END as ::core::ffi::c_uint)
                as ::core::ffi::c_int as BOOL;
            if (*lastpt).corner as ::core::ffi::c_uint
                == POINTTYPE_CURVE_START as ::core::ffi::c_uint
            {
                (*lastpt).corner = POINTTYPE_CORNER;
            }
            pt = (*outline).items.offset(1 as isize) as *mut point2d;
            if attempt_line_merge(
                outline,
                0 as ::core::ffi::c_int,
                &raw mut (*pt).pos,
                to_curve_0,
                cos_table,
            ) != 0
            {
                *lastpt = *(*outline).items.offset((*outline).count as isize);
            }
        }
        lastpt = (*outline)
            .items
            .offset(((*outline).count - 1 as ::core::ffi::c_int) as isize)
            as *mut point2d;
        pt = (*outline).items.offset(0 as isize) as *mut point2d;
        unit_vec2(&raw mut lastdir, &raw mut (*lastpt).pos, &raw mut (*pt).pos);
        j = 0 as ::core::ffi::c_int;
        while j < (*outline).count {
            let mut curdir: D3DXVECTOR2 = D3DXVECTOR2 { x: 0., y: 0. };
            lastpt = pt;
            pt = (*outline)
                .items
                .offset(((j + 1 as ::core::ffi::c_int) % (*outline).count) as isize)
                as *mut point2d;
            unit_vec2(&raw mut curdir, &raw mut (*lastpt).pos, &raw mut (*pt).pos);
            match ((*lastpt).corner as ::core::ffi::c_uint) as i32 {
                POINTTYPE_CURVE_START | POINTTYPE_CURVE_END => {
                    if is_direction_similar(&raw mut lastdir, &raw mut curdir, (*cos_table).cos_45)
                        == 0
                    {
                        (*lastpt).corner = POINTTYPE_CORNER;
                    }
                }
                POINTTYPE_CURVE_MIDDLE => {
                    if is_direction_similar(&raw mut lastdir, &raw mut curdir, (*cos_table).cos_90)
                        == 0
                    {
                        (*lastpt).corner = POINTTYPE_CORNER;
                    } else {
                        (*lastpt).corner = POINTTYPE_CURVE;
                    }
                }
                _ => {}
            }
            lastdir = curdir;
            j += 1;
        }
        header = (header as *mut ::core::ffi::c_char).offset((*header).cb as isize)
            as *mut TTPOLYGONHEADER;
    }
    return S_OK;
}
unsafe extern "C" fn get_line_to_point_y_distance(
    line_pt1: *mut D3DXVECTOR2,
    line_pt2: *mut D3DXVECTOR2,
    point: *mut D3DXVECTOR2,
) -> f32 {
    let mut line_vec = D3DXVECTOR2 {
        x: 0.0,
        y: 0.0,
    };
    let mut line_pt_dx: f32;
    let mut line_y: f32;

    D3DXVec2Subtract(core::ptr::addr_of_mut!(line_vec), line_pt2, line_pt1);
    line_pt_dx = (*point).x - (*line_pt1).x;
    line_y = (*line_pt1).y + (line_vec.y * line_pt_dx) / line_vec.x;
    (*point).y - line_y
}
unsafe extern "C" fn get_indexed_point(pt_idx: *mut point2d_index) -> *mut D3DXVECTOR2 {
    core::ptr::addr_of_mut!((*(*(*pt_idx).outline).items.offset((*pt_idx).vertex as isize)).pos)
}
unsafe extern "C" fn get_ordered_vertex(glyph: *mut glyphinfo, index: WORD) -> *mut D3DXVECTOR2 {
    get_indexed_point((*glyph).ordered_vertices.items.add(index as usize))
}
unsafe extern "C" fn remove_triangulation(array: *mut triangulation_array, item: *mut triangulation) {
    free((*item).vertex_stack.items as *mut core::ffi::c_void);
    MoveMemory!(
        item as *mut core::ffi::c_void,
        item.add(1) as *const core::ffi::c_void,
        ((*array).items.add((*array).count as usize) as *mut u8)
            .offset_from(item.add(1) as *mut u8) as usize,
    );
    (*array).count -= 1;
}
unsafe extern "C" fn triangulation_add_point(
    t_ptr: *mut *mut triangulation,
    triangulations: *mut triangulation_array,
    vtx_idx: WORD,
    to_top: BOOL,
) -> HRESULT {
    let glyph: *mut glyphinfo = (*triangulations).glyph;
    let t: *mut triangulation = *t_ptr;
    let mut hr: HRESULT;
    let mut face: *mut face = core::ptr::null_mut();
    let mut f1: ::core::ffi::c_int;
    let mut f2: ::core::ffi::c_int;

    if (*t).last_on_top != 0 {
        f1 = 1;
        f2 = 2;
    } else {
        f1 = 2;
        f2 = 1;
    }

    if (*t).last_on_top != to_top && (*t).vertex_stack.count > 1 {
        let mut last_pt: WORD = *(*t).vertex_stack.items.offset(0 as isize);
        let mut i: ::core::ffi::c_int;
        i = 1;
        while i < (*t).vertex_stack.count {
            face = add_face(&raw mut (*glyph).faces);
            if face.is_null() {
                return E_OUTOFMEMORY;
            }
            (*face)[0 as usize] = vtx_idx;
            (*face)[f1 as usize] = last_pt;
            last_pt = *(*t).vertex_stack.items.offset(i as isize);
            (*face)[f2 as usize] = last_pt;
            i += 1;
        }
        *(*t).vertex_stack.items.offset(0 as isize) = last_pt;
        (*t).vertex_stack.count = 1;
    } else if (*t).vertex_stack.count > 1 {
        let mut i: ::core::ffi::c_int = (*t).vertex_stack.count - 1;
        let point: *mut D3DXVECTOR2 = get_ordered_vertex(glyph, vtx_idx);
        let mut top_idx: WORD = *(*t).vertex_stack.items.offset(i as isize);
        i -= 1;
        let mut top_pt: *mut D3DXVECTOR2 = get_ordered_vertex(glyph, top_idx);

        while i >= 0 {
            let prev_idx: WORD = *(*t).vertex_stack.items.offset(i as isize);
            i -= 1;
            let prev_pt: *mut D3DXVECTOR2 = get_ordered_vertex(glyph, prev_idx);

            if (*prev_pt).x != (*top_pt).x
                && ((to_top != 0
                    && get_line_to_point_y_distance(prev_pt, top_pt, point)
                        > (0 as f32))
                    || (to_top == 0
                        && get_line_to_point_y_distance(prev_pt, top_pt, point)
                            < (0 as f32)))
            {
                break;
            }

            face = add_face(&raw mut (*glyph).faces);
            if face.is_null() {
                return E_OUTOFMEMORY;
            }
            (*face)[0 as usize] = vtx_idx;
            (*face)[f1 as usize] = prev_idx;
            (*face)[f2 as usize] = top_idx;

            top_pt = prev_pt;
            top_idx = prev_idx;
            (*t).vertex_stack.count -= 1;
        }
    }
    (*t).last_on_top = to_top;

    hr = add_vertex_index(&raw mut (*t).vertex_stack, vtx_idx);

    if hr == S_OK && (*t).merging != 0 {
        let mut t2: *mut triangulation;

        t2 = if to_top != 0 {
            t.offset(-(1 as isize))
        } else {
            t.offset(1 as isize)
        };
        (*t2).merging = FALSE as BOOL;
        hr = triangulation_add_point(&raw mut t2, triangulations, vtx_idx, to_top);
        if hr != S_OK {
            return hr;
        }
        remove_triangulation(triangulations, t);
        if t2 > t {
            t2 = t2.offset(-1);
        }
        *t_ptr = t2;
    }
    hr
}
unsafe extern "C" fn triangulation_get_next_point(t: *mut triangulation, glyph: *mut glyphinfo, on_top: BOOL) -> *mut D3DXVECTOR2 {
    let mut i: core::ffi::c_int = if (*t).last_on_top == on_top {
        (*t).vertex_stack.count - 1
    } else {
        0
    };
    let idx: WORD = *(*t).vertex_stack.items.offset(i as isize);
    let pt_idx: *mut point2d_index = (*glyph).ordered_vertices.items.offset(idx as isize);
    let outline: *mut outline = (*pt_idx).outline;
    if on_top != 0 {
        i = ((*pt_idx).vertex + (*outline).count - 1) % (*outline).count;
    } else {
        i = ((*pt_idx).vertex + 1) % (*outline).count;
    }
    core::ptr::addr_of_mut!((*(*outline).items.offset(i as isize)).pos)
}

unsafe extern "C" fn compare_vertex_indices(a: *const core::ffi::c_void, b: *const core::ffi::c_void) -> core::ffi::c_int {
    let idx1 = a as *const point2d_index;
    let idx2 = b as *const point2d_index;
    let p1 = core::ptr::addr_of!((*(*(*idx1).outline).items.offset((*idx1).vertex as isize)).pos);
    let p2 = core::ptr::addr_of!((*(*(*idx2).outline).items.offset((*idx2).vertex as isize)).pos);
    let mut diff: f32 = (*p1).x - (*p2).x;
    if diff == 0.0f32 {
        diff = (*p1).y - (*p2).y;
    }
    if diff == 0.0f32 {
        0
    } else if diff > 0.0f32 {
        -1
    } else {
        1
    }
}
unsafe extern "C" fn triangulate(triangulations: *mut triangulation_array) -> HRESULT {
    let mut sweep_idx: i32 = 0;
    let mut hr: HRESULT;
    let glyph: *mut glyphinfo = (*triangulations).glyph;
    let mut nb_vertices: i32 = 0;
    let mut i: i32;
    let mut idx_ptr: *mut point2d_index;

    /* Glyphs without outlines do not generate any vertices. */
    if (*glyph).outlines.count == 0 {
        return D3D_OK;
    }

    i = 0;
    while i < (*glyph).outlines.count {
        nb_vertices += (*(*glyph).outlines.items.offset(i as isize)).count;
        i += 1;
    }

    (*glyph).ordered_vertices.items = malloc(
        (nb_vertices as usize) * ::core::mem::size_of::<point2d_index>(),
    ) as *mut point2d_index;
    if (*glyph).ordered_vertices.items.is_null() {
        return E_OUTOFMEMORY;
    }

    idx_ptr = (*glyph).ordered_vertices.items;
    i = 0;
    while i < (*glyph).outlines.count {
        let outline: *mut outline = (*glyph).outlines.items.offset(i as isize);
        let mut j: i32;

        (*idx_ptr).outline = outline;
        (*idx_ptr).vertex = 0;
        idx_ptr = idx_ptr.offset(1);
        j = (*outline).count - 1;
        while j > 0 {
            (*idx_ptr).outline = outline;
            (*idx_ptr).vertex = j;
            idx_ptr = idx_ptr.offset(1);
            j -= 1;
        }
        i += 1;
    }
    (*glyph).ordered_vertices.count = nb_vertices;

    /* Native implementation seems to try to create a triangle fan from
     * the first outline point if the glyph only has one outline. */
    if (*glyph).outlines.count == 1 {
        let outline: *mut outline = (*glyph).outlines.items;
        let base: *mut D3DXVECTOR2 = &raw mut (*(*outline).items.offset(0 as isize)).pos;
        let mut last: *mut D3DXVECTOR2 = &raw mut (*(*outline).items.offset(1 as isize)).pos;
        let mut ccw: f32 = 0.0;

        i = 2;
        while i < (*outline).count {
            let next: *mut D3DXVECTOR2 = &raw mut (*(*outline).items.offset(i as isize)).pos;
            let mut v1: D3DXVECTOR2 = D3DXVECTOR2 { x: 0.0f32, y: 0.0f32 };
            let mut v2: D3DXVECTOR2 = D3DXVECTOR2 { x: 0.0f32, y: 0.0f32 };

            D3DXVec2Subtract(&raw mut v1, base, last);
            D3DXVec2Subtract(&raw mut v2, last, next);
            ccw = D3DXVec2CCW(&raw mut v1, &raw mut v2);
            if ccw > 0.0f32 {
                break;
            }

            last = next;
            i += 1;
        }
        if ccw <= 0.0 {
            let _ = 0;
            (*glyph).faces.items = malloc(
                (((*outline).count - 2) as usize) * ::core::mem::size_of::<face>(),
            ) as *mut face;
            if (*glyph).faces.items.is_null() {
                return E_OUTOFMEMORY;
            }

            (*glyph).faces.count = (*outline).count - 2;
            i = 0;
            while i < (*glyph).faces.count {
                (*(*glyph).faces.items.offset(i as isize))[0 as usize] = 0;
                (*(*glyph).faces.items.offset(i as isize))[1 as usize] = (i + 1) as WORD;
                (*(*glyph).faces.items.offset(i as isize))[2 as usize] = (i + 2) as WORD;
                i += 1;
            }
            return S_OK;
        }
    }

    /* Perform 2D polygon triangulation for complex glyphs.
     * Triangulation is performed using a sweep line concept, from right to left,
     * by processing vertices in sorted order. Complex polygons are split into
     * monotone polygons which are triangulated separately. */
    /* FIXME: The order of the faces is not consistent with the native implementation. */

    /* Reserve space for maximum possible faces from triangulation.
     * # faces for outer outlines = outline->count - 2
     * # faces for inner outlines = outline->count + 2
     * There must be at least 1 outer outline. */
    let _ = 0;
    (*glyph).faces.items = malloc(
        ((nb_vertices + (*glyph).outlines.count * 2 - 4) as usize)
            * ::core::mem::size_of::<face>(),
    ) as *mut face;
    if (*glyph).faces.items.is_null() {
        return E_OUTOFMEMORY;
    }

    qsort(
        (*glyph).ordered_vertices.items as *mut ::core::ffi::c_void,
        nb_vertices as usize,
        ::core::mem::size_of_val(&*(*glyph).ordered_vertices.items.offset(0 as isize)),
        Some(compare_vertex_indices as unsafe extern "C" fn(*const ::core::ffi::c_void, *const ::core::ffi::c_void) -> i32),
    );

    sweep_idx = 0;
    while sweep_idx < (*glyph).ordered_vertices.count {
        let mut start: i32 = 0;
        let mut end: i32 = (*triangulations).count;

        while start < end {
            let sweep_vtx: *mut D3DXVECTOR2 = get_ordered_vertex(glyph, sweep_idx as WORD);
            let current: i32 = (start + end) / 2;
            let mut t: *mut triangulation = (*triangulations).items.offset(current as isize);
            let mut on_top_outline: BOOL = (FALSE) as BOOL;
            let top_next: *mut D3DXVECTOR2;
            let bottom_next: *mut D3DXVECTOR2;
            let top_idx: WORD;
            let bottom_idx: WORD;

            if (*t).merging != 0 && (*t).last_on_top != 0 {
                top_next = triangulation_get_next_point(t.offset(1 as isize), glyph, (TRUE) as BOOL);
            } else {
                top_next = triangulation_get_next_point(t, glyph, (TRUE) as BOOL);
            }
            if sweep_vtx == top_next {
                if (*t).merging != 0 && (*t).last_on_top != 0 {
                    t = t.offset(1);
                }
                hr = triangulation_add_point(&raw mut t, triangulations, sweep_idx as WORD, (TRUE) as BOOL);
                if hr != S_OK {
                    return hr;
                }

                if t.offset(1 as isize)
                    < (*triangulations).items.offset((*triangulations).count as isize)
                    && triangulation_get_next_point(t.offset(1 as isize), glyph, (FALSE) as BOOL) == sweep_vtx
                {
                    /* point also on bottom outline of higher triangulation */
                    let mut t2: *mut triangulation = t.offset(1 as isize);
                    hr = triangulation_add_point(&raw mut t2, triangulations, sweep_idx as WORD, (FALSE) as BOOL);
                    if hr != S_OK {
                        return hr;
                    }

                    (*t).merging = (TRUE as i32);
                    (*t2).merging = (TRUE as i32);
                }
                on_top_outline = (TRUE) as BOOL;
            }

            if (*t).merging != 0 && (*t).last_on_top == 0 {
                bottom_next = triangulation_get_next_point(t.offset(-(1 as isize)), glyph, (FALSE) as BOOL);
            } else {
                bottom_next = triangulation_get_next_point(t, glyph, (FALSE) as BOOL);
            }
            if sweep_vtx == bottom_next {
                if (*t).merging != 0 && (*t).last_on_top == 0 {
                    t = t.offset(-1);
                }
                if on_top_outline != 0 {
                    /* outline finished */
                    remove_triangulation(triangulations, t);
                    break;
                }

                hr = triangulation_add_point(&raw mut t, triangulations, sweep_idx as WORD, (FALSE) as BOOL);
                if hr != S_OK {
                    return hr;
                }

                if t > (*triangulations).items
                    && triangulation_get_next_point(t.offset(-(1 as isize)), glyph, (TRUE) as BOOL) == sweep_vtx
                {
                    let mut t2: *mut triangulation = t.offset(-(1 as isize));
                    /* point also on top outline of lower triangulation */
                    hr = triangulation_add_point(&raw mut t2, triangulations, sweep_idx as WORD, (TRUE) as BOOL);
                    if hr != S_OK {
                        return hr;
                    }
                    t = t2.offset(1 as isize); /* t may be invalidated by triangulation merging */

                    (*t).merging = (TRUE as i32);
                    (*t2).merging = (TRUE as i32);
                }
                break;
            }
            if on_top_outline != 0 {
                break;
            }

            if (*t).last_on_top != 0 {
                top_idx = *(*t).vertex_stack.items.offset(((*t).vertex_stack.count - 1) as isize);
                bottom_idx = *(*t).vertex_stack.items.offset(0 as isize);
            } else {
                top_idx = *(*t).vertex_stack.items.offset(0 as isize);
                bottom_idx = *(*t).vertex_stack.items.offset(((*t).vertex_stack.count - 1) as isize);
            }

            /* check if the point is inside or outside this polygon */
            if get_line_to_point_y_distance(get_ordered_vertex(glyph, top_idx), top_next, sweep_vtx) > 0 as f32
            { /* above */
                start = current + 1;
            } else if get_line_to_point_y_distance(get_ordered_vertex(glyph, bottom_idx), bottom_next, sweep_vtx) < 0 as f32
            { /* below */
                end = current;
            } else if (*t).merging != 0 {
                /* inside, so cancel merging */
                let t2: *mut triangulation = if (*t).last_on_top != 0 {
                    t.offset(1 as isize)
                } else {
                    t.offset(-(1 as isize))
                };
                (*t).merging = (FALSE as i32);
                (*t2).merging = (FALSE as i32);
                hr = triangulation_add_point(&raw mut t, triangulations, sweep_idx as WORD, (*t).last_on_top);
                if hr != S_OK {
                    return hr;
                }
                hr = triangulation_add_point(&raw mut t2, triangulations, sweep_idx as WORD, (*t2).last_on_top);
                if hr != S_OK {
                    return hr;
                }
                break;
            } else {
                /* inside, so split polygon into two monotone parts */
                let mut t2: *mut triangulation = add_triangulation(triangulations);
                if t2.is_null() {
                    return E_OUTOFMEMORY;
                }
                MoveMemory!(
                    t.offset(1 as isize) as *mut ::core::ffi::c_void,
                    t as *const ::core::ffi::c_void,
                    ((t2.offset(1 as isize) as usize) - (t as usize)),
                );
                if (*t).last_on_top != 0 {
                    t2 = t.offset(1 as isize);
                } else {
                    t2 = t;
                    t = t.offset(1);
                }

                ZeroMemory!(
                    &raw mut (*t2).vertex_stack as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<word_array>(),
                );
                hr = add_vertex_index(
                    &raw mut (*t2).vertex_stack,
                    *(*t).vertex_stack.items.offset(((*t).vertex_stack.count - 1) as isize),
                );
                if hr != S_OK {
                    return hr;
                }
                hr = add_vertex_index(&raw mut (*t2).vertex_stack, sweep_idx as WORD);
                if hr != S_OK {
                    return hr;
                }
                (*t2).last_on_top = ((*t).last_on_top == 0) as BOOL;

                hr = triangulation_add_point(&raw mut t, triangulations, sweep_idx as WORD, (*t).last_on_top);
                if hr != S_OK {
                    return hr;
                }
                break;
            }
        }
        if start >= end {
            let t: *mut triangulation;
            let t2: *mut triangulation = add_triangulation(triangulations);
            if t2.is_null() {
                return E_OUTOFMEMORY;
            }
            t = (*triangulations).items.offset(start as isize);
            MoveMemory!(
                t.offset(1 as isize) as *mut ::core::ffi::c_void,
                t as *const ::core::ffi::c_void,
                ((t2.offset(1 as isize) as usize) - (t as usize)),
            );
            ZeroMemory!(t as *mut ::core::ffi::c_void, ::core::mem::size_of::<triangulation>());
            hr = add_vertex_index(&raw mut (*t).vertex_stack, sweep_idx as WORD);
            if hr != S_OK {
                return hr;
            }
        }
        sweep_idx += 1;
    }
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextW(
    device: *mut IDirect3DDevice9,
    hdc: HDC,
    text: *const WCHAR,
    mut deviation: f32,
    extrusion: f32,
    mesh_ptr: *mut *mut ID3DXMesh,
    adjacency: *mut *mut ID3DXBuffer,
    glyphmetrics: *mut GLYPHMETRICSFLOAT,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut mesh: *mut ID3DXMesh = core::ptr::null_mut();
    let mut nb_vertices: DWORD = 0;
    let mut nb_faces: DWORD = 0;
    let mut nb_front_faces: DWORD = 0;
    let mut nb_corners: DWORD = 0;
    let mut nb_outline_points: DWORD = 0;
    let mut vertices: *mut vertex = core::ptr::null_mut();
    let mut faces: *mut face = core::ptr::null_mut();
    let mut textlen: ::core::ffi::c_int = 0;
    let mut offset_x: f32 = 0.0;
    let mut lf: LOGFONTW = core::mem::zeroed();
    let mut otm: OUTLINETEXTMETRICW = core::mem::zeroed();
    let mut font: HFONT = core::ptr::null_mut();
    let mut oldfont: HFONT = core::ptr::null_mut();
    let identity: MAT2 = _MAT2 {
        eM11: _FIXED {
            fract: 0 as WORD,
            value: 1 as ::core::ffi::c_short,
        },
        eM12: _FIXED {
            fract: 0 as WORD,
            value: 0 as ::core::ffi::c_short,
        },
        eM21: _FIXED {
            fract: 0 as WORD,
            value: 0 as ::core::ffi::c_short,
        },
        eM22: _FIXED {
            fract: 0 as WORD,
            value: 1 as ::core::ffi::c_short,
        },
    };
    let mut raw_outline: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut bufsize: ::core::ffi::c_int = 0;
    let mut glyphs: *mut glyphinfo = core::ptr::null_mut();
    let mut gm: GLYPHMETRICS = core::mem::zeroed();
    let mut triangulations: triangulation_array = triangulation_array {
        count: 0,
        capacity: 0,
        items: core::ptr::null_mut(),
        glyph: core::ptr::null_mut(),
    };
    let mut i: ::core::ffi::c_int;
    let mut vertex_ptr: *mut vertex;
    let mut face_ptr: *mut face;
    let mut max_deviation_sq: f32;
    let cos_table: cos_table = cos_table {
        cos_half: cosf(D3DXToRadian(0.5f32)),
        cos_45: cosf(D3DXToRadian(45.0f32)),
        cos_90: cosf(D3DXToRadian(90.0f32)),
    };
    let mut f1: ::core::ffi::c_int;
    let mut f2: ::core::ffi::c_int;

    TRACE!(
        b"(%p, %p, %s, %f, %f, %p, %p, %p)\n\0".as_ptr() as PCHAR,
        device,
        hdc,
        debugstr_w(text),
        deviation as f64,
        extrusion as f64,
        mesh_ptr,
        adjacency,
        glyphmetrics,
    );

    if device.is_null()
        || hdc.is_null()
        || text.is_null()
        || *text == 0
        || deviation < 0.0
        || extrusion < 0.0
        || mesh_ptr.is_null()
    {
        return D3DERR_INVALIDCALL;
    }

    if !adjacency.is_null() {
        FIXME!(b"Case of adjacency != NULL not implemented.\n\0".as_ptr() as PCHAR);
        return E_NOTIMPL;
    }

    if GetObjectW(
        GetCurrentObject(hdc, OBJ_FONT) as HANDLE,
        ::core::mem::size_of::<LOGFONTW>() as ::core::ffi::c_int,
        &raw mut lf as LPVOID,
    ) == 0
        || GetOutlineTextMetricsW(
            hdc,
            ::core::mem::size_of::<OUTLINETEXTMETRICW>() as UINT,
            &raw mut otm,
        ) == 0
    {
        return D3DERR_INVALIDCALL;
    }

    if deviation == 0.0 {
        deviation = 1.0 / otm.otmEMSquare as f32;
    }
    max_deviation_sq = deviation * deviation;

    lf.lfHeight = otm.otmEMSquare as LONG;
    lf.lfWidth = 0 as LONG;
    font = CreateFontIndirectW(&raw mut lf);
    'error: {
        if font.is_null() {
            hr = E_OUTOFMEMORY;
            break 'error;
        }
        oldfont = SelectObject(hdc, font as HGDIOBJ) as HFONT;

        textlen = lstrlenW(text as LPCWSTR);
        i = 0;
        while i < textlen {
            let datasize: ::core::ffi::c_int = GetGlyphOutlineW(
                hdc,
                *text.offset(i as isize) as UINT,
                GGO_NATIVE as UINT,
                &raw mut gm,
                0 as DWORD,
                core::ptr::null_mut(),
                &raw const identity,
            ) as ::core::ffi::c_int;
            if datasize < 0 {
                return D3DERR_INVALIDCALL;
            }
            if bufsize < datasize {
                bufsize = datasize;
            }
            i += 1;
        }
        if bufsize == 0 {
            hr = D3DERR_INVALIDCALL;
            break 'error;
        }

        glyphs = calloc(
            textlen as size_t,
            ::core::mem::size_of::<glyphinfo>() as size_t,
        ) as *mut glyphinfo;
        raw_outline = malloc(bufsize as size_t);
        if glyphs.is_null() || raw_outline.is_null() {
            hr = E_OUTOFMEMORY;
            break 'error;
        }

        offset_x = 0.0;
        i = 0;
        while i < textlen {
            (*glyphs.offset(i as isize)).offset_x = offset_x;

            let datasize: ::core::ffi::c_int = GetGlyphOutlineW(
                hdc,
                *text.offset(i as isize) as UINT,
                GGO_NATIVE as UINT,
                &raw mut gm,
                bufsize as DWORD,
                raw_outline as LPVOID,
                &raw const identity,
            ) as ::core::ffi::c_int;
            hr = create_outline(
                glyphs.offset(i as isize),
                raw_outline,
                datasize,
                max_deviation_sq,
                otm.otmEMSquare as ::core::ffi::c_uint,
                &raw const cos_table,
            );
            if hr != S_OK {
                break 'error;
            }

            triangulations.glyph = glyphs.offset(i as isize);
            hr = triangulate(&raw mut triangulations);
            if hr != S_OK {
                break 'error;
            }
            if triangulations.count != 0 {
                ERR!(
                    b"%d incomplete triangulations of glyph (%u).\n\0".as_ptr() as PCHAR,
                    triangulations.count,
                    *text.offset(i as isize) as ::core::ffi::c_int,
                );
                triangulations.count = 0;
            }

            if !glyphmetrics.is_null() {
                (*glyphmetrics.offset(i as isize)).gmfBlackBoxX =
                    gm.gmBlackBoxX as f32 / otm.otmEMSquare as f32;
                (*glyphmetrics.offset(i as isize)).gmfBlackBoxY =
                    gm.gmBlackBoxY as f32 / otm.otmEMSquare as f32;
                (*glyphmetrics.offset(i as isize)).gmfptGlyphOrigin.x =
                    gm.gmptGlyphOrigin.x as f32 / otm.otmEMSquare as f32;
                (*glyphmetrics.offset(i as isize)).gmfptGlyphOrigin.y =
                    gm.gmptGlyphOrigin.y as f32 / otm.otmEMSquare as f32;
                (*glyphmetrics.offset(i as isize)).gmfCellIncX =
                    gm.gmCellIncX as ::core::ffi::c_int as f32 / otm.otmEMSquare as f32;
                (*glyphmetrics.offset(i as isize)).gmfCellIncY =
                    gm.gmCellIncY as ::core::ffi::c_int as f32 / otm.otmEMSquare as f32;
            }
            offset_x += gm.gmCellIncX as ::core::ffi::c_int as f32 / otm.otmEMSquare as f32;
            i += 1;
        }

        /* corner points need an extra vertex for the different side faces normals */
        nb_corners = 0;
        nb_outline_points = 0;
        nb_front_faces = 0;
        i = 0;
        while i < textlen {
            let mut j: ::core::ffi::c_int;
            nb_outline_points = nb_outline_points
                .wrapping_add((*glyphs.offset(i as isize)).ordered_vertices.count as DWORD);
            nb_front_faces =
                nb_front_faces.wrapping_add((*glyphs.offset(i as isize)).faces.count as DWORD);
            j = 0;
            while j < (*glyphs.offset(i as isize)).outlines.count {
                let mut k: ::core::ffi::c_int;
                let outline: *mut outline =
                    (*glyphs.offset(i as isize)).outlines.items.offset(j as isize);
                nb_corners = nb_corners.wrapping_add(1); /* first outline point always repeated as a corner */
                k = 1;
                while k < (*outline).count {
                    if (*(*outline).items.offset(k as isize)).corner as u64 != 0 {
                        nb_corners = nb_corners.wrapping_add(1);
                    }
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }

        nb_vertices = nb_outline_points
            .wrapping_add(nb_corners)
            .wrapping_mul(2 as DWORD)
            .wrapping_add(nb_outline_points.wrapping_mul(2 as DWORD));
        nb_faces = nb_outline_points
            .wrapping_mul(2 as DWORD)
            .wrapping_add(nb_front_faces.wrapping_mul(2 as DWORD));

        hr = D3DXCreateMeshFVF(
            nb_faces,
            nb_vertices,
            D3DXMESH_MANAGED as DWORD,
            (D3DFVF_XYZ | D3DFVF_NORMAL) as DWORD,
            device,
            &raw mut mesh,
        );
        if hr < 0 {
            break 'error;
        }

        hr = (*(*mesh).lpVtbl)
            .LockVertexBuffer
            .unwrap_unchecked()(
            mesh,
            0 as DWORD,
            &raw mut vertices as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'error;
        }

        hr = (*(*mesh).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked()(
            mesh,
            0 as DWORD,
            &raw mut faces as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            break 'error;
        }

        /* convert 2D vertices and faces into 3D mesh */
        vertex_ptr = vertices;
        face_ptr = faces;
        if extrusion == 0.0 {
            f1 = 1;
            f2 = 2;
        } else {
            f1 = 2;
            f2 = 1;
        }
        i = 0;
        while i < textlen {
            let mut j_0: ::core::ffi::c_int;
            let mut count: ::core::ffi::c_int;
            let mut back_vertices: *mut vertex;
            let mut back_faces: *mut face;

            /* side vertices and faces */
            j_0 = 0;
            while j_0 < (*glyphs.offset(i as isize)).outlines.count {
                let mut outline_vertices: *mut vertex = vertex_ptr;
                let outline_0: *mut outline =
                    (*glyphs.offset(i as isize)).outlines.items.offset(j_0 as isize);
                let mut k_0: ::core::ffi::c_int;
                let mut prevpt: *mut point2d = (*outline_0)
                    .items
                    .offset(((*outline_0).count - 1) as isize);
                let mut pt: *mut point2d = (*outline_0)
                    .items
                    .offset(0 as isize);

                k_0 = 1;
                while k_0 <= (*outline_0).count {
                    let mut vtx: vertex = core::mem::zeroed();
                    let nextpt: *mut point2d = (*outline_0)
                        .items
                        .offset((k_0 % (*outline_0).count) as isize);
                    let vtx_idx: WORD = vertex_ptr.offset_from(vertices) as ::core::ffi::c_longlong
                        as WORD;
                    let mut vec: D3DXVECTOR2 = core::mem::zeroed();

                    if (*pt).corner as ::core::ffi::c_uint
                        == POINTTYPE_CURVE_START as ::core::ffi::c_uint
                    {
                        D3DXVec2Subtract(
                            &raw mut vec,
                            &raw mut (*pt).pos,
                            &raw mut (*prevpt).pos,
                        );
                    } else if (*pt).corner as u64 != 0 {
                        D3DXVec2Subtract(
                            &raw mut vec,
                            &raw mut (*nextpt).pos,
                            &raw mut (*pt).pos,
                        );
                    } else {
                        D3DXVec2Subtract(
                            &raw mut vec,
                            &raw mut (*nextpt).pos,
                            &raw mut (*prevpt).pos,
                        );
                    }
                    D3DXVec2Normalize(&raw mut vec, &raw mut vec);
                    vtx.normal.x = -vec.y;
                    vtx.normal.y = vec.x;
                    vtx.normal.z = 0 as f32;

                    vtx.position.x = (*pt).pos.x + (*glyphs.offset(i as isize)).offset_x;
                    vtx.position.y = (*pt).pos.y;
                    vtx.position.z = 0 as f32;
                    *vertex_ptr = vtx;
                    vertex_ptr = vertex_ptr.offset(1);

                    vtx.position.z = -extrusion;
                    *vertex_ptr = vtx;
                    vertex_ptr = vertex_ptr.offset(1);

                    vtx.position.x = (*nextpt).pos.x + (*glyphs.offset(i as isize)).offset_x;
                    vtx.position.y = (*nextpt).pos.y;
                    if (*pt).corner as ::core::ffi::c_uint != 0
                        && (*nextpt).corner as ::core::ffi::c_uint != 0
                        && (*nextpt).corner as ::core::ffi::c_uint
                            != POINTTYPE_CURVE_END as ::core::ffi::c_uint
                    {
                        vtx.position.z = -extrusion;
                        *vertex_ptr = vtx;
                        vertex_ptr = vertex_ptr.offset(1);
                        vtx.position.z = 0 as f32;
                        *vertex_ptr = vtx;
                        vertex_ptr = vertex_ptr.offset(1);

                        (*face_ptr)[0 as usize] = vtx_idx;
                        (*face_ptr)[1 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
                                as WORD;
                        (*face_ptr)[2 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as WORD;
                        face_ptr = face_ptr.offset(1);

                        (*face_ptr)[0 as usize] = vtx_idx;
                        (*face_ptr)[1 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 3 as ::core::ffi::c_int)
                                as WORD;
                        (*face_ptr)[2 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
                                as WORD;
                        face_ptr = face_ptr.offset(1);
                    } else {
                        if (*nextpt).corner as u64 != 0 {
                            if (*nextpt).corner as ::core::ffi::c_uint
                                == POINTTYPE_CURVE_END as ::core::ffi::c_uint
                            {
                                let nextpt2: *mut D3DXVECTOR2 = &raw mut (*(*outline_0).items.offset(
                                    ((k_0 + 1 as ::core::ffi::c_int)
                                        % (*outline_0).count) as isize,
                                ))
                                .pos;
                                D3DXVec2Subtract(&raw mut vec, nextpt2, &raw mut (*nextpt).pos);
                            } else {
                                D3DXVec2Subtract(
                                    &raw mut vec,
                                    &raw mut (*nextpt).pos,
                                    &raw mut (*pt).pos,
                                );
                            }
                            D3DXVec2Normalize(&raw mut vec, &raw mut vec);
                            vtx.normal.x = -vec.y;
                            vtx.normal.y = vec.x;

                            vtx.position.z = 0 as f32;
                            *vertex_ptr = vtx;
                            vertex_ptr = vertex_ptr.offset(1);
                            vtx.position.z = -extrusion;
                            *vertex_ptr = vtx;
                            vertex_ptr = vertex_ptr.offset(1);
                        }

                        (*face_ptr)[0 as usize] = vtx_idx;
                        (*face_ptr)[1 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 3 as ::core::ffi::c_int)
                                as WORD;
                        (*face_ptr)[2 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as WORD;
                        face_ptr = face_ptr.offset(1);

                        (*face_ptr)[0 as usize] = vtx_idx;
                        (*face_ptr)[1 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 2 as ::core::ffi::c_int)
                                as WORD;
                        (*face_ptr)[2 as usize] =
                            (vtx_idx as ::core::ffi::c_int + 3 as ::core::ffi::c_int)
                                as WORD;
                        face_ptr = face_ptr.offset(1);
                    }

                    prevpt = pt;
                    pt = nextpt;
                    k_0 += 1;
                }
                if (*pt).corner as u64 == 0 {
                    *vertex_ptr = *outline_vertices;
                    outline_vertices = outline_vertices.offset(1);
                    vertex_ptr = vertex_ptr.offset(1);
                    *vertex_ptr = *outline_vertices;
                    outline_vertices = outline_vertices.offset(1);
                    vertex_ptr = vertex_ptr.offset(1);
                }
                j_0 += 1;
            }

            /* back vertices and faces */
            back_faces = face_ptr;
            back_vertices = vertex_ptr;
            j_0 = 0;
            while j_0 < (*glyphs.offset(i as isize)).ordered_vertices.count {
                let pt_0: *mut D3DXVECTOR2 = get_ordered_vertex(
                    glyphs.offset(i as isize),
                    j_0 as WORD,
                );
                (*vertex_ptr).position.x = (*pt_0).x + (*glyphs.offset(i as isize)).offset_x;
                (*vertex_ptr).position.y = (*pt_0).y;
                (*vertex_ptr).position.z = 0 as f32;
                (*vertex_ptr).normal.x = 0 as f32;
                (*vertex_ptr).normal.y = 0 as f32;
                (*vertex_ptr).normal.z = 1 as f32;
                vertex_ptr = vertex_ptr.offset(1);
                j_0 += 1;
            }
            count = back_vertices.offset_from(vertices) as ::core::ffi::c_longlong
                as ::core::ffi::c_int;
            j_0 = 0;
            while j_0 < (*glyphs.offset(i as isize)).faces.count {
                let f: *mut face = (*glyphs.offset(i as isize)).faces.items.offset(j_0 as isize);
                (*face_ptr)[0 as usize] =
                    ((*f)[0 as usize] as ::core::ffi::c_int + count) as WORD;
                (*face_ptr)[1 as usize] =
                    ((*f)[1 as usize] as ::core::ffi::c_int + count) as WORD;
                (*face_ptr)[2 as usize] =
                    ((*f)[2 as usize] as ::core::ffi::c_int + count) as WORD;
                face_ptr = face_ptr.offset(1);
                j_0 += 1;
            }

            /* front vertices and faces */
            count = vertex_ptr.offset_from(back_vertices) as ::core::ffi::c_longlong
                as ::core::ffi::c_int;
            j_0 = count;
            while j_0 != 0 {
                j_0 -= 1;
                (*vertex_ptr).position.x = (*back_vertices).position.x;
                (*vertex_ptr).position.y = (*back_vertices).position.y;
                (*vertex_ptr).position.z = -extrusion;
                (*vertex_ptr).normal.x = 0 as f32;
                (*vertex_ptr).normal.y = 0 as f32;
                (*vertex_ptr).normal.z = if extrusion == 0.0 { 1.0 } else { -1.0 };
                vertex_ptr = vertex_ptr.offset(1);
                back_vertices = back_vertices.offset(1);
            }
            j_0 = face_ptr.offset_from(back_faces) as ::core::ffi::c_longlong as ::core::ffi::c_int;
            while j_0 != 0 {
                j_0 -= 1;
                (*face_ptr)[0 as usize] =
                    ((*back_faces)[0 as usize] as ::core::ffi::c_int + count)
                        as WORD;
                (*face_ptr)[1 as usize] =
                    ((*back_faces)[f1 as usize] as ::core::ffi::c_int + count) as WORD;
                (*face_ptr)[2 as usize] =
                    ((*back_faces)[f2 as usize] as ::core::ffi::c_int + count) as WORD;
                face_ptr = face_ptr.offset(1);
                back_faces = back_faces.offset(1);
            }
            i += 1;
        }

        *mesh_ptr = mesh;
        hr = D3D_OK;
    }

    /* error: */
    if !mesh.is_null() {
        if !faces.is_null() {
            (*(*mesh).lpVtbl)
                .UnlockIndexBuffer
                .unwrap_unchecked()(mesh);
        }
        if !vertices.is_null() {
            (*(*mesh).lpVtbl)
                .UnlockVertexBuffer
                .unwrap_unchecked()(mesh);
        }
        if hr != D3D_OK {
            (*(*mesh).lpVtbl)
                .Release
                .unwrap_unchecked()(mesh);
        }
    }
    if !glyphs.is_null() {
        i = 0;
        while i < textlen {
            let mut j_1: ::core::ffi::c_int;
            j_1 = 0;
            while j_1 < (*glyphs.offset(i as isize)).outlines.count {
                free(
                    (*(*glyphs.offset(i as isize)).outlines.items.offset(j_1 as isize)).items
                        as *mut ::core::ffi::c_void,
                );
                j_1 += 1;
            }
            free(
                (*glyphs.offset(i as isize)).outlines.items as *mut ::core::ffi::c_void,
            );
            free((*glyphs.offset(i as isize)).faces.items as *mut ::core::ffi::c_void);
            free(
                (*glyphs.offset(i as isize)).ordered_vertices.items as *mut ::core::ffi::c_void,
            );
            i += 1;
        }
        free(glyphs as *mut ::core::ffi::c_void);
    }
    if !triangulations.items.is_null() {
        let mut i_0: ::core::ffi::c_int = 0;
        while i_0 < triangulations.count {
            free(
                (*triangulations.items.offset(i_0 as isize)).vertex_stack.items
                    as *mut ::core::ffi::c_void,
            );
            i_0 += 1;
        }
        free(triangulations.items as *mut ::core::ffi::c_void);
    }
    free(raw_outline);
    if !oldfont.is_null() {
        SelectObject(hdc, oldfont as HGDIOBJ);
    }
    if !font.is_null() {
        DeleteObject(font as HGDIOBJ);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXValidMesh(
    mesh: *mut ID3DXMesh,
    adjacency: *const DWORD,
    errors_and_warnings: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("mesh %p, adjacency %p, errors_and_warnings %p stub.\n", mesh, adjacency, errors_and_warnings);
    E_NOTIMPL
}
unsafe extern "C" fn weld_float1(to: *mut ::core::ffi::c_void, from: *mut ::core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let v1: *mut FLOAT = to as *mut FLOAT;
    let v2: *mut FLOAT = from as *mut FLOAT;
    if fabsf(*v1 - *v2) <= epsilon {
        *v1 = *v2;
        return (TRUE) as BOOL;
    }
    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_float2(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let v1: *mut D3DXVECTOR2 = to as *mut D3DXVECTOR2;
    let v2: *mut D3DXVECTOR2 = from as *mut D3DXVECTOR2;
    let diff_x: FLOAT = fabsf((*v1).x - (*v2).x);
    let diff_y: FLOAT = fabsf((*v1).y - (*v2).y);
    let max_abs_diff: FLOAT = max(diff_x, diff_y);

    if max_abs_diff <= epsilon {
        memcpy(to, from, core::mem::size_of::<D3DXVECTOR2>());

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_float3(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let v1: *mut D3DXVECTOR3 = to as *mut D3DXVECTOR3;
    let v2: *mut D3DXVECTOR3 = from as *mut D3DXVECTOR3;
    let diff_x: FLOAT = fabsf((*v1).x - (*v2).x);
    let diff_y: FLOAT = fabsf((*v1).y - (*v2).y);
    let diff_z: FLOAT = fabsf((*v1).z - (*v2).z);
    let mut max_abs_diff: FLOAT = max(diff_x, diff_y);
    max_abs_diff = max(diff_z, max_abs_diff);

    if max_abs_diff <= epsilon {
        memcpy(to, from, core::mem::size_of::<D3DXVECTOR3>());

        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}
unsafe extern "C" fn weld_float4(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let v1: *mut D3DXVECTOR4 = to as *mut D3DXVECTOR4;
    let v2: *mut D3DXVECTOR4 = from as *mut D3DXVECTOR4;
    let diff_x: FLOAT = fabsf((*v1).x - (*v2).x);
    let diff_y: FLOAT = fabsf((*v1).y - (*v2).y);
    let diff_z: FLOAT = fabsf((*v1).z - (*v2).z);
    let diff_w: FLOAT = fabsf((*v1).w - (*v2).w);
    let mut max_abs_diff: FLOAT = max(diff_x, diff_y);
    max_abs_diff = max(diff_z, max_abs_diff);
    max_abs_diff = max(diff_w, max_abs_diff);

    if max_abs_diff <= epsilon {
        memcpy(to, from, ::core::mem::size_of::<D3DXVECTOR4>() as size_t);

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_ubyte4(to: *mut ::core::ffi::c_void, from: *mut ::core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let b1 = to as *mut BYTE;
    let b2 = from as *mut BYTE;
    let truncated_epsilon: BYTE = epsilon as BYTE;
    let diff_x: BYTE = (if *b1.add(0 as usize) > *b2.add(0 as usize) {
        *b1.add(0 as usize) as ::core::ffi::c_int - *b2.add(0 as usize) as ::core::ffi::c_int
    } else {
        *b2.add(0 as usize) as ::core::ffi::c_int - *b1.add(0 as usize) as ::core::ffi::c_int
    }) as BYTE;
    let diff_y: BYTE = (if *b1.add(1 as usize) > *b2.add(1 as usize) {
        *b1.add(1 as usize) as ::core::ffi::c_int - *b2.add(1 as usize) as ::core::ffi::c_int
    } else {
        *b2.add(1 as usize) as ::core::ffi::c_int - *b1.add(1 as usize) as ::core::ffi::c_int
    }) as BYTE;
    let diff_z: BYTE = (if *b1.add(2 as usize) > *b2.add(2 as usize) {
        *b1.add(2 as usize) as ::core::ffi::c_int - *b2.add(2 as usize) as ::core::ffi::c_int
    } else {
        *b2.add(2 as usize) as ::core::ffi::c_int - *b1.add(2 as usize) as ::core::ffi::c_int
    }) as BYTE;
    let diff_w: BYTE = (if *b1.add(3 as usize) > *b2.add(3 as usize) {
        *b1.add(3 as usize) as ::core::ffi::c_int - *b2.add(3 as usize) as ::core::ffi::c_int
    } else {
        *b2.add(3 as usize) as ::core::ffi::c_int - *b1.add(3 as usize) as ::core::ffi::c_int
    }) as BYTE;
    let mut max_diff: BYTE = max(diff_x, diff_y);
    max_diff = max(diff_z, max_diff);
    max_diff = max(diff_w, max_diff);

    if max_diff <= truncated_epsilon {
        memcpy(to, from, (4 as usize) * ::core::mem::size_of::<BYTE>());

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_ubyte4n(to: *mut ::core::ffi::c_void, from: *mut ::core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    weld_ubyte4(to, from, epsilon * UCHAR_MAX as FLOAT)
}

unsafe extern "C" fn weld_d3dcolor(
    to: *mut core::ffi::c_void,
    from: *mut core::ffi::c_void,
    epsilon: FLOAT,
) -> BOOL {
    weld_ubyte4n(to, from, epsilon)
}
unsafe extern "C" fn weld_short2(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let s1 = to as *mut SHORT;
    let s2 = from as *mut SHORT;
    let truncated_epsilon = epsilon as SHORT;
    let diff_x = abs(
        *s1.offset(0 as isize) as core::ffi::c_int
            - *s2.offset(0 as isize) as core::ffi::c_int,
    ) as SHORT;
    let diff_y = abs(
        *s1.offset(1 as isize) as core::ffi::c_int
            - *s2.offset(1 as isize) as core::ffi::c_int,
    ) as SHORT;
    let max_abs_diff = max(diff_x, diff_y);

    if max_abs_diff as core::ffi::c_int <= truncated_epsilon as core::ffi::c_int {
        memcpy(
            to,
            from,
            2 * core::mem::size_of::<SHORT>(),
        );

        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}
unsafe extern "C" fn weld_short2n(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    return weld_short2(to, from, epsilon * SHRT_MAX as FLOAT);
}
unsafe extern "C" fn weld_short4(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let s1: *mut SHORT = to as *mut SHORT;
    let s2: *mut SHORT = from as *mut SHORT;
    let truncated_epsilon: SHORT = epsilon as SHORT;
    let diff_x: SHORT = abs(
        *s1.offset(0 as isize) as core::ffi::c_int
            - *s2.offset(0 as isize) as core::ffi::c_int,
    ) as SHORT;
    let diff_y: SHORT = abs(
        *s1.offset(1 as isize) as core::ffi::c_int
            - *s2.offset(1 as isize) as core::ffi::c_int,
    ) as SHORT;
    let diff_z: SHORT = abs(
        *s1.offset(2 as isize) as core::ffi::c_int
            - *s2.offset(2 as isize) as core::ffi::c_int,
    ) as SHORT;
    let diff_w: SHORT = abs(
        *s1.offset(3 as isize) as core::ffi::c_int
            - *s2.offset(3 as isize) as core::ffi::c_int,
    ) as SHORT;
    let mut max_abs_diff: SHORT = max(diff_x as core::ffi::c_int, diff_y as core::ffi::c_int) as SHORT;
    max_abs_diff = max(diff_z as core::ffi::c_int, max_abs_diff as core::ffi::c_int) as SHORT;
    max_abs_diff = max(diff_w as core::ffi::c_int, max_abs_diff as core::ffi::c_int) as SHORT;

    if (max_abs_diff as core::ffi::c_int) <= (truncated_epsilon as core::ffi::c_int) {
        memcpy(
            to,
            from,
            (4 * core::mem::size_of::<SHORT>()) as usize,
        );

        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}
unsafe extern "C" fn weld_short4n(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    return weld_short4(to, from, epsilon * SHRT_MAX as FLOAT);
}
unsafe extern "C" fn weld_ushort2n(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let s1 = to as *mut USHORT;
    let s2 = from as *mut USHORT;
    let scaled_epsilon: USHORT = (epsilon * (USHRT_MAX) as FLOAT) as USHORT;
    let diff_x: USHORT = (if *s1.add(0 as usize) > *s2.add(0 as usize) {
        *s1.add(0 as usize) as i32 - *s2.add(0 as usize) as i32
    } else {
        *s2.add(0 as usize) as i32 - *s1.add(0 as usize) as i32
    }) as USHORT;
    let diff_y: USHORT = (if *s1.add(1 as usize) > *s2.add(1 as usize) {
        *s1.add(1 as usize) as i32 - *s2.add(1 as usize) as i32
    } else {
        *s2.add(1 as usize) as i32 - *s1.add(1 as usize) as i32
    }) as USHORT;
    let max_diff: USHORT = max(diff_x, diff_y);

    if max_diff <= scaled_epsilon {
        memcpy(
            to,
            from,
            (2 as size_t).wrapping_mul(::core::mem::size_of::<USHORT>() as size_t),
        );

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_ushort4n(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let s1 = to as *mut USHORT;
    let s2 = from as *mut USHORT;
    let scaled_epsilon = (epsilon * USHRT_MAX) as USHORT;
    let diff_x: USHORT = if *s1.offset(0 as isize) > *s2.offset(0 as isize) {
        *s1.offset(0 as isize) - *s2.offset(0 as isize)
    } else {
        *s2.offset(0 as isize) - *s1.offset(0 as isize)
    };
    let diff_y: USHORT = if *s1.offset(1 as isize) > *s2.offset(1 as isize) {
        *s1.offset(1 as isize) - *s2.offset(1 as isize)
    } else {
        *s2.offset(1 as isize) - *s1.offset(1 as isize)
    };
    let diff_z: USHORT = if *s1.offset(2 as isize) > *s2.offset(2 as isize) {
        *s1.offset(2 as isize) - *s2.offset(2 as isize)
    } else {
        *s2.offset(2 as isize) - *s1.offset(2 as isize)
    };
    let diff_w: USHORT = if *s1.offset(3 as isize) > *s2.offset(3 as isize) {
        *s1.offset(3 as isize) - *s2.offset(3 as isize)
    } else {
        *s2.offset(3 as isize) - *s1.offset(3 as isize)
    };
    let mut max_diff: USHORT = max(diff_x, diff_y);
    max_diff = max(diff_z, max_diff);
    max_diff = max(diff_w, max_diff);

    if max_diff <= scaled_epsilon {
        memcpy(to, from, (4 as usize) * core::mem::size_of::<USHORT>());

        return (TRUE) as BOOL;
    }

    (FALSE as i32)
}
unsafe extern "C" fn dword_to_udec3(d: DWORD) -> udec3 {
    let mut v: udec3 = udec3 {
        x: 0,
        y: 0,
        z: 0,
        w: 0,
    };

    v.x = (d & 0x3ff) as UINT;
    v.y = ((d & 0xffc00) >> 10) as UINT;
    v.z = ((d & 0x3ff00000) >> 20) as UINT;
    v.w = ((d & 0xc0000000) >> 30) as UINT;

    return v;
}
unsafe extern "C" fn weld_udec3(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let d1: *mut DWORD = to as *mut DWORD;
    let d2: *mut DWORD = from as *mut DWORD;
    let v1: udec3 = dword_to_udec3(*d1);
    let v2: udec3 = dword_to_udec3(*d2);
    let truncated_epsilon: UINT = epsilon as UINT;
    let diff_x: UINT = if v1.x > v2.x { v1.x.wrapping_sub(v2.x) } else { v2.x.wrapping_sub(v1.x) };
    let diff_y: UINT = if v1.y > v2.y { v1.y.wrapping_sub(v2.y) } else { v2.y.wrapping_sub(v1.y) };
    let diff_z: UINT = if v1.z > v2.z { v1.z.wrapping_sub(v2.z) } else { v2.z.wrapping_sub(v1.z) };
    let diff_w: UINT = if v1.w > v2.w { v1.w.wrapping_sub(v2.w) } else { v2.w.wrapping_sub(v1.w) };
    let mut max_diff: UINT = max(diff_x, diff_y);
    max_diff = max(diff_z, max_diff);
    max_diff = max(diff_w, max_diff);

    if max_diff <= truncated_epsilon {
        memcpy(to, from, core::mem::size_of::<DWORD>() as size_t);

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn dword_to_dec3n(d: DWORD) -> dec3n {
    let mut v: dec3n = dec3n {
        x: 0,
        y: 0,
        z: 0,
        w: 0,
    };

    v.x = (d & 0x3ff) as INT;
    v.y = ((d & 0xffc00) >> 10) as INT;
    v.z = ((d & 0x3ff00000) >> 20) as INT;
    v.w = ((d & 0xc0000000) >> 30) as INT;

    return v;
}
unsafe extern "C" fn weld_dec3n(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let MAX_DEC3N: UINT = 511 as UINT;
    let d1: *mut DWORD = to as *mut DWORD;
    let d2: *mut DWORD = from as *mut DWORD;
    let v1: dec3n = dword_to_dec3n(*d1);
    let v2: dec3n = dword_to_dec3n(*d2);
    let scaled_epsilon: INT = (epsilon * MAX_DEC3N as FLOAT) as INT;
    let diff_x: INT = abs(v1.x - v2.x);
    let diff_y: INT = abs(v1.y - v2.y);
    let diff_z: INT = abs(v1.z - v2.z);
    let diff_w: INT = abs(v1.w - v2.w);
    let mut max_abs_diff: INT = max(diff_x, diff_y);
    max_abs_diff = max(diff_z, max_abs_diff);
    max_abs_diff = max(diff_w, max_abs_diff);

    if max_abs_diff <= scaled_epsilon {
        memcpy(to, from, ::core::mem::size_of::<DWORD>() as size_t);

        return TRUE as BOOL;
    }

    return FALSE as BOOL;
}
unsafe extern "C" fn weld_float16_2(to: *mut core::ffi::c_void, from: *mut core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let v1_float16: *mut D3DXFLOAT16 = to as *mut D3DXFLOAT16;
    let v2_float16: *mut D3DXFLOAT16 = from as *mut D3DXFLOAT16;
    let mut diff_x: FLOAT;
    let mut diff_y: FLOAT;
    let mut max_abs_diff: FLOAT;
    let mut v1: [FLOAT; NUM_ELEM] = [0.0; NUM_ELEM];
    let mut v2: [FLOAT; NUM_ELEM] = [0.0; NUM_ELEM];

    D3DXFloat16To32Array(v1.as_mut_ptr(), v1_float16, NUM_ELEM as UINT);
    D3DXFloat16To32Array(v2.as_mut_ptr(), v2_float16, NUM_ELEM as UINT);

    diff_x = fabsf(v1[0] - v2[0]);
    diff_y = fabsf(v1[1] - v2[1]);
    max_abs_diff = max(diff_x, diff_y);

    if max_abs_diff <= epsilon {
        memcpy(
            to,
            from,
            (2 as size_t).wrapping_mul(core::mem::size_of::<D3DXFLOAT16>() as size_t),
        );

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_float16_4(to: *mut ::core::ffi::c_void, from: *mut ::core::ffi::c_void, epsilon: FLOAT) -> BOOL {
    let v1_float16: *mut D3DXFLOAT16 = to as *mut D3DXFLOAT16;
    let v2_float16: *mut D3DXFLOAT16 = from as *mut D3DXFLOAT16;
    let mut diff_x: FLOAT;
    let mut diff_y: FLOAT;
    let mut diff_z: FLOAT;
    let mut diff_w: FLOAT;
    let mut max_abs_diff: FLOAT;
    let mut v1: [FLOAT; NUM_ELEM] = [0.0; NUM_ELEM];
    let mut v2: [FLOAT; NUM_ELEM] = [0.0; NUM_ELEM];

    D3DXFloat16To32Array(v1.as_mut_ptr(), v1_float16, NUM_ELEM);
    D3DXFloat16To32Array(v2.as_mut_ptr(), v2_float16, NUM_ELEM);

    diff_x = fabsf(v1[0] - v2[0]);
    diff_y = fabsf(v1[1] - v2[1]);
    diff_z = fabsf(v1[2] - v2[2]);
    diff_w = fabsf(v1[3] - v2[3]);
    max_abs_diff = max(diff_x, diff_y);
    max_abs_diff = max(diff_z, max_abs_diff);
    max_abs_diff = max(diff_w, max_abs_diff);

    if max_abs_diff <= epsilon {
        memcpy(to, from, 4 * ::core::mem::size_of::<D3DXFLOAT16>());

        return (TRUE) as BOOL;
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn weld_component(
    to: *mut ::core::ffi::c_void,
    from: *mut ::core::ffi::c_void,
    type_: D3DDECLTYPE,
    epsilon: FLOAT,
) -> BOOL {
    let mut fixme_once_unused: BOOL = (FALSE) as BOOL;
    let mut fixme_once_unknown: BOOL = (FALSE) as BOOL;

    match type_ as ::core::ffi::c_uint {
        D3DDECLTYPE_FLOAT1 => return weld_float1(to, from, epsilon),
        D3DDECLTYPE_FLOAT2 => return weld_float2(to, from, epsilon),
        D3DDECLTYPE_FLOAT3 => return weld_float3(to, from, epsilon),
        D3DDECLTYPE_FLOAT4 => return weld_float4(to, from, epsilon),
        D3DDECLTYPE_D3DCOLOR => return weld_d3dcolor(to, from, epsilon),
        D3DDECLTYPE_UBYTE4 => return weld_ubyte4(to, from, epsilon),
        D3DDECLTYPE_SHORT2 => return weld_short2(to, from, epsilon),
        D3DDECLTYPE_SHORT4 => return weld_short4(to, from, epsilon),
        D3DDECLTYPE_UBYTE4N => return weld_ubyte4n(to, from, epsilon),
        D3DDECLTYPE_SHORT2N => return weld_short2n(to, from, epsilon),
        D3DDECLTYPE_SHORT4N => return weld_short4n(to, from, epsilon),
        D3DDECLTYPE_USHORT2N => return weld_ushort2n(to, from, epsilon),
        D3DDECLTYPE_USHORT4N => return weld_ushort4n(to, from, epsilon),
        D3DDECLTYPE_UDEC3 => return weld_udec3(to, from, epsilon),
        D3DDECLTYPE_DEC3N => return weld_dec3n(to, from, epsilon),
        D3DDECLTYPE_FLOAT16_2 => return weld_float16_2(to, from, epsilon),
        D3DDECLTYPE_FLOAT16_4 => return weld_float16_4(to, from, epsilon),
        D3DDECLTYPE_UNUSED => {
            let fresh70 = fixme_once_unused;
            fixme_once_unused = fixme_once_unused + 1;
            if fresh70 == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"weld_component\0" as *const u8 as *const ::core::ffi::c_char,
                        6793 as ::core::ffi::c_int,
                        b"D3DDECLTYPE_UNUSED welding not implemented.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        _ => {
            let fresh71 = fixme_once_unknown;
            fixme_once_unknown = fixme_once_unknown + 1;
            if fresh71 == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl_0: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl_0,
                        __dbch_0,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"weld_component\0" as *const u8 as *const ::core::ffi::c_char,
                        6798 as ::core::ffi::c_int,
                        b"Welding of unknown declaration type %d is not implemented.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        type_ as ::core::ffi::c_uint,
                    );
                }
            }
        }
    }

    return (FALSE) as BOOL;
}
unsafe extern "C" fn get_component_epsilon(
    decl_ptr: *const D3DVERTEXELEMENT9,
    epsilons: *const D3DXWELDEPSILONS,
) -> FLOAT {
    let mut epsilon: FLOAT = 0.0f32;
    static mut fixme_once_blendindices: BOOL = (FALSE as i32);
    static mut fixme_once_positiont: BOOL = (FALSE as i32);
    static mut fixme_once_fog: BOOL = (FALSE as i32);
    static mut fixme_once_depth: BOOL = (FALSE as i32);
    static mut fixme_once_sample: BOOL = (FALSE as i32);
    static mut fixme_once_unknown: BOOL = (FALSE as i32);

    match (*decl_ptr).Usage as ::core::ffi::c_int {
        D3DDECLUSAGE_POSITION => {
            epsilon = (*epsilons).Position;
        }
        D3DDECLUSAGE_BLENDWEIGHT => {
            epsilon = (*epsilons).BlendWeights;
        }
        D3DDECLUSAGE_NORMAL => {
            epsilon = (*epsilons).Normals;
        }
        D3DDECLUSAGE_PSIZE => {
            epsilon = (*epsilons).PSize;
        }
        D3DDECLUSAGE_TEXCOORD => {
            let mut usage_index: BYTE = (*decl_ptr).UsageIndex;
            if usage_index as ::core::ffi::c_int > 7 {
                usage_index = 7 as BYTE;
            }
            epsilon = (*epsilons).Texcoords[usage_index as usize];
        }
        D3DDECLUSAGE_TANGENT => {
            epsilon = (*epsilons).Tangent;
        }
        D3DDECLUSAGE_BINORMAL => {
            epsilon = (*epsilons).Binormal;
        }
        D3DDECLUSAGE_TESSFACTOR => {
            epsilon = (*epsilons).TessFactor;
        }
        D3DDECLUSAGE_COLOR => {
            if (*decl_ptr).UsageIndex as ::core::ffi::c_int == 0 {
                epsilon = (*epsilons).Diffuse;
            } else if (*decl_ptr).UsageIndex as ::core::ffi::c_int == 1 {
                epsilon = (*epsilons).Specular;
            } else {
                epsilon = 1e-6f32 as FLOAT;
            }
        }
        D3DDECLUSAGE_BLENDINDICES => {
            let fresh = fixme_once_blendindices;
            fixme_once_blendindices = fixme_once_blendindices.wrapping_add(1);
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"get_component_epsilon\0" as *const u8 as *const ::core::ffi::c_char,
                        6857 as ::core::ffi::c_int,
                        b"D3DDECLUSAGE_BLENDINDICES welding not implemented.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        D3DDECLUSAGE_POSITIONT => {
            let fresh = fixme_once_positiont;
            fixme_once_positiont = fixme_once_positiont.wrapping_add(1);
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"get_component_epsilon\0" as *const u8 as *const ::core::ffi::c_char,
                        6861 as ::core::ffi::c_int,
                        b"D3DDECLUSAGE_POSITIONT welding not implemented.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        D3DDECLUSAGE_FOG => {
            let fresh = fixme_once_fog;
            fixme_once_fog = fixme_once_fog.wrapping_add(1);
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"get_component_epsilon\0" as *const u8 as *const ::core::ffi::c_char,
                        6865 as ::core::ffi::c_int,
                        b"D3DDECLUSAGE_FOG welding not implemented.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        D3DDECLUSAGE_DEPTH => {
            let fresh = fixme_once_depth;
            fixme_once_depth = fixme_once_depth.wrapping_add(1);
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"get_component_epsilon\0" as *const u8 as *const ::core::ffi::c_char,
                        6869 as ::core::ffi::c_int,
                        b"D3DDECLUSAGE_DEPTH welding not implemented.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        D3DDECLUSAGE_SAMPLE => {
            let fresh = fixme_once_sample;
            fixme_once_sample = fixme_once_sample.wrapping_add(1);
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"get_component_epsilon\0" as *const u8 as *const ::core::ffi::c_char,
                        6873 as ::core::ffi::c_int,
                        b"D3DDECLUSAGE_SAMPLE welding not implemented.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        _ => {
            let fresh = fixme_once_unknown;
            fixme_once_unknown = fixme_once_unknown.wrapping_add(1);
            if fresh == 0 {
                if (*__wine_dbch___default).flags as ::core::ffi::c_int
                    & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
                    != 0
                {
                    let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                    let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
                    ros_dbg_log(
                        __dbcl,
                        __dbch,
                        b"dll/directx/wine/d3dx9_36/mesh.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"get_component_epsilon\0" as *const u8 as *const ::core::ffi::c_char,
                        6877 as ::core::ffi::c_int,
                        b"Unknown usage %x\n\0" as *const u8 as *const ::core::ffi::c_char,
                        (*decl_ptr).Usage as ::core::ffi::c_int,
                    );
                }
            }
        }
    }
    return epsilon;
}
unsafe extern "C" fn read_ib(index_buffer: *mut core::ffi::c_void, indices_are_32bit: BOOL, index: DWORD) -> DWORD {
    if indices_are_32bit != 0 {
        let indices: *mut DWORD = index_buffer as *mut DWORD;
        return *indices.add(index as usize);
    } else {
        let indices: *mut WORD = index_buffer as *mut WORD;
        return *indices.add(index as usize) as DWORD;
    }
}
unsafe extern "C" fn write_ib(index_buffer: *mut core::ffi::c_void, indices_are_32bit: BOOL, index: DWORD, value: DWORD) {
    if indices_are_32bit != 0 {
        let indices = index_buffer as *mut DWORD;
        *indices.add(index as usize) = value;
    } else {
        let indices = index_buffer as *mut WORD;
        *indices.add(index as usize) = value as WORD;
    }
}

#[no_mangle]
pub unsafe extern "system" fn D3DXWeldVertices(
    mesh: *mut ID3DXMesh,
    mut flags: DWORD,
    epsilons: *const D3DXWELDEPSILONS,
    adjacency: *const DWORD,
    adjacency_out: *mut DWORD,
    face_remap_out: *mut DWORD,
    vertex_remap_out: *mut *mut ID3DXBuffer,
) -> HRESULT {
    let mut adjacency_generated: *mut DWORD = core::ptr::null_mut();
    let mut adjacency_ptr: *const DWORD = core::ptr::null();
    let mut attributes: *mut DWORD = core::ptr::null_mut();
    let DEFAULT_EPSILON: FLOAT = 1.0e-6f32;
    let mut hr: HRESULT = 0;
    let mut i: DWORD = 0;
    let mut indices: *mut core::ffi::c_void = core::ptr::null_mut();
    let indices_are_32bit: BOOL = ((*(*mesh).lpVtbl)
        .GetOptions
        .unwrap_unchecked()(mesh)
        & D3DXMESH_32BIT) as BOOL;
    let mut optimize_flags: DWORD = 0;
    let mut point_reps: *mut DWORD = core::ptr::null_mut();
    let This: *mut d3dx9_mesh = impl_from_ID3DXMesh(mesh);
    let mut vertex_face_map: *mut DWORD = core::ptr::null_mut();
    let mut vertices: *mut BYTE = core::ptr::null_mut();

    if flags == 0 {
        WARN!(b"No flags are undefined. Using D3DXWELDEPSILONS_WELDPARTIALMATCHES instead.\n\0".as_ptr() as *const ::core::ffi::c_char);
        flags = D3DXWELDEPSILONS_WELDPARTIALMATCHES;
    }

    'cleanup: {
        if !adjacency.is_null() {
            adjacency_ptr = adjacency;
        } else {
            adjacency_generated = malloc(
                (3 as size_t)
                    .wrapping_mul((*This).numfaces as size_t)
                    .wrapping_mul(core::mem::size_of::<DWORD>() as size_t),
            ) as *mut DWORD;
            if adjacency_generated.is_null() {
                ERR!(b"Couldn't allocate memory for adjacency_generated.\n\0".as_ptr() as *const ::core::ffi::c_char);
                hr = E_OUTOFMEMORY;
                break 'cleanup;
            }
            hr = (*(*mesh).lpVtbl)
                .GenerateAdjacency
                .unwrap_unchecked()(
                mesh,
                DEFAULT_EPSILON,
                adjacency_generated,
            );
            if hr < 0 {
                ERR!(b"Couldn't generate adjacency.\n\0".as_ptr() as *const ::core::ffi::c_char);
                break 'cleanup;
            }
            adjacency_ptr = adjacency_generated;
        }

        point_reps = malloc(
            (*This).numvertices as size_t * core::mem::size_of::<DWORD>() as size_t,
        ) as *mut DWORD;
        if point_reps.is_null() {
            hr = E_OUTOFMEMORY;
            ERR!(b"Couldn't allocate memory for point_reps.\n\0".as_ptr() as *const ::core::ffi::c_char);
            break 'cleanup;
        }
        hr = (*(*mesh).lpVtbl)
            .ConvertAdjacencyToPointReps
            .unwrap_unchecked()(mesh, adjacency_ptr, point_reps);
        if hr < 0 {
            ERR!(b"ConvertAdjacencyToPointReps failed.\n\0".as_ptr() as *const ::core::ffi::c_char);
            break 'cleanup;
        }

        hr = (*(*mesh).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked()(
            mesh,
            0,
            &raw mut indices,
        );
        if hr < 0 {
            ERR!(b"Couldn't lock index buffer.\n\0".as_ptr() as *const ::core::ffi::c_char);
            break 'cleanup;
        }

        hr = (*(*mesh).lpVtbl)
            .LockAttributeBuffer
            .unwrap_unchecked()(
            mesh,
            0,
            &raw mut attributes,
        );
        if hr < 0 {
            ERR!(b"Couldn't lock attribute buffer.\n\0".as_ptr() as *const ::core::ffi::c_char);
            break 'cleanup;
        }

        vertex_face_map = malloc(
            (*This).numvertices as size_t * core::mem::size_of::<DWORD>() as size_t,
        ) as *mut DWORD;
        if vertex_face_map.is_null() {
            hr = E_OUTOFMEMORY;
            ERR!(b"Couldn't allocate memory for vertex_face_map.\n\0".as_ptr() as *const ::core::ffi::c_char);
            break 'cleanup;
        }

        i = 0;
        while i < (*This).numfaces {
            let mut j: DWORD = 0;
            while j < 3 {
                let index: DWORD = read_ib(
                    indices,
                    indices_are_32bit,
                    3 * i + j,
                );
                *vertex_face_map.offset(index as isize) = i;
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        if (flags & D3DXWELDEPSILONS_WELDPARTIALMATCHES) != 0 {
            hr = (*(*mesh).lpVtbl)
                .LockVertexBuffer
                .unwrap_unchecked()(
                mesh,
                0,
                &raw mut vertices as *mut *mut ::core::ffi::c_void,
            );
            if hr < 0 {
                ERR!(b"Couldn't lock vertex buffer.\n\0".as_ptr() as *const ::core::ffi::c_char);
                break 'cleanup;
            }
            i = 0;
            while i < 3 * (*This).numfaces {
                'iter: {
                    let mut decl_ptr: *mut D3DVERTEXELEMENT9 = core::ptr::null_mut();
                    let vertex_size: DWORD = (*(*mesh).lpVtbl)
                        .GetNumBytesPerVertex
                        .unwrap_unchecked()(mesh);
                    let mut num_vertex_components: DWORD = 0;
                    let mut matches: INT = 0;
                    let index: DWORD = read_ib(indices, indices_are_32bit, i);

                    decl_ptr = (&raw mut (*This).cached_declaration) as *mut D3DVERTEXELEMENT9;
                    num_vertex_components = 0;
                    while (*decl_ptr).Stream as ::core::ffi::c_int != 0xFF {
                        let to: *mut BYTE = vertices.offset(
                            vertex_size
                                .wrapping_mul(index)
                                .wrapping_add((*decl_ptr).Offset as DWORD)
                                as isize,
                        );
                        let from: *mut BYTE = vertices.offset(
                            vertex_size
                                .wrapping_mul(*point_reps.offset(index as isize))
                                .wrapping_add((*decl_ptr).Offset as DWORD)
                                as isize,
                        );
                        let epsilon: FLOAT = get_component_epsilon(decl_ptr, epsilons);

                        if index == *point_reps.offset(index as isize) {
                            matches += 1;
                        } else if weld_component(
                            to as *mut ::core::ffi::c_void,
                            from as *mut ::core::ffi::c_void,
                            (*decl_ptr).Type as D3DDECLTYPE,
                            epsilon,
                        ) != 0
                        {
                            matches += 1;
                        }
                        decl_ptr = decl_ptr.offset(1);
                        num_vertex_components = num_vertex_components.wrapping_add(1);
                    }

                    let all_match: BOOL = (num_vertex_components == matches as DWORD) as BOOL;
                    if all_match != 0 && (flags & D3DXWELDEPSILONS_DONOTREMOVEVERTICES) == 0 {
                        let to_face: DWORD = *vertex_face_map.offset(index as isize);
                        let from_face: DWORD =
                            *vertex_face_map.offset(*point_reps.offset(index as isize) as isize);
                        if *attributes.offset(to_face as isize)
                            != *attributes.offset(from_face as isize)
                            && (flags & D3DXWELDEPSILONS_DONOTSPLIT) == 0
                        {
                            break 'iter;
                        }
                        write_ib(
                            indices,
                            indices_are_32bit,
                            i,
                            *point_reps.offset(index as isize),
                        );
                    }
                }
                i = i.wrapping_add(1);
            }
            (*(*mesh).lpVtbl)
                .UnlockVertexBuffer
                .unwrap_unchecked()(mesh);
            vertices = core::ptr::null_mut();
        } else if (flags & D3DXWELDEPSILONS_WELDALL) != 0 {
            i = 0;
            while i < 3 * (*This).numfaces {
                'iter: {
                    let index: DWORD = read_ib(indices, indices_are_32bit, i);
                    let to_face: DWORD = *vertex_face_map.offset(index as isize);
                    let from_face: DWORD =
                        *vertex_face_map.offset(*point_reps.offset(index as isize) as isize);
                    if *attributes.offset(to_face as isize)
                        != *attributes.offset(from_face as isize)
                        && (flags & D3DXWELDEPSILONS_DONOTSPLIT) == 0
                    {
                        break 'iter;
                    }
                    write_ib(
                        indices,
                        indices_are_32bit,
                        i,
                        *point_reps.offset(index as isize),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        (*(*mesh).lpVtbl)
            .UnlockAttributeBuffer
            .unwrap_unchecked()(mesh);
        attributes = core::ptr::null_mut();
        (*(*mesh).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(mesh);
        indices = core::ptr::null_mut();

        optimize_flags = D3DXMESHOPT_COMPACT;
        hr = (*(*mesh).lpVtbl)
            .OptimizeInplace
            .unwrap_unchecked()(
            mesh,
            optimize_flags,
            adjacency_ptr,
            adjacency_out,
            face_remap_out,
            vertex_remap_out,
        );
        if hr < 0 {
            ERR!(b"Couldn't compact mesh.\n\0".as_ptr() as *const ::core::ffi::c_char);
            break 'cleanup;
        }

        hr = D3D_OK;
    }

    free(adjacency_generated as *mut ::core::ffi::c_void);
    free(point_reps as *mut ::core::ffi::c_void);
    free(vertex_face_map as *mut ::core::ffi::c_void);
    if !attributes.is_null() {
        (*(*mesh).lpVtbl)
            .UnlockAttributeBuffer
            .unwrap_unchecked()(mesh);
    }
    if !indices.is_null() {
        (*(*mesh).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(mesh);
    }
    if !vertices.is_null() {
        (*(*mesh).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(mesh);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXOptimizeFaces(
    indices: *const ::core::ffi::c_void,
    num_faces: UINT,
    num_vertices: UINT,
    indices_are_32bit: BOOL,
    face_remap: *mut DWORD,
) -> HRESULT {
    let mut i: UINT = 0;
    let mut j: UINT = num_faces.wrapping_sub(1);
    let limit_16_bit: UINT = (2 << 15) as UINT;
    let mut hr: HRESULT = D3D_OK;
    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_FIXME as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/mesh.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"D3DXOptimizeFaces\0" as *const u8 as *const ::core::ffi::c_char,
            7157 as ::core::ffi::c_int,
            b"indices %p, num_faces %u, num_vertices %u, indices_are_32bit %#x, face_remap %p semi-stub. Face order will not be optimal.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            indices,
            num_faces,
            num_vertices,
            indices_are_32bit,
            face_remap,
        );
    }
    if indices_are_32bit == 0 && num_faces >= limit_16_bit {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_0: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_0,
                __dbch_0,
                b"dll/directx/wine/d3dx9_36/mesh.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"D3DXOptimizeFaces\0" as *const u8 as *const ::core::ffi::c_char,
                7162 as ::core::ffi::c_int,
                b"Number of faces must be less than %d when using 16-bit indices.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                limit_16_bit,
            );
        }
        hr = D3DERR_INVALIDCALL;
        return hr;
    }
    if face_remap.is_null() {
        if (*__wine_dbch___default).flags as ::core::ffi::c_int
            & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
            != 0
        {
            let __dbch_1: *mut __wine_debug_channel = __wine_dbch___default;
            let __dbcl_1: __wine_debug_class = __WINE_DBCL_WARN;
            ros_dbg_log(
                __dbcl_1,
                __dbch_1,
                b"dll/directx/wine/d3dx9_36/mesh.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"D3DXOptimizeFaces\0" as *const u8 as *const ::core::ffi::c_char,
                7169 as ::core::ffi::c_int,
                b"Face remap pointer is NULL.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
        hr = D3DERR_INVALIDCALL;
        return hr;
    }
    while i < num_faces {
        *face_remap.add(i as usize) = j as DWORD;
        j = j.wrapping_sub(1);
        i = i.wrapping_add(1);
    }
    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXOptimizeVertices(indices: *const core::ffi::c_void, face_count: UINT, vertex_count: UINT, indices_are_32bit: BOOL, vertex_remap: *mut DWORD) -> HRESULT {
    let mut i: UINT;

    if indices.is_null() || face_count == 0 || vertex_count == 0 || vertex_remap.is_null() {
        return D3DERR_INVALIDCALL;
    }

    i = 0;
    while i < vertex_count {
        *vertex_remap.add(i as usize) = i as DWORD;
        i = i.wrapping_add(1);
    }

    return D3D_OK;
}
unsafe extern "C" fn vertex_element_vec3(
    vertices: *mut BYTE,
    declaration: *const D3DVERTEXELEMENT9,
    vertex_stride: DWORD,
    index: DWORD,
) -> *mut D3DXVECTOR3 {
    vertices
        .offset((*declaration).Offset as isize)
        .offset(index.wrapping_mul(vertex_stride) as isize) as *mut D3DXVECTOR3
}
unsafe extern "C" fn read_vec3(
    vertices: *mut BYTE,
    declaration: *const D3DVERTEXELEMENT9,
    vertex_stride: DWORD,
    index: DWORD,
) -> D3DXVECTOR3 {
    let mut vec3: D3DXVECTOR3 = D3DXVECTOR3 { x: 0.0, y: 0.0, z: 0.0 };
    let src: *const D3DXVECTOR3 =
        vertex_element_vec3(vertices, declaration, vertex_stride, index);

    match (*declaration).Type as core::ffi::c_int {
        D3DDECLTYPE_FLOAT1 => {
            vec3.x = (*src).x;
        }
        D3DDECLTYPE_FLOAT2 => {
            vec3.x = (*src).x;
            vec3.y = (*src).y;
        }
        D3DDECLTYPE_FLOAT3 | D3DDECLTYPE_FLOAT4 => {
            vec3 = *src;
        }
        _ => {
            ERR!(b"Cannot read vec3\n\0".as_ptr() as PCHAR);
        }
    }

    vec3
}
#[no_mangle]
pub unsafe extern "system" fn D3DXComputeTangentFrameEx(mesh: *mut ID3DXMesh, texture_in_semantic: DWORD, texture_in_index: DWORD, u_partial_out_semantic: DWORD, u_partial_out_index: DWORD, v_partial_out_semantic: DWORD, v_partial_out_index: DWORD, normal_out_semantic: DWORD, normal_out_index: DWORD, options: DWORD, adjacency: *const DWORD, partial_edge_threshold: f32, singular_point_threshold: f32, normal_edge_threshold: f32, mesh_out: *mut *mut ID3DXMesh, vertex_mapping: *mut *mut ID3DXBuffer) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut indices: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut vertices: *mut BYTE = core::ptr::null_mut();
    let mut point_reps: *mut DWORD = core::ptr::null_mut();
    let mut normal_size: usize = 0;
    let mut indices_are_32bit: BOOL = 0;
    let mut i: DWORD = 0;
    let mut j: DWORD = 0;
    let mut num_faces: DWORD = 0;
    let mut num_vertices: DWORD = 0;
    let mut vertex_stride: DWORD = 0;
    let mut declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = {
        let mut d: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
        d[0] = D3DDECL_END();
        d
    };
    let mut position_declaration: *mut D3DVERTEXELEMENT9 = core::ptr::null_mut();
    let mut normal_declaration: *mut D3DVERTEXELEMENT9 = core::ptr::null_mut();
    let weighting_method: DWORD = options & (D3DXTANGENT_WEIGHT_EQUAL | D3DXTANGENT_WEIGHT_BY_AREA);

    if mesh.is_null() {
        WARN!(b"mesh is NULL\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    if weighting_method == (D3DXTANGENT_WEIGHT_EQUAL | D3DXTANGENT_WEIGHT_BY_AREA) {
        WARN!(b"D3DXTANGENT_WEIGHT_BY_AREA and D3DXTANGENT_WEIGHT_EQUAL are mutally exclusive\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    if u_partial_out_semantic != D3DX_DEFAULT {
        return E_NOTIMPL;
    }

    if v_partial_out_semantic != D3DX_DEFAULT {
        return E_NOTIMPL;
    }

    if (options & !(D3DXTANGENT_GENERATE_IN_PLACE | D3DXTANGENT_CALCULATE_NORMALS | D3DXTANGENT_WEIGHT_EQUAL | D3DXTANGENT_WEIGHT_BY_AREA)) != 0 {
        return E_NOTIMPL;
    }

    if (options & D3DXTANGENT_CALCULATE_NORMALS) == 0 {
        return E_NOTIMPL;
    }

    if (options & D3DXTANGENT_GENERATE_IN_PLACE) == 0 || !mesh_out.is_null() || !vertex_mapping.is_null() {
        return E_NOTIMPL;
    }

    hr = (*(*mesh).lpVtbl).GetDeclaration.unwrap_unchecked()(mesh, declaration.as_mut_ptr());
    if hr < 0 {
        return hr;
    }

    i = 0;
    while declaration[i as usize].Stream != 0xff {
        if declaration[i as usize].Usage == D3DDECLUSAGE_POSITION && declaration[i as usize].UsageIndex == 0 {
            position_declaration = core::ptr::addr_of_mut!(declaration[i as usize]);
        }
        if declaration[i as usize].Usage as DWORD == normal_out_semantic && declaration[i as usize].UsageIndex as DWORD == normal_out_index {
            normal_declaration = core::ptr::addr_of_mut!(declaration[i as usize]);
        }
        i = i.wrapping_add(1);
    }

    if position_declaration.is_null() || normal_declaration.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if (*normal_declaration).Type == D3DDECLTYPE_FLOAT3 {
        normal_size = core::mem::size_of::<D3DXVECTOR3>() as usize;
    } else if (*normal_declaration).Type == D3DDECLTYPE_FLOAT4 {
        normal_size = core::mem::size_of::<D3DXVECTOR4>() as usize;
    } else {
        WARN!(b"unsupported normals type %u\n\0".as_ptr() as PCHAR, (*normal_declaration).Type as DWORD);
        return D3DERR_INVALIDCALL;
    }

    num_faces = (*(*mesh).lpVtbl).GetNumFaces.unwrap_unchecked()(mesh);
    num_vertices = (*(*mesh).lpVtbl).GetNumVertices.unwrap_unchecked()(mesh);
    vertex_stride = (*(*mesh).lpVtbl).GetNumBytesPerVertex.unwrap_unchecked()(mesh);
    indices_are_32bit = ((*(*mesh).lpVtbl).GetOptions.unwrap_unchecked()(mesh) & D3DXMESH_32BIT) as BOOL;

    'work: {
        point_reps = malloc((num_vertices as usize).wrapping_mul(core::mem::size_of::<DWORD>())) as *mut DWORD;
        if point_reps.is_null() {
            hr = E_OUTOFMEMORY;
            break 'work;
        }

        if !adjacency.is_null() {
            hr = (*(*mesh).lpVtbl).ConvertAdjacencyToPointReps.unwrap_unchecked()(mesh, adjacency, point_reps);
            if hr < 0 {
                break 'work;
            }
        } else {
            i = 0;
            while i < num_vertices {
                *point_reps.offset(i as isize) = i;
                i = i.wrapping_add(1);
            }
        }

        hr = (*(*mesh).lpVtbl).LockIndexBuffer.unwrap_unchecked()(mesh, 0, &raw mut indices);
        if hr < 0 {
            break 'work;
        }

        hr = (*(*mesh).lpVtbl).LockVertexBuffer.unwrap_unchecked()(mesh, 0, &raw mut vertices as *mut *mut core::ffi::c_void);
        if hr < 0 {
            break 'work;
        }

        i = 0;
        while i < num_vertices {
            static DEFAULT_VECTOR: D3DXVECTOR4 = D3DXVECTOR4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
            let normal: *mut core::ffi::c_void = vertices
                .add((*normal_declaration).Offset as usize + i.wrapping_mul(vertex_stride) as usize)
                as *mut core::ffi::c_void;

            memcpy(normal, &raw const DEFAULT_VECTOR as *const core::ffi::c_void, normal_size);
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < num_faces {
            let mut denominator: f32;
            let mut weights: [f32; 3] = [0.0; 3];
            let mut a: D3DXVECTOR3 = core::mem::zeroed();
            let mut b: D3DXVECTOR3 = core::mem::zeroed();
            let mut cross: D3DXVECTOR3 = core::mem::zeroed();
            let mut face_normal: D3DXVECTOR3 = core::mem::zeroed();
            let face_indices: [DWORD; 3] = [
                read_ib(indices, indices_are_32bit, 3 * i + 0),
                read_ib(indices, indices_are_32bit, 3 * i + 1),
                read_ib(indices, indices_are_32bit, 3 * i + 2),
            ];
            let v0: D3DXVECTOR3 = read_vec3(vertices, position_declaration, vertex_stride, face_indices[0 as usize]);
            let v1: D3DXVECTOR3 = read_vec3(vertices, position_declaration, vertex_stride, face_indices[1 as usize]);
            let v2: D3DXVECTOR3 = read_vec3(vertices, position_declaration, vertex_stride, face_indices[2 as usize]);

            D3DXVec3Cross(
                &raw mut cross,
                D3DXVec3Subtract(&raw mut a, &raw const v0, &raw const v1),
                D3DXVec3Subtract(&raw mut b, &raw const v0, &raw const v2),
            );

            if weighting_method == D3DXTANGENT_WEIGHT_EQUAL {
                weights[0 as usize] = 1.0;
                weights[1 as usize] = 1.0;
                weights[2 as usize] = 1.0;
            } else if weighting_method == D3DXTANGENT_WEIGHT_BY_AREA {
                let len: f32 = D3DXVec3Length(&raw mut cross) as f32;
                weights[0 as usize] = len;
                weights[1 as usize] = len;
                weights[2 as usize] = len;
            } else {
                /* weight by angle */
                denominator = (D3DXVec3Length(&raw mut a) * D3DXVec3Length(&raw mut b)) as f32;
                if denominator == 0.0 {
                    weights[0 as usize] = 0.0;
                } else {
                    weights[0 as usize] = acosf((D3DXVec3Dot(&raw mut a, &raw mut b) as f32) / denominator);
                }

                D3DXVec3Subtract(&raw mut a, &raw const v1, &raw const v0);
                D3DXVec3Subtract(&raw mut b, &raw const v1, &raw const v2);
                denominator = (D3DXVec3Length(&raw mut a) * D3DXVec3Length(&raw mut b)) as f32;
                if denominator == 0.0 {
                    weights[1 as usize] = 0.0;
                } else {
                    weights[1 as usize] = acosf((D3DXVec3Dot(&raw mut a, &raw mut b) as f32) / denominator);
                }

                D3DXVec3Subtract(&raw mut a, &raw const v2, &raw const v0);
                D3DXVec3Subtract(&raw mut b, &raw const v2, &raw const v1);
                denominator = (D3DXVec3Length(&raw mut a) * D3DXVec3Length(&raw mut b)) as f32;
                if denominator == 0.0 {
                    weights[2 as usize] = 0.0;
                } else {
                    weights[2 as usize] = acosf((D3DXVec3Dot(&raw mut a, &raw mut b) as f32) / denominator);
                }
            }

            D3DXVec3Normalize(&raw mut face_normal, &raw mut cross);

            j = 0;
            while j < 3 {
                let mut normal: D3DXVECTOR3 = core::mem::zeroed();
                let rep_index: DWORD = *point_reps.offset(face_indices[j as usize] as isize);
                let rep_normal: *mut D3DXVECTOR3 = vertex_element_vec3(vertices, normal_declaration, vertex_stride, rep_index);

                D3DXVec3Scale(&raw mut normal, &raw mut face_normal, weights[j as usize]);
                D3DXVec3Add(rep_normal, rep_normal, &raw mut normal);
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }

        i = 0;
        while i < num_vertices {
            let rep_index: DWORD = *point_reps.offset(i as isize);
            let normal: *mut D3DXVECTOR3 = vertex_element_vec3(vertices, normal_declaration, vertex_stride, i);
            let rep_normal: *mut D3DXVECTOR3 = vertex_element_vec3(vertices, normal_declaration, vertex_stride, rep_index);

            if i == rep_index {
                D3DXVec3Normalize(rep_normal, rep_normal);
            } else {
                *normal = *rep_normal;
            }
            i = i.wrapping_add(1);
        }

        hr = D3D_OK;
    }

    if !vertices.is_null() {
        (*(*mesh).lpVtbl).UnlockVertexBuffer.unwrap_unchecked()(mesh);
    }

    if !indices.is_null() {
        (*(*mesh).lpVtbl).UnlockIndexBuffer.unwrap_unchecked()(mesh);
    }

    free(point_reps as *mut core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXComputeNormals(mesh: *mut ID3DXBaseMesh, adjacency: *const DWORD) -> HRESULT {
    if !mesh.is_null() && (*mesh).lpVtbl as *const ID3DXMeshVtbl != core::ptr::addr_of!(D3DXMesh_Vtbl) {
        ERR!(b"Invalid virtual table\n\0".as_ptr() as PCHAR);
        return D3DERR_INVALIDCALL;
    }

    D3DXComputeTangentFrameEx(
        mesh as *mut ID3DXMesh,
        D3DX_DEFAULT,
        0,
        D3DX_DEFAULT,
        0,
        D3DX_DEFAULT,
        0,
        D3DDECLUSAGE_NORMAL,
        0,
        (D3DXTANGENT_GENERATE_IN_PLACE | D3DXTANGENT_CALCULATE_NORMALS) as DWORD,
        adjacency,
        -1.01f32,
        -0.01f32,
        -1.01f32,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
    )
}
unsafe extern "C" fn d3dx_intersect(
    mesh: *mut ID3DXBaseMesh,
    filter_by_attribute: BOOL,
    attrib_id: DWORD,
    ray_pos: *const D3DXVECTOR3,
    ray_dir: *const D3DXVECTOR3,
    hit: *mut BOOL,
    face_index: *mut DWORD,
    u: *mut f32,
    v: *mut f32,
    distance: *mut f32,
    all_hits: *mut *mut ID3DXBuffer,
    count_of_hits: *mut DWORD,
) -> HRESULT {
    let mut declaration: [D3DVERTEXELEMENT9; MAX_FVF_DECL_SIZE] = core::mem::zeroed();
    let mut pos_offset: DWORD = 0;
    let mut vertex_size: DWORD = 0;
    let mut num_faces: DWORD = 0;
    let mut hit_count: DWORD = 0;
    let mut hits: dynamic_array = core::mem::zeroed();
    let mut nearest_hit: D3DXINTERSECTINFO = core::mem::zeroed();
    let mut face_start: DWORD = 0;
    let mut face_end: DWORD = 0;
    let mut i: DWORD = 0;
    let mut found_position: BOOL = (FALSE) as BOOL;
    let mut indices_32bit: BOOL = 0;
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut vertices: *const BYTE = core::ptr::null();
    let mut indices: *const core::ffi::c_void = core::ptr::null();
    let mut hr: HRESULT = 0;

    if mesh.is_null() || ray_pos.is_null() || ray_dir.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if hit.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = (*(*mesh).lpVtbl)
        .GetDeclaration
        .unwrap_unchecked()(
        mesh,
        declaration.as_mut_ptr(),
    );
    if hr < 0 {
        return hr;
    }

    i = 0;
    while i < MAX_FVF_DECL_SIZE
        && declaration[i as usize].Stream as core::ffi::c_int != 0xff
    {
        if declaration[i as usize].Usage as core::ffi::c_int == D3DDECLUSAGE_POSITION
            && declaration[i as usize].UsageIndex == 0
            && declaration[i as usize].Type as core::ffi::c_int == D3DDECLTYPE_FLOAT3
        {
            pos_offset = declaration[i as usize].Offset as DWORD;
            found_position = (TRUE) as BOOL;
            break;
        }
        i = i.wrapping_add(1);
    }

    if found_position == 0 {
        WARN!(b"Mesh has no float3 position element.\n\0".as_ptr() as *const core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    num_faces = (*(*mesh).lpVtbl)
        .GetNumFaces
        .unwrap_unchecked()(mesh);
    vertex_size = (*(*mesh).lpVtbl)
        .GetNumBytesPerVertex
        .unwrap_unchecked()(mesh);
    indices_32bit = (((*(*mesh).lpVtbl)
        .GetOptions
        .unwrap_unchecked()(mesh)
        & D3DXMESH_32BIT)
        != 0) as core::ffi::c_int as BOOL;
    face_end = num_faces;

    if filter_by_attribute != 0 {
        let mut attrib_table: *mut D3DXATTRIBUTERANGE = core::ptr::null_mut();
        let mut attrib_table_size: DWORD = 0;

        hr = (*(*mesh).lpVtbl)
            .GetAttributeTable
            .unwrap_unchecked()(
            mesh,
            core::ptr::null_mut(),
            core::ptr::addr_of_mut!(attrib_table_size),
        );
        if hr < 0 {
            return hr;
        }

        if attrib_table_size == 0 {
            WARN!(b"Mesh has no attribute table.\n\0".as_ptr() as *const core::ffi::c_char);
            return D3DERR_INVALIDCALL;
        }

        attrib_table = malloc(
            (attrib_table_size as usize).wrapping_mul(core::mem::size_of::<D3DXATTRIBUTERANGE>()),
        ) as *mut D3DXATTRIBUTERANGE;
        if attrib_table.is_null() {
            return E_OUTOFMEMORY;
        }

        hr = (*(*mesh).lpVtbl)
            .GetAttributeTable
            .unwrap_unchecked()(
            mesh,
            attrib_table,
            core::ptr::addr_of_mut!(attrib_table_size),
        );
        if hr >= 0 {
            i = 0;
            while i < attrib_table_size {
                if (*attrib_table.offset(i as isize)).AttribId != attrib_id {
                    i = i.wrapping_add(1);
                    continue;
                }
                face_start = (*attrib_table.offset(i as isize)).FaceStart;
                face_end = min(
                    num_faces,
                    face_start.wrapping_add((*attrib_table.offset(i as isize)).FaceCount),
                );
                break;
            }
        }
        free(attrib_table as *mut core::ffi::c_void);

        if hr < 0 {
            return hr;
        }

        if i == attrib_table_size {
            *hit = (FALSE as i32);
            return D3D_OK;
        }
    }

    'done: {
        hr = (*(*mesh).lpVtbl)
            .LockVertexBuffer
            .unwrap_unchecked()(
            mesh,
            D3DLOCK_READONLY,
            core::ptr::addr_of_mut!(vertices) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            break 'done;
        }

        hr = (*(*mesh).lpVtbl)
            .LockIndexBuffer
            .unwrap_unchecked()(
            mesh,
            D3DLOCK_READONLY,
            core::ptr::addr_of_mut!(indices) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            break 'done;
        }

        i = face_start;
        while i < face_end {
            let mut vertex: [*const D3DXVECTOR3; 3] = [core::ptr::null(); 3];
            let mut face_u: f32 = 0.0;
            let mut face_v: f32 = 0.0;
            let mut face_dist: f32 = 0.0;
            let mut j: core::ffi::c_uint;

            j = 0;
            while j < 3 {
                let index: DWORD = if indices_32bit != 0 {
                    *(indices as *const DWORD).offset(
                        (i as core::ffi::c_uint)
                            .wrapping_mul(3)
                            .wrapping_add(j) as isize,
                    )
                } else {
                    *(indices as *const WORD).offset(
                        (i as core::ffi::c_uint)
                            .wrapping_mul(3)
                            .wrapping_add(j) as isize,
                    ) as DWORD
                };

                vertex[j as usize] = vertices
                    .offset(index.wrapping_mul(vertex_size) as isize)
                    .offset(pos_offset as isize)
                    as *const D3DXVECTOR3;
                j = j.wrapping_add(1);
            }

            if D3DXIntersectTri(
                vertex[0 as usize],
                vertex[1 as usize],
                vertex[2 as usize],
                ray_pos,
                ray_dir,
                core::ptr::addr_of_mut!(face_u),
                core::ptr::addr_of_mut!(face_v),
                core::ptr::addr_of_mut!(face_dist),
            ) != 0
            {
                if !all_hits.is_null() {
                    let info: *mut D3DXINTERSECTINFO;

                    if reserve(
                        core::ptr::addr_of_mut!(hits),
                        hit_count.wrapping_add(1) as core::ffi::c_int,
                        core::mem::size_of::<D3DXINTERSECTINFO>() as core::ffi::c_int,
                    ) == 0
                    {
                        hr = E_OUTOFMEMORY;
                        break 'done;
                    }
                    info = (hits.items as *mut D3DXINTERSECTINFO).offset(hit_count as isize);
                    (*info).FaceIndex = i;
                    (*info).U = face_u;
                    (*info).V = face_v;
                    (*info).Dist = face_dist;
                }

                if hit_count == 0 || face_dist < nearest_hit.Dist {
                    nearest_hit.FaceIndex = i;
                    nearest_hit.U = face_u;
                    nearest_hit.V = face_v;
                    nearest_hit.Dist = face_dist;
                }

                hit_count = hit_count.wrapping_add(1);
            }

            i = i.wrapping_add(1);
        }

        if !all_hits.is_null() && hit_count != 0 {
            hr = D3DXCreateBuffer(
                (hit_count as usize).wrapping_mul(core::mem::size_of::<D3DXINTERSECTINFO>()) as DWORD,
                core::ptr::addr_of_mut!(buffer),
            );
            if hr < 0 {
                break 'done;
            }
            memcpy(
                ID3DXBuffer_GetBufferPointer(buffer),
                hits.items,
                (hit_count as usize).wrapping_mul(core::mem::size_of::<D3DXINTERSECTINFO>()),
            );
        }

        *hit = (hit_count != 0) as core::ffi::c_int as BOOL;
        if !count_of_hits.is_null() {
            *count_of_hits = hit_count;
        }

        if hit_count != 0 {
            if !face_index.is_null() {
                *face_index = nearest_hit.FaceIndex;
            }
            if !u.is_null() {
                *u = nearest_hit.U;
            }
            if !v.is_null() {
                *v = nearest_hit.V;
            }
            if !distance.is_null() {
                *distance = nearest_hit.Dist;
            }
        }

        if !all_hits.is_null() {
            *all_hits = buffer;
            buffer = core::ptr::null_mut();
        }

        hr = D3D_OK;
    }

    if !buffer.is_null() {
        ID3DXBuffer_Release(buffer);
    }
    if !indices.is_null() {
        (*(*mesh).lpVtbl)
            .UnlockIndexBuffer
            .unwrap_unchecked()(mesh);
    }
    if !vertices.is_null() {
        (*(*mesh).lpVtbl)
            .UnlockVertexBuffer
            .unwrap_unchecked()(mesh);
    }
    free(hits.items);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXIntersect(
    mesh: *mut ID3DXBaseMesh,
    ray_pos: *const D3DXVECTOR3,
    ray_dir: *const D3DXVECTOR3,
    hit: *mut BOOL,
    face_index: *mut DWORD,
    u: *mut f32,
    v: *mut f32,
    distance: *mut f32,
    all_hits: *mut *mut ID3DXBuffer,
    count_of_hits: *mut DWORD,
) -> HRESULT {
    return d3dx_intersect(mesh, (FALSE) as BOOL, 0, ray_pos, ray_dir, hit, face_index, u, v, distance, all_hits, count_of_hits);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXIntersectSubset(
    mesh: *mut ID3DXBaseMesh,
    attrib_id: DWORD,
    ray_pos: *const D3DXVECTOR3,
    ray_dir: *const D3DXVECTOR3,
    hit: *mut BOOL,
    face_index: *mut DWORD,
    u: *mut f32,
    v: *mut f32,
    distance: *mut f32,
    all_hits: *mut *mut ID3DXBuffer,
    count_of_hits: *mut DWORD,
) -> HRESULT {
    d3dx_intersect(
        mesh,
        (TRUE) as BOOL,
        attrib_id,
        ray_pos,
        ray_dir,
        hit,
        face_index,
        u,
        v,
        distance,
        all_hits,
        count_of_hits,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXTessellateNPatches(
    mesh: *mut ID3DXMesh,
    adjacency_in: *const DWORD,
    num_segs: float,
    quadratic_normals: BOOL,
    mesh_out: *mut *mut ID3DXMesh,
    adjacency_out: *mut *mut ID3DXBuffer,
) -> HRESULT {
    FIXME!("mesh %p, adjacency_in %p, num_segs %f, quadratic_normals %d, mesh_out %p, adjacency_out %p stub.\n", mesh, adjacency_in, num_segs, quadratic_normals, mesh_out, adjacency_out);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DXConvertMeshSubsetToSingleStrip(
    mesh_in: *mut ID3DXBaseMesh,
    attribute_id: DWORD,
    ib_flags: DWORD,
    index_buffer: *mut *mut IDirect3DIndexBuffer9,
    index_count: *mut DWORD,
) -> HRESULT {
    FIXME!("mesh_in %p, attribute_id %lu, ib_flags %#lx, index_buffer %p, index_count %p stub.\n", mesh_in, attribute_id, ib_flags, index_buffer, index_count);
    E_NOTIMPL
}
unsafe extern "C" fn queue_frame_node(queue: *mut list, frame: *mut D3DXFRAME) -> BOOL {
    let mut node: *mut frame_node = core::ptr::null_mut::<frame_node>();
    if (*frame).pFrameFirstChild.is_null() {
        return (TRUE) as BOOL;
    }
    node = malloc(core::mem::size_of::<frame_node>() as size_t) as *mut frame_node;
    if node.is_null() {
        return (FALSE) as BOOL;
    }
    (*node).frame = frame;
    list_add_tail(queue, core::ptr::addr_of_mut!((*node).entry));
    return (TRUE) as BOOL;
}
unsafe extern "C" fn empty_frame_queue(queue: *mut LIST_ENTRY) {
    let mut cur: *mut frame_node = CONTAINING_RECORD!((*queue).Flink, frame_node, entry);
    let mut cur2: *mut frame_node = CONTAINING_RECORD!((*cur).entry.Flink, frame_node, entry);
    while core::ptr::addr_of_mut!((*cur).entry) != queue {
        list_remove(core::ptr::addr_of_mut!((*cur).entry));
        free(cur as *mut core::ffi::c_void);
        cur = cur2;
        cur2 = CONTAINING_RECORD!((*cur).entry.Flink, frame_node, entry);
    }
}
#[no_mangle]
pub unsafe extern "system" fn D3DXFrameFind(root: *const D3DXFRAME, name: *const core::ffi::c_char) -> *mut D3DXFRAME {
    let mut found: *mut D3DXFRAME = core::ptr::null_mut();
    let mut frame: *mut D3DXFRAME = core::ptr::null_mut();
    let mut queue: list = core::mem::zeroed();
    if root.is_null() {
        return core::ptr::null_mut();
    }
    list_init(&raw mut queue);
    frame = root as *mut D3DXFRAME;
    'cleanup: loop {
        let mut node: *mut frame_node = core::ptr::null_mut();
        while !frame.is_null() {
            if (!name.is_null() && !(*frame).Name.is_null() && strcmp((*frame).Name, name) == 0)
                || (name.is_null() && (*frame).Name.is_null())
            {
                found = frame;
                break 'cleanup;
            }
            if queue_frame_node(&raw mut queue, frame) == 0 {
                break 'cleanup;
            }
            frame = (*frame).pFrameSibling as *mut D3DXFRAME;
        }
        if list_empty(&raw mut queue) != 0 {
            break;
        }
        node = (list_head(&raw mut queue) as *mut core::ffi::c_char)
            .sub(core::mem::offset_of!(frame_node, entry)) as *mut frame_node;
        list_remove(&raw mut (*node).entry);
        frame = (*(*node).frame).pFrameFirstChild as *mut D3DXFRAME;
        free(node as *mut core::ffi::c_void);
    }
    empty_frame_queue(&raw mut queue);
    found
}

// COM vtable tables — generated from mesh.c by vtbl_gen.py
/// mesh.c:1866 `static const ID3DXMeshVtbl D3DXMesh_Vtbl`  (slot order: rust:types_amd64.rs)
pub static D3DXMesh_Vtbl: ID3DXMeshVtbl = ID3DXMeshVtbl {
    QueryInterface: Some(d3dx9_mesh_QueryInterface),
    AddRef: Some(d3dx9_mesh_AddRef),
    Release: Some(d3dx9_mesh_Release),
    DrawSubset: Some(d3dx9_mesh_DrawSubset),
    GetNumFaces: Some(d3dx9_mesh_GetNumFaces),
    GetNumVertices: Some(d3dx9_mesh_GetNumVertices),
    GetFVF: Some(d3dx9_mesh_GetFVF),
    GetDeclaration: Some(d3dx9_mesh_GetDeclaration),
    GetNumBytesPerVertex: Some(d3dx9_mesh_GetNumBytesPerVertex),
    GetOptions: Some(d3dx9_mesh_GetOptions),
    GetDevice: Some(d3dx9_mesh_GetDevice),
    CloneMeshFVF: Some(d3dx9_mesh_CloneMeshFVF),
    CloneMesh: Some(d3dx9_mesh_CloneMesh),
    GetVertexBuffer: Some(d3dx9_mesh_GetVertexBuffer),
    GetIndexBuffer: Some(d3dx9_mesh_GetIndexBuffer),
    LockVertexBuffer: Some(d3dx9_mesh_LockVertexBuffer),
    UnlockVertexBuffer: Some(d3dx9_mesh_UnlockVertexBuffer),
    LockIndexBuffer: Some(d3dx9_mesh_LockIndexBuffer),
    UnlockIndexBuffer: Some(d3dx9_mesh_UnlockIndexBuffer),
    GetAttributeTable: Some(d3dx9_mesh_GetAttributeTable),
    ConvertPointRepsToAdjacency: Some(d3dx9_mesh_ConvertPointRepsToAdjacency),
    ConvertAdjacencyToPointReps: Some(d3dx9_mesh_ConvertAdjacencyToPointReps),
    GenerateAdjacency: Some(d3dx9_mesh_GenerateAdjacency),
    UpdateSemantics: Some(d3dx9_mesh_UpdateSemantics),
    LockAttributeBuffer: Some(d3dx9_mesh_LockAttributeBuffer),
    UnlockAttributeBuffer: Some(d3dx9_mesh_UnlockAttributeBuffer),
    Optimize: Some(d3dx9_mesh_Optimize),
    OptimizeInplace: Some(d3dx9_mesh_OptimizeInplace),
    SetAttributeTable: Some(d3dx9_mesh_SetAttributeTable),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
//  /*
//  * Mesh operations specific to D3DX9.
//  *
//  * Copyright (C) 2005 Henri Verbeet
//  * Copyright (C) 2006 Ivan Gyurdiev
//  * Copyright (C) 2009 David Adam
//  * Copyright (C) 2010 Tony Wasserka
//  * Copyright (C) 2011 Dylan Smith
//  * Copyright (C) 2011 Michael Mc Donnell
//  * Copyright (C) 2013 Christian Costa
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
//  */
//
//
// #include <assert.h>
// #include <float.h>
//
// #include "d3dx9_private.h"
// #undef MAKE_DDHRESULT
// #include "dxfile.h"
// #include "rmxfguid.h"
// #include "rmxftmpl.h"
// #include "wine/list.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// /* for provide_flags parameters */
// #define PROVIDE_MATERIALS 0x1
// #define PROVIDE_SKININFO  0x2
// #define PROVIDE_ADJACENCY 0x4
//
// struct d3dx9_mesh
// {
//     ID3DXMesh ID3DXMesh_iface;
//     LONG ref;
//
//     DWORD numfaces;
//     DWORD numvertices;
//     DWORD options;
//     DWORD fvf;
//     IDirect3DDevice9 *device;
//     D3DVERTEXELEMENT9 cached_declaration[MAX_FVF_DECL_SIZE];
//     IDirect3DVertexDeclaration9 *vertex_declaration;
//     UINT vertex_declaration_size;
//     UINT num_elem;
//     IDirect3DVertexBuffer9 *vertex_buffer;
//     IDirect3DIndexBuffer9 *index_buffer;
//     DWORD *attrib_buffer;
//     LONG attrib_buffer_lock_count;
//     DWORD attrib_table_size;
//     D3DXATTRIBUTERANGE *attrib_table;
// };
//
// const unsigned int d3dx_decltype_size[] =
// {
//    /* D3DDECLTYPE_FLOAT1    */ sizeof(FLOAT),
//    /* D3DDECLTYPE_FLOAT2    */ sizeof(D3DXVECTOR2),
//    /* D3DDECLTYPE_FLOAT3    */ sizeof(D3DXVECTOR3),
//    /* D3DDECLTYPE_FLOAT4    */ sizeof(D3DXVECTOR4),
//    /* D3DDECLTYPE_D3DCOLOR  */ sizeof(D3DCOLOR),
//    /* D3DDECLTYPE_UBYTE4    */ 4 * sizeof(BYTE),
//    /* D3DDECLTYPE_SHORT2    */ 2 * sizeof(SHORT),
//    /* D3DDECLTYPE_SHORT4    */ 4 * sizeof(SHORT),
//    /* D3DDECLTYPE_UBYTE4N   */ 4 * sizeof(BYTE),
//    /* D3DDECLTYPE_SHORT2N   */ 2 * sizeof(SHORT),
//    /* D3DDECLTYPE_SHORT4N   */ 4 * sizeof(SHORT),
//    /* D3DDECLTYPE_USHORT2N  */ 2 * sizeof(USHORT),
//    /* D3DDECLTYPE_USHORT4N  */ 4 * sizeof(USHORT),
//    /* D3DDECLTYPE_UDEC3     */ 4, /* 3 * 10 bits + 2 padding */
//    /* D3DDECLTYPE_DEC3N     */ 4,
//    /* D3DDECLTYPE_FLOAT16_2 */ 2 * sizeof(D3DXFLOAT16),
//    /* D3DDECLTYPE_FLOAT16_4 */ 4 * sizeof(D3DXFLOAT16),
// };
//
// static inline struct d3dx9_mesh *impl_from_ID3DXMesh(ID3DXMesh *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3dx9_mesh, ID3DXMesh_iface);
// }
//
// static HRESULT WINAPI d3dx9_mesh_QueryInterface(ID3DXMesh *iface, REFIID riid, void **out)
// {
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_IUnknown) ||
//         IsEqualGUID(riid, &IID_ID3DXBaseMesh) ||
//         IsEqualGUID(riid, &IID_ID3DXMesh))
//     {
//         iface->lpVtbl->AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     WARN("Interface %s not found.\n", debugstr_guid(riid));
//
//     return E_NOINTERFACE;
// }
//
// static ULONG WINAPI d3dx9_mesh_AddRef(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//     ULONG refcount = InterlockedIncrement(&mesh->ref);
//
//     TRACE("%p increasing refcount to %lu.\n", mesh, refcount);
//
//     return refcount;
// }
//
// static ULONG WINAPI d3dx9_mesh_Release(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//     ULONG refcount = InterlockedDecrement(&mesh->ref);
//
//     TRACE("%p decreasing refcount to %lu.\n", mesh, refcount);
//
//     if (!refcount)
//     {
//         IDirect3DIndexBuffer9_Release(mesh->index_buffer);
//         IDirect3DVertexBuffer9_Release(mesh->vertex_buffer);
//         if (mesh->vertex_declaration)
//             IDirect3DVertexDeclaration9_Release(mesh->vertex_declaration);
//         IDirect3DDevice9_Release(mesh->device);
//         free(mesh->attrib_buffer);
//         free(mesh->attrib_table);
//         free(mesh);
//     }
//
//     return refcount;
// }
//
// static HRESULT WINAPI d3dx9_mesh_DrawSubset(ID3DXMesh *iface, DWORD attrib_id)
// {
//     struct d3dx9_mesh *This = impl_from_ID3DXMesh(iface);
//     HRESULT hr;
//     DWORD face_start;
//     DWORD face_end = 0;
//     DWORD vertex_size;
//
//     TRACE("iface %p, attrib_id %lu.\n", iface, attrib_id);
//
//     if (!This->vertex_declaration)
//     {
//         WARN("Can't draw a mesh with an invalid vertex declaration.\n");
//         return E_FAIL;
//     }
//
//     vertex_size = iface->lpVtbl->GetNumBytesPerVertex(iface);
//
//     hr = IDirect3DDevice9_SetVertexDeclaration(This->device, This->vertex_declaration);
//     if (FAILED(hr)) return hr;
//     hr = IDirect3DDevice9_SetStreamSource(This->device, 0, This->vertex_buffer, 0, vertex_size);
//     if (FAILED(hr)) return hr;
//     hr = IDirect3DDevice9_SetIndices(This->device, This->index_buffer);
//     if (FAILED(hr)) return hr;
//
//     while (face_end < This->numfaces)
//     {
//         for (face_start = face_end; face_start < This->numfaces; face_start++)
//         {
//             if (This->attrib_buffer[face_start] == attrib_id)
//                 break;
//         }
//         if (face_start >= This->numfaces)
//             break;
//         for (face_end = face_start + 1; face_end < This->numfaces; face_end++)
//         {
//             if (This->attrib_buffer[face_end] != attrib_id)
//                 break;
//         }
//
//         hr = IDirect3DDevice9_DrawIndexedPrimitive(This->device, D3DPT_TRIANGLELIST,
//                 0, 0, This->numvertices, face_start * 3, face_end - face_start);
//         if (FAILED(hr)) return hr;
//     }
//
//     return D3D_OK;
// }
//
// static DWORD WINAPI d3dx9_mesh_GetNumFaces(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return mesh->numfaces;
// }
//
// static DWORD WINAPI d3dx9_mesh_GetNumVertices(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return mesh->numvertices;
// }
//
// static DWORD WINAPI d3dx9_mesh_GetFVF(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return mesh->fvf;
// }
//
// static void copy_declaration(D3DVERTEXELEMENT9 *dst, const D3DVERTEXELEMENT9 *src, UINT num_elem)
// {
//     memcpy(dst, src, num_elem * sizeof(*src));
// }
//
// static HRESULT WINAPI d3dx9_mesh_GetDeclaration(ID3DXMesh *iface, D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE])
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, declaration %p.\n", iface, declaration);
//
//     if (!declaration)
//         return D3DERR_INVALIDCALL;
//
//     copy_declaration(declaration, mesh->cached_declaration, mesh->num_elem);
//
//     return D3D_OK;
// }
//
// static DWORD WINAPI d3dx9_mesh_GetNumBytesPerVertex(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return mesh->vertex_declaration_size;
// }
//
// static DWORD WINAPI d3dx9_mesh_GetOptions(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return mesh->options;
// }
//
// static HRESULT WINAPI d3dx9_mesh_GetDevice(struct ID3DXMesh *iface, struct IDirect3DDevice9 **device)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//     *device = mesh->device;
//     IDirect3DDevice9_AddRef(mesh->device);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_CloneMeshFVF(struct ID3DXMesh *iface, DWORD options, DWORD fvf,
//         struct IDirect3DDevice9 *device, struct ID3DXMesh **clone_mesh)
// {
//     HRESULT hr;
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE];
//
//     TRACE("iface %p, options %#lx, fvf %#lx, device %p, clone_mesh %p.\n",
//             iface, options, fvf, device, clone_mesh);
//
//     if (FAILED(hr = D3DXDeclaratorFromFVF(fvf, declaration)))
//         return hr;
//
//     return iface->lpVtbl->CloneMesh(iface, options, declaration, device, clone_mesh);
// }
//
// static FLOAT scale_clamp_ubyten(FLOAT value)
// {
//     value = value * UCHAR_MAX;
//
//     if (value < 0.0f)
//     {
//         return 0.0f;
//     }
//     else
//     {
//         if (value > UCHAR_MAX) /* Clamp at 255 */
//             return UCHAR_MAX;
//         else
//             return value;
//     }
// }
//
// static FLOAT scale_clamp_shortn(FLOAT value)
// {
//     value = value * SHRT_MAX;
//
//     /* The tests show that the range is SHRT_MIN + 1 to SHRT_MAX. */
//     if (value <= SHRT_MIN)
//     {
//         return SHRT_MIN + 1;
//     }
//     else if (value > SHRT_MAX)
//     {
//          return SHRT_MAX;
//     }
//     else
//     {
//         return value;
//     }
// }
//
// static FLOAT scale_clamp_ushortn(FLOAT value)
// {
//     value = value * USHRT_MAX;
//
//     if (value < 0.0f)
//     {
//         return 0.0f;
//     }
//     else
//     {
//         if (value > USHRT_MAX) /* Clamp at 65535 */
//             return USHRT_MAX;
//         else
//             return value;
//     }
// }
//
// static INT simple_round(FLOAT value)
// {
//     int res = (INT)(value + 0.5f);
//
//     return res;
// }
//
// static void convert_float4(BYTE *dst, const D3DXVECTOR4 *src, D3DDECLTYPE type_dst)
// {
//     BOOL fixme_once = FALSE;
//
//     switch (type_dst)
//     {
//         case D3DDECLTYPE_FLOAT1:
//         {
//             FLOAT *dst_ptr = (FLOAT*)dst;
//             *dst_ptr = src->x;
//             break;
//         }
//         case D3DDECLTYPE_FLOAT2:
//         {
//             D3DXVECTOR2 *dst_ptr = (D3DXVECTOR2*)dst;
//             dst_ptr->x = src->x;
//             dst_ptr->y = src->y;
//             break;
//         }
//         case D3DDECLTYPE_FLOAT3:
//         {
//             D3DXVECTOR3 *dst_ptr = (D3DXVECTOR3*)dst;
//             dst_ptr->x = src->x;
//             dst_ptr->y = src->y;
//             dst_ptr->z = src->z;
//             break;
//         }
//         case D3DDECLTYPE_FLOAT4:
//         {
//             D3DXVECTOR4 *dst_ptr = (D3DXVECTOR4*)dst;
//             dst_ptr->x = src->x;
//             dst_ptr->y = src->y;
//             dst_ptr->z = src->z;
//             dst_ptr->w = src->w;
//             break;
//         }
//         case D3DDECLTYPE_D3DCOLOR:
//         {
//             dst[0] = (BYTE)simple_round(scale_clamp_ubyten(src->z));
//             dst[1] = (BYTE)simple_round(scale_clamp_ubyten(src->y));
//             dst[2] = (BYTE)simple_round(scale_clamp_ubyten(src->x));
//             dst[3] = (BYTE)simple_round(scale_clamp_ubyten(src->w));
//             break;
//         }
//         case D3DDECLTYPE_UBYTE4:
//         {
//             dst[0] = src->x < 0.0f ? 0 : (BYTE)simple_round(src->x);
//             dst[1] = src->y < 0.0f ? 0 : (BYTE)simple_round(src->y);
//             dst[2] = src->z < 0.0f ? 0 : (BYTE)simple_round(src->z);
//             dst[3] = src->w < 0.0f ? 0 : (BYTE)simple_round(src->w);
//             break;
//         }
//         case D3DDECLTYPE_SHORT2:
//         {
//             SHORT *dst_ptr = (SHORT*)dst;
//             dst_ptr[0] = (SHORT)simple_round(src->x);
//             dst_ptr[1] = (SHORT)simple_round(src->y);
//             break;
//         }
//         case D3DDECLTYPE_SHORT4:
//         {
//             SHORT *dst_ptr = (SHORT*)dst;
//             dst_ptr[0] = (SHORT)simple_round(src->x);
//             dst_ptr[1] = (SHORT)simple_round(src->y);
//             dst_ptr[2] = (SHORT)simple_round(src->z);
//             dst_ptr[3] = (SHORT)simple_round(src->w);
//             break;
//         }
//         case D3DDECLTYPE_UBYTE4N:
//         {
//             dst[0] = (BYTE)simple_round(scale_clamp_ubyten(src->x));
//             dst[1] = (BYTE)simple_round(scale_clamp_ubyten(src->y));
//             dst[2] = (BYTE)simple_round(scale_clamp_ubyten(src->z));
//             dst[3] = (BYTE)simple_round(scale_clamp_ubyten(src->w));
//             break;
//         }
//         case D3DDECLTYPE_SHORT2N:
//         {
//             SHORT *dst_ptr = (SHORT*)dst;
//             dst_ptr[0] = (SHORT)simple_round(scale_clamp_shortn(src->x));
//             dst_ptr[1] = (SHORT)simple_round(scale_clamp_shortn(src->y));
//             break;
//         }
//         case D3DDECLTYPE_SHORT4N:
//         {
//             SHORT *dst_ptr = (SHORT*)dst;
//             dst_ptr[0] = (SHORT)simple_round(scale_clamp_shortn(src->x));
//             dst_ptr[1] = (SHORT)simple_round(scale_clamp_shortn(src->y));
//             dst_ptr[2] = (SHORT)simple_round(scale_clamp_shortn(src->z));
//             dst_ptr[3] = (SHORT)simple_round(scale_clamp_shortn(src->w));
//             break;
//         }
//         case D3DDECLTYPE_USHORT2N:
//         {
//             USHORT *dst_ptr = (USHORT*)dst;
//             dst_ptr[0] = (USHORT)simple_round(scale_clamp_ushortn(src->x));
//             dst_ptr[1] = (USHORT)simple_round(scale_clamp_ushortn(src->y));
//             break;
//         }
//         case D3DDECLTYPE_USHORT4N:
//         {
//             USHORT *dst_ptr = (USHORT*)dst;
//             dst_ptr[0] = (USHORT)simple_round(scale_clamp_ushortn(src->x));
//             dst_ptr[1] = (USHORT)simple_round(scale_clamp_ushortn(src->y));
//             dst_ptr[2] = (USHORT)simple_round(scale_clamp_ushortn(src->z));
//             dst_ptr[3] = (USHORT)simple_round(scale_clamp_ushortn(src->w));
//             break;
//         }
//         case D3DDECLTYPE_FLOAT16_2:
//         {
//             D3DXFloat32To16Array((D3DXFLOAT16*)dst, (FLOAT*)src, 2);
//             break;
//         }
//         case D3DDECLTYPE_FLOAT16_4:
//         {
//             D3DXFloat32To16Array((D3DXFLOAT16*)dst, (FLOAT*)src, 4);
//             break;
//         }
//         default:
//             if (!fixme_once++)
//                 FIXME("Conversion from D3DDECLTYPE_FLOAT4 to %d not implemented.\n", type_dst);
//             break;
//     }
// }
//
// static void convert_component(BYTE *dst, BYTE *src, D3DDECLTYPE type_dst, D3DDECLTYPE type_src)
// {
//     BOOL fixme_once = FALSE;
//
//     switch (type_src)
//     {
//         case D3DDECLTYPE_FLOAT1:
//         {
//             FLOAT *src_ptr = (FLOAT*)src;
//             D3DXVECTOR4 src_float4 = {*src_ptr, 0.0f, 0.0f, 1.0f};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_FLOAT2:
//         {
//             D3DXVECTOR2 *src_ptr = (D3DXVECTOR2*)src;
//             D3DXVECTOR4 src_float4 = {src_ptr->x, src_ptr->y, 0.0f, 1.0f};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_FLOAT3:
//         {
//             D3DXVECTOR3 *src_ptr = (D3DXVECTOR3*)src;
//             D3DXVECTOR4 src_float4 = {src_ptr->x, src_ptr->y, src_ptr->z, 1.0f};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_FLOAT4:
//         {
//             D3DXVECTOR4 *src_ptr = (D3DXVECTOR4*)src;
//             D3DXVECTOR4 src_float4 = {src_ptr->x, src_ptr->y, src_ptr->z, src_ptr->w};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_D3DCOLOR:
//         {
//             D3DXVECTOR4 src_float4 =
//             {
//                 (FLOAT)src[2]/UCHAR_MAX,
//                 (FLOAT)src[1]/UCHAR_MAX,
//                 (FLOAT)src[0]/UCHAR_MAX,
//                 (FLOAT)src[3]/UCHAR_MAX
//             };
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_UBYTE4:
//         {
//             D3DXVECTOR4 src_float4 = {src[0], src[1], src[2], src[3]};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_SHORT2:
//         {
//             SHORT *src_ptr = (SHORT*)src;
//             D3DXVECTOR4 src_float4 = {src_ptr[0], src_ptr[1], 0.0f, 1.0f};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_SHORT4:
//         {
//             SHORT *src_ptr = (SHORT*)src;
//             D3DXVECTOR4 src_float4 = {src_ptr[0], src_ptr[1], src_ptr[2], src_ptr[3]};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_UBYTE4N:
//         {
//             D3DXVECTOR4 src_float4 =
//             {
//                 (FLOAT)src[0]/UCHAR_MAX,
//                 (FLOAT)src[1]/UCHAR_MAX,
//                 (FLOAT)src[2]/UCHAR_MAX,
//                 (FLOAT)src[3]/UCHAR_MAX
//             };
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_SHORT2N:
//         {
//             SHORT *src_ptr = (SHORT*)src;
//             D3DXVECTOR4 src_float4 = {(FLOAT)src_ptr[0]/SHRT_MAX, (FLOAT)src_ptr[1]/SHRT_MAX, 0.0f, 1.0f};
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_SHORT4N:
//         {
//             SHORT *src_ptr = (SHORT*)src;
//             D3DXVECTOR4 src_float4 =
//             {
//                 (FLOAT)src_ptr[0]/SHRT_MAX,
//                 (FLOAT)src_ptr[1]/SHRT_MAX,
//                 (FLOAT)src_ptr[2]/SHRT_MAX,
//                 (FLOAT)src_ptr[3]/SHRT_MAX
//             };
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_FLOAT16_2:
//         {
//             D3DXVECTOR4 src_float4 = {0.0f, 0.0f, 0.0f, 1.0f};
//             D3DXFloat16To32Array((FLOAT*)&src_float4, (D3DXFLOAT16*)src, 2);
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         case D3DDECLTYPE_FLOAT16_4:
//         {
//             D3DXVECTOR4 src_float4;
//             D3DXFloat16To32Array((FLOAT*)&src_float4, (D3DXFLOAT16*)src, 4);
//             convert_float4(dst, &src_float4, type_dst);
//             break;
//         }
//         default:
//             if (!fixme_once++)
//                 FIXME("Conversion of D3DDECLTYPE %d to %d not implemented.\n", type_src, type_dst);
//             break;
//     }
// }
//
// static INT get_equivalent_declaration_index(D3DVERTEXELEMENT9 orig_declaration, D3DVERTEXELEMENT9 *declaration)
// {
//     INT i;
//
//     for (i = 0; declaration[i].Stream != 0xff; i++)
//     {
//         if (orig_declaration.Usage == declaration[i].Usage
//             && orig_declaration.UsageIndex == declaration[i].UsageIndex)
//         {
//             return i;
//         }
//     }
//
//     return -1;
// }
//
// static HRESULT convert_vertex_buffer(ID3DXMesh *mesh_dst, ID3DXMesh *mesh_src)
// {
//     HRESULT hr;
//     D3DVERTEXELEMENT9 orig_declaration[MAX_FVF_DECL_SIZE] = {D3DDECL_END()};
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE] = {D3DDECL_END()};
//     BYTE *vb_dst = NULL;
//     BYTE *vb_src = NULL;
//     UINT i;
//     UINT num_vertices = mesh_src->lpVtbl->GetNumVertices(mesh_src);
//     UINT dst_vertex_size = mesh_dst->lpVtbl->GetNumBytesPerVertex(mesh_dst);
//     UINT src_vertex_size = mesh_src->lpVtbl->GetNumBytesPerVertex(mesh_src);
//
//     hr = mesh_src->lpVtbl->GetDeclaration(mesh_src, orig_declaration);
//     if (FAILED(hr)) return hr;
//     hr = mesh_dst->lpVtbl->GetDeclaration(mesh_dst, declaration);
//     if (FAILED(hr)) return hr;
//
//     hr = mesh_src->lpVtbl->LockVertexBuffer(mesh_src, D3DLOCK_READONLY, (void**)&vb_src);
//     if (FAILED(hr)) goto cleanup;
//     hr = mesh_dst->lpVtbl->LockVertexBuffer(mesh_dst, 0, (void**)&vb_dst);
//     if (FAILED(hr)) goto cleanup;
//
//     /* Clear all new fields by clearing the entire vertex buffer. */
//     memset(vb_dst, 0, num_vertices * dst_vertex_size);
//
//     for (i = 0; orig_declaration[i].Stream != 0xff; i++)
//     {
//         INT eq_idx = get_equivalent_declaration_index(orig_declaration[i], declaration);
//
//         if (eq_idx >= 0)
//         {
//             UINT j;
//             for (j = 0; j < num_vertices; j++)
//             {
//                 UINT idx_dst = dst_vertex_size * j + declaration[eq_idx].Offset;
//                 UINT idx_src = src_vertex_size * j + orig_declaration[i].Offset;
//                 UINT type_size = d3dx_decltype_size[orig_declaration[i].Type];
//
//                 if (orig_declaration[i].Type == declaration[eq_idx].Type)
//                     memcpy(&vb_dst[idx_dst], &vb_src[idx_src], type_size);
//                 else
//                    convert_component(&vb_dst[idx_dst], &vb_src[idx_src], declaration[eq_idx].Type, orig_declaration[i].Type);
//             }
//         }
//     }
//
//     hr = D3D_OK;
// cleanup:
//     if (vb_dst) mesh_dst->lpVtbl->UnlockVertexBuffer(mesh_dst);
//     if (vb_src) mesh_src->lpVtbl->UnlockVertexBuffer(mesh_src);
//
//     return hr;
// }
//
// static BOOL declaration_equals(const D3DVERTEXELEMENT9 *declaration1, const D3DVERTEXELEMENT9 *declaration2)
// {
//     UINT size1 = 0, size2 = 0;
//
//     /* Find the size of each declaration */
//     while (size1 < MAX_FVF_DECL_SIZE && declaration1[size1].Stream != 0xff) size1++;
//     while (size2 < MAX_FVF_DECL_SIZE && declaration2[size2].Stream != 0xff) size2++;
//
//     /* If not same size then they are definitely not equal */
//     if (size1 != size2)
//         return FALSE;
//
//     /* Check that all components are the same */
//     if (memcmp(declaration1, declaration2, size1*sizeof(*declaration1)) == 0)
//         return TRUE;
//
//     return FALSE;
// }
//
// static HRESULT WINAPI d3dx9_mesh_CloneMesh(struct ID3DXMesh *iface, DWORD options,
//         const D3DVERTEXELEMENT9 *declaration, struct IDirect3DDevice9 *device, struct ID3DXMesh **clone_mesh_out)
// {
//     struct d3dx9_mesh *This = impl_from_ID3DXMesh(iface);
//     struct d3dx9_mesh *cloned_this;
//     ID3DXMesh *clone_mesh;
//     D3DVERTEXELEMENT9 orig_declaration[MAX_FVF_DECL_SIZE] = { D3DDECL_END() };
//     void *data_in, *data_out;
//     DWORD vertex_size;
//     HRESULT hr;
//     BOOL same_declaration;
//
//     TRACE("iface %p, options %#lx, declaration %p, device %p, clone_mesh_out %p.\n",
//             iface, options, declaration, device, clone_mesh_out);
//
//     if (!clone_mesh_out)
//         return D3DERR_INVALIDCALL;
//
//     hr = iface->lpVtbl->GetDeclaration(iface, orig_declaration);
//     if (FAILED(hr)) return hr;
//
//     hr = D3DXCreateMesh(This->numfaces, This->numvertices, options & ~D3DXMESH_VB_SHARE,
//                         declaration, device, &clone_mesh);
//     if (FAILED(hr)) return hr;
//
//     cloned_this = impl_from_ID3DXMesh(clone_mesh);
//     vertex_size = clone_mesh->lpVtbl->GetNumBytesPerVertex(clone_mesh);
//     same_declaration = declaration_equals(declaration, orig_declaration);
//
//     if (options & D3DXMESH_VB_SHARE) {
//         if (!same_declaration) {
//             hr = D3DERR_INVALIDCALL;
//             goto error;
//         }
//         IDirect3DVertexBuffer9_AddRef(This->vertex_buffer);
//         /* FIXME: refactor to avoid creating a new vertex buffer */
//         IDirect3DVertexBuffer9_Release(cloned_this->vertex_buffer);
//         cloned_this->vertex_buffer = This->vertex_buffer;
//     } else if (same_declaration) {
//         hr = iface->lpVtbl->LockVertexBuffer(iface, D3DLOCK_READONLY, &data_in);
//         if (FAILED(hr)) goto error;
//         hr = clone_mesh->lpVtbl->LockVertexBuffer(clone_mesh, 0, &data_out);
//         if (FAILED(hr)) {
//             iface->lpVtbl->UnlockVertexBuffer(iface);
//             goto error;
//         }
//         memcpy(data_out, data_in, This->numvertices * vertex_size);
//         clone_mesh->lpVtbl->UnlockVertexBuffer(clone_mesh);
//         iface->lpVtbl->UnlockVertexBuffer(iface);
//     } else {
//         hr = convert_vertex_buffer(clone_mesh, iface);
//         if (FAILED(hr)) goto error;
//     }
//
//     hr = iface->lpVtbl->LockIndexBuffer(iface, D3DLOCK_READONLY, &data_in);
//     if (FAILED(hr)) goto error;
//     hr = clone_mesh->lpVtbl->LockIndexBuffer(clone_mesh, 0, &data_out);
//     if (FAILED(hr)) {
//         iface->lpVtbl->UnlockIndexBuffer(iface);
//         goto error;
//     }
//     if ((options ^ This->options) & D3DXMESH_32BIT) {
//         DWORD i;
//         if (options & D3DXMESH_32BIT) {
//             for (i = 0; i < This->numfaces * 3; i++)
//                 ((DWORD*)data_out)[i] = ((WORD*)data_in)[i];
//         } else {
//             for (i = 0; i < This->numfaces * 3; i++)
//                 ((WORD*)data_out)[i] = ((DWORD*)data_in)[i];
//         }
//     } else {
//         memcpy(data_out, data_in, This->numfaces * 3 * (options & D3DXMESH_32BIT ? 4 : 2));
//     }
//     clone_mesh->lpVtbl->UnlockIndexBuffer(clone_mesh);
//     iface->lpVtbl->UnlockIndexBuffer(iface);
//
//     memcpy(cloned_this->attrib_buffer, This->attrib_buffer, This->numfaces * sizeof(*This->attrib_buffer));
//
//     if (This->attrib_table_size)
//     {
//         cloned_this->attrib_table_size = This->attrib_table_size;
//         cloned_this->attrib_table = malloc(This->attrib_table_size * sizeof(*This->attrib_table));
//         if (!cloned_this->attrib_table) {
//             hr = E_OUTOFMEMORY;
//             goto error;
//         }
//         memcpy(cloned_this->attrib_table, This->attrib_table, This->attrib_table_size * sizeof(*This->attrib_table));
//     }
//
//     *clone_mesh_out = clone_mesh;
//
//     return D3D_OK;
// error:
//     IUnknown_Release(clone_mesh);
//     return hr;
// }
//
// static HRESULT WINAPI d3dx9_mesh_GetVertexBuffer(struct ID3DXMesh *iface,
//         struct IDirect3DVertexBuffer9 **vertex_buffer)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, vertex_buffer %p.\n", iface, vertex_buffer);
//
//     if (!vertex_buffer)
//         return D3DERR_INVALIDCALL;
//     *vertex_buffer = mesh->vertex_buffer;
//     IDirect3DVertexBuffer9_AddRef(mesh->vertex_buffer);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_GetIndexBuffer(struct ID3DXMesh *iface,
//         struct IDirect3DIndexBuffer9 **index_buffer)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, index_buffer %p.\n", iface, index_buffer);
//
//     if (!index_buffer)
//         return D3DERR_INVALIDCALL;
//     *index_buffer = mesh->index_buffer;
//     IDirect3DIndexBuffer9_AddRef(mesh->index_buffer);
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_LockVertexBuffer(ID3DXMesh *iface, DWORD flags, void **data)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, flags %#lx, data %p.\n", iface, flags, data);
//
//     return IDirect3DVertexBuffer9_Lock(mesh->vertex_buffer, 0, 0, data, flags);
// }
//
// static HRESULT WINAPI d3dx9_mesh_UnlockVertexBuffer(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return IDirect3DVertexBuffer9_Unlock(mesh->vertex_buffer);
// }
//
// static HRESULT WINAPI d3dx9_mesh_LockIndexBuffer(ID3DXMesh *iface, DWORD flags, void **data)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, flags %#lx, data %p.\n", iface, flags, data);
//
//     return IDirect3DIndexBuffer9_Lock(mesh->index_buffer, 0, 0, data, flags);
// }
//
// static HRESULT WINAPI d3dx9_mesh_UnlockIndexBuffer(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return IDirect3DIndexBuffer9_Unlock(mesh->index_buffer);
// }
//
// /* FIXME: This looks just wrong, we never check *attrib_table_size before
//  * copying the data. */
// static HRESULT WINAPI d3dx9_mesh_GetAttributeTable(ID3DXMesh *iface,
//         D3DXATTRIBUTERANGE *attrib_table, DWORD *attrib_table_size)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, attrib_table %p, attrib_table_size %p.\n",
//             iface, attrib_table, attrib_table_size);
//
//     if (attrib_table_size)
//         *attrib_table_size = mesh->attrib_table_size;
//
//     if (attrib_table)
//         memcpy(attrib_table, mesh->attrib_table, mesh->attrib_table_size * sizeof(*attrib_table));
//
//     return D3D_OK;
// }
//
// struct edge_face
// {
//     struct list entry;
//     DWORD v2;
//     DWORD face;
// };
//
// struct edge_face_map
// {
//     struct list *lists;
//     struct edge_face *entries;
// };
//
// /* Builds up a map of which face a new edge belongs to. That way the adjacency
//  * of another edge can be looked up. An edge has an adjacent face if there
//  * is an edge going in the opposite direction in the map. For example if the
//  * edge (v1, v2) belongs to face 4, and there is a mapping (v2, v1)->7, then
//  * face 4 and 7 are adjacent.
//  *
//  * Each edge might have been replaced with another edge, or none at all. There
//  * is at most one edge to face mapping, i.e. an edge can only belong to one
//  * face.
//  */
// static HRESULT init_edge_face_map(struct edge_face_map *edge_face_map, const DWORD *index_buffer,
//         const DWORD *point_reps, DWORD num_faces)
// {
//     DWORD face, edge;
//     DWORD i;
//
//     edge_face_map->lists = malloc(3 * num_faces * sizeof(*edge_face_map->lists));
//     if (!edge_face_map->lists) return E_OUTOFMEMORY;
//
//     edge_face_map->entries = malloc(3 * num_faces * sizeof(*edge_face_map->entries));
//     if (!edge_face_map->entries) return E_OUTOFMEMORY;
//
//
//     /* Initialize all lists */
//     for (i = 0; i < 3 * num_faces; i++)
//     {
//         list_init(&edge_face_map->lists[i]);
//     }
//     /* Build edge face mapping */
//     for (face = 0; face < num_faces; face++)
//     {
//         for (edge = 0; edge < 3; edge++)
//         {
//             DWORD v1 = index_buffer[3*face + edge];
//             DWORD v2 = index_buffer[3*face + (edge+1)%3];
//             DWORD new_v1 = point_reps[v1]; /* What v1 has been replaced with */
//             DWORD new_v2 = point_reps[v2];
//
//             if (v1 != v2) /* Only map non-collapsed edges */
//             {
//                 i = 3*face + edge;
//                 edge_face_map->entries[i].v2 = new_v2;
//                 edge_face_map->entries[i].face = face;
//                 list_add_head(&edge_face_map->lists[new_v1], &edge_face_map->entries[i].entry);
//             }
//         }
//     }
//
//     return D3D_OK;
// }
//
// static DWORD find_adjacent_face(struct edge_face_map *edge_face_map, DWORD vertex1, DWORD vertex2, DWORD num_faces)
// {
//     struct edge_face *edge_face_ptr;
//
//     LIST_FOR_EACH_ENTRY(edge_face_ptr, &edge_face_map->lists[vertex2], struct edge_face, entry)
//     {
//         if (edge_face_ptr->v2 == vertex1)
//             return edge_face_ptr->face;
//     }
//
//     return -1;
// }
//
// static DWORD *generate_identity_point_reps(DWORD num_vertices)
// {
//         DWORD *id_point_reps;
//         DWORD i;
//
//         id_point_reps = malloc(num_vertices * sizeof(*id_point_reps));
//         if (!id_point_reps)
//             return NULL;
//
//         for (i = 0; i < num_vertices; i++)
//         {
//             id_point_reps[i] = i;
//         }
//
//         return id_point_reps;
// }
//
// static HRESULT WINAPI d3dx9_mesh_ConvertPointRepsToAdjacency(ID3DXMesh *iface,
//         const DWORD *point_reps, DWORD *adjacency)
// {
//     HRESULT hr;
//     DWORD num_faces = iface->lpVtbl->GetNumFaces(iface);
//     DWORD num_vertices = iface->lpVtbl->GetNumVertices(iface);
//     DWORD options = iface->lpVtbl->GetOptions(iface);
//     BOOL indices_are_16_bit = !(options & D3DXMESH_32BIT);
//     DWORD *ib = NULL;
//     void *ib_ptr = NULL;
//     DWORD face;
//     DWORD edge;
//     struct edge_face_map edge_face_map = {0};
//     const DWORD *point_reps_ptr = NULL;
//     DWORD *id_point_reps = NULL;
//
//     TRACE("iface %p, point_reps %p, adjacency %p.\n", iface, point_reps, adjacency);
//
//     if (!adjacency) return D3DERR_INVALIDCALL;
//
//     if (!point_reps) /* Identity point reps */
//     {
//         id_point_reps = generate_identity_point_reps(num_vertices);
//         if (!id_point_reps)
//         {
//             hr = E_OUTOFMEMORY;
//             goto cleanup;
//         }
//
//         point_reps_ptr = id_point_reps;
//     }
//     else
//     {
//         point_reps_ptr = point_reps;
//     }
//
//     hr = iface->lpVtbl->LockIndexBuffer(iface, D3DLOCK_READONLY, &ib_ptr);
//     if (FAILED(hr)) goto cleanup;
//
//     if (indices_are_16_bit)
//     {
//         /* Widen 16 bit to 32 bit */
//         DWORD i;
//         WORD *ib_16bit = ib_ptr;
//         ib = malloc(3 * num_faces * sizeof(DWORD));
//         if (!ib)
//         {
//             hr = E_OUTOFMEMORY;
//             goto cleanup;
//         }
//         for (i = 0; i < 3 * num_faces; i++)
//         {
//             ib[i] = ib_16bit[i];
//         }
//     }
//     else
//     {
//         ib = ib_ptr;
//     }
//
//     hr = init_edge_face_map(&edge_face_map, ib, point_reps_ptr, num_faces);
//     if (FAILED(hr)) goto cleanup;
//
//     /* Create adjacency */
//     for (face = 0; face < num_faces; face++)
//     {
//         for (edge = 0; edge < 3; edge++)
//         {
//             DWORD v1 = ib[3*face + edge];
//             DWORD v2 = ib[3*face + (edge+1)%3];
//             DWORD new_v1 = point_reps_ptr[v1];
//             DWORD new_v2 = point_reps_ptr[v2];
//             DWORD adj_face;
//
//             adj_face = find_adjacent_face(&edge_face_map, new_v1, new_v2, num_faces);
//             adjacency[3*face + edge] = adj_face;
//         }
//     }
//
//     hr = D3D_OK;
// cleanup:
//     free(id_point_reps);
//     if (indices_are_16_bit) free(ib);
//     free(edge_face_map.lists);
//     free(edge_face_map.entries);
//     if(ib_ptr) iface->lpVtbl->UnlockIndexBuffer(iface);
//     return hr;
// }
//
// /* ConvertAdjacencyToPointReps helper function.
//  *
//  * Goes around the edges of each face and replaces the vertices in any adjacent
//  * face's edge with its own vertices(if its vertices have a lower index). This
//  * way as few as possible low index vertices are shared among the faces. The
//  * re-ordered index buffer is stored in new_indices.
//  *
//  * The vertices in a point representation must be ordered sequentially, e.g.
//  * index 5 holds the index of the vertex that replaces vertex 5, i.e. if
//  * vertex 5 is replaced by vertex 3 then index 5 would contain 3. If no vertex
//  * replaces it, then it contains the same number as the index itself, e.g.
//  * index 5 would contain 5. */
// static HRESULT propagate_face_vertices(const DWORD *adjacency, DWORD *point_reps,
//         const uint32_t *indices, uint32_t *new_indices, unsigned int face_idx, unsigned int face_count)
// {
//     unsigned int face_base = 3 * face_idx;
//     unsigned int edge, opp_edge;
//
//     for (edge = 0; edge < 3; ++edge)
//     {
//         unsigned int adj_face = adjacency[face_base + edge];
//         unsigned int adj_face_base;
//         unsigned int i;
//
//         if (adj_face == ~0u) /* No adjacent face. */
//             continue;
//         else if (adj_face >= face_count)
//         {
//             /* This crashes on Windows. */
//             WARN("Index out of bounds. Got %u, expected less than %u.\n", adj_face, face_count);
//             return D3DERR_INVALIDCALL;
//         }
//         adj_face_base = 3 * adj_face;
//
//         /* Find opposite edge in adjacent face. */
//         for (opp_edge = 0; opp_edge < 3; ++opp_edge)
//         {
//             unsigned int opp_edge_index = adj_face_base + opp_edge;
//
//             if (adjacency[opp_edge_index] == face_idx)
//                 break; /* Found opposite edge. */
//         }
//
//         /* Replaces vertices in opposite edge with vertices from current edge. */
//         for (i = 0; i < 2; ++i)
//         {
//             unsigned int from = face_base + (edge + (1 - i)) % 3;
//             unsigned int to = adj_face_base + (opp_edge + i) % 3;
//
//             /* Propagate lowest index. */
//             if (new_indices[to] > new_indices[from])
//             {
//                 new_indices[to] = new_indices[from];
//                 point_reps[indices[to]] = new_indices[from];
//             }
//         }
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_ConvertAdjacencyToPointReps(ID3DXMesh *iface,
//         const DWORD *adjacency, DWORD *point_reps)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//     uint16_t *indices_16bit = NULL;
//     uint32_t *new_indices = NULL;
//     uint32_t *indices = NULL;
//     unsigned int face, i;
//     HRESULT hr;
//
//     TRACE("iface %p, adjacency %p, point_reps %p.\n", iface, adjacency, point_reps);
//
//     if (!adjacency)
//     {
//         WARN("NULL adjacency.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (!point_reps)
//     {
//         WARN("NULL point_reps.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     /* Should never happen as CreateMesh does not allow meshes with 0 faces. */
//     if (!mesh->numfaces)
//     {
//         ERR("Number of faces was zero.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (!(new_indices = malloc(3 * mesh->numfaces * sizeof(*indices))))
//         return E_OUTOFMEMORY;
//
//     if (mesh->options & D3DXMESH_32BIT)
//     {
//         if (FAILED(hr = iface->lpVtbl->LockIndexBuffer(iface, D3DLOCK_READONLY, (void **)&indices)))
//             goto cleanup;
//         memcpy(new_indices, indices, 3 * mesh->numfaces * sizeof(*indices));
//     }
//     else
//     {
//         /* Make a widening copy of indices_16bit into indices and new_indices
//          * in order to re-use the helper function. */
//         if (FAILED(hr = iface->lpVtbl->LockIndexBuffer(iface, D3DLOCK_READONLY, (void **)&indices_16bit)))
//             goto cleanup;
//
//         if (!(indices = malloc(3 * mesh->numfaces * sizeof(*indices))))
//         {
//             hr = E_OUTOFMEMORY;
//             goto cleanup;
//         }
//         for (i = 0; i < 3 * mesh->numfaces; ++i)
//         {
//             new_indices[i] = indices_16bit[i];
//             indices[i] = indices_16bit[i];
//         }
//     }
//
//     /* Vertices are ordered sequentially in the point representation. */
//     for (i = 0; i < mesh->numvertices; ++i)
//         point_reps[i] = i;
//
//     /* Propagate vertices with low indices so as few vertices as possible are
//      * used in the mesh. */
//     for (face = 0; face < mesh->numfaces; ++face)
//     {
//         if (FAILED(hr = propagate_face_vertices(adjacency, point_reps, indices, new_indices, face, mesh->numfaces)))
//             goto cleanup;
//     }
//     /* Go in opposite direction to catch all face orderings. */
//     for (face = 0; face < mesh->numfaces; ++face)
//     {
//         if (FAILED(hr = propagate_face_vertices(adjacency, point_reps, indices, new_indices,
//                 (mesh->numfaces - 1) - face, mesh->numfaces)))
//             goto cleanup;
//     }
//
//     hr = D3D_OK;
//
//  cleanup:
//     if (mesh->options & D3DXMESH_32BIT)
//     {
//         if (indices)
//             iface->lpVtbl->UnlockIndexBuffer(iface);
//     }
//     else
//     {
//         if (indices_16bit)
//             iface->lpVtbl->UnlockIndexBuffer(iface);
//         free(indices);
//     }
//     free(new_indices);
//     return hr;
// }
//
// struct vertex_metadata {
//   float key;
//   DWORD vertex_index;
//   DWORD first_shared_index;
// };
//
// static int __cdecl compare_vertex_keys(const void *a, const void *b)
// {
//     const struct vertex_metadata *left = a;
//     const struct vertex_metadata *right = b;
//     if (left->key == right->key)
//         return 0;
//     return left->key < right->key ? -1 : 1;
// }
//
// static HRESULT WINAPI d3dx9_mesh_GenerateAdjacency(ID3DXMesh *iface, float epsilon, DWORD *adjacency)
// {
//     struct d3dx9_mesh *This = impl_from_ID3DXMesh(iface);
//     HRESULT hr;
//     BYTE *vertices = NULL;
//     const DWORD *indices = NULL;
//     DWORD vertex_size;
//     DWORD buffer_size;
//     /* sort the vertices by (x + y + z) to quickly find coincident vertices */
//     struct vertex_metadata *sorted_vertices;
//     /* shared_indices links together identical indices in the index buffer so
//      * that adjacency checks can be limited to faces sharing a vertex */
//     DWORD *shared_indices = NULL;
//     const FLOAT epsilon_sq = epsilon * epsilon;
//     DWORD i;
//
//     TRACE("iface %p, epsilon %.8e, adjacency %p.\n", iface, epsilon, adjacency);
//
//     if (!adjacency)
//         return D3DERR_INVALIDCALL;
//
//     buffer_size = This->numfaces * 3 * sizeof(*shared_indices) + This->numvertices * sizeof(*sorted_vertices);
//     if (!(This->options & D3DXMESH_32BIT))
//         buffer_size += This->numfaces * 3 * sizeof(*indices);
//     shared_indices = malloc(buffer_size);
//     if (!shared_indices)
//         return E_OUTOFMEMORY;
//     sorted_vertices = (struct vertex_metadata*)(shared_indices + This->numfaces * 3);
//
//     hr = iface->lpVtbl->LockVertexBuffer(iface, D3DLOCK_READONLY, (void**)&vertices);
//     if (FAILED(hr)) goto cleanup;
//     hr = iface->lpVtbl->LockIndexBuffer(iface, D3DLOCK_READONLY, (void**)&indices);
//     if (FAILED(hr)) goto cleanup;
//
//     if (!(This->options & D3DXMESH_32BIT)) {
//         const WORD *word_indices = (const WORD*)indices;
//         DWORD *dword_indices = (DWORD*)(sorted_vertices + This->numvertices);
//         indices = dword_indices;
//         for (i = 0; i < This->numfaces * 3; i++)
//             *dword_indices++ = *word_indices++;
//     }
//
//     vertex_size = iface->lpVtbl->GetNumBytesPerVertex(iface);
//     for (i = 0; i < This->numvertices; i++) {
//         D3DXVECTOR3 *vertex = (D3DXVECTOR3*)(vertices + vertex_size * i);
//         sorted_vertices[i].first_shared_index = -1;
//         sorted_vertices[i].key = vertex->x + vertex->y + vertex->z;
//         sorted_vertices[i].vertex_index = i;
//     }
//     for (i = 0; i < This->numfaces * 3; i++) {
//         DWORD *first_shared_index = &sorted_vertices[indices[i]].first_shared_index;
//         shared_indices[i] = *first_shared_index;
//         *first_shared_index = i;
//         adjacency[i] = -1;
//     }
//     qsort(sorted_vertices, This->numvertices, sizeof(*sorted_vertices), compare_vertex_keys);
//
//     for (i = 0; i < This->numvertices; i++) {
//         struct vertex_metadata *sorted_vertex_a = &sorted_vertices[i];
//         D3DXVECTOR3 *vertex_a = (D3DXVECTOR3*)(vertices + sorted_vertex_a->vertex_index * vertex_size);
//         DWORD shared_index_a = sorted_vertex_a->first_shared_index;
//
//         while (shared_index_a != -1) {
//             DWORD j = i;
//             DWORD shared_index_b = shared_indices[shared_index_a];
//             struct vertex_metadata *sorted_vertex_b = sorted_vertex_a;
//
//             while (TRUE) {
//                 while (shared_index_b != -1) {
//                     /* faces are adjacent if they have another coincident vertex */
//                     DWORD base_a = (shared_index_a / 3) * 3;
//                     DWORD base_b = (shared_index_b / 3) * 3;
//                     BOOL adjacent = FALSE;
//                     int k;
//
//                     for (k = 0; k < 3; k++) {
//                         if (adjacency[base_b + k] == shared_index_a / 3) {
//                             adjacent = TRUE;
//                             break;
//                         }
//                     }
//                     if (!adjacent) {
//                         for (k = 1; k <= 2; k++) {
//                             DWORD vertex_index_a = base_a + (shared_index_a + k) % 3;
//                             DWORD vertex_index_b = base_b + (shared_index_b + (3 - k)) % 3;
//                             adjacent = indices[vertex_index_a] == indices[vertex_index_b];
//                             if (!adjacent && epsilon >= 0.0f) {
//                                 D3DXVECTOR3 delta = {0.0f, 0.0f, 0.0f};
//                                 FLOAT length_sq;
//
//                                 D3DXVec3Subtract(&delta,
//                                                  (D3DXVECTOR3*)(vertices + indices[vertex_index_a] * vertex_size),
//                                                  (D3DXVECTOR3*)(vertices + indices[vertex_index_b] * vertex_size));
//                                 length_sq = D3DXVec3LengthSq(&delta);
//                                 adjacent = epsilon == 0.0f ? length_sq == 0.0f : length_sq < epsilon_sq;
//                             }
//                             if (adjacent) {
//                                 DWORD adj_a = base_a + 2 - (vertex_index_a + shared_index_a + 1) % 3;
//                                 DWORD adj_b = base_b + 2 - (vertex_index_b + shared_index_b + 1) % 3;
//                                 if (adjacency[adj_a] == -1 && adjacency[adj_b] == -1) {
//                                     adjacency[adj_a] = base_b / 3;
//                                     adjacency[adj_b] = base_a / 3;
//                                     break;
//                                 }
//                             }
//                         }
//                     }
//
//                     shared_index_b = shared_indices[shared_index_b];
//                 }
//                 while (++j < This->numvertices) {
//                     D3DXVECTOR3 *vertex_b;
//
//                     sorted_vertex_b++;
//                     if (sorted_vertex_b->key - sorted_vertex_a->key > epsilon * 3.0f) {
//                         /* no more coincident vertices to try */
//                         j = This->numvertices;
//                         break;
//                     }
//                     /* check for coincidence */
//                     vertex_b = (D3DXVECTOR3*)(vertices + sorted_vertex_b->vertex_index * vertex_size);
//                     if (fabsf(vertex_a->x - vertex_b->x) <= epsilon &&
//                         fabsf(vertex_a->y - vertex_b->y) <= epsilon &&
//                         fabsf(vertex_a->z - vertex_b->z) <= epsilon)
//                     {
//                         break;
//                     }
//                 }
//                 if (j >= This->numvertices)
//                     break;
//                 shared_index_b = sorted_vertex_b->first_shared_index;
//             }
//
//             sorted_vertex_a->first_shared_index = shared_indices[sorted_vertex_a->first_shared_index];
//             shared_index_a = sorted_vertex_a->first_shared_index;
//         }
//     }
//
//     hr = D3D_OK;
// cleanup:
//     if (indices) iface->lpVtbl->UnlockIndexBuffer(iface);
//     if (vertices) iface->lpVtbl->UnlockVertexBuffer(iface);
//     free(shared_indices);
//     return hr;
// }
//
// static HRESULT WINAPI d3dx9_mesh_UpdateSemantics(ID3DXMesh *iface, D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE])
// {
//     struct d3dx9_mesh *This = impl_from_ID3DXMesh(iface);
//     HRESULT hr;
//     UINT vertex_declaration_size;
//     int i;
//
//     TRACE("iface %p, declaration %p.\n", iface, declaration);
//
//     if (!declaration)
//     {
//         WARN("Invalid declaration. Can't use NULL declaration.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     /* New declaration must be same size as original */
//     vertex_declaration_size = D3DXGetDeclVertexSize(declaration, declaration[0].Stream);
//     if (vertex_declaration_size != This->vertex_declaration_size)
//     {
//         WARN("Invalid declaration. New vertex size does not match the original vertex size.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     /* New declaration must not contain non-zero Stream values */
//     for (i = 0; i < MAX_FVF_DECL_SIZE && declaration[i].Stream != 0xff; i++)
//     {
//         if (declaration[i].Stream != 0)
//         {
//             WARN("Invalid declaration. New declaration contains non-zero Stream value.\n");
//             return D3DERR_INVALIDCALL;
//         }
//     }
//     if (i >= MAX_FVF_DECL_SIZE)
//     {
//         WARN("Declaration is too long, ignoring.\n");
//         return D3D_OK;
//     }
//
//     This->num_elem = i + 1;
//     copy_declaration(This->cached_declaration, declaration, This->num_elem);
//
//     if (This->vertex_declaration)
//         IDirect3DVertexDeclaration9_Release(This->vertex_declaration);
//
//     /* An application can pass an invalid declaration to UpdateSemantics and
//      * still expect D3D_OK (see tests). If the declaration is invalid, then
//      * subsequent calls to DrawSubset will fail. This is handled by setting the
//      * vertex declaration to NULL.
//      *     GetDeclaration, GetNumBytesPerVertex must, however, use the new
//      * invalid declaration. This is handled by them using the cached vertex
//      * declaration instead of the actual vertex declaration.
//      */
//     hr = IDirect3DDevice9_CreateVertexDeclaration(This->device,
//                                                   declaration,
//                                                   &This->vertex_declaration);
//     if (FAILED(hr))
//     {
//         WARN("Using invalid declaration. Calls to DrawSubset will fail.\n");
//         This->vertex_declaration = NULL;
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_LockAttributeBuffer(ID3DXMesh *iface, DWORD flags, DWORD **data)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//
//     TRACE("iface %p, flags %#lx, data %p.\n", iface, flags, data);
//
//     InterlockedIncrement(&mesh->attrib_buffer_lock_count);
//
//     if (!(flags & D3DLOCK_READONLY))
//     {
//         D3DXATTRIBUTERANGE *attrib_table = mesh->attrib_table;
//         mesh->attrib_table_size = 0;
//         mesh->attrib_table = NULL;
//         free(attrib_table);
//     }
//
//     *data = mesh->attrib_buffer;
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_UnlockAttributeBuffer(ID3DXMesh *iface)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//     int lock_count;
//
//     TRACE("iface %p.\n", iface);
//
//     lock_count = InterlockedDecrement(&mesh->attrib_buffer_lock_count);
//     if (lock_count < 0)
//     {
//         InterlockedIncrement(&mesh->attrib_buffer_lock_count);
//         return D3DERR_INVALIDCALL;
//     }
//
//     return D3D_OK;
// }
//
// static HRESULT WINAPI d3dx9_mesh_Optimize(ID3DXMesh *iface, DWORD flags, const DWORD *adjacency_in,
//         DWORD *adjacency_out, DWORD *face_remap, ID3DXBuffer **vertex_remap, ID3DXMesh **opt_mesh)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//     HRESULT hr;
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE] = { D3DDECL_END() };
//     ID3DXMesh *optimized_mesh;
//
//     TRACE("iface %p, flags %#lx, adjacency_in %p, adjacency_out %p, face_remap %p, vertex_remap %p, opt_mesh %p.\n",
//             iface, flags, adjacency_in, adjacency_out, face_remap, vertex_remap, opt_mesh);
//
//     if (!opt_mesh)
//         return D3DERR_INVALIDCALL;
//
//     hr = iface->lpVtbl->GetDeclaration(iface, declaration);
//     if (FAILED(hr)) return hr;
//
//     if (FAILED(hr = iface->lpVtbl->CloneMesh(iface, mesh->options, declaration, mesh->device, &optimized_mesh)))
//         return hr;
//
//     hr = optimized_mesh->lpVtbl->OptimizeInplace(optimized_mesh, flags, adjacency_in, adjacency_out, face_remap, vertex_remap);
//     if (SUCCEEDED(hr))
//         *opt_mesh = optimized_mesh;
//     else
//         IUnknown_Release(optimized_mesh);
//     return hr;
// }
//
// /* Creates a vertex_remap that removes unused vertices.
//  * Indices are updated according to the vertex_remap. */
// static HRESULT compact_mesh(struct d3dx9_mesh *This, DWORD *indices,
//         DWORD *new_num_vertices, ID3DXBuffer **vertex_remap)
// {
//     HRESULT hr;
//     DWORD *vertex_remap_ptr;
//     DWORD num_used_vertices;
//     DWORD i;
//
//     hr = D3DXCreateBuffer(This->numvertices * sizeof(DWORD), vertex_remap);
//     if (FAILED(hr)) return hr;
//     vertex_remap_ptr = ID3DXBuffer_GetBufferPointer(*vertex_remap);
//
//     for (i = 0; i < This->numfaces * 3; i++)
//         vertex_remap_ptr[indices[i]] = 1;
//
//     /* create old->new vertex mapping */
//     num_used_vertices = 0;
//     for (i = 0; i < This->numvertices; i++) {
//         if (vertex_remap_ptr[i])
//             vertex_remap_ptr[i] = num_used_vertices++;
//         else
//             vertex_remap_ptr[i] = -1;
//     }
//     /* convert indices */
//     for (i = 0; i < This->numfaces * 3; i++)
//         indices[i] = vertex_remap_ptr[indices[i]];
//
//     /* create new->old vertex mapping */
//     num_used_vertices = 0;
//     for (i = 0; i < This->numvertices; i++) {
//         if (vertex_remap_ptr[i] != -1)
//             vertex_remap_ptr[num_used_vertices++] = i;
//     }
//     for (i = num_used_vertices; i < This->numvertices; i++)
//         vertex_remap_ptr[i] = -1;
//
//     *new_num_vertices = num_used_vertices;
//
//     return D3D_OK;
// }
//
// /* count the number of unique attribute values in a sorted attribute buffer */
// static DWORD count_attributes(const DWORD *attrib_buffer, DWORD numfaces)
// {
//     DWORD last_attribute = attrib_buffer[0];
//     DWORD attrib_table_size = 1;
//     DWORD i;
//     for (i = 1; i < numfaces; i++) {
//         if (attrib_buffer[i] != last_attribute) {
//             last_attribute = attrib_buffer[i];
//             attrib_table_size++;
//         }
//     }
//     return attrib_table_size;
// }
//
// static void fill_attribute_table(DWORD *attrib_buffer, DWORD numfaces, void *indices,
//                                  BOOL is_32bit_indices, D3DXATTRIBUTERANGE *attrib_table)
// {
//     DWORD attrib_table_size = 0;
//     DWORD last_attribute = attrib_buffer[0];
//     DWORD min_vertex, max_vertex;
//     DWORD i;
//
//     attrib_table[0].AttribId = last_attribute;
//     attrib_table[0].FaceStart = 0;
//     min_vertex = (DWORD)-1;
//     max_vertex = 0;
//     for (i = 0; i < numfaces; i++) {
//         DWORD j;
//
//         if (attrib_buffer[i] != last_attribute) {
//             last_attribute = attrib_buffer[i];
//             attrib_table[attrib_table_size].FaceCount = i - attrib_table[attrib_table_size].FaceStart;
//             attrib_table[attrib_table_size].VertexStart = min_vertex;
//             attrib_table[attrib_table_size].VertexCount = max_vertex - min_vertex + 1;
//             attrib_table_size++;
//             attrib_table[attrib_table_size].AttribId = attrib_buffer[i];
//             attrib_table[attrib_table_size].FaceStart = i;
//             min_vertex = (DWORD)-1;
//             max_vertex = 0;
//         }
//         for (j = 0; j < 3; j++) {
//             DWORD vertex_index = is_32bit_indices ? ((DWORD*)indices)[i * 3 + j] : ((WORD*)indices)[i * 3 + j];
//             if (vertex_index < min_vertex)
//                 min_vertex = vertex_index;
//             if (vertex_index > max_vertex)
//                 max_vertex = vertex_index;
//         }
//     }
//     attrib_table[attrib_table_size].FaceCount = i - attrib_table[attrib_table_size].FaceStart;
//     attrib_table[attrib_table_size].VertexStart = min_vertex;
//     attrib_table[attrib_table_size].VertexCount = max_vertex - min_vertex + 1;
//     attrib_table_size++;
// }
//
// static int __cdecl attrib_entry_compare(const void *a, const void *b)
// {
//     const DWORD *ptr_a = *(const DWORD **)a;
//     const DWORD *ptr_b = *(const DWORD **)b;
//     int delta = *ptr_a - *ptr_b;
//
//     if (delta)
//         return delta;
//
//     delta = ptr_a - ptr_b; /* for stable sort */
//     return delta;
// }
//
// /* Create face_remap, a new attribute buffer for attribute sort optimization. */
// static HRESULT remap_faces_for_attrsort(struct d3dx9_mesh *This, const DWORD *indices,
//         DWORD *attrib_buffer, DWORD **sorted_attrib_buffer, DWORD **face_remap)
// {
//     DWORD **sorted_attrib_ptr_buffer = NULL;
//     DWORD i;
//
//     sorted_attrib_ptr_buffer = malloc(This->numfaces * sizeof(*sorted_attrib_ptr_buffer));
//     if (!sorted_attrib_ptr_buffer)
//         return E_OUTOFMEMORY;
//
//     *face_remap = malloc(This->numfaces * sizeof(**face_remap));
//     if (!*face_remap)
//     {
//         free(sorted_attrib_ptr_buffer);
//         return E_OUTOFMEMORY;
//     }
//
//     for (i = 0; i < This->numfaces; i++)
//         sorted_attrib_ptr_buffer[i] = &attrib_buffer[i];
//     qsort(sorted_attrib_ptr_buffer, This->numfaces, sizeof(*sorted_attrib_ptr_buffer), attrib_entry_compare);
//
//     for (i = 0; i < This->numfaces; i++)
//     {
//         DWORD old_face = sorted_attrib_ptr_buffer[i] - attrib_buffer;
//         (*face_remap)[old_face] = i;
//     }
//
//     /* overwrite sorted_attrib_ptr_buffer with the values themselves */
//     *sorted_attrib_buffer = (DWORD*)sorted_attrib_ptr_buffer;
//     for (i = 0; i < This->numfaces; i++)
//         (*sorted_attrib_buffer)[(*face_remap)[i]] = attrib_buffer[i];
//
//     return D3D_OK;
// }
//
// static DWORD adjacency_remap(DWORD *face_remap, DWORD index)
// {
//     if (index == 0xffffffff)
//         return index;
//     return face_remap[index];
// }
//
// static HRESULT WINAPI d3dx9_mesh_OptimizeInplace(ID3DXMesh *iface, DWORD flags, const DWORD *adjacency_in,
//         DWORD *adjacency_out, DWORD *face_remap_out, ID3DXBuffer **vertex_remap_out)
// {
//     struct d3dx9_mesh *This = impl_from_ID3DXMesh(iface);
//     void *indices = NULL;
//     DWORD *attrib_buffer = NULL;
//     HRESULT hr;
//     ID3DXBuffer *vertex_remap = NULL;
//     DWORD *face_remap = NULL; /* old -> new mapping */
//     DWORD *dword_indices = NULL;
//     DWORD new_num_vertices = 0;
//     DWORD new_num_alloc_vertices = 0;
//     IDirect3DVertexBuffer9 *vertex_buffer = NULL;
//     DWORD *sorted_attrib_buffer = NULL;
//     DWORD i;
//
//     TRACE("iface %p, flags %#lx, adjacency_in %p, adjacency_out %p, face_remap_out %p, vertex_remap_out %p.\n",
//             iface, flags, adjacency_in, adjacency_out, face_remap_out, vertex_remap_out);
//
//     if (!flags)
//         return D3DERR_INVALIDCALL;
//     if (!adjacency_in && (flags & (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER)))
//         return D3DERR_INVALIDCALL;
//     if ((flags & (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER)) == (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER))
//         return D3DERR_INVALIDCALL;
//
//     if (flags & (D3DXMESHOPT_VERTEXCACHE | D3DXMESHOPT_STRIPREORDER))
//     {
//         if (flags & D3DXMESHOPT_VERTEXCACHE)
//             FIXME("D3DXMESHOPT_VERTEXCACHE not implemented.\n");
//         if (flags & D3DXMESHOPT_STRIPREORDER)
//             FIXME("D3DXMESHOPT_STRIPREORDER not implemented.\n");
//         return E_NOTIMPL;
//     }
//
//     dword_indices = malloc(This->numfaces * 3 * sizeof(DWORD));
//     if (!dword_indices) return E_OUTOFMEMORY;
//
//     hr = iface->lpVtbl->LockIndexBuffer(iface, 0, &indices);
//     if (FAILED(hr)) goto cleanup;
//
//     if (This->options & D3DXMESH_32BIT) {
//         memcpy(dword_indices, indices, This->numfaces * 3 * sizeof(DWORD));
//     } else {
//         WORD *word_indices = indices;
//         for (i = 0; i < This->numfaces * 3; i++)
//             dword_indices[i] = *word_indices++;
//     }
//
//     if ((flags & (D3DXMESHOPT_COMPACT | D3DXMESHOPT_IGNOREVERTS | D3DXMESHOPT_ATTRSORT)) == D3DXMESHOPT_COMPACT)
//     {
//         new_num_alloc_vertices = This->numvertices;
//         hr = compact_mesh(This, dword_indices, &new_num_vertices, &vertex_remap);
//         if (FAILED(hr)) goto cleanup;
//     } else if (flags & D3DXMESHOPT_ATTRSORT) {
//         if (!(flags & D3DXMESHOPT_IGNOREVERTS))
//             FIXME("D3DXMESHOPT_ATTRSORT vertex reordering not implemented.\n");
//
//         hr = iface->lpVtbl->LockAttributeBuffer(iface, 0, &attrib_buffer);
//         if (FAILED(hr)) goto cleanup;
//
//         hr = remap_faces_for_attrsort(This, dword_indices, attrib_buffer, &sorted_attrib_buffer, &face_remap);
//         if (FAILED(hr)) goto cleanup;
//     }
//
//     if (vertex_remap)
//     {
//         /* reorder the vertices using vertex_remap */
//         D3DVERTEXBUFFER_DESC vertex_desc;
//         DWORD *vertex_remap_ptr = ID3DXBuffer_GetBufferPointer(vertex_remap);
//         DWORD vertex_size = iface->lpVtbl->GetNumBytesPerVertex(iface);
//         BYTE *orig_vertices;
//         BYTE *new_vertices;
//
//         hr = IDirect3DVertexBuffer9_GetDesc(This->vertex_buffer, &vertex_desc);
//         if (FAILED(hr)) goto cleanup;
//
//         hr = IDirect3DDevice9_CreateVertexBuffer(This->device, new_num_alloc_vertices * vertex_size,
//                 vertex_desc.Usage, This->fvf, vertex_desc.Pool, &vertex_buffer, NULL);
//         if (FAILED(hr)) goto cleanup;
//
//         hr = IDirect3DVertexBuffer9_Lock(This->vertex_buffer, 0, 0, (void**)&orig_vertices, D3DLOCK_READONLY);
//         if (FAILED(hr)) goto cleanup;
//
//         hr = IDirect3DVertexBuffer9_Lock(vertex_buffer, 0, 0, (void**)&new_vertices, 0);
//         if (FAILED(hr)) {
//             IDirect3DVertexBuffer9_Unlock(This->vertex_buffer);
//             goto cleanup;
//         }
//
//         for (i = 0; i < new_num_vertices; i++)
//             memcpy(new_vertices + i * vertex_size, orig_vertices + vertex_remap_ptr[i] * vertex_size, vertex_size);
//
//         IDirect3DVertexBuffer9_Unlock(This->vertex_buffer);
//         IDirect3DVertexBuffer9_Unlock(vertex_buffer);
//     } else if (vertex_remap_out) {
//         DWORD *vertex_remap_ptr;
//
//         hr = D3DXCreateBuffer(This->numvertices * sizeof(DWORD), &vertex_remap);
//         if (FAILED(hr)) goto cleanup;
//         vertex_remap_ptr = ID3DXBuffer_GetBufferPointer(vertex_remap);
//         for (i = 0; i < This->numvertices; i++)
//             *vertex_remap_ptr++ = i;
//     }
//
//     if (flags & D3DXMESHOPT_ATTRSORT)
//     {
//         D3DXATTRIBUTERANGE *attrib_table;
//         DWORD attrib_table_size;
//
//         attrib_table_size = count_attributes(sorted_attrib_buffer, This->numfaces);
//         attrib_table = malloc(attrib_table_size * sizeof(*attrib_table));
//         if (!attrib_table) {
//             hr = E_OUTOFMEMORY;
//             goto cleanup;
//         }
//
//         memcpy(attrib_buffer, sorted_attrib_buffer, This->numfaces * sizeof(*attrib_buffer));
//
//         /* reorder the indices using face_remap */
//         if (This->options & D3DXMESH_32BIT) {
//             for (i = 0; i < This->numfaces; i++)
//                 memcpy((DWORD*)indices + face_remap[i] * 3, dword_indices + i * 3, 3 * sizeof(DWORD));
//         } else {
//             WORD *word_indices = indices;
//             for (i = 0; i < This->numfaces; i++) {
//                 DWORD new_pos = face_remap[i] * 3;
//                 DWORD old_pos = i * 3;
//                 word_indices[new_pos++] = dword_indices[old_pos++];
//                 word_indices[new_pos++] = dword_indices[old_pos++];
//                 word_indices[new_pos] = dword_indices[old_pos];
//             }
//         }
//
//         fill_attribute_table(attrib_buffer, This->numfaces, indices,
//                              This->options & D3DXMESH_32BIT, attrib_table);
//
//         free(This->attrib_table);
//         This->attrib_table = attrib_table;
//         This->attrib_table_size = attrib_table_size;
//     } else {
//         if (This->options & D3DXMESH_32BIT) {
//             memcpy(indices, dword_indices, This->numfaces * 3 * sizeof(DWORD));
//         } else {
//             WORD *word_indices = indices;
//             for (i = 0; i < This->numfaces * 3; i++)
//                 *word_indices++ = dword_indices[i];
//         }
//     }
//
//     if (adjacency_out) {
//         if (face_remap) {
//             for (i = 0; i < This->numfaces; i++) {
//                 DWORD old_pos = i * 3;
//                 DWORD new_pos = face_remap[i] * 3;
//
//                 adjacency_out[new_pos++] = adjacency_remap(face_remap, adjacency_in[old_pos++]);
//                 adjacency_out[new_pos++] = adjacency_remap(face_remap, adjacency_in[old_pos++]);
//                 adjacency_out[new_pos] = adjacency_remap(face_remap, adjacency_in[old_pos]);
//             }
//         } else {
//             memcpy(adjacency_out, adjacency_in, This->numfaces * 3 * sizeof(*adjacency_out));
//         }
//     }
//     if (face_remap_out) {
//         if (face_remap) {
//             for (i = 0; i < This->numfaces; i++)
//                 face_remap_out[face_remap[i]] = i;
//         } else {
//             for (i = 0; i < This->numfaces; i++)
//                 face_remap_out[i] = i;
//         }
//     }
//     if (vertex_remap_out)
//         *vertex_remap_out = vertex_remap;
//     vertex_remap = NULL;
//
//     if (vertex_buffer) {
//         IDirect3DVertexBuffer9_Release(This->vertex_buffer);
//         This->vertex_buffer = vertex_buffer;
//         vertex_buffer = NULL;
//         This->numvertices = new_num_vertices;
//     }
//
//     hr = D3D_OK;
// cleanup:
//     free(sorted_attrib_buffer);
//     free(face_remap);
//     free(dword_indices);
//     if (vertex_remap) ID3DXBuffer_Release(vertex_remap);
//     if (vertex_buffer) IDirect3DVertexBuffer9_Release(vertex_buffer);
//     if (attrib_buffer) iface->lpVtbl->UnlockAttributeBuffer(iface);
//     if (indices) iface->lpVtbl->UnlockIndexBuffer(iface);
//     return hr;
// }
//
// static HRESULT WINAPI d3dx9_mesh_SetAttributeTable(ID3DXMesh *iface,
//         const D3DXATTRIBUTERANGE *attrib_table, DWORD attrib_table_size)
// {
//     struct d3dx9_mesh *mesh = impl_from_ID3DXMesh(iface);
//     D3DXATTRIBUTERANGE *new_table = NULL;
//
//     TRACE("iface %p, attrib_table %p, attrib_table_size %lu.\n", iface, attrib_table, attrib_table_size);
//
//     if (attrib_table_size) {
//         size_t size = attrib_table_size * sizeof(*attrib_table);
//
//         new_table = malloc(size);
//         if (!new_table)
//             return E_OUTOFMEMORY;
//
//         CopyMemory(new_table, attrib_table, size);
//     } else if (attrib_table) {
//         return D3DERR_INVALIDCALL;
//     }
//     free(mesh->attrib_table);
//     mesh->attrib_table = new_table;
//     mesh->attrib_table_size = attrib_table_size;
//
//     return D3D_OK;
// }
//
// static const struct ID3DXMeshVtbl D3DXMesh_Vtbl =
// {
//     d3dx9_mesh_QueryInterface,
//     d3dx9_mesh_AddRef,
//     d3dx9_mesh_Release,
//     d3dx9_mesh_DrawSubset,
//     d3dx9_mesh_GetNumFaces,
//     d3dx9_mesh_GetNumVertices,
//     d3dx9_mesh_GetFVF,
//     d3dx9_mesh_GetDeclaration,
//     d3dx9_mesh_GetNumBytesPerVertex,
//     d3dx9_mesh_GetOptions,
//     d3dx9_mesh_GetDevice,
//     d3dx9_mesh_CloneMeshFVF,
//     d3dx9_mesh_CloneMesh,
//     d3dx9_mesh_GetVertexBuffer,
//     d3dx9_mesh_GetIndexBuffer,
//     d3dx9_mesh_LockVertexBuffer,
//     d3dx9_mesh_UnlockVertexBuffer,
//     d3dx9_mesh_LockIndexBuffer,
//     d3dx9_mesh_UnlockIndexBuffer,
//     d3dx9_mesh_GetAttributeTable,
//     d3dx9_mesh_ConvertPointRepsToAdjacency,
//     d3dx9_mesh_ConvertAdjacencyToPointReps,
//     d3dx9_mesh_GenerateAdjacency,
//     d3dx9_mesh_UpdateSemantics,
//     d3dx9_mesh_LockAttributeBuffer,
//     d3dx9_mesh_UnlockAttributeBuffer,
//     d3dx9_mesh_Optimize,
//     d3dx9_mesh_OptimizeInplace,
//     d3dx9_mesh_SetAttributeTable,
// };
//
// static void append_decl_element(D3DVERTEXELEMENT9 *declaration, UINT *idx, UINT *offset,
//         D3DDECLTYPE type, D3DDECLUSAGE usage, UINT usage_idx)
// {
//     declaration[*idx].Stream = 0;
//     declaration[*idx].Offset = *offset;
//     declaration[*idx].Type = type;
//     declaration[*idx].Method = D3DDECLMETHOD_DEFAULT;
//     declaration[*idx].Usage = usage;
//     declaration[*idx].UsageIndex = usage_idx;
//
//     *offset += d3dx_decltype_size[type];
//     ++(*idx);
// }
//
// /*************************************************************************
//  * D3DXDeclaratorFromFVF
//  */
// HRESULT WINAPI D3DXDeclaratorFromFVF(DWORD fvf, D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE])
// {
//     static const D3DVERTEXELEMENT9 end_element = D3DDECL_END();
//     DWORD tex_count = (fvf & D3DFVF_TEXCOUNT_MASK) >> D3DFVF_TEXCOUNT_SHIFT;
//     unsigned int offset = 0;
//     unsigned int idx = 0;
//     unsigned int i;
//
//     TRACE("fvf %#lx, declaration %p.\n", fvf, declaration);
//
//     if (fvf & (D3DFVF_RESERVED0 | D3DFVF_RESERVED2)) return D3DERR_INVALIDCALL;
//
//     if (fvf & D3DFVF_POSITION_MASK)
//     {
//         BOOL has_blend = (fvf & D3DFVF_XYZB5) >= D3DFVF_XYZB1;
//         DWORD blend_count = 1 + (((fvf & D3DFVF_XYZB5) - D3DFVF_XYZB1) >> 1);
//         BOOL has_blend_idx = (fvf & D3DFVF_LASTBETA_D3DCOLOR) || (fvf & D3DFVF_LASTBETA_UBYTE4);
//
//         if (has_blend_idx) --blend_count;
//
//         if ((fvf & D3DFVF_POSITION_MASK) == D3DFVF_XYZW
//                 || (has_blend && blend_count > 4))
//             return D3DERR_INVALIDCALL;
//
//         if ((fvf & D3DFVF_POSITION_MASK) == D3DFVF_XYZRHW)
//             append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT4, D3DDECLUSAGE_POSITIONT, 0);
//         else
//             append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_POSITION, 0);
//
//         if (has_blend)
//         {
//             switch (blend_count)
//             {
//                  case 0:
//                     break;
//                  case 1:
//                     append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT1, D3DDECLUSAGE_BLENDWEIGHT, 0);
//                     break;
//                  case 2:
//                     append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT2, D3DDECLUSAGE_BLENDWEIGHT, 0);
//                     break;
//                  case 3:
//                     append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_BLENDWEIGHT, 0);
//                     break;
//                  case 4:
//                     append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT4, D3DDECLUSAGE_BLENDWEIGHT, 0);
//                     break;
//                  default:
//                      ERR("Invalid blend count %lu.\n", blend_count);
//                      break;
//             }
//
//             if (has_blend_idx)
//             {
//                 if (fvf & D3DFVF_LASTBETA_UBYTE4)
//                     append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_UBYTE4, D3DDECLUSAGE_BLENDINDICES, 0);
//                 else if (fvf & D3DFVF_LASTBETA_D3DCOLOR)
//                     append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_D3DCOLOR, D3DDECLUSAGE_BLENDINDICES, 0);
//             }
//         }
//     }
//
//     if (fvf & D3DFVF_NORMAL)
//         append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_NORMAL, 0);
//     if (fvf & D3DFVF_PSIZE)
//         append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT1, D3DDECLUSAGE_PSIZE, 0);
//     if (fvf & D3DFVF_DIFFUSE)
//         append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_D3DCOLOR, D3DDECLUSAGE_COLOR, 0);
//     if (fvf & D3DFVF_SPECULAR)
//         append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_D3DCOLOR, D3DDECLUSAGE_COLOR, 1);
//
//     for (i = 0; i < tex_count; ++i)
//     {
//         switch ((fvf >> (16 + 2 * i)) & 0x03)
//         {
//             case D3DFVF_TEXTUREFORMAT1:
//                 append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT1, D3DDECLUSAGE_TEXCOORD, i);
//                 break;
//             case D3DFVF_TEXTUREFORMAT2:
//                 append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT2, D3DDECLUSAGE_TEXCOORD, i);
//                 break;
//             case D3DFVF_TEXTUREFORMAT3:
//                 append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT3, D3DDECLUSAGE_TEXCOORD, i);
//                 break;
//             case D3DFVF_TEXTUREFORMAT4:
//                 append_decl_element(declaration, &idx, &offset, D3DDECLTYPE_FLOAT4, D3DDECLUSAGE_TEXCOORD, i);
//                 break;
//         }
//     }
//
//     declaration[idx] = end_element;
//
//     return D3D_OK;
// }
//
// /*************************************************************************
//  * D3DXFVFFromDeclarator
//  */
// HRESULT WINAPI D3DXFVFFromDeclarator(const D3DVERTEXELEMENT9 *declaration, DWORD *fvf)
// {
//     unsigned int i = 0, texture, offset;
//
//     TRACE("(%p, %p)\n", declaration, fvf);
//
//     *fvf = 0;
//     if (declaration[0].Type == D3DDECLTYPE_FLOAT3 && declaration[0].Usage == D3DDECLUSAGE_POSITION)
//     {
//         if ((declaration[1].Type == D3DDECLTYPE_FLOAT4 && declaration[1].Usage == D3DDECLUSAGE_BLENDWEIGHT &&
//              declaration[1].UsageIndex == 0) &&
//             (declaration[2].Type == D3DDECLTYPE_FLOAT1 && declaration[2].Usage == D3DDECLUSAGE_BLENDINDICES &&
//              declaration[2].UsageIndex == 0))
//         {
//             return D3DERR_INVALIDCALL;
//         }
//         else if ((declaration[1].Type == D3DDECLTYPE_UBYTE4 || declaration[1].Type == D3DDECLTYPE_D3DCOLOR) &&
//                  declaration[1].Usage == D3DDECLUSAGE_BLENDINDICES && declaration[1].UsageIndex == 0)
//         {
//             if (declaration[1].Type == D3DDECLTYPE_UBYTE4)
//             {
//                 *fvf |= D3DFVF_XYZB1 | D3DFVF_LASTBETA_UBYTE4;
//             }
//             else
//             {
//                 *fvf |= D3DFVF_XYZB1 | D3DFVF_LASTBETA_D3DCOLOR;
//             }
//             i = 2;
//         }
//         else if (declaration[1].Type <= D3DDECLTYPE_FLOAT4 && declaration[1].Usage == D3DDECLUSAGE_BLENDWEIGHT &&
//                  declaration[1].UsageIndex == 0)
//         {
//             if ((declaration[2].Type == D3DDECLTYPE_UBYTE4 || declaration[2].Type == D3DDECLTYPE_D3DCOLOR) &&
//                 declaration[2].Usage == D3DDECLUSAGE_BLENDINDICES && declaration[2].UsageIndex == 0)
//             {
//                 if (declaration[2].Type == D3DDECLTYPE_UBYTE4)
//                 {
//                     *fvf |= D3DFVF_LASTBETA_UBYTE4;
//                 }
//                 else
//                 {
//                     *fvf |= D3DFVF_LASTBETA_D3DCOLOR;
//                 }
//                 switch (declaration[1].Type)
//                 {
//                     case D3DDECLTYPE_FLOAT1: *fvf |= D3DFVF_XYZB2; break;
//                     case D3DDECLTYPE_FLOAT2: *fvf |= D3DFVF_XYZB3; break;
//                     case D3DDECLTYPE_FLOAT3: *fvf |= D3DFVF_XYZB4; break;
//                     case D3DDECLTYPE_FLOAT4: *fvf |= D3DFVF_XYZB5; break;
//                 }
//                 i = 3;
//             }
//             else
//             {
//                 switch (declaration[1].Type)
//                 {
//                     case D3DDECLTYPE_FLOAT1: *fvf |= D3DFVF_XYZB1; break;
//                     case D3DDECLTYPE_FLOAT2: *fvf |= D3DFVF_XYZB2; break;
//                     case D3DDECLTYPE_FLOAT3: *fvf |= D3DFVF_XYZB3; break;
//                     case D3DDECLTYPE_FLOAT4: *fvf |= D3DFVF_XYZB4; break;
//                 }
//                 i = 2;
//             }
//         }
//         else
//         {
//             *fvf |= D3DFVF_XYZ;
//             i = 1;
//         }
//     }
//     else if (declaration[0].Type == D3DDECLTYPE_FLOAT4 && declaration[0].Usage == D3DDECLUSAGE_POSITIONT &&
//              declaration[0].UsageIndex == 0)
//     {
//         *fvf |= D3DFVF_XYZRHW;
//         i = 1;
//     }
//
//     if (declaration[i].Type == D3DDECLTYPE_FLOAT3 && declaration[i].Usage == D3DDECLUSAGE_NORMAL)
//     {
//         *fvf |= D3DFVF_NORMAL;
//         i++;
//     }
//     if (declaration[i].Type == D3DDECLTYPE_FLOAT1 && declaration[i].Usage == D3DDECLUSAGE_PSIZE &&
//         declaration[i].UsageIndex == 0)
//     {
//         *fvf |= D3DFVF_PSIZE;
//         i++;
//     }
//     if (declaration[i].Type == D3DDECLTYPE_D3DCOLOR && declaration[i].Usage == D3DDECLUSAGE_COLOR &&
//         declaration[i].UsageIndex == 0)
//     {
//         *fvf |= D3DFVF_DIFFUSE;
//         i++;
//     }
//     if (declaration[i].Type == D3DDECLTYPE_D3DCOLOR && declaration[i].Usage == D3DDECLUSAGE_COLOR &&
//         declaration[i].UsageIndex == 1)
//     {
//         *fvf |= D3DFVF_SPECULAR;
//         i++;
//     }
//
//     for (texture = 0; texture < D3DDP_MAXTEXCOORD; i++, texture++)
//     {
//         if (declaration[i].Stream == 0xFF)
//         {
//             break;
//         }
//         else if (declaration[i].Type == D3DDECLTYPE_FLOAT1 && declaration[i].Usage == D3DDECLUSAGE_TEXCOORD &&
//                  declaration[i].UsageIndex == texture)
//         {
//             *fvf |= D3DFVF_TEXCOORDSIZE1(declaration[i].UsageIndex);
//         }
//         else if (declaration[i].Type == D3DDECLTYPE_FLOAT2 && declaration[i].Usage == D3DDECLUSAGE_TEXCOORD &&
//                  declaration[i].UsageIndex == texture)
//         {
//             *fvf |= D3DFVF_TEXCOORDSIZE2(declaration[i].UsageIndex);
//         }
//         else if (declaration[i].Type == D3DDECLTYPE_FLOAT3 && declaration[i].Usage == D3DDECLUSAGE_TEXCOORD &&
//                  declaration[i].UsageIndex == texture)
//         {
//             *fvf |= D3DFVF_TEXCOORDSIZE3(declaration[i].UsageIndex);
//         }
//         else if (declaration[i].Type == D3DDECLTYPE_FLOAT4 && declaration[i].Usage == D3DDECLUSAGE_TEXCOORD &&
//                  declaration[i].UsageIndex == texture)
//         {
//             *fvf |= D3DFVF_TEXCOORDSIZE4(declaration[i].UsageIndex);
//         }
//         else
//         {
//             return D3DERR_INVALIDCALL;
//         }
//     }
//
//     *fvf |= (texture << D3DFVF_TEXCOUNT_SHIFT);
//
//     for (offset = 0, i = 0; declaration[i].Stream != 0xFF;
//          offset += d3dx_decltype_size[declaration[i].Type], i++)
//     {
//         if (declaration[i].Offset != offset)
//         {
//             return D3DERR_INVALIDCALL;
//         }
//     }
//
//     return D3D_OK;
// }
//
// /*************************************************************************
//  * D3DXGetFVFVertexSize
//  */
// static UINT Get_TexCoord_Size_From_FVF(DWORD FVF, int tex_num)
// {
//     return (((((FVF) >> (16 + (2 * (tex_num)))) + 1) & 0x03) + 1);
// }
//
// UINT WINAPI D3DXGetFVFVertexSize(DWORD FVF)
// {
//     DWORD size = 0;
//     UINT i;
//     UINT numTextures = (FVF & D3DFVF_TEXCOUNT_MASK) >> D3DFVF_TEXCOUNT_SHIFT;
//
//     if (FVF & D3DFVF_NORMAL) size += sizeof(D3DXVECTOR3);
//     if (FVF & D3DFVF_DIFFUSE) size += sizeof(DWORD);
//     if (FVF & D3DFVF_SPECULAR) size += sizeof(DWORD);
//     if (FVF & D3DFVF_PSIZE) size += sizeof(DWORD);
//
//     switch (FVF & D3DFVF_POSITION_MASK)
//     {
//         case D3DFVF_XYZ:    size += sizeof(D3DXVECTOR3); break;
//         case D3DFVF_XYZRHW: size += 4 * sizeof(FLOAT); break;
//         case D3DFVF_XYZB1:  size += 4 * sizeof(FLOAT); break;
//         case D3DFVF_XYZB2:  size += 5 * sizeof(FLOAT); break;
//         case D3DFVF_XYZB3:  size += 6 * sizeof(FLOAT); break;
//         case D3DFVF_XYZB4:  size += 7 * sizeof(FLOAT); break;
//         case D3DFVF_XYZB5:  size += 8 * sizeof(FLOAT); break;
//         case D3DFVF_XYZW:   size += 4 * sizeof(FLOAT); break;
//     }
//
//     for (i = 0; i < numTextures; i++)
//     {
//         size += Get_TexCoord_Size_From_FVF(FVF, i) * sizeof(FLOAT);
//     }
//
//     return size;
// }
//
// /*************************************************************************
//  * D3DXGetDeclVertexSize
//  */
// UINT WINAPI D3DXGetDeclVertexSize(const D3DVERTEXELEMENT9 *decl, DWORD stream_idx)
// {
//     const D3DVERTEXELEMENT9 *element;
//     UINT size = 0;
//
//     TRACE("decl %p, stream_idx %lu.\n", decl, stream_idx);
//
//     if (!decl) return 0;
//
//     for (element = decl; element->Stream != 0xff; ++element)
//     {
//         UINT type_size;
//
//         if (element->Stream != stream_idx) continue;
//
//         if (element->Type >= ARRAY_SIZE(d3dx_decltype_size))
//         {
//             FIXME("Unhandled element type %#x, size will be incorrect.\n", element->Type);
//             continue;
//         }
//
//         type_size = d3dx_decltype_size[element->Type];
//         if (element->Offset + type_size > size) size = element->Offset + type_size;
//     }
//
//     return size;
// }
//
// /*************************************************************************
//  * D3DXGetDeclLength
//  */
// UINT WINAPI D3DXGetDeclLength(const D3DVERTEXELEMENT9 *decl)
// {
//     const D3DVERTEXELEMENT9 *element;
//
//     TRACE("decl %p\n", decl);
//
//     /* null decl results in exception on Windows XP */
//
//     for (element = decl; element->Stream != 0xff; ++element);
//
//     return element - decl;
// }
//
// /*************************************************************************
//  * D3DXCreateMesh
//  */
// HRESULT WINAPI D3DXCreateMesh(DWORD numfaces, DWORD numvertices, DWORD options,
//         const D3DVERTEXELEMENT9 *declaration, struct IDirect3DDevice9 *device, struct ID3DXMesh **mesh)
// {
//     HRESULT hr;
//     DWORD fvf;
//     IDirect3DVertexDeclaration9 *vertex_declaration;
//     UINT vertex_declaration_size;
//     UINT num_elem;
//     IDirect3DVertexBuffer9 *vertex_buffer;
//     IDirect3DIndexBuffer9 *index_buffer;
//     DWORD *attrib_buffer;
//     struct d3dx9_mesh *object;
//     DWORD index_usage = 0;
//     D3DPOOL index_pool = D3DPOOL_DEFAULT;
//     D3DFORMAT index_format = D3DFMT_INDEX16;
//     DWORD vertex_usage = 0;
//     D3DPOOL vertex_pool = D3DPOOL_DEFAULT;
//     int i;
//
//     TRACE("numfaces %lu, numvertices %lu, options %#lx, declaration %p, device %p, mesh %p.\n",
//             numfaces, numvertices, options, declaration, device, mesh);
//
//     if (numfaces == 0 || numvertices == 0 || declaration == NULL || device == NULL || mesh == NULL ||
//         /* D3DXMESH_VB_SHARE is for cloning, and D3DXMESH_USEHWONLY is for ConvertToBlendedMesh */
//         (options & (D3DXMESH_VB_SHARE | D3DXMESH_USEHWONLY | 0xfffe0000)))
//     {
//         return D3DERR_INVALIDCALL;
//     }
//     for (i = 0; i < MAX_FVF_DECL_SIZE - 1 && declaration[i].Stream != 0xff; i++)
//         if (declaration[i].Stream != 0)
//             return D3DERR_INVALIDCALL;
//     num_elem = i + 1;
//     if (num_elem >= MAX_FVF_DECL_SIZE)
//     {
//         WARN("Declaration is too long.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (options & D3DXMESH_32BIT)
//         index_format = D3DFMT_INDEX32;
//
//     if (options & D3DXMESH_DONOTCLIP) {
//         index_usage |= D3DUSAGE_DONOTCLIP;
//         vertex_usage |= D3DUSAGE_DONOTCLIP;
//     }
//     if (options & D3DXMESH_POINTS) {
//         index_usage |= D3DUSAGE_POINTS;
//         vertex_usage |= D3DUSAGE_POINTS;
//     }
//     if (options & D3DXMESH_RTPATCHES) {
//         index_usage |= D3DUSAGE_RTPATCHES;
//         vertex_usage |= D3DUSAGE_RTPATCHES;
//     }
//     if (options & D3DXMESH_NPATCHES) {
//         index_usage |= D3DUSAGE_NPATCHES;
//         vertex_usage |= D3DUSAGE_NPATCHES;
//     }
//
//     if (options & D3DXMESH_VB_SYSTEMMEM)
//         vertex_pool = D3DPOOL_SYSTEMMEM;
//     else if (options & D3DXMESH_VB_MANAGED)
//         vertex_pool = D3DPOOL_MANAGED;
//
//     if (options & D3DXMESH_VB_WRITEONLY)
//         vertex_usage |= D3DUSAGE_WRITEONLY;
//     if (options & D3DXMESH_VB_DYNAMIC)
//         vertex_usage |= D3DUSAGE_DYNAMIC;
//     if (options & D3DXMESH_VB_SOFTWAREPROCESSING)
//         vertex_usage |= D3DUSAGE_SOFTWAREPROCESSING;
//
//     if (options & D3DXMESH_IB_SYSTEMMEM)
//         index_pool = D3DPOOL_SYSTEMMEM;
//     else if (options & D3DXMESH_IB_MANAGED)
//         index_pool = D3DPOOL_MANAGED;
//
//     if (options & D3DXMESH_IB_WRITEONLY)
//         index_usage |= D3DUSAGE_WRITEONLY;
//     if (options & D3DXMESH_IB_DYNAMIC)
//         index_usage |= D3DUSAGE_DYNAMIC;
//     if (options & D3DXMESH_IB_SOFTWAREPROCESSING)
//         index_usage |= D3DUSAGE_SOFTWAREPROCESSING;
//
//     hr = D3DXFVFFromDeclarator(declaration, &fvf);
//     if (hr != D3D_OK)
//     {
//         fvf = 0;
//     }
//
//     if (FAILED(hr = IDirect3DDevice9_CreateVertexDeclaration(device, declaration, &vertex_declaration)))
//     {
//         WARN("Failed to create vertex declaration, hr %#lx.\n", hr);
//         return hr;
//     }
//     vertex_declaration_size = D3DXGetDeclVertexSize(declaration, declaration[0].Stream);
//
//     if (FAILED(hr = IDirect3DDevice9_CreateVertexBuffer(device, numvertices * vertex_declaration_size,
//             vertex_usage, fvf, vertex_pool, &vertex_buffer, NULL)))
//     {
//         WARN("Failed to create vertex buffer, hr %#lx.\n", hr);
//         IDirect3DVertexDeclaration9_Release(vertex_declaration);
//         return hr;
//     }
//
//     if (FAILED(hr = IDirect3DDevice9_CreateIndexBuffer(device,
//             numfaces * 3 * ((index_format == D3DFMT_INDEX16) ? 2 : 4), index_usage, index_format,
//             index_pool, &index_buffer, NULL)))
//     {
//         WARN("Failed to create index buffer, hr %#lx.\n", hr);
//         IDirect3DVertexBuffer9_Release(vertex_buffer);
//         IDirect3DVertexDeclaration9_Release(vertex_declaration);
//         return hr;
//     }
//
//     attrib_buffer = calloc(numfaces, sizeof(*attrib_buffer));
//     object = calloc(1, sizeof(*object));
//     if (object == NULL || attrib_buffer == NULL)
//     {
//         free(object);
//         free(attrib_buffer);
//         IDirect3DIndexBuffer9_Release(index_buffer);
//         IDirect3DVertexBuffer9_Release(vertex_buffer);
//         IDirect3DVertexDeclaration9_Release(vertex_declaration);
//         *mesh = NULL;
//         return E_OUTOFMEMORY;
//     }
//     object->ID3DXMesh_iface.lpVtbl = &D3DXMesh_Vtbl;
//     object->ref = 1;
//
//     object->numfaces = numfaces;
//     object->numvertices = numvertices;
//     object->options = options;
//     object->fvf = fvf;
//     object->device = device;
//     IDirect3DDevice9_AddRef(device);
//
//     copy_declaration(object->cached_declaration, declaration, num_elem);
//     object->vertex_declaration = vertex_declaration;
//     object->vertex_declaration_size = vertex_declaration_size;
//     object->num_elem = num_elem;
//     object->vertex_buffer = vertex_buffer;
//     object->index_buffer = index_buffer;
//     object->attrib_buffer = attrib_buffer;
//
//     *mesh = &object->ID3DXMesh_iface;
//
//     return D3D_OK;
// }
//
// /*************************************************************************
//  * D3DXCreateMeshFVF
//  */
// HRESULT WINAPI D3DXCreateMeshFVF(DWORD face_count, DWORD vertex_count, DWORD options,
//         DWORD fvf, struct IDirect3DDevice9 *device, struct ID3DXMesh **mesh)
// {
//     HRESULT hr;
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE];
//
//     TRACE("face_count %lu, vertex_count %lu, options %#lx, fvf %#lx, device %p, mesh %p.\n",
//             face_count, vertex_count, options, fvf, device, mesh);
//
//     hr = D3DXDeclaratorFromFVF(fvf, declaration);
//     if (FAILED(hr)) return hr;
//
//     return D3DXCreateMesh(face_count, vertex_count, options, declaration, device, mesh);
// }
//
//
// struct mesh_data {
//     unsigned int num_vertices;
//     unsigned int num_poly_faces;
//     unsigned int num_tri_faces;
//     D3DXVECTOR3 *vertices;
//     unsigned int *num_tri_per_face;
//     DWORD *indices;
//
//     DWORD fvf;
//
//     /* optional mesh data */
//
//     unsigned int num_normals;
//     D3DXVECTOR3 *normals;
//     DWORD *normal_indices;
//
//     D3DXVECTOR2 *tex_coords;
//
//     DWORD *vertex_colors;
//
//     unsigned int num_materials;
//     D3DXMATERIAL *materials;
//     DWORD *material_indices;
//
//     struct ID3DXSkinInfo *skin_info;
//     unsigned int bone_count;
//     unsigned int skin_weights_info_count;
// };
//
// static HRESULT parse_texture_filename(ID3DXFileData *filedata, char **filename_out)
// {
//     HRESULT hr;
//     SIZE_T data_size;
//     BYTE *data;
//     char *filename_in;
//
//     /* template TextureFilename {
//      *     STRING filename;
//      * }
//      */
//
//     free(*filename_out);
//     *filename_out = NULL;
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void**)&data);
//     if (FAILED(hr)) return hr;
//
//     /* FIXME: String must be retrieved directly instead of through a pointer once ID3DXFILE is fixed */
//     if (data_size < sizeof(filename_in))
//     {
//         WARN("Truncated data (%Iu bytes).\n", data_size);
//         filedata->lpVtbl->Unlock(filedata);
//         return E_FAIL;
//     }
//     filename_in = *(char **)data;
//
//     if (!(*filename_out = strdup(filename_in))) {
//         filedata->lpVtbl->Unlock(filedata);
//         return E_OUTOFMEMORY;
//     }
//
//     filedata->lpVtbl->Unlock(filedata);
//
//     return D3D_OK;
// }
//
// static HRESULT parse_material(ID3DXFileData *filedata, D3DXMATERIAL *material)
// {
//     HRESULT hr;
//     SIZE_T data_size;
//     const BYTE *data;
//     GUID type;
//     ID3DXFileData *child;
//     SIZE_T i, nb_children;
//
//     material->pTextureFilename = NULL;
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void**)&data);
//     if (FAILED(hr)) return hr;
//
//     /*
//      * template ColorRGBA {
//      *     FLOAT red;
//      *     FLOAT green;
//      *     FLOAT blue;
//      *     FLOAT alpha;
//      * }
//      * template ColorRGB {
//      *     FLOAT red;
//      *     FLOAT green;
//      *     FLOAT blue;
//      * }
//      * template Material {
//      *     ColorRGBA faceColor;
//      *     FLOAT power;
//      *     ColorRGB specularColor;
//      *     ColorRGB emissiveColor;
//      *     [ ... ]
//      * }
//      */
//     if (data_size != sizeof(float) * 11)
//     {
//         WARN("Incorrect data size (%Id bytes).\n", data_size);
//         filedata->lpVtbl->Unlock(filedata);
//         return E_FAIL;
//     }
//
//     memcpy(&material->MatD3D.Diffuse, data, sizeof(D3DCOLORVALUE));
//     data += sizeof(D3DCOLORVALUE);
//     material->MatD3D.Power = *(FLOAT*)data;
//     data += sizeof(FLOAT);
//     memcpy(&material->MatD3D.Specular, data, sizeof(FLOAT) * 3);
//     material->MatD3D.Specular.a = 1.0f;
//     data += 3 * sizeof(FLOAT);
//     memcpy(&material->MatD3D.Emissive, data, sizeof(FLOAT) * 3);
//     material->MatD3D.Emissive.a = 1.0f;
//     material->MatD3D.Ambient.r = 0.0f;
//     material->MatD3D.Ambient.g = 0.0f;
//     material->MatD3D.Ambient.b = 0.0f;
//     material->MatD3D.Ambient.a = 1.0f;
//
//     filedata->lpVtbl->Unlock(filedata);
//
//     hr = filedata->lpVtbl->GetChildren(filedata, &nb_children);
//     if (FAILED(hr))
//         return hr;
//
//     for (i = 0; i < nb_children; i++)
//     {
//         hr = filedata->lpVtbl->GetChild(filedata, i, &child);
//         if (FAILED(hr))
//             return hr;
//         hr = child->lpVtbl->GetType(child, &type);
//         if (FAILED(hr))
//             goto err;
//
//         if (IsEqualGUID(&type, &TID_D3DRMTextureFilename)) {
//             hr = parse_texture_filename(child, &material->pTextureFilename);
//             if (FAILED(hr))
//                 goto err;
//         }
//         IUnknown_Release(child);
//     }
//     return D3D_OK;
//
// err:
//     IUnknown_Release(child);
//     return hr;
// }
//
// static void destroy_materials(struct mesh_data *mesh)
// {
//     unsigned int i;
//
//     for (i = 0; i < mesh->num_materials; ++i)
//         free(mesh->materials[i].pTextureFilename);
//     free(mesh->materials);
//     free(mesh->material_indices);
//     mesh->num_materials = 0;
//     mesh->materials = NULL;
//     mesh->material_indices = NULL;
// }
//
// static HRESULT parse_material_list(ID3DXFileData *filedata, struct mesh_data *mesh, DWORD flags)
// {
//     ID3DXFileData *child = NULL;
//     unsigned int material_count;
//     const uint32_t *in_ptr;
//     SIZE_T nb_children;
//     SIZE_T data_size;
//     const void *data;
//     unsigned int i;
//     HRESULT hr;
//     GUID type;
//
//     if (!(flags & PROVIDE_MATERIALS))
//         return S_OK;
//
//     destroy_materials(mesh);
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, &data);
//     if (FAILED(hr)) return hr;
//
//     /* template MeshMaterialList {
//      *     DWORD nMaterials;
//      *     DWORD nFaceIndexes;
//      *     array DWORD faceIndexes[nFaceIndexes];
//      *     [ Material ]
//      * }
//      */
//
//     in_ptr = data;
//     hr = E_FAIL;
//
//     if (data_size < sizeof(uint32_t))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     material_count = *in_ptr++;
//     if (!material_count) {
//         hr = D3D_OK;
//         goto end;
//     }
//
//     if (data_size < 2 * sizeof(uint32_t))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     if (*in_ptr++ != mesh->num_poly_faces)
//     {
//         WARN("Number of material face indices (%u) doesn't match number of faces (%u).\n",
//              *(in_ptr - 1), mesh->num_poly_faces);
//         goto end;
//     }
//     if (data_size < 2 * sizeof(uint32_t) + mesh->num_poly_faces * sizeof(uint32_t))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     for (i = 0; i < mesh->num_poly_faces; ++i)
//     {
//         if (*in_ptr++ >= material_count)
//         {
//             WARN("Face %u: reference to undefined material %u (only %u materials).\n",
//                     i, *(in_ptr - 1), material_count);
//             goto end;
//         }
//     }
//
//     mesh->materials = malloc(material_count * sizeof(*mesh->materials));
//     mesh->material_indices = malloc(mesh->num_poly_faces * sizeof(*mesh->material_indices));
//     if (!mesh->materials || !mesh->material_indices) {
//         hr = E_OUTOFMEMORY;
//         goto end;
//     }
//     memcpy(mesh->material_indices, (const uint32_t *)data + 2, mesh->num_poly_faces * sizeof(uint32_t));
//
//     hr = filedata->lpVtbl->GetChildren(filedata, &nb_children);
//     if (FAILED(hr))
//         goto end;
//
//     for (i = 0; i < nb_children; i++)
//     {
//         hr = filedata->lpVtbl->GetChild(filedata, i, &child);
//         if (FAILED(hr))
//             goto end;
//         hr = child->lpVtbl->GetType(child, &type);
//         if (FAILED(hr))
//             goto end;
//
//         if (IsEqualGUID(&type, &TID_D3DRMMaterial))
//         {
//             if (mesh->num_materials >= material_count)
//             {
//                 WARN("%u materials defined, only %u declared.\n", mesh->num_materials, material_count);
//                 hr = E_FAIL;
//                 goto end;
//             }
//             hr = parse_material(child, &mesh->materials[mesh->num_materials++]);
//             if (FAILED(hr))
//                 goto end;
//         }
//
//         IUnknown_Release(child);
//         child = NULL;
//     }
//     if (material_count != mesh->num_materials)
//     {
//         WARN("Only %u of %u materials defined.\n", material_count, mesh->num_materials);
//         hr = E_FAIL;
//     }
//
// end:
//     if (child)
//         IUnknown_Release(child);
//     filedata->lpVtbl->Unlock(filedata);
//     return hr;
// }
//
// static HRESULT parse_texture_coords(ID3DXFileData *filedata, struct mesh_data *mesh, DWORD flags)
// {
//     const uint32_t *data;
//     SIZE_T data_size;
//     HRESULT hr;
//
//     free(mesh->tex_coords);
//     mesh->tex_coords = NULL;
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data);
//     if (FAILED(hr)) return hr;
//
//     /* template Coords2d {
//      *     FLOAT u;
//      *     FLOAT v;
//      * }
//      * template MeshTextureCoords {
//      *     DWORD nTextureCoords;
//      *     array Coords2d textureCoords[nTextureCoords];
//      * }
//      */
//
//     hr = E_FAIL;
//
//     if (data_size < sizeof(uint32_t))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     if (*data != mesh->num_vertices)
//     {
//         WARN("Number of texture coordinates (%u) doesn't match number of vertices (%u).\n",
//                 *data, mesh->num_vertices);
//         goto end;
//     }
//     ++data;
//     if (data_size < sizeof(uint32_t) + mesh->num_vertices * sizeof(*mesh->tex_coords))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//
//     mesh->tex_coords = malloc(mesh->num_vertices * sizeof(*mesh->tex_coords));
//     if (!mesh->tex_coords) {
//         hr = E_OUTOFMEMORY;
//         goto end;
//     }
//     memcpy(mesh->tex_coords, data, mesh->num_vertices * sizeof(*mesh->tex_coords));
//
//     mesh->fvf |= D3DFVF_TEX1;
//
//     hr = D3D_OK;
//
// end:
//     filedata->lpVtbl->Unlock(filedata);
//     return hr;
// }
//
// static HRESULT parse_vertex_colors(ID3DXFileData *filedata, struct mesh_data *mesh, DWORD flags)
// {
//     unsigned int color_count, i;
//     const uint32_t *data;
//     SIZE_T data_size;
//     HRESULT hr;
//
//     free(mesh->vertex_colors);
//     mesh->vertex_colors = NULL;
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data);
//     if (FAILED(hr)) return hr;
//
//     /* template IndexedColor {
//      *     DWORD index;
//      *     ColorRGBA indexColor;
//      * }
//      * template MeshVertexColors {
//      *     DWORD nVertexColors;
//      *     array IndexedColor vertexColors[nVertexColors];
//      * }
//      */
//
//     hr = E_FAIL;
//
//     if (data_size < sizeof(uint32_t))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     color_count = *data;
//     ++data;
//     if (data_size < sizeof(uint32_t) + color_count * (sizeof(uint32_t) + sizeof(D3DCOLORVALUE)))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//
//     mesh->vertex_colors = malloc(mesh->num_vertices * sizeof(*mesh->vertex_colors));
//     if (!mesh->vertex_colors) {
//         hr = E_OUTOFMEMORY;
//         goto end;
//     }
//
//     for (i = 0; i < mesh->num_vertices; i++)
//         mesh->vertex_colors[i] = D3DCOLOR_ARGB(0, 0xff, 0xff, 0xff);
//     for (i = 0; i < color_count; ++i)
//     {
//         D3DCOLORVALUE color;
//         unsigned int index = *data;
//
//         ++data;
//         if (index >= mesh->num_vertices)
//         {
//             WARN("Vertex color %u references undefined vertex %u (only %u vertices).\n",
//                     i, index, mesh->num_vertices);
//             goto end;
//         }
//         memcpy(&color, data, sizeof(color));
//         data += sizeof(color) / sizeof(*data);
//         color.r = min(1.0f, max(0.0f, color.r));
//         color.g = min(1.0f, max(0.0f, color.g));
//         color.b = min(1.0f, max(0.0f, color.b));
//         color.a = min(1.0f, max(0.0f, color.a));
//         mesh->vertex_colors[index] = D3DCOLOR_ARGB((BYTE)(color.a * 255.0f + 0.5f),
//                                                    (BYTE)(color.r * 255.0f + 0.5f),
//                                                    (BYTE)(color.g * 255.0f + 0.5f),
//                                                    (BYTE)(color.b * 255.0f + 0.5f));
//     }
//
//     mesh->fvf |= D3DFVF_DIFFUSE;
//
//     hr = D3D_OK;
//
// end:
//     filedata->lpVtbl->Unlock(filedata);
//     return hr;
// }
//
// static HRESULT parse_normals(ID3DXFileData *filedata, struct mesh_data *mesh, DWORD flags)
// {
//     unsigned int num_face_indices = mesh->num_poly_faces * 2 + mesh->num_tri_faces;
//     DWORD *index_out_ptr;
//     SIZE_T data_size;
//     const BYTE *data;
//     unsigned int i;
//     HRESULT hr;
//
//     free(mesh->normals);
//     mesh->num_normals = 0;
//     mesh->normals = NULL;
//     mesh->normal_indices = NULL;
//     mesh->fvf |= D3DFVF_NORMAL;
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data);
//     if (FAILED(hr)) return hr;
//
//     /* template Vector {
//      *     FLOAT x;
//      *     FLOAT y;
//      *     FLOAT z;
//      * }
//      * template MeshFace {
//      *     DWORD nFaceVertexIndices;
//      *     array DWORD faceVertexIndices[nFaceVertexIndices];
//      * }
//      * template MeshNormals {
//      *     DWORD nNormals;
//      *     array Vector normals[nNormals];
//      *     DWORD nFaceNormals;
//      *     array MeshFace faceNormals[nFaceNormals];
//      * }
//      */
//
//     hr = E_FAIL;
//
//     if (data_size < sizeof(uint32_t) * 2)
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     mesh->num_normals = *(uint32_t *)data;
//     data += sizeof(uint32_t);
//     if (data_size < sizeof(uint32_t) * 2 + mesh->num_normals * sizeof(D3DXVECTOR3) +
//             mesh->num_poly_faces * sizeof(uint32_t) + num_face_indices * sizeof(uint32_t))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//
//     mesh->normals = malloc(mesh->num_normals * sizeof(D3DXVECTOR3));
//     mesh->normal_indices = malloc(num_face_indices * sizeof(*mesh->normal_indices));
//     if (!mesh->normals || !mesh->normal_indices) {
//         hr = E_OUTOFMEMORY;
//         goto end;
//     }
//
//     memcpy(mesh->normals, data, mesh->num_normals * sizeof(D3DXVECTOR3));
//     data += mesh->num_normals * sizeof(D3DXVECTOR3);
//     for (i = 0; i < mesh->num_normals; i++)
//         D3DXVec3Normalize(&mesh->normals[i], &mesh->normals[i]);
//
//     if (*(uint32_t *)data != mesh->num_poly_faces)
//     {
//         WARN("Number of face normals (%u) doesn't match number of faces (%u).\n",
//              *(uint32_t *)data, mesh->num_poly_faces);
//         goto end;
//     }
//     data += sizeof(uint32_t);
//     index_out_ptr = mesh->normal_indices;
//     for (i = 0; i < mesh->num_poly_faces; i++)
//     {
//         unsigned int count = *(uint32_t *)data;
//         unsigned int j;
//
//         if (count != mesh->num_tri_per_face[i] + 2)
//         {
//             WARN("Face %u: number of normals (%u) doesn't match number of vertices (%u).\n",
//                  i, count, mesh->num_tri_per_face[i] + 2);
//             goto end;
//         }
//         data += sizeof(uint32_t);
//
//         for (j = 0; j < count; j++)
//         {
//             uint32_t normal_index = *(uint32_t *)data;
//
//             if (normal_index >= mesh->num_normals)
//             {
//                 WARN("Face %u, normal index %u: reference to undefined normal %u (only %u normals).\n",
//                         i, j, normal_index, mesh->num_normals);
//                 goto end;
//             }
//             *index_out_ptr++ = normal_index;
//             data += sizeof(uint32_t);
//         }
//     }
//
//     hr =  D3D_OK;
//
// end:
//     filedata->lpVtbl->Unlock(filedata);
//     return hr;
// }
//
// static HRESULT parse_skin_mesh_header(ID3DXFileData *filedata, struct mesh_data *mesh_data, DWORD flags)
// {
//     const BYTE *data;
//     SIZE_T data_size;
//     HRESULT hr;
//
//     TRACE("filedata %p, mesh_data %p.\n", filedata, mesh_data);
//
//     if (!(flags & PROVIDE_SKININFO))
//         return S_OK;
//
//     if (mesh_data->skin_info)
//     {
//         WARN("Skin mesh header already encountered\n");
//         return E_FAIL;
//     }
//
//     if (FAILED(hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data)))
//         return hr;
//
//     if (data_size < sizeof(WORD) * 3)
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         filedata->lpVtbl->Unlock(filedata);
//         return E_FAIL;
//     }
//     /* Skip nMaxSkinWeightsPerVertex and nMaxSkinWeightsPerFace */
//     data += 2 * sizeof(WORD);
//     mesh_data->bone_count = *(WORD *)data;
//     hr = D3DXCreateSkinInfoFVF(mesh_data->num_vertices, mesh_data->fvf, mesh_data->bone_count,
//             &mesh_data->skin_info);
//
//     return hr;
// }
//
// static HRESULT parse_skin_weights_info(ID3DXFileData *filedata, struct mesh_data *mesh_data, DWORD flags)
// {
//     unsigned int index = mesh_data->skin_weights_info_count;
//     uint32_t influence_count;
//     const char *name;
//     const BYTE *data;
//     SIZE_T data_size;
//     HRESULT hr;
//
//     TRACE("filedata %p, mesh_data %p, index %u.\n", filedata, mesh_data, index);
//
//     if (!(flags & PROVIDE_SKININFO))
//         return S_OK;
//
//     if (!mesh_data->skin_info)
//     {
//         WARN("Skin weights found but skin mesh header not encountered yet.\n");
//         return E_FAIL;
//     }
//
//     if (FAILED(hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data)))
//         return hr;
//
//     if (data_size < sizeof(name) + sizeof(influence_count))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         filedata->lpVtbl->Unlock(filedata);
//         return E_FAIL;
//     }
//
//     /* FIXME: String will have to be retrieved directly instead of through a
//      * pointer once our ID3DXFileData implementation is fixed. */
//     name = *(const char **)data;
//     data += sizeof(char *);
//
//     influence_count = *(uint32_t *)data;
//     data += sizeof(uint32_t);
//
//     if (data_size < (sizeof(char *) + sizeof(uint32_t) + influence_count * (sizeof(uint32_t) + sizeof(float))
//             + 16 * sizeof(float)))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         filedata->lpVtbl->Unlock(filedata);
//         return E_FAIL;
//     }
//
//     hr = mesh_data->skin_info->lpVtbl->SetBoneName(mesh_data->skin_info, index, name);
//     if (SUCCEEDED(hr))
//         hr = mesh_data->skin_info->lpVtbl->SetBoneInfluence(mesh_data->skin_info, index, influence_count,
//                 (const DWORD *)data, (const float *)(data + influence_count * sizeof(uint32_t)));
//     if (SUCCEEDED(hr))
//         hr = mesh_data->skin_info->lpVtbl->SetBoneOffsetMatrix(mesh_data->skin_info, index,
//                 (const D3DMATRIX *)(data + influence_count * (sizeof(uint32_t) + sizeof(float))));
//
//     if (SUCCEEDED(hr))
//         ++mesh_data->skin_weights_info_count;
//     return hr;
// }
//
// typedef HRESULT (*mesh_parse_func)(ID3DXFileData *, struct mesh_data *, DWORD);
//
// static mesh_parse_func mesh_get_parse_func(const GUID *type)
// {
//     static const struct
//     {
//         const GUID *type;
//         mesh_parse_func func;
//     }
//     funcs[] =
//     {
//         {&TID_D3DRMMeshNormals, parse_normals},
//         {&TID_D3DRMMeshVertexColors, parse_vertex_colors},
//         {&TID_D3DRMMeshTextureCoords, parse_texture_coords},
//         {&TID_D3DRMMeshMaterialList, parse_material_list},
//         {&DXFILEOBJ_XSkinMeshHeader, parse_skin_mesh_header},
//         {&DXFILEOBJ_SkinWeights, parse_skin_weights_info},
//     };
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE(funcs); ++i)
//         if (IsEqualGUID(type, funcs[i].type))
//             return funcs[i].func;
//
//     return NULL;
// }
//
// static HRESULT parse_mesh(ID3DXFileData *filedata, struct mesh_data *mesh_data, DWORD provide_flags)
// {
//     ID3DXFileData *child = NULL;
//     mesh_parse_func parse_func;
//     const BYTE *data, *in_ptr;
//     DWORD *index_out_ptr;
//     SIZE_T child_count;
//     SIZE_T data_size;
//     unsigned int i;
//     HRESULT hr;
//     GUID type;
//
//     /*
//      * template Mesh {
//      *     DWORD nVertices;
//      *     array Vector vertices[nVertices];
//      *     DWORD nFaces;
//      *     array MeshFace faces[nFaces];
//      *     [ ... ]
//      * }
//      */
//
//     mesh_data->skin_weights_info_count = 0;
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data);
//     if (FAILED(hr)) return hr;
//
//     in_ptr = data;
//     hr = E_FAIL;
//
//     if (data_size < sizeof(uint32_t) * 2)
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     mesh_data->num_vertices = *(uint32_t *)in_ptr;
//     if (data_size < sizeof(uint32_t) * 2 + mesh_data->num_vertices * sizeof(D3DXVECTOR3))
//     {
//         WARN("Truncated data (%Id bytes).\n", data_size);
//         goto end;
//     }
//     in_ptr += sizeof(uint32_t) + mesh_data->num_vertices * sizeof(D3DXVECTOR3);
//
//     mesh_data->num_poly_faces = *(uint32_t *)in_ptr;
//     in_ptr += sizeof(uint32_t);
//
//     mesh_data->num_tri_faces = 0;
//     for (i = 0; i < mesh_data->num_poly_faces; i++)
//     {
//         unsigned int poly_vertices_count;
//         unsigned int j;
//
//         if (data_size - (in_ptr - data) < sizeof(uint32_t))
//         {
//             WARN("Truncated data (%Id bytes).\n", data_size);
//             goto end;
//         }
//         poly_vertices_count = *(uint32_t *)in_ptr;
//         in_ptr += sizeof(uint32_t);
//         if (data_size - (in_ptr - data) < poly_vertices_count * sizeof(uint32_t))
//         {
//             WARN("Truncated data (%Id bytes).\n", data_size);
//             goto end;
//         }
//         if (poly_vertices_count < 3)
//         {
//             WARN("Face %u has only %u vertices.\n", i, poly_vertices_count);
//             goto end;
//         }
//         for (j = 0; j < poly_vertices_count; j++)
//         {
//             if (*(uint32_t *)in_ptr >= mesh_data->num_vertices)
//             {
//                 WARN("Face %u, index %u: undefined vertex %u (only %u vertices).\n",
//                      i, j, *(uint32_t *)in_ptr, mesh_data->num_vertices);
//                 goto end;
//             }
//             in_ptr += sizeof(uint32_t);
//         }
//         mesh_data->num_tri_faces += poly_vertices_count - 2;
//     }
//
//     mesh_data->fvf = D3DFVF_XYZ;
//
//     mesh_data->vertices = malloc(mesh_data->num_vertices * sizeof(*mesh_data->vertices));
//     mesh_data->num_tri_per_face = malloc(mesh_data->num_poly_faces * sizeof(*mesh_data->num_tri_per_face));
//     mesh_data->indices = malloc((mesh_data->num_tri_faces + mesh_data->num_poly_faces * 2) * sizeof(*mesh_data->indices));
//     if (!mesh_data->vertices || !mesh_data->num_tri_per_face || !mesh_data->indices) {
//         hr = E_OUTOFMEMORY;
//         goto end;
//     }
//
//     in_ptr = data + sizeof(uint32_t);
//     memcpy(mesh_data->vertices, in_ptr, mesh_data->num_vertices * sizeof(D3DXVECTOR3));
//     in_ptr += mesh_data->num_vertices * sizeof(D3DXVECTOR3) + sizeof(uint32_t);
//
//     index_out_ptr = mesh_data->indices;
//     for (i = 0; i < mesh_data->num_poly_faces; i++)
//     {
//         unsigned int count;
//
//         count = *(uint32_t *)in_ptr;
//         in_ptr += sizeof(uint32_t);
//         mesh_data->num_tri_per_face[i] = count - 2;
//
//         while (count--)
//         {
//             *index_out_ptr++ = *(uint32_t *)in_ptr;
//             in_ptr += sizeof(uint32_t);
//         }
//     }
//
//     hr = filedata->lpVtbl->GetChildren(filedata, &child_count);
//     if (FAILED(hr))
//         goto end;
//
//     for (i = 0; i < child_count; i++)
//     {
//         hr = filedata->lpVtbl->GetChild(filedata, i, &child);
//         if (FAILED(hr))
//             goto end;
//         hr = child->lpVtbl->GetType(child, &type);
//         if (FAILED(hr))
//             goto end;
//
//         if ((parse_func = mesh_get_parse_func(&type)))
//             hr = parse_func(child, mesh_data, provide_flags);
//         if (FAILED(hr))
//             goto end;
//
//         IUnknown_Release(child);
//         child = NULL;
//     }
//
//     if (mesh_data->skin_info && (mesh_data->skin_weights_info_count != mesh_data->bone_count))
//     {
//         WARN("Mismatch between skin weights info count %u and bones count %u from skin mesh header.\n",
//                 mesh_data->skin_weights_info_count, mesh_data->bone_count);
//         hr = E_FAIL;
//         goto end;
//     }
//
//     if ((provide_flags & PROVIDE_SKININFO) && !mesh_data->skin_info)
//     {
//         if (FAILED(hr = D3DXCreateSkinInfoFVF(mesh_data->num_vertices, mesh_data->fvf,
//                 mesh_data->bone_count, &mesh_data->skin_info)))
//             goto end;
//     }
//
//     hr = D3D_OK;
//
// end:
//     if (child)
//         IUnknown_Release(child);
//     filedata->lpVtbl->Unlock(filedata);
//     return hr;
// }
//
// static HRESULT generate_effects(ID3DXBuffer *materials, DWORD num_materials,
//                                 ID3DXBuffer **effects)
// {
//     HRESULT hr;
//     D3DXEFFECTINSTANCE *effect_ptr;
//     BYTE *out_ptr;
//     const D3DXMATERIAL *material_ptr = ID3DXBuffer_GetBufferPointer(materials);
//     static const struct {
//         const char *param_name;
//         DWORD name_size;
//         DWORD num_bytes;
//         DWORD value_offset;
//     } material_effects[] = {
// #define EFFECT_TABLE_ENTRY(str, field) \
//     {str, sizeof(str), sizeof(material_ptr->MatD3D.field), offsetof(D3DXMATERIAL, MatD3D.field)}
//         EFFECT_TABLE_ENTRY("Diffuse", Diffuse),
//         EFFECT_TABLE_ENTRY("Power", Power),
//         EFFECT_TABLE_ENTRY("Specular", Specular),
//         EFFECT_TABLE_ENTRY("Emissive", Emissive),
//         EFFECT_TABLE_ENTRY("Ambient", Ambient),
// #undef EFFECT_TABLE_ENTRY
//     };
//     static const char texture_paramname[] = "Texture0@Name";
//     DWORD buffer_size;
//     DWORD i;
//
//     /* effects buffer layout:
//      *
//      * D3DXEFFECTINSTANCE effects[num_materials];
//      * for (effect in effects)
//      * {
//      *     D3DXEFFECTDEFAULT defaults[effect.NumDefaults];
//      *     for (default in defaults)
//      *     {
//      *         *default.pParamName;
//      *         *default.pValue;
//      *     }
//      * }
//      */
//     buffer_size = sizeof(D3DXEFFECTINSTANCE);
//     buffer_size += sizeof(D3DXEFFECTDEFAULT) * ARRAY_SIZE(material_effects);
//     for (i = 0; i < ARRAY_SIZE(material_effects); i++) {
//         buffer_size += material_effects[i].name_size;
//         buffer_size += material_effects[i].num_bytes;
//     }
//     buffer_size *= num_materials;
//     for (i = 0; i < num_materials; i++) {
//         if (material_ptr[i].pTextureFilename) {
//             buffer_size += sizeof(D3DXEFFECTDEFAULT);
//             buffer_size += sizeof(texture_paramname);
//             buffer_size += strlen(material_ptr[i].pTextureFilename) + 1;
//         }
//     }
//
//     hr = D3DXCreateBuffer(buffer_size, effects);
//     if (FAILED(hr)) return hr;
//     effect_ptr = ID3DXBuffer_GetBufferPointer(*effects);
//     out_ptr = (BYTE*)(effect_ptr + num_materials);
//
//     for (i = 0; i < num_materials; i++)
//     {
//         DWORD j;
//         D3DXEFFECTDEFAULT *defaults = (D3DXEFFECTDEFAULT*)out_ptr;
//
//         effect_ptr->pDefaults = defaults;
//         effect_ptr->NumDefaults = material_ptr->pTextureFilename ? 6 : 5;
//         out_ptr = (BYTE*)(effect_ptr->pDefaults + effect_ptr->NumDefaults);
//
//         for (j = 0; j < ARRAY_SIZE(material_effects); j++)
//         {
//             defaults->pParamName = (char *)out_ptr;
//             strcpy(defaults->pParamName, material_effects[j].param_name);
//             defaults->pValue = defaults->pParamName + material_effects[j].name_size;
//             defaults->Type = D3DXEDT_FLOATS;
//             defaults->NumBytes = material_effects[j].num_bytes;
//             memcpy(defaults->pValue, (BYTE*)material_ptr + material_effects[j].value_offset, defaults->NumBytes);
//             out_ptr = (BYTE*)defaults->pValue + defaults->NumBytes;
//             defaults++;
//         }
//
//         if (material_ptr->pTextureFilename)
//         {
//             defaults->pParamName = (char *)out_ptr;
//             strcpy(defaults->pParamName, texture_paramname);
//             defaults->pValue = defaults->pParamName + sizeof(texture_paramname);
//             defaults->Type = D3DXEDT_STRING;
//             defaults->NumBytes = strlen(material_ptr->pTextureFilename) + 1;
//             strcpy(defaults->pValue, material_ptr->pTextureFilename);
//             out_ptr = (BYTE*)defaults->pValue + defaults->NumBytes;
//         }
//         material_ptr++;
//         effect_ptr++;
//     }
//     assert(out_ptr - (BYTE*)ID3DXBuffer_GetBufferPointer(*effects) == buffer_size);
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXLoadSkinMeshFromXof(struct ID3DXFileData *filedata, DWORD options,
//         struct IDirect3DDevice9 *device, struct ID3DXBuffer **adjacency_out, struct ID3DXBuffer **materials_out,
//         struct ID3DXBuffer **effects_out, DWORD *num_materials_out, struct ID3DXSkinInfo **skin_info_out,
//         struct ID3DXMesh **mesh_out)
// {
//     HRESULT hr;
//     DWORD *index_in_ptr;
//     struct mesh_data mesh_data;
//     DWORD total_vertices;
//     ID3DXMesh *d3dxmesh = NULL;
//     ID3DXBuffer *adjacency = NULL;
//     ID3DXBuffer *materials = NULL;
//     ID3DXBuffer *effects = NULL;
//     struct vertex_duplication {
//         DWORD normal_index;
//         struct list entry;
//     } *duplications = NULL;
//     DWORD i;
//     void *vertices = NULL;
//     void *indices = NULL;
//     BYTE *out_ptr;
//     DWORD provide_flags = 0;
//
//     TRACE("filedata %p, options %#lx, device %p, adjacency_out %p, materials_out %p, "
//             "effects_out %p, num_materials_out %p, skin_info_out %p, mesh_out %p.\n",
//             filedata, options, device, adjacency_out, materials_out,
//             effects_out, num_materials_out, skin_info_out, mesh_out);
//
//     ZeroMemory(&mesh_data, sizeof(mesh_data));
//
//     if (num_materials_out || materials_out || effects_out)
//         provide_flags |= PROVIDE_MATERIALS;
//     if (skin_info_out)
//         provide_flags |= PROVIDE_SKININFO;
//
//     hr = parse_mesh(filedata, &mesh_data, provide_flags);
//     if (FAILED(hr)) goto cleanup;
//
//     if (!mesh_data.num_vertices)
//     {
//         if (adjacency_out)
//             *adjacency_out = NULL;
//         if (materials_out)
//             *materials_out = NULL;
//         if (effects_out)
//             *effects_out = NULL;
//         *mesh_out = NULL;
//         hr = D3D_OK;
//         goto cleanup;
//     }
//
//     total_vertices = mesh_data.num_vertices;
//     if (mesh_data.fvf & D3DFVF_NORMAL) {
//         /* duplicate vertices with multiple normals */
//         DWORD num_face_indices = mesh_data.num_poly_faces * 2 + mesh_data.num_tri_faces;
//         duplications = malloc((mesh_data.num_vertices + num_face_indices) * sizeof(*duplications));
//         if (!duplications) {
//             hr = E_OUTOFMEMORY;
//             goto cleanup;
//         }
//         for (i = 0; i < total_vertices; i++)
//         {
//             duplications[i].normal_index = -1;
//             list_init(&duplications[i].entry);
//         }
//         for (i = 0; i < num_face_indices; i++) {
//             DWORD vertex_index = mesh_data.indices[i];
//             DWORD normal_index = mesh_data.normal_indices[i];
//             struct vertex_duplication *dup_ptr = &duplications[vertex_index];
//
//             if (dup_ptr->normal_index == -1) {
//                 dup_ptr->normal_index = normal_index;
//             } else {
//                 D3DXVECTOR3 *new_normal = &mesh_data.normals[normal_index];
//                 struct list *dup_list = &dup_ptr->entry;
//                 while (TRUE) {
//                     D3DXVECTOR3 *cur_normal = &mesh_data.normals[dup_ptr->normal_index];
//                     if (new_normal->x == cur_normal->x &&
//                         new_normal->y == cur_normal->y &&
//                         new_normal->z == cur_normal->z)
//                     {
//                         mesh_data.indices[i] = dup_ptr - duplications;
//                         break;
//                     } else if (!list_next(dup_list, &dup_ptr->entry)) {
//                         dup_ptr = &duplications[total_vertices++];
//                         dup_ptr->normal_index = normal_index;
//                         list_add_tail(dup_list, &dup_ptr->entry);
//                         mesh_data.indices[i] = dup_ptr - duplications;
//                         break;
//                     } else {
//                         dup_ptr = LIST_ENTRY(list_next(dup_list, &dup_ptr->entry),
//                                              struct vertex_duplication, entry);
//                     }
//                 }
//             }
//         }
//     }
//
//     hr = D3DXCreateMeshFVF(mesh_data.num_tri_faces, total_vertices, options, mesh_data.fvf, device, &d3dxmesh);
//     if (FAILED(hr)) goto cleanup;
//
//     hr = d3dxmesh->lpVtbl->LockVertexBuffer(d3dxmesh, 0, &vertices);
//     if (FAILED(hr)) goto cleanup;
//
//     out_ptr = vertices;
//     for (i = 0; i < mesh_data.num_vertices; i++) {
//         *(D3DXVECTOR3*)out_ptr = mesh_data.vertices[i];
//         out_ptr += sizeof(D3DXVECTOR3);
//         if (mesh_data.fvf & D3DFVF_NORMAL) {
//             if (duplications[i].normal_index == -1)
//                 ZeroMemory(out_ptr, sizeof(D3DXVECTOR3));
//             else
//                 *(D3DXVECTOR3*)out_ptr = mesh_data.normals[duplications[i].normal_index];
//             out_ptr += sizeof(D3DXVECTOR3);
//         }
//         if (mesh_data.fvf & D3DFVF_DIFFUSE) {
//             *(DWORD*)out_ptr = mesh_data.vertex_colors[i];
//             out_ptr += sizeof(DWORD);
//         }
//         if (mesh_data.fvf & D3DFVF_TEX1) {
//             *(D3DXVECTOR2*)out_ptr = mesh_data.tex_coords[i];
//             out_ptr += sizeof(D3DXVECTOR2);
//         }
//     }
//     if (mesh_data.fvf & D3DFVF_NORMAL) {
//         DWORD vertex_size = D3DXGetFVFVertexSize(mesh_data.fvf);
//         out_ptr = vertices;
//         for (i = 0; i < mesh_data.num_vertices; i++) {
//             struct vertex_duplication *dup_ptr;
//             LIST_FOR_EACH_ENTRY(dup_ptr, &duplications[i].entry, struct vertex_duplication, entry)
//             {
//                 int j = dup_ptr - duplications;
//                 BYTE *dest_vertex = (BYTE*)vertices + j * vertex_size;
//
//                 memcpy(dest_vertex, out_ptr, vertex_size);
//                 dest_vertex += sizeof(D3DXVECTOR3);
//                 *(D3DXVECTOR3*)dest_vertex = mesh_data.normals[dup_ptr->normal_index];
//             }
//             out_ptr += vertex_size;
//         }
//     }
//     d3dxmesh->lpVtbl->UnlockVertexBuffer(d3dxmesh);
//
//     hr = d3dxmesh->lpVtbl->LockIndexBuffer(d3dxmesh, 0, &indices);
//     if (FAILED(hr)) goto cleanup;
//
//     index_in_ptr = mesh_data.indices;
// #define FILL_INDEX_BUFFER(indices_var) \
//         for (i = 0; i < mesh_data.num_poly_faces; i++) \
//         { \
//             DWORD count = mesh_data.num_tri_per_face[i]; \
//             WORD first_index = *index_in_ptr++; \
//             while (count--) { \
//                 *indices_var++ = first_index; \
//                 *indices_var++ = *index_in_ptr; \
//                 index_in_ptr++; \
//                 *indices_var++ = *index_in_ptr; \
//             } \
//             index_in_ptr++; \
//         }
//     if (options & D3DXMESH_32BIT) {
//         DWORD *dword_indices = indices;
//         FILL_INDEX_BUFFER(dword_indices)
//     } else {
//         WORD *word_indices = indices;
//         FILL_INDEX_BUFFER(word_indices)
//     }
// #undef FILL_INDEX_BUFFER
//     d3dxmesh->lpVtbl->UnlockIndexBuffer(d3dxmesh);
//
//     if (mesh_data.material_indices) {
//         DWORD *attrib_buffer = NULL;
//         hr = d3dxmesh->lpVtbl->LockAttributeBuffer(d3dxmesh, 0, &attrib_buffer);
//         if (FAILED(hr)) goto cleanup;
//         for (i = 0; i < mesh_data.num_poly_faces; i++)
//         {
//             DWORD count = mesh_data.num_tri_per_face[i];
//             while (count--)
//                 *attrib_buffer++ = mesh_data.material_indices[i];
//         }
//         d3dxmesh->lpVtbl->UnlockAttributeBuffer(d3dxmesh);
//
//         hr = d3dxmesh->lpVtbl->OptimizeInplace(d3dxmesh,
//                 D3DXMESHOPT_ATTRSORT | D3DXMESHOPT_IGNOREVERTS | D3DXMESHOPT_DONOTSPLIT,
//                 NULL, NULL, NULL, NULL);
//         if (FAILED(hr)) goto cleanup;
//     }
//
//     if (mesh_data.num_materials && (materials_out || effects_out)) {
//         DWORD buffer_size = mesh_data.num_materials * sizeof(D3DXMATERIAL);
//         char *strings_out_ptr;
//         D3DXMATERIAL *materials_ptr;
//
//         for (i = 0; i < mesh_data.num_materials; i++) {
//             if (mesh_data.materials[i].pTextureFilename)
//                 buffer_size += strlen(mesh_data.materials[i].pTextureFilename) + 1;
//         }
//
//         hr = D3DXCreateBuffer(buffer_size, &materials);
//         if (FAILED(hr)) goto cleanup;
//
//         materials_ptr = ID3DXBuffer_GetBufferPointer(materials);
//         memcpy(materials_ptr, mesh_data.materials, mesh_data.num_materials * sizeof(D3DXMATERIAL));
//         strings_out_ptr = (char*)(materials_ptr + mesh_data.num_materials);
//         for (i = 0; i < mesh_data.num_materials; i++) {
//             if (materials_ptr[i].pTextureFilename) {
//                 strcpy(strings_out_ptr, mesh_data.materials[i].pTextureFilename);
//                 materials_ptr[i].pTextureFilename = strings_out_ptr;
//                 strings_out_ptr += strlen(mesh_data.materials[i].pTextureFilename) + 1;
//             }
//         }
//     }
//
//     if (mesh_data.num_materials && effects_out) {
//         hr = generate_effects(materials, mesh_data.num_materials, &effects);
//         if (FAILED(hr)) goto cleanup;
//
//         if (!materials_out) {
//             ID3DXBuffer_Release(materials);
//             materials = NULL;
//         }
//     }
//
//     if (adjacency_out) {
//         hr = D3DXCreateBuffer(mesh_data.num_tri_faces * 3 * sizeof(DWORD), &adjacency);
//         if (FAILED(hr)) goto cleanup;
//         hr = d3dxmesh->lpVtbl->GenerateAdjacency(d3dxmesh, 0.0f, ID3DXBuffer_GetBufferPointer(adjacency));
//         if (FAILED(hr)) goto cleanup;
//     }
//
//     *mesh_out = d3dxmesh;
//     if (adjacency_out) *adjacency_out = adjacency;
//     if (num_materials_out) *num_materials_out = mesh_data.num_materials;
//     if (materials_out) *materials_out = materials;
//     if (effects_out) *effects_out = effects;
//     if (skin_info_out) *skin_info_out = mesh_data.skin_info;
//
//     hr = D3D_OK;
// cleanup:
//     if (FAILED(hr)) {
//         if (d3dxmesh) IUnknown_Release(d3dxmesh);
//         if (adjacency) ID3DXBuffer_Release(adjacency);
//         if (materials) ID3DXBuffer_Release(materials);
//         if (effects) ID3DXBuffer_Release(effects);
//         if (mesh_data.skin_info) mesh_data.skin_info->lpVtbl->Release(mesh_data.skin_info);
//         if (skin_info_out) *skin_info_out = NULL;
//     }
//     free(mesh_data.vertices);
//     free(mesh_data.num_tri_per_face);
//     free(mesh_data.indices);
//     free(mesh_data.normals);
//     free(mesh_data.normal_indices);
//     destroy_materials(&mesh_data);
//     free(mesh_data.tex_coords);
//     free(mesh_data.vertex_colors);
//     free(duplications);
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadMeshHierarchyFromXA(const char *filename, DWORD options, struct IDirect3DDevice9 *device,
//         struct ID3DXAllocateHierarchy *alloc_hier, struct ID3DXLoadUserData *load_user_data,
//         D3DXFRAME **frame_hierarchy, struct ID3DXAnimationController **anim_controller)
// {
//     WCHAR *filenameW;
//     HRESULT hr;
//     int len;
//
//     TRACE("filename %s, options %#lx, device %p, alloc_hier %p, "
//             "load_user_data %p, frame_hierarchy %p, anim_controller %p.\n",
//             debugstr_a(filename), options, device, alloc_hier,
//             load_user_data, frame_hierarchy, anim_controller);
//
//     if (!filename)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filenameW = malloc(len * sizeof(WCHAR));
//     if (!filenameW) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filenameW, len);
//
//     hr = D3DXLoadMeshHierarchyFromXW(filenameW, options, device,
//             alloc_hier, load_user_data, frame_hierarchy, anim_controller);
//     free(filenameW);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadMeshHierarchyFromXW(const WCHAR *filename, DWORD options, struct IDirect3DDevice9 *device,
//         struct ID3DXAllocateHierarchy *alloc_hier, struct ID3DXLoadUserData *load_user_data,
//         D3DXFRAME **frame_hierarchy, struct ID3DXAnimationController **anim_controller)
// {
//     void *buffer;
//     HRESULT hr;
//     DWORD size;
//
//     TRACE("filename %s, options %#lx, device %p, alloc_hier %p, "
//             "load_user_data %p, frame_hierarchy %p, anim_controller %p.\n",
//             debugstr_w(filename), options, device, alloc_hier,
//             load_user_data, frame_hierarchy, anim_controller);
//
//     if (!filename)
//         return D3DERR_INVALIDCALL;
//
//     hr = map_view_of_file(filename, &buffer, &size);
//     if (FAILED(hr))
//         return D3DXERR_INVALIDDATA;
//
//     hr = D3DXLoadMeshHierarchyFromXInMemory(buffer, size, options, device,
//             alloc_hier, load_user_data, frame_hierarchy, anim_controller);
//
//     UnmapViewOfFile(buffer);
//
//     return hr;
// }
//
// static HRESULT filedata_get_name(ID3DXFileData *filedata, char **name)
// {
//     HRESULT hr;
//     SIZE_T name_len;
//
//     hr = filedata->lpVtbl->GetName(filedata, NULL, &name_len);
//     if (FAILED(hr)) return hr;
//
//     if (!name_len)
//         name_len++;
//     *name = malloc(name_len);
//     if (!*name) return E_OUTOFMEMORY;
//
//     hr = filedata->lpVtbl->GetName(filedata, *name, &name_len);
//     if (FAILED(hr))
//     {
//         free(*name);
//         *name = NULL;
//     }
//     else if (!name_len)
//     {
//         (*name)[0] = 0;
//     }
//
//     return hr;
// }
//
// static HRESULT load_mesh_container(struct ID3DXFileData *filedata, DWORD options, struct IDirect3DDevice9 *device,
//         struct ID3DXAllocateHierarchy *alloc_hier, D3DXMESHCONTAINER **mesh_container,
//         struct ID3DXLoadUserData *load_user_data)
// {
//     HRESULT hr;
//     ID3DXBuffer *adjacency = NULL;
//     ID3DXBuffer *materials = NULL;
//     ID3DXBuffer *effects = NULL;
//     ID3DXSkinInfo *skin_info = NULL;
//     D3DXMESHDATA mesh_data;
//     DWORD num_materials = 0;
//     char *name = NULL;
//     SIZE_T child_count;
//     ID3DXFileData *child = NULL;
//     GUID type;
//     unsigned int i;
//
//     mesh_data.Type = D3DXMESHTYPE_MESH;
//     mesh_data.pMesh = NULL;
//
//     hr = D3DXLoadSkinMeshFromXof(filedata, options, device,
//             &adjacency, &materials, &effects, &num_materials,
//             &skin_info, &mesh_data.pMesh);
//     if (FAILED(hr)) return hr;
//
//     hr = filedata_get_name(filedata, &name);
//     if (FAILED(hr)) goto cleanup;
//
//     if (!mesh_data.pMesh)
//         goto cleanup;
//     hr = alloc_hier->lpVtbl->CreateMeshContainer(alloc_hier, name, &mesh_data,
//             materials ? ID3DXBuffer_GetBufferPointer(materials) : NULL,
//             effects ? ID3DXBuffer_GetBufferPointer(effects) : NULL,
//             num_materials,
//             adjacency ? ID3DXBuffer_GetBufferPointer(adjacency) : NULL,
//             skin_info, mesh_container);
//     if (FAILED(hr) || !load_user_data)
//         goto cleanup;
//
//     hr = filedata->lpVtbl->GetChildren(filedata, &child_count);
//     if (FAILED(hr))
//         goto cleanup;
//
//     for (i = 0; i < child_count; i++)
//     {
//         if (FAILED(hr = filedata->lpVtbl->GetChild(filedata, i, &child)))
//             goto cleanup;
//         if (FAILED(hr = child->lpVtbl->GetType(child, &type)))
//             goto cleanup;
//
//         if (!mesh_get_parse_func(&type)
//                 && FAILED(hr = load_user_data->lpVtbl->LoadMeshChildData(load_user_data, *mesh_container, child)))
//             goto cleanup;
//
//         IUnknown_Release(child);
//         child = NULL;
//     }
//
// cleanup:
//     if (child) IUnknown_Release(child);
//     if (materials) ID3DXBuffer_Release(materials);
//     if (effects) ID3DXBuffer_Release(effects);
//     if (adjacency) ID3DXBuffer_Release(adjacency);
//     if (skin_info) IUnknown_Release(skin_info);
//     if (mesh_data.pMesh) IUnknown_Release(mesh_data.pMesh);
//     free(name);
//     return hr;
// }
//
// static HRESULT parse_transform_matrix(ID3DXFileData *filedata, D3DXMATRIX *transform)
// {
//     SIZE_T data_size;
//     const BYTE *data;
//     HRESULT hr;
//
//     /* template Matrix4x4 {
//      *     array FLOAT matrix[16];
//      * }
//      * template FrameTransformMatrix {
//      *     Matrix4x4 frameMatrix;
//      * }
//      */
//
//     hr = filedata->lpVtbl->Lock(filedata, &data_size, (const void **)&data);
//     if (FAILED(hr))
//         return hr;
//
//     if (data_size != sizeof(D3DXMATRIX))
//     {
//         WARN("Incorrect data size (%Id bytes).\n", data_size);
//         filedata->lpVtbl->Unlock(filedata);
//         return E_FAIL;
//     }
//
//     memcpy(transform, data, sizeof(D3DXMATRIX));
//
//     filedata->lpVtbl->Unlock(filedata);
//     return D3D_OK;
// }
//
// static HRESULT load_frame(struct ID3DXFileData *filedata, DWORD options, struct IDirect3DDevice9 *device,
//         struct ID3DXAllocateHierarchy *alloc_hier, D3DXFRAME **frame_out, struct ID3DXLoadUserData *load_user_data)
// {
//     HRESULT hr;
//     GUID type;
//     ID3DXFileData *child;
//     char *name = NULL;
//     D3DXFRAME *frame = NULL;
//     D3DXMESHCONTAINER **next_container;
//     D3DXFRAME **next_child;
//     SIZE_T i, nb_children;
//
//     hr = filedata_get_name(filedata, &name);
//     if (FAILED(hr)) return hr;
//
//     hr = alloc_hier->lpVtbl->CreateFrame(alloc_hier, name, frame_out);
//     free(name);
//     if (FAILED(hr)) return E_FAIL;
//
//     frame = *frame_out;
//     D3DXMatrixIdentity(&frame->TransformationMatrix);
//     next_child = &frame->pFrameFirstChild;
//     next_container = &frame->pMeshContainer;
//
//     hr = filedata->lpVtbl->GetChildren(filedata, &nb_children);
//     if (FAILED(hr))
//         return hr;
//
//     for (i = 0; i < nb_children; i++)
//     {
//         hr = filedata->lpVtbl->GetChild(filedata, i, &child);
//         if (FAILED(hr))
//             return hr;
//         hr = child->lpVtbl->GetType(child, &type);
//         if (FAILED(hr))
//             goto err;
//
//         if (IsEqualGUID(&type, &TID_D3DRMMesh)) {
//             hr = load_mesh_container(child, options, device, alloc_hier, next_container, load_user_data);
//             if (SUCCEEDED(hr))
//                 next_container = &(*next_container)->pNextMeshContainer;
//         } else if (IsEqualGUID(&type, &TID_D3DRMFrameTransformMatrix)) {
//             hr = parse_transform_matrix(child, &frame->TransformationMatrix);
//         } else if (IsEqualGUID(&type, &TID_D3DRMFrame)) {
//             hr = load_frame(child, options, device, alloc_hier, next_child, load_user_data);
//             if (SUCCEEDED(hr))
//                 next_child = &(*next_child)->pFrameSibling;
//         } else if (load_user_data) {
//             TRACE("Loading %s as user data.\n", debugstr_guid(&type));
//             hr = load_user_data->lpVtbl->LoadFrameChildData(load_user_data, frame, child);
//         }
//         if (FAILED(hr))
//             goto err;
//
//         IUnknown_Release(child);
//     }
//     return D3D_OK;
//
// err:
//     IUnknown_Release(child);
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadMeshHierarchyFromXInMemory(const void *memory, DWORD memory_size, DWORD options,
//         struct IDirect3DDevice9 *device, struct ID3DXAllocateHierarchy *alloc_hier,
//         struct ID3DXLoadUserData *load_user_data, D3DXFRAME **frame_hierarchy,
//         struct ID3DXAnimationController **anim_controller)
// {
//     HRESULT hr;
//     ID3DXFile *d3dxfile = NULL;
//     ID3DXFileEnumObject *enumobj = NULL;
//     ID3DXFileData *filedata = NULL;
//     D3DXF_FILELOADMEMORY source;
//     D3DXFRAME *first_frame = NULL;
//     D3DXFRAME **next_frame = &first_frame;
//     SIZE_T i, nb_children;
//     GUID guid;
//
//     TRACE("memory %p, memory_size %lu, options %#lx, device %p, alloc_hier %p, load_user_data %p, "
//             "frame_hierarchy %p, anim_controller %p.\n", memory, memory_size, options,
//             device, alloc_hier, load_user_data, frame_hierarchy, anim_controller);
//
//     if (!memory || !memory_size || !device || !frame_hierarchy || !alloc_hier)
//         return D3DERR_INVALIDCALL;
//
//     hr = D3DXFileCreate(&d3dxfile);
//     if (FAILED(hr)) goto cleanup;
//
//     hr = d3dxfile->lpVtbl->RegisterTemplates(d3dxfile, D3DRM_XTEMPLATES, D3DRM_XTEMPLATE_BYTES);
//     if (FAILED(hr)) goto cleanup;
//
//     source.lpMemory = (void*)memory;
//     source.dSize = memory_size;
//     hr = d3dxfile->lpVtbl->CreateEnumObject(d3dxfile, &source, D3DXF_FILELOAD_FROMMEMORY, &enumobj);
//     if (FAILED(hr)) goto cleanup;
//
//     hr = enumobj->lpVtbl->GetChildren(enumobj, &nb_children);
//     if (FAILED(hr))
//         goto cleanup;
//
//     for (i = 0; i < nb_children; i++)
//     {
//         hr = enumobj->lpVtbl->GetChild(enumobj, i, &filedata);
//         if (FAILED(hr))
//             goto cleanup;
//
//         hr = filedata->lpVtbl->GetType(filedata, &guid);
//         if (SUCCEEDED(hr)) {
//             if (IsEqualGUID(&guid, &TID_D3DRMMesh)) {
//                 hr = alloc_hier->lpVtbl->CreateFrame(alloc_hier, NULL, next_frame);
//                 if (FAILED(hr)) {
//                     hr = E_FAIL;
//                     goto cleanup;
//                 }
//
//                 D3DXMatrixIdentity(&(*next_frame)->TransformationMatrix);
//
//                 hr = load_mesh_container(filedata, options, device, alloc_hier, &(*next_frame)->pMeshContainer,
//                         load_user_data);
//                 if (FAILED(hr)) goto cleanup;
//             } else if (IsEqualGUID(&guid, &TID_D3DRMFrame)) {
//                 hr = load_frame(filedata, options, device, alloc_hier, next_frame, load_user_data);
//                 if (FAILED(hr)) goto cleanup;
//             } else if (load_user_data) {
//                 TRACE("Loading %s as user data.\n", debugstr_guid(&guid));
//                 hr = load_user_data->lpVtbl->LoadTopLevelData(load_user_data, filedata);
//             }
//             while (*next_frame)
//                 next_frame = &(*next_frame)->pFrameSibling;
//         }
//
//         filedata->lpVtbl->Release(filedata);
//         filedata = NULL;
//         if (FAILED(hr))
//             goto cleanup;
//     }
//
//     if (!first_frame) {
//         hr = E_FAIL;
//     } else if (first_frame->pFrameSibling) {
//         D3DXFRAME *root_frame = NULL;
//         hr = alloc_hier->lpVtbl->CreateFrame(alloc_hier, NULL, &root_frame);
//         if (FAILED(hr)) {
//             hr = E_FAIL;
//             goto cleanup;
//         }
//         D3DXMatrixIdentity(&root_frame->TransformationMatrix);
//         root_frame->pFrameFirstChild = first_frame;
//         *frame_hierarchy = root_frame;
//         hr = D3D_OK;
//     } else {
//         *frame_hierarchy = first_frame;
//         hr = D3D_OK;
//     }
//
//     if (anim_controller)
//     {
//         *anim_controller = NULL;
//         FIXME("Animation controller creation not implemented.\n");
//     }
//
// cleanup:
//     if (FAILED(hr) && first_frame) D3DXFrameDestroy(first_frame, alloc_hier);
//     if (filedata) filedata->lpVtbl->Release(filedata);
//     if (enumobj) enumobj->lpVtbl->Release(enumobj);
//     if (d3dxfile) d3dxfile->lpVtbl->Release(d3dxfile);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCleanMesh(D3DXCLEANTYPE clean_type, ID3DXMesh *mesh_in, const DWORD *adjacency_in,
//         ID3DXMesh **mesh_out, DWORD *adjacency_out, ID3DXBuffer **errors_and_warnings)
// {
//     FIXME("(%u, %p, %p, %p, %p, %p)\n", clean_type, mesh_in, adjacency_in, mesh_out, adjacency_out, errors_and_warnings);
//
//     return E_NOTIMPL;
// }
//
// HRESULT WINAPI D3DXFrameDestroy(D3DXFRAME *frame, ID3DXAllocateHierarchy *alloc_hier)
// {
//     HRESULT hr;
//     BOOL last = FALSE;
//
//     TRACE("(%p, %p)\n", frame, alloc_hier);
//
//     if (!frame || !alloc_hier)
//         return D3DERR_INVALIDCALL;
//
//     while (!last) {
//         D3DXMESHCONTAINER *container;
//         D3DXFRAME *current_frame;
//
//         if (frame->pFrameSibling) {
//             current_frame = frame->pFrameSibling;
//             frame->pFrameSibling = current_frame->pFrameSibling;
//             current_frame->pFrameSibling = NULL;
//         } else {
//             current_frame = frame;
//             last = TRUE;
//         }
//
//         if (current_frame->pFrameFirstChild) {
//             hr = D3DXFrameDestroy(current_frame->pFrameFirstChild, alloc_hier);
//             if (FAILED(hr)) return hr;
//             current_frame->pFrameFirstChild = NULL;
//         }
//
//         container = current_frame->pMeshContainer;
//         while (container) {
//             D3DXMESHCONTAINER *next_container = container->pNextMeshContainer;
//             hr = alloc_hier->lpVtbl->DestroyMeshContainer(alloc_hier, container);
//             if (FAILED(hr)) return hr;
//             container = next_container;
//         }
//         hr = alloc_hier->lpVtbl->DestroyFrame(alloc_hier, current_frame);
//         if (FAILED(hr)) return hr;
//     }
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXLoadMeshFromXA(const char *filename, DWORD options, struct IDirect3DDevice9 *device,
//         struct ID3DXBuffer **adjacency, struct ID3DXBuffer **materials, struct ID3DXBuffer **effect_instances,
//         DWORD *num_materials, struct ID3DXMesh **mesh)
// {
//     WCHAR *filenameW;
//     HRESULT hr;
//     int len;
//
//     TRACE("filename %s, options %#lx, device %p, adjacency %p, materials %p, "
//             "effect_instances %p, num_materials %p, mesh %p.\n",
//             debugstr_a(filename), options, device, adjacency, materials,
//             effect_instances, num_materials, mesh);
//
//     if (!filename)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filenameW = malloc(len * sizeof(WCHAR));
//     if (!filenameW) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filenameW, len);
//
//     hr = D3DXLoadMeshFromXW(filenameW, options, device, adjacency, materials,
//                             effect_instances, num_materials, mesh);
//     free(filenameW);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadMeshFromXW(const WCHAR *filename, DWORD options, struct IDirect3DDevice9 *device,
//         struct ID3DXBuffer **adjacency, struct ID3DXBuffer **materials, struct ID3DXBuffer **effect_instances,
//         DWORD *num_materials, struct ID3DXMesh **mesh)
// {
//     void *buffer;
//     HRESULT hr;
//     DWORD size;
//
//     TRACE("filename %s, options %#lx, device %p, adjacency %p, materials %p, "
//             "effect_instances %p, num_materials %p, mesh %p.\n",
//             debugstr_w(filename), options, device, adjacency, materials,
//             effect_instances, num_materials, mesh);
//
//     if (!filename)
//         return D3DERR_INVALIDCALL;
//
//     hr = map_view_of_file(filename, &buffer, &size);
//     if (FAILED(hr))
//         return D3DXERR_INVALIDDATA;
//
//     hr = D3DXLoadMeshFromXInMemory(buffer, size, options, device, adjacency,
//             materials, effect_instances, num_materials, mesh);
//
//     UnmapViewOfFile(buffer);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadMeshFromXResource(HMODULE module, const char *name, const char *type, DWORD options,
//         struct IDirect3DDevice9 *device, struct ID3DXBuffer **adjacency, struct ID3DXBuffer **materials,
//         struct ID3DXBuffer **effect_instances, DWORD *num_materials, struct ID3DXMesh **mesh)
// {
//     HRESULT hr;
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("module %p, name %s, type %s, options %#lx, device %p, adjacency %p, "
//             "materials %p, effect_instances %p, num_materials %p, mesh %p.\n",
//             module, debugstr_a(name), debugstr_a(type), options, device, adjacency,
//             materials, effect_instances, num_materials, mesh);
//
//     resinfo = FindResourceA(module, name, type);
//     if (!resinfo) return D3DXERR_INVALIDDATA;
//
//     hr = load_resource_into_memory(module, resinfo, &buffer, &size);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     return D3DXLoadMeshFromXInMemory(buffer, size, options, device, adjacency,
//             materials, effect_instances, num_materials, mesh);
// }
//
// struct mesh_container
// {
//     struct list entry;
//     ID3DXMesh *mesh;
//     ID3DXBuffer *adjacency;
//     ID3DXBuffer *materials;
//     ID3DXBuffer *effects;
//     DWORD num_materials;
//     D3DXMATRIX transform;
// };
//
// static HRESULT parse_frame(struct ID3DXFileData *filedata, DWORD options, struct IDirect3DDevice9 *device,
//         const D3DXMATRIX *parent_transform, struct list *container_list, DWORD provide_flags)
// {
//     HRESULT hr;
//     D3DXMATRIX transform = *parent_transform;
//     ID3DXFileData *child;
//     GUID type;
//     SIZE_T i, nb_children;
//
//     hr = filedata->lpVtbl->GetChildren(filedata, &nb_children);
//     if (FAILED(hr))
//         return hr;
//
//     for (i = 0; i < nb_children; i++)
//     {
//         hr = filedata->lpVtbl->GetChild(filedata, i, &child);
//         if (FAILED(hr))
//             return hr;
//         hr = child->lpVtbl->GetType(child, &type);
//         if (FAILED(hr))
//             goto err;
//
//         if (IsEqualGUID(&type, &TID_D3DRMMesh)) {
//             struct mesh_container *container = calloc(1, sizeof(*container));
//             if (!container)
//             {
//                 hr = E_OUTOFMEMORY;
//                 goto err;
//             }
//
//             hr = D3DXLoadSkinMeshFromXof(child, options, device,
//                     (provide_flags & PROVIDE_ADJACENCY) ? &container->adjacency : NULL,
//                     (provide_flags & PROVIDE_MATERIALS) ? &container->materials : NULL,
//                     NULL, &container->num_materials, NULL, &container->mesh);
//
//             if (container->mesh)
//             {
//                 list_add_tail(container_list, &container->entry);
//                 container->transform = transform;
//             }
//             else
//             {
//                 free(container);
//             }
//         } else if (IsEqualGUID(&type, &TID_D3DRMFrameTransformMatrix)) {
//             D3DXMATRIX new_transform;
//             hr = parse_transform_matrix(child, &new_transform);
//             D3DXMatrixMultiply(&transform, &transform, &new_transform);
//         } else if (IsEqualGUID(&type, &TID_D3DRMFrame)) {
//             hr = parse_frame(child, options, device, &transform, container_list, provide_flags);
//         }
//         if (FAILED(hr))
//             goto err;
//
//         IUnknown_Release(child);
//     }
//     return D3D_OK;
//
// err:
//     IUnknown_Release(child);
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadMeshFromXInMemory(const void *memory, DWORD memory_size, DWORD options,
//         struct IDirect3DDevice9 *device, struct ID3DXBuffer **adjacency_out, struct ID3DXBuffer **materials_out,
//         struct ID3DXBuffer **effects_out, DWORD *num_materials_out, struct ID3DXMesh **mesh_out)
// {
//     HRESULT hr;
//     ID3DXFile *d3dxfile = NULL;
//     ID3DXFileEnumObject *enumobj = NULL;
//     ID3DXFileData *filedata = NULL;
//     D3DXF_FILELOADMEMORY source;
//     ID3DXBuffer *materials = NULL;
//     ID3DXBuffer *effects = NULL;
//     ID3DXBuffer *adjacency = NULL;
//     struct list container_list = LIST_INIT(container_list);
//     struct mesh_container *container_ptr, *next_container_ptr;
//     DWORD num_materials;
//     DWORD num_faces, num_vertices;
//     D3DXMATRIX identity;
//     DWORD provide_flags = 0;
//     DWORD fvf;
//     ID3DXMesh *concat_mesh = NULL;
//     D3DVERTEXELEMENT9 concat_decl[MAX_FVF_DECL_SIZE];
//     BYTE *concat_vertices = NULL;
//     void *concat_indices = NULL;
//     DWORD index_offset;
//     DWORD concat_vertex_size;
//     SIZE_T i, nb_children;
//     GUID guid;
//
//     TRACE("memory %p, memory_size %lu, options %#lx, device %p, adjacency_out %p, materials_out %p, "
//             "effects_out %p, num_materials_out %p, mesh_out %p.\n", memory, memory_size, options,
//             device, adjacency_out, materials_out, effects_out, num_materials_out, mesh_out);
//
//     if (!memory || !memory_size || !device || !mesh_out)
//         return D3DERR_INVALIDCALL;
//
//     hr = D3DXFileCreate(&d3dxfile);
//     if (FAILED(hr)) goto cleanup;
//
//     hr = d3dxfile->lpVtbl->RegisterTemplates(d3dxfile, D3DRM_XTEMPLATES, D3DRM_XTEMPLATE_BYTES);
//     if (FAILED(hr)) goto cleanup;
//
//     source.lpMemory = (void*)memory;
//     source.dSize = memory_size;
//     hr = d3dxfile->lpVtbl->CreateEnumObject(d3dxfile, &source, D3DXF_FILELOAD_FROMMEMORY, &enumobj);
//     if (FAILED(hr)) goto cleanup;
//
//     D3DXMatrixIdentity(&identity);
//     if (adjacency_out) provide_flags |= PROVIDE_ADJACENCY;
//     if (materials_out || effects_out) provide_flags |= PROVIDE_MATERIALS;
//
//     hr = enumobj->lpVtbl->GetChildren(enumobj, &nb_children);
//     if (FAILED(hr))
//         goto cleanup;
//
//     for (i = 0; i < nb_children; i++)
//     {
//         hr = enumobj->lpVtbl->GetChild(enumobj, i, &filedata);
//         if (FAILED(hr))
//             goto cleanup;
//
//         hr = filedata->lpVtbl->GetType(filedata, &guid);
//         if (SUCCEEDED(hr)) {
//             if (IsEqualGUID(&guid, &TID_D3DRMMesh)) {
//                 container_ptr = calloc(1, sizeof(*container_ptr));
//                 if (!container_ptr) {
//                     hr = E_OUTOFMEMORY;
//                     goto cleanup;
//                 }
//
//                 hr = D3DXLoadSkinMeshFromXof(filedata, options, device,
//                         (provide_flags & PROVIDE_ADJACENCY) ? &container_ptr->adjacency : NULL,
//                         (provide_flags & PROVIDE_MATERIALS) ? &container_ptr->materials : NULL,
//                         NULL, &container_ptr->num_materials, NULL, &container_ptr->mesh);
//                 if (container_ptr->mesh)
//                 {
//                     list_add_tail(&container_list, &container_ptr->entry);
//                     D3DXMatrixIdentity(&container_ptr->transform);
//                 }
//                 else
//                 {
//                     free(container_ptr);
//                 }
//             } else if (IsEqualGUID(&guid, &TID_D3DRMFrame)) {
//                 hr = parse_frame(filedata, options, device, &identity, &container_list, provide_flags);
//             }
//             if (FAILED(hr)) goto cleanup;
//         }
//         filedata->lpVtbl->Release(filedata);
//         filedata = NULL;
//         if (FAILED(hr))
//             goto cleanup;
//     }
//
//     enumobj->lpVtbl->Release(enumobj);
//     enumobj = NULL;
//     d3dxfile->lpVtbl->Release(d3dxfile);
//     d3dxfile = NULL;
//
//     if (list_empty(&container_list)) {
//         hr = E_FAIL;
//         goto cleanup;
//     }
//
//     fvf = D3DFVF_XYZ;
//     num_faces = 0;
//     num_vertices = 0;
//     num_materials = 0;
//     LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//     {
//         ID3DXMesh *mesh = container_ptr->mesh;
//         fvf |= mesh->lpVtbl->GetFVF(mesh);
//         num_faces += mesh->lpVtbl->GetNumFaces(mesh);
//         num_vertices += mesh->lpVtbl->GetNumVertices(mesh);
//         num_materials += container_ptr->num_materials;
//     }
//
//     hr = D3DXCreateMeshFVF(num_faces, num_vertices, options, fvf, device, &concat_mesh);
//     if (FAILED(hr)) goto cleanup;
//
//     hr = concat_mesh->lpVtbl->GetDeclaration(concat_mesh, concat_decl);
//     if (FAILED(hr)) goto cleanup;
//
//     concat_vertex_size = D3DXGetDeclVertexSize(concat_decl, 0);
//
//     hr = concat_mesh->lpVtbl->LockVertexBuffer(concat_mesh, 0, (void**)&concat_vertices);
//     if (FAILED(hr)) goto cleanup;
//
//     LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//     {
//         D3DVERTEXELEMENT9 mesh_decl[MAX_FVF_DECL_SIZE];
//         ID3DXMesh *mesh = container_ptr->mesh;
//         DWORD num_mesh_vertices = mesh->lpVtbl->GetNumVertices(mesh);
//         DWORD mesh_vertex_size;
//         const BYTE *mesh_vertices;
//         DWORD i;
//
//         hr = mesh->lpVtbl->GetDeclaration(mesh, mesh_decl);
//         if (FAILED(hr)) goto cleanup;
//
//         mesh_vertex_size = D3DXGetDeclVertexSize(mesh_decl, 0);
//
//         hr = mesh->lpVtbl->LockVertexBuffer(mesh, D3DLOCK_READONLY, (void**)&mesh_vertices);
//         if (FAILED(hr)) goto cleanup;
//
//         for (i = 0; i < num_mesh_vertices; i++) {
//             int j;
//             int k = 1;
//
//             D3DXVec3TransformCoord((D3DXVECTOR3*)concat_vertices,
//                                    (D3DXVECTOR3*)mesh_vertices,
//                                    &container_ptr->transform);
//             for (j = 1; concat_decl[j].Stream != 0xff; j++)
//             {
//                 if (concat_decl[j].Usage == mesh_decl[k].Usage &&
//                     concat_decl[j].UsageIndex == mesh_decl[k].UsageIndex)
//                 {
//                     if (concat_decl[j].Usage == D3DDECLUSAGE_NORMAL) {
//                         D3DXVec3TransformCoord((D3DXVECTOR3*)(concat_vertices + concat_decl[j].Offset),
//                                                (D3DXVECTOR3*)(mesh_vertices + mesh_decl[k].Offset),
//                                                &container_ptr->transform);
//                     } else {
//                         memcpy(concat_vertices + concat_decl[j].Offset,
//                                mesh_vertices + mesh_decl[k].Offset,
//                                d3dx_decltype_size[mesh_decl[k].Type]);
//                     }
//                     k++;
//                 }
//             }
//             mesh_vertices += mesh_vertex_size;
//             concat_vertices += concat_vertex_size;
//         }
//
//         mesh->lpVtbl->UnlockVertexBuffer(mesh);
//     }
//
//     concat_mesh->lpVtbl->UnlockVertexBuffer(concat_mesh);
//     concat_vertices = NULL;
//
//     hr = concat_mesh->lpVtbl->LockIndexBuffer(concat_mesh, 0, &concat_indices);
//     if (FAILED(hr)) goto cleanup;
//
//     index_offset = 0;
//     LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//     {
//         ID3DXMesh *mesh = container_ptr->mesh;
//         const void *mesh_indices;
//         DWORD num_mesh_faces = mesh->lpVtbl->GetNumFaces(mesh);
//         DWORD i;
//
//         hr = mesh->lpVtbl->LockIndexBuffer(mesh, D3DLOCK_READONLY, (void**)&mesh_indices);
//         if (FAILED(hr)) goto cleanup;
//
//         if (options & D3DXMESH_32BIT) {
//             DWORD *dest = concat_indices;
//             const DWORD *src = mesh_indices;
//             for (i = 0; i < num_mesh_faces * 3; i++)
//                 *dest++ = index_offset + *src++;
//             concat_indices = dest;
//         } else {
//             WORD *dest = concat_indices;
//             const WORD *src = mesh_indices;
//             for (i = 0; i < num_mesh_faces * 3; i++)
//                 *dest++ = index_offset + *src++;
//             concat_indices = dest;
//         }
//         mesh->lpVtbl->UnlockIndexBuffer(mesh);
//
//         index_offset += num_mesh_faces * 3;
//     }
//
//     concat_mesh->lpVtbl->UnlockIndexBuffer(concat_mesh);
//     concat_indices = NULL;
//
//     if (num_materials) {
//         DWORD *concat_attrib_buffer = NULL;
//         DWORD offset = 0;
//
//         hr = concat_mesh->lpVtbl->LockAttributeBuffer(concat_mesh, 0, &concat_attrib_buffer);
//         if (FAILED(hr)) goto cleanup;
//
//         LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//         {
//             ID3DXMesh *mesh = container_ptr->mesh;
//             const DWORD *mesh_attrib_buffer = NULL;
//             DWORD count = mesh->lpVtbl->GetNumFaces(mesh);
//
//             hr = mesh->lpVtbl->LockAttributeBuffer(mesh, D3DLOCK_READONLY, (DWORD**)&mesh_attrib_buffer);
//             if (FAILED(hr)) {
//                 concat_mesh->lpVtbl->UnlockAttributeBuffer(concat_mesh);
//                 goto cleanup;
//             }
//
//             while (count--)
//                 *concat_attrib_buffer++ = offset + *mesh_attrib_buffer++;
//
//             mesh->lpVtbl->UnlockAttributeBuffer(mesh);
//             offset += container_ptr->num_materials;
//         }
//         concat_mesh->lpVtbl->UnlockAttributeBuffer(concat_mesh);
//     }
//
//     if (materials_out || effects_out) {
//         D3DXMATERIAL *out_ptr;
//         if (!num_materials) {
//             /* create default material */
//             hr = D3DXCreateBuffer(sizeof(D3DXMATERIAL), &materials);
//             if (FAILED(hr)) goto cleanup;
//
//             out_ptr = ID3DXBuffer_GetBufferPointer(materials);
//             out_ptr->MatD3D.Diffuse.r = 0.5f;
//             out_ptr->MatD3D.Diffuse.g = 0.5f;
//             out_ptr->MatD3D.Diffuse.b = 0.5f;
//             out_ptr->MatD3D.Specular.r = 0.5f;
//             out_ptr->MatD3D.Specular.g = 0.5f;
//             out_ptr->MatD3D.Specular.b = 0.5f;
//             /* D3DXCreateBuffer initializes the rest to zero */
//         } else {
//             DWORD buffer_size = num_materials * sizeof(D3DXMATERIAL);
//             char *strings_out_ptr;
//
//             LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//             {
//                 if (container_ptr->materials) {
//                     DWORD i;
//                     const D3DXMATERIAL *in_ptr = ID3DXBuffer_GetBufferPointer(container_ptr->materials);
//                     for (i = 0; i < container_ptr->num_materials; i++)
//                     {
//                         if (in_ptr->pTextureFilename)
//                             buffer_size += strlen(in_ptr->pTextureFilename) + 1;
//                         in_ptr++;
//                     }
//                 }
//             }
//
//             hr = D3DXCreateBuffer(buffer_size, &materials);
//             if (FAILED(hr)) goto cleanup;
//             out_ptr = ID3DXBuffer_GetBufferPointer(materials);
//             strings_out_ptr = (char*)(out_ptr + num_materials);
//
//             LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//             {
//                 if (container_ptr->materials) {
//                     DWORD i;
//                     const D3DXMATERIAL *in_ptr = ID3DXBuffer_GetBufferPointer(container_ptr->materials);
//                     for (i = 0; i < container_ptr->num_materials; i++)
//                     {
//                         out_ptr->MatD3D = in_ptr->MatD3D;
//                         if (in_ptr->pTextureFilename) {
//                             out_ptr->pTextureFilename = strings_out_ptr;
//                             strcpy(out_ptr->pTextureFilename, in_ptr->pTextureFilename);
//                             strings_out_ptr += strlen(in_ptr->pTextureFilename) + 1;
//                         }
//                         in_ptr++;
//                         out_ptr++;
//                     }
//                 }
//             }
//         }
//     }
//     if (!num_materials)
//         num_materials = 1;
//
//     if (effects_out) {
//         generate_effects(materials, num_materials, &effects);
//         if (!materials_out) {
//             ID3DXBuffer_Release(materials);
//             materials = NULL;
//         }
//     }
//
//     if (adjacency_out) {
//         if (!list_next(&container_list, list_head(&container_list))) {
//             container_ptr = LIST_ENTRY(list_head(&container_list), struct mesh_container, entry);
//             adjacency = container_ptr->adjacency;
//             container_ptr->adjacency = NULL;
//         } else {
//             DWORD offset = 0;
//             DWORD *out_ptr;
//
//             hr = D3DXCreateBuffer(num_faces * 3 * sizeof(DWORD), &adjacency);
//             if (FAILED(hr)) goto cleanup;
//
//             out_ptr = ID3DXBuffer_GetBufferPointer(adjacency);
//             LIST_FOR_EACH_ENTRY(container_ptr, &container_list, struct mesh_container, entry)
//             {
//                 DWORD i;
//                 DWORD count = 3 * container_ptr->mesh->lpVtbl->GetNumFaces(container_ptr->mesh);
//                 DWORD *in_ptr = ID3DXBuffer_GetBufferPointer(container_ptr->adjacency);
//
//                 for (i = 0; i < count; i++)
//                     *out_ptr++ = offset + *in_ptr++;
//
//                 offset += count;
//             }
//         }
//     }
//
//     *mesh_out = concat_mesh;
//     if (adjacency_out) *adjacency_out = adjacency;
//     if (materials_out) *materials_out = materials;
//     if (effects_out) *effects_out = effects;
//     if (num_materials_out) *num_materials_out = num_materials;
//
//     hr = D3D_OK;
// cleanup:
//     if (concat_indices) concat_mesh->lpVtbl->UnlockIndexBuffer(concat_mesh);
//     if (concat_vertices) concat_mesh->lpVtbl->UnlockVertexBuffer(concat_mesh);
//     if (filedata) filedata->lpVtbl->Release(filedata);
//     if (enumobj) enumobj->lpVtbl->Release(enumobj);
//     if (d3dxfile) d3dxfile->lpVtbl->Release(d3dxfile);
//     if (FAILED(hr)) {
//         if (concat_mesh) IUnknown_Release(concat_mesh);
//         if (materials) ID3DXBuffer_Release(materials);
//         if (effects) ID3DXBuffer_Release(effects);
//         if (adjacency) ID3DXBuffer_Release(adjacency);
//     }
//     LIST_FOR_EACH_ENTRY_SAFE(container_ptr, next_container_ptr, &container_list, struct mesh_container, entry)
//     {
//         if (container_ptr->mesh) IUnknown_Release(container_ptr->mesh);
//         if (container_ptr->adjacency) ID3DXBuffer_Release(container_ptr->adjacency);
//         if (container_ptr->materials) ID3DXBuffer_Release(container_ptr->materials);
//         if (container_ptr->effects) ID3DXBuffer_Release(container_ptr->effects);
//         free(container_ptr);
//     }
//     return hr;
// }
//
// struct vertex
// {
//     D3DXVECTOR3 position;
//     D3DXVECTOR3 normal;
// };
//
// HRESULT WINAPI D3DXCreatePolygon(struct IDirect3DDevice9 *device, float length, UINT sides,
//         struct ID3DXMesh **mesh, struct ID3DXBuffer **adjacency)
// {
//     HRESULT hr;
//     ID3DXMesh *polygon;
//     struct vertex *vertices;
//     WORD (*faces)[3];
//     DWORD (*adjacency_buf)[3];
//     float angle, scale;
//     unsigned int i;
//
//     TRACE("device %p, length %f, sides %u, mesh %p, adjacency %p.\n",
//             device, length, sides, mesh, adjacency);
//
//     if (!device || length < 0.0f || sides < 3 || !mesh)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = D3DXCreateMeshFVF(sides, sides + 1, D3DXMESH_MANAGED,
//             D3DFVF_XYZ | D3DFVF_NORMAL, device, &polygon)))
//     {
//         return hr;
//     }
//
//     if (FAILED(hr = polygon->lpVtbl->LockVertexBuffer(polygon, 0, (void **)&vertices)))
//     {
//         polygon->lpVtbl->Release(polygon);
//         return hr;
//     }
//
//     if (FAILED(hr = polygon->lpVtbl->LockIndexBuffer(polygon, 0, (void **)&faces)))
//     {
//         polygon->lpVtbl->UnlockVertexBuffer(polygon);
//         polygon->lpVtbl->Release(polygon);
//         return hr;
//     }
//
//     angle = D3DX_PI / sides;
//     scale = 0.5f * length / sinf(angle);
//     angle *= 2.0f;
//
//     vertices[0].position.x = 0.0f;
//     vertices[0].position.y = 0.0f;
//     vertices[0].position.z = 0.0f;
//     vertices[0].normal.x = 0.0f;
//     vertices[0].normal.y = 0.0f;
//     vertices[0].normal.z = 1.0f;
//
//     for (i = 0; i < sides; ++i)
//     {
//         vertices[i + 1].position.x = cosf(angle * i) * scale;
//         vertices[i + 1].position.y = sinf(angle * i) * scale;
//         vertices[i + 1].position.z = 0.0f;
//         vertices[i + 1].normal.x = 0.0f;
//         vertices[i + 1].normal.y = 0.0f;
//         vertices[i + 1].normal.z = 1.0f;
//
//         faces[i][0] = 0;
//         faces[i][1] = i + 1;
//         faces[i][2] = i + 2;
//     }
//
//     faces[sides - 1][2] = 1;
//
//     polygon->lpVtbl->UnlockVertexBuffer(polygon);
//     polygon->lpVtbl->UnlockIndexBuffer(polygon);
//
//     if (adjacency)
//     {
//         if (FAILED(hr = D3DXCreateBuffer(sides * sizeof(DWORD) * 3, adjacency)))
//         {
//             polygon->lpVtbl->Release(polygon);
//             return hr;
//         }
//
//         adjacency_buf = ID3DXBuffer_GetBufferPointer(*adjacency);
//         for (i = 0; i < sides; ++i)
//         {
//             adjacency_buf[i][0] = i - 1;
//             adjacency_buf[i][1] = ~0U;
//             adjacency_buf[i][2] = i + 1;
//         }
//         adjacency_buf[0][0] = sides - 1;
//         adjacency_buf[sides - 1][2] = 0;
//     }
//
//     *mesh = polygon;
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateBox(struct IDirect3DDevice9 *device, float width, float height,
//         float depth, struct ID3DXMesh **mesh, struct ID3DXBuffer **adjacency)
// {
//     HRESULT hr;
//     ID3DXMesh *box;
//     struct vertex *vertices;
//     WORD (*faces)[3];
//     DWORD *adjacency_buf;
//     unsigned int i, face;
//     static const D3DXVECTOR3 unit_box[] =
//     {
//         {-0.5f, -0.5f, -0.5f}, {-0.5f, -0.5f,  0.5f}, {-0.5f,  0.5f,  0.5f}, {-0.5f,  0.5f, -0.5f},
//         {-0.5f,  0.5f, -0.5f}, {-0.5f,  0.5f,  0.5f}, { 0.5f,  0.5f,  0.5f}, { 0.5f,  0.5f, -0.5f},
//         { 0.5f,  0.5f, -0.5f}, { 0.5f,  0.5f,  0.5f}, { 0.5f, -0.5f,  0.5f}, { 0.5f, -0.5f, -0.5f},
//         {-0.5f, -0.5f,  0.5f}, {-0.5f, -0.5f, -0.5f}, { 0.5f, -0.5f, -0.5f}, { 0.5f, -0.5f,  0.5f},
//         {-0.5f, -0.5f,  0.5f}, { 0.5f, -0.5f,  0.5f}, { 0.5f,  0.5f,  0.5f}, {-0.5f,  0.5f,  0.5f},
//         {-0.5f, -0.5f, -0.5f}, {-0.5f,  0.5f, -0.5f}, { 0.5f,  0.5f, -0.5f}, { 0.5f, -0.5f, -0.5f}
//     };
//     static const D3DXVECTOR3 normals[] =
//     {
//         {-1.0f,  0.0f, 0.0f}, { 0.0f, 1.0f, 0.0f}, { 1.0f, 0.0f,  0.0f},
//         { 0.0f, -1.0f, 0.0f}, { 0.0f, 0.0f, 1.0f}, { 0.0f, 0.0f, -1.0f}
//     };
//     static const DWORD adjacency_table[] =
//     {
//         6, 9, 1, 2, 10, 0, 1,  9,  3, 4, 10,  2,
//         3, 8, 5, 7, 11, 4, 0, 11,  7, 5,  8,  6,
//         7, 4, 9, 2,  0, 8, 1,  3, 11, 5,  6, 10
//     };
//
//     TRACE("device %p, width %f, height %f, depth %f, mesh %p, adjacency %p\n",
//                     device, width, height, depth, mesh, adjacency);
//
//     if (!device || width < 0.0f || height < 0.0f || depth < 0.0f || !mesh)
//     {
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (FAILED(hr = D3DXCreateMeshFVF(12, 24, D3DXMESH_MANAGED, D3DFVF_XYZ | D3DFVF_NORMAL, device, &box)))
//     {
//         return hr;
//     }
//
//     if (FAILED(hr = box->lpVtbl->LockVertexBuffer(box, 0, (void **)&vertices)))
//     {
//         box->lpVtbl->Release(box);
//         return hr;
//     }
//
//     if (FAILED(hr = box->lpVtbl->LockIndexBuffer(box, 0, (void **)&faces)))
//     {
//         box->lpVtbl->UnlockVertexBuffer(box);
//         box->lpVtbl->Release(box);
//         return hr;
//     }
//
//     for (i = 0; i < 24; i++)
//     {
//         vertices[i].position.x = width * unit_box[i].x;
//         vertices[i].position.y = height * unit_box[i].y;
//         vertices[i].position.z = depth * unit_box[i].z;
//         vertices[i].normal.x = normals[i / 4].x;
//         vertices[i].normal.y = normals[i / 4].y;
//         vertices[i].normal.z = normals[i / 4].z;
//     }
//
//     face = 0;
//     for (i = 0; i < 12; i++)
//     {
//         faces[i][0] = face++;
//         faces[i][1] = face++;
//         faces[i][2] = (i % 2) ? face - 4 : face;
//     }
//
//     box->lpVtbl->UnlockIndexBuffer(box);
//     box->lpVtbl->UnlockVertexBuffer(box);
//
//     if (adjacency)
//     {
//         if (FAILED(hr = D3DXCreateBuffer(sizeof(adjacency_table), adjacency)))
//         {
//             box->lpVtbl->Release(box);
//             return hr;
//         }
//
//         adjacency_buf = ID3DXBuffer_GetBufferPointer(*adjacency);
//         memcpy(adjacency_buf, adjacency_table, sizeof(adjacency_table));
//     }
//
//     *mesh = box;
//
//     return D3D_OK;
// }
//
// typedef WORD face[3];
//
// struct sincos_table
// {
//     float *sin;
//     float *cos;
// };
//
// static void free_sincos_table(struct sincos_table *sincos_table)
// {
//     free(sincos_table->cos);
//     free(sincos_table->sin);
// }
//
// /* pre compute sine and cosine tables; caller must free */
// static BOOL compute_sincos_table(struct sincos_table *sincos_table, float angle_start, float angle_step, int n)
// {
//     float angle;
//     int i;
//
//     sincos_table->sin = malloc(n * sizeof(*sincos_table->sin));
//     if (!sincos_table->sin)
//     {
//         return FALSE;
//     }
//     sincos_table->cos = malloc(n * sizeof(*sincos_table->cos));
//     if (!sincos_table->cos)
//     {
//         free(sincos_table->sin);
//         return FALSE;
//     }
//
//     angle = angle_start;
//     for (i = 0; i < n; i++)
//     {
//         sincos_table->sin[i] = sinf(angle);
//         sincos_table->cos[i] = cosf(angle);
//         angle += angle_step;
//     }
//
//     return TRUE;
// }
//
// static WORD vertex_index(UINT slices, int slice, int stack)
// {
//     return stack*slices+slice+1;
// }
//
// HRESULT WINAPI D3DXCreateSphere(struct IDirect3DDevice9 *device, float radius, UINT slices,
//         UINT stacks, struct ID3DXMesh **mesh, struct ID3DXBuffer **adjacency)
// {
//     DWORD number_of_vertices, number_of_faces;
//     HRESULT hr;
//     ID3DXMesh *sphere;
//     struct vertex *vertices;
//     face *faces;
//     float phi_step, phi_start;
//     struct sincos_table phi;
//     float theta_step, theta, sin_theta, cos_theta;
//     DWORD vertex, face, stack, slice;
//
//     TRACE("(%p, %f, %u, %u, %p, %p)\n", device, radius, slices, stacks, mesh, adjacency);
//
//     if (!device || radius < 0.0f || slices < 2 || stacks < 2 || !mesh)
//     {
//         return D3DERR_INVALIDCALL;
//     }
//
//     number_of_vertices = 2 + slices * (stacks-1);
//     number_of_faces = 2 * slices + (stacks - 2) * (2 * slices);
//
//     hr = D3DXCreateMeshFVF(number_of_faces, number_of_vertices, D3DXMESH_MANAGED,
//                            D3DFVF_XYZ | D3DFVF_NORMAL, device, &sphere);
//     if (FAILED(hr))
//     {
//         return hr;
//     }
//
//     if (FAILED(hr = sphere->lpVtbl->LockVertexBuffer(sphere, 0, (void **)&vertices)))
//     {
//         sphere->lpVtbl->Release(sphere);
//         return hr;
//     }
//
//     if (FAILED(hr = sphere->lpVtbl->LockIndexBuffer(sphere, 0, (void **)&faces)))
//     {
//         sphere->lpVtbl->UnlockVertexBuffer(sphere);
//         sphere->lpVtbl->Release(sphere);
//         return hr;
//     }
//
//     /* phi = angle on xz plane wrt z axis */
//     phi_step = -2.0f * D3DX_PI / slices;
//     phi_start = D3DX_PI / 2.0f;
//
//     if (!compute_sincos_table(&phi, phi_start, phi_step, slices))
//     {
//         sphere->lpVtbl->UnlockIndexBuffer(sphere);
//         sphere->lpVtbl->UnlockVertexBuffer(sphere);
//         sphere->lpVtbl->Release(sphere);
//         return E_OUTOFMEMORY;
//     }
//
//     /* theta = angle on xy plane wrt x axis */
//     theta_step = D3DX_PI / stacks;
//     theta = theta_step;
//
//     vertex = 0;
//     face = 0;
//
//     vertices[vertex].normal.x = 0.0f;
//     vertices[vertex].normal.y = 0.0f;
//     vertices[vertex].normal.z = 1.0f;
//     vertices[vertex].position.x = 0.0f;
//     vertices[vertex].position.y = 0.0f;
//     vertices[vertex].position.z = radius;
//     vertex++;
//
//     for (stack = 0; stack < stacks - 1; stack++)
//     {
//         sin_theta = sinf(theta);
//         cos_theta = cosf(theta);
//
//         for (slice = 0; slice < slices; slice++)
//         {
//             vertices[vertex].normal.x = sin_theta * phi.cos[slice];
//             vertices[vertex].normal.y = sin_theta * phi.sin[slice];
//             vertices[vertex].normal.z = cos_theta;
//             vertices[vertex].position.x = radius * sin_theta * phi.cos[slice];
//             vertices[vertex].position.y = radius * sin_theta * phi.sin[slice];
//             vertices[vertex].position.z = radius * cos_theta;
//             vertex++;
//
//             if (slice > 0)
//             {
//                 if (stack == 0)
//                 {
//                     /* top stack is triangle fan */
//                     faces[face][0] = 0;
//                     faces[face][1] = slice + 1;
//                     faces[face][2] = slice;
//                     face++;
//                 }
//                 else
//                 {
//                     /* stacks in between top and bottom are quad strips */
//                     faces[face][0] = vertex_index(slices, slice-1, stack-1);
//                     faces[face][1] = vertex_index(slices, slice, stack-1);
//                     faces[face][2] = vertex_index(slices, slice-1, stack);
//                     face++;
//
//                     faces[face][0] = vertex_index(slices, slice, stack-1);
//                     faces[face][1] = vertex_index(slices, slice, stack);
//                     faces[face][2] = vertex_index(slices, slice-1, stack);
//                     face++;
//                 }
//             }
//         }
//
//         theta += theta_step;
//
//         if (stack == 0)
//         {
//             faces[face][0] = 0;
//             faces[face][1] = 1;
//             faces[face][2] = slice;
//             face++;
//         }
//         else
//         {
//             faces[face][0] = vertex_index(slices, slice-1, stack-1);
//             faces[face][1] = vertex_index(slices, 0, stack-1);
//             faces[face][2] = vertex_index(slices, slice-1, stack);
//             face++;
//
//             faces[face][0] = vertex_index(slices, 0, stack-1);
//             faces[face][1] = vertex_index(slices, 0, stack);
//             faces[face][2] = vertex_index(slices, slice-1, stack);
//             face++;
//         }
//     }
//
//     vertices[vertex].position.x = 0.0f;
//     vertices[vertex].position.y = 0.0f;
//     vertices[vertex].position.z = -radius;
//     vertices[vertex].normal.x = 0.0f;
//     vertices[vertex].normal.y = 0.0f;
//     vertices[vertex].normal.z = -1.0f;
//
//     /* bottom stack is triangle fan */
//     for (slice = 1; slice < slices; slice++)
//     {
//         faces[face][0] = vertex_index(slices, slice-1, stack-1);
//         faces[face][1] = vertex_index(slices, slice, stack-1);
//         faces[face][2] = vertex;
//         face++;
//     }
//
//     faces[face][0] = vertex_index(slices, slice-1, stack-1);
//     faces[face][1] = vertex_index(slices, 0, stack-1);
//     faces[face][2] = vertex;
//
//     free_sincos_table(&phi);
//     sphere->lpVtbl->UnlockIndexBuffer(sphere);
//     sphere->lpVtbl->UnlockVertexBuffer(sphere);
//
//
//     if (adjacency)
//     {
//         if (FAILED(hr = D3DXCreateBuffer(number_of_faces * sizeof(DWORD) * 3, adjacency)))
//         {
//             sphere->lpVtbl->Release(sphere);
//             return hr;
//         }
//
//         if (FAILED(hr = sphere->lpVtbl->GenerateAdjacency(sphere, 0.0f, (*adjacency)->lpVtbl->GetBufferPointer(*adjacency))))
//         {
//             (*adjacency)->lpVtbl->Release(*adjacency);
//             sphere->lpVtbl->Release(sphere);
//             return hr;
//         }
//     }
//
//     *mesh = sphere;
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateCylinder(struct IDirect3DDevice9 *device, float radius1, float radius2,
//         float length, UINT slices, UINT stacks, struct ID3DXMesh **mesh, struct ID3DXBuffer **adjacency)
// {
//     DWORD number_of_vertices, number_of_faces;
//     HRESULT hr;
//     ID3DXMesh *cylinder;
//     struct vertex *vertices;
//     face *faces;
//     float theta_step, theta_start;
//     struct sincos_table theta;
//     float delta_radius, radius, radius_step;
//     float z, z_step, z_normal;
//     DWORD vertex, face, slice, stack;
//
//     TRACE("(%p, %f, %f, %f, %u, %u, %p, %p)\n", device, radius1, radius2, length, slices, stacks, mesh, adjacency);
//
//     if (device == NULL || radius1 < 0.0f || radius2 < 0.0f || length < 0.0f || slices < 2 || stacks < 1 || mesh == NULL)
//     {
//         return D3DERR_INVALIDCALL;
//     }
//
//     number_of_vertices = 2 + (slices * (3 + stacks));
//     number_of_faces = 2 * slices + stacks * (2 * slices);
//
//     hr = D3DXCreateMeshFVF(number_of_faces, number_of_vertices, D3DXMESH_MANAGED,
//                            D3DFVF_XYZ | D3DFVF_NORMAL, device, &cylinder);
//     if (FAILED(hr))
//     {
//         return hr;
//     }
//
//     if (FAILED(hr = cylinder->lpVtbl->LockVertexBuffer(cylinder, 0, (void **)&vertices)))
//     {
//         cylinder->lpVtbl->Release(cylinder);
//         return hr;
//     }
//
//     if (FAILED(hr = cylinder->lpVtbl->LockIndexBuffer(cylinder, 0, (void **)&faces)))
//     {
//         cylinder->lpVtbl->UnlockVertexBuffer(cylinder);
//         cylinder->lpVtbl->Release(cylinder);
//         return hr;
//     }
//
//     /* theta = angle on xy plane wrt x axis */
//     theta_step = -2.0f * D3DX_PI / slices;
//     theta_start = D3DX_PI / 2.0f;
//
//     if (!compute_sincos_table(&theta, theta_start, theta_step, slices))
//     {
//         cylinder->lpVtbl->UnlockIndexBuffer(cylinder);
//         cylinder->lpVtbl->UnlockVertexBuffer(cylinder);
//         cylinder->lpVtbl->Release(cylinder);
//         return E_OUTOFMEMORY;
//     }
//
//     vertex = 0;
//     face = 0;
//
//     delta_radius = radius1 - radius2;
//     radius = radius1;
//     radius_step = delta_radius / stacks;
//
//     z = -length / 2;
//     z_step = length / stacks;
//     z_normal = delta_radius / length;
//     if (isnan(z_normal))
//     {
//         z_normal = 0.0f;
//     }
//
//     vertices[vertex].normal.x = 0.0f;
//     vertices[vertex].normal.y = 0.0f;
//     vertices[vertex].normal.z = -1.0f;
//     vertices[vertex].position.x = 0.0f;
//     vertices[vertex].position.y = 0.0f;
//     vertices[vertex++].position.z = z;
//
//     for (slice = 0; slice < slices; slice++, vertex++)
//     {
//         vertices[vertex].normal.x = 0.0f;
//         vertices[vertex].normal.y = 0.0f;
//         vertices[vertex].normal.z = -1.0f;
//         vertices[vertex].position.x = radius * theta.cos[slice];
//         vertices[vertex].position.y = radius * theta.sin[slice];
//         vertices[vertex].position.z = z;
//
//         if (slice > 0)
//         {
//             faces[face][0] = 0;
//             faces[face][1] = slice;
//             faces[face++][2] = slice + 1;
//         }
//     }
//
//     faces[face][0] = 0;
//     faces[face][1] = slice;
//     faces[face++][2] = 1;
//
//     for (stack = 1; stack <= stacks+1; stack++)
//     {
//         for (slice = 0; slice < slices; slice++, vertex++)
//         {
//             vertices[vertex].normal.x = theta.cos[slice];
//             vertices[vertex].normal.y = theta.sin[slice];
//             vertices[vertex].normal.z = z_normal;
//             D3DXVec3Normalize(&vertices[vertex].normal, &vertices[vertex].normal);
//             vertices[vertex].position.x = radius * theta.cos[slice];
//             vertices[vertex].position.y = radius * theta.sin[slice];
//             vertices[vertex].position.z = z;
//
//             if (stack > 1 && slice > 0)
//             {
//                 faces[face][0] = vertex_index(slices, slice-1, stack-1);
//                 faces[face][1] = vertex_index(slices, slice-1, stack);
//                 faces[face++][2] = vertex_index(slices, slice, stack-1);
//
//                 faces[face][0] = vertex_index(slices, slice, stack-1);
//                 faces[face][1] = vertex_index(slices, slice-1, stack);
//                 faces[face++][2] = vertex_index(slices, slice, stack);
//             }
//         }
//
//         if (stack > 1)
//         {
//             faces[face][0] = vertex_index(slices, slice-1, stack-1);
//             faces[face][1] = vertex_index(slices, slice-1, stack);
//             faces[face++][2] = vertex_index(slices, 0, stack-1);
//
//             faces[face][0] = vertex_index(slices, 0, stack-1);
//             faces[face][1] = vertex_index(slices, slice-1, stack);
//             faces[face++][2] = vertex_index(slices, 0, stack);
//         }
//
//         if (stack < stacks + 1)
//         {
//             z += z_step;
//             radius -= radius_step;
//         }
//     }
//
//     for (slice = 0; slice < slices; slice++, vertex++)
//     {
//         vertices[vertex].normal.x = 0.0f;
//         vertices[vertex].normal.y = 0.0f;
//         vertices[vertex].normal.z = 1.0f;
//         vertices[vertex].position.x = radius * theta.cos[slice];
//         vertices[vertex].position.y = radius * theta.sin[slice];
//         vertices[vertex].position.z = z;
//
//         if (slice > 0)
//         {
//             faces[face][0] = vertex_index(slices, slice-1, stack);
//             faces[face][1] = number_of_vertices - 1;
//             faces[face++][2] = vertex_index(slices, slice, stack);
//         }
//     }
//
//     vertices[vertex].position.x = 0.0f;
//     vertices[vertex].position.y = 0.0f;
//     vertices[vertex].position.z = z;
//     vertices[vertex].normal.x = 0.0f;
//     vertices[vertex].normal.y = 0.0f;
//     vertices[vertex].normal.z = 1.0f;
//
//     faces[face][0] = vertex_index(slices, slice-1, stack);
//     faces[face][1] = number_of_vertices - 1;
//     faces[face][2] = vertex_index(slices, 0, stack);
//
//     free_sincos_table(&theta);
//     cylinder->lpVtbl->UnlockIndexBuffer(cylinder);
//     cylinder->lpVtbl->UnlockVertexBuffer(cylinder);
//
//     if (adjacency)
//     {
//         if (FAILED(hr = D3DXCreateBuffer(number_of_faces * sizeof(DWORD) * 3, adjacency)))
//         {
//             cylinder->lpVtbl->Release(cylinder);
//             return hr;
//         }
//
//         if (FAILED(hr = cylinder->lpVtbl->GenerateAdjacency(cylinder, 0.0f, (*adjacency)->lpVtbl->GetBufferPointer(*adjacency))))
//         {
//             (*adjacency)->lpVtbl->Release(*adjacency);
//             cylinder->lpVtbl->Release(cylinder);
//             return hr;
//         }
//     }
//
//     *mesh = cylinder;
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateTeapot(struct IDirect3DDevice9 *device,
//         struct ID3DXMesh **mesh, struct ID3DXBuffer **adjacency)
// {
//     FIXME("device %p, mesh %p, adjacency %p semi-stub.\n", device, mesh, adjacency);
//
//     return D3DXCreateSphere(device, 1.0f, 4, 4, mesh, adjacency);
// }
//
// HRESULT WINAPI D3DXCreateTextA(struct IDirect3DDevice9 *device, HDC hdc, const char *text, float deviation,
//         float extrusion, struct ID3DXMesh **mesh, struct ID3DXBuffer **adjacency, GLYPHMETRICSFLOAT *glyphmetrics)
// {
//     WCHAR *textW;
//     HRESULT hr;
//     int len;
//
//     TRACE("device %p, hdc %p, text %s, deviation %.8e, extrusion %.8e, mesh %p, adjacency %p, glyphmetrics %p.\n",
//             device, hdc, debugstr_a(text), deviation, extrusion, mesh, adjacency, glyphmetrics);
//
//     if (!text)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, text, -1, NULL, 0);
//     textW = malloc(len * sizeof(WCHAR));
//     MultiByteToWideChar(CP_ACP, 0, text, -1, textW, len);
//
//     hr = D3DXCreateTextW(device, hdc, textW, deviation, extrusion,
//                          mesh, adjacency, glyphmetrics);
//     free(textW);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateTorus(struct IDirect3DDevice9 *device,
//         float innerradius, float outerradius, UINT sides, UINT rings, struct ID3DXMesh **mesh, ID3DXBuffer **adjacency)
// {
//     HRESULT hr;
//     ID3DXMesh *torus;
//     WORD (*faces)[3];
//     struct vertex *vertices;
//     float phi, phi_step, sin_phi, cos_phi;
//     float theta, theta_step, sin_theta, cos_theta;
//     unsigned int i, j, numvert, numfaces;
//
//     TRACE("device %p, innerradius %.8e, outerradius %.8e, sides %u, rings %u, mesh %p, adjacency %p.\n",
//             device, innerradius, outerradius, sides, rings, mesh, adjacency);
//
//     numvert = sides * rings;
//     numfaces = numvert * 2;
//
//     if (!device || innerradius < 0.0f || outerradius < 0.0f || sides < 3 || rings < 3 || !mesh)
//     {
//         WARN("Invalid arguments.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (FAILED(hr = D3DXCreateMeshFVF(numfaces, numvert, D3DXMESH_MANAGED, D3DFVF_XYZ | D3DFVF_NORMAL, device, &torus)))
//         return hr;
//
//     if (FAILED(hr = torus->lpVtbl->LockVertexBuffer(torus, 0, (void **)&vertices)))
//     {
//         torus->lpVtbl->Release(torus);
//         return hr;
//     }
//
//     if (FAILED(hr = torus->lpVtbl->LockIndexBuffer(torus, 0, (void **)&faces)))
//     {
//         torus->lpVtbl->UnlockVertexBuffer(torus);
//         torus->lpVtbl->Release(torus);
//         return hr;
//     }
//
//     phi_step = D3DX_PI / sides * 2.0f;
//     theta_step = D3DX_PI / rings * -2.0f;
//
//     theta = 0.0f;
//
//     for (i = 0; i < rings; ++i)
//     {
//         phi = 0.0f;
//
//         sin_theta = sinf(theta);
//         cos_theta = cosf(theta);
//
//         for (j = 0; j < sides; ++j)
//         {
//             sin_phi = sinf(phi);
//             cos_phi = cosf(phi);
//
//             vertices[i * sides + j].position.x = (innerradius * cos_phi + outerradius) * cos_theta;
//             vertices[i * sides + j].position.y = (innerradius * cos_phi + outerradius) * sin_theta;
//             vertices[i * sides + j].position.z = innerradius * sin_phi;
//             vertices[i * sides + j].normal.x = cos_phi * cos_theta;
//             vertices[i * sides + j].normal.y = cos_phi * sin_theta;
//             vertices[i * sides + j].normal.z = sin_phi;
//
//             phi += phi_step;
//         }
//
//         theta += theta_step;
//     }
//
//     for (i = 0; i < numfaces - sides * 2; ++i)
//     {
//         faces[i][0] = i % 2 ? i / 2 + sides : i / 2;
//         faces[i][1] = (i / 2 + 1) % sides ? i / 2 + 1 : i / 2 + 1 - sides;
//         faces[i][2] = (i + 1) % (sides * 2) ? (i + 1) / 2 + sides : (i + 1) / 2;
//     }
//
//     for (j = 0; i < numfaces; ++i, ++j)
//     {
//         faces[i][0] = i % 2 ? j / 2 : i / 2;
//         faces[i][1] = (i / 2 + 1) % sides ? i / 2 + 1 : i / 2 + 1 - sides;
//         faces[i][2] = i == numfaces - 1 ? 0 : (j + 1) / 2;
//     }
//
//     torus->lpVtbl->UnlockIndexBuffer(torus);
//     torus->lpVtbl->UnlockVertexBuffer(torus);
//
//     if (adjacency)
//     {
//         if (FAILED(hr = D3DXCreateBuffer(numfaces * sizeof(DWORD) * 3, adjacency)))
//         {
//             torus->lpVtbl->Release(torus);
//             return hr;
//         }
//
//         if (FAILED(hr = torus->lpVtbl->GenerateAdjacency(torus, 0.0f, (*adjacency)->lpVtbl->GetBufferPointer(*adjacency))))
//         {
//             (*adjacency)->lpVtbl->Release(*adjacency);
//             torus->lpVtbl->Release(torus);
//             return hr;
//         }
//     }
//
//     *mesh = torus;
//
//     return D3D_OK;
// }
//
// enum pointtype {
//     POINTTYPE_CURVE = 0,
//     POINTTYPE_CORNER,
//     POINTTYPE_CURVE_START,
//     POINTTYPE_CURVE_END,
//     POINTTYPE_CURVE_MIDDLE,
// };
//
// struct point2d
// {
//     D3DXVECTOR2 pos;
//     enum pointtype corner;
// };
//
// struct dynamic_array
// {
//     int count, capacity;
//     void *items;
// };
//
// /* is a dynamic_array */
// struct outline
// {
//     int count, capacity;
//     struct point2d *items;
// };
//
// /* is a dynamic_array */
// struct outline_array
// {
//     int count, capacity;
//     struct outline *items;
// };
//
// struct face_array
// {
//     int count;
//     face *items;
// };
//
// struct point2d_index
// {
//     struct outline *outline;
//     int vertex;
// };
//
// struct point2d_index_array
// {
//     int count;
//     struct point2d_index *items;
// };
//
// struct glyphinfo
// {
//     struct outline_array outlines;
//     struct face_array faces;
//     struct point2d_index_array ordered_vertices;
//     float offset_x;
// };
//
// /* is an dynamic_array */
// struct word_array
// {
//     int count, capacity;
//     WORD *items;
// };
//
// /* complex polygons are split into monotone polygons, which have
//  * at most 2 intersections with the vertical sweep line */
// struct triangulation
// {
//     struct word_array vertex_stack;
//     BOOL last_on_top, merging;
// };
//
// /* is an dynamic_array */
// struct triangulation_array
// {
//     int count, capacity;
//     struct triangulation *items;
//
//     struct glyphinfo *glyph;
// };
//
// static BOOL reserve(struct dynamic_array *array, int count, int itemsize)
// {
//     if (count > array->capacity) {
//         void *new_buffer;
//         int new_capacity = max(array->capacity ? array->capacity * 2 : 16, count);
//         new_buffer = realloc(array->items, new_capacity * itemsize);
//         if (!new_buffer)
//             return FALSE;
//         array->items = new_buffer;
//         array->capacity = new_capacity;
//     }
//     return TRUE;
// }
//
// static struct point2d *add_points(struct outline *array, int num)
// {
//     struct point2d *item;
//
//     if (!reserve((struct dynamic_array *)array, array->count + num, sizeof(array->items[0])))
//         return NULL;
//
//     item = &array->items[array->count];
//     array->count += num;
//     return item;
// }
//
// static struct outline *add_outline(struct outline_array *array)
// {
//     struct outline *item;
//
//     if (!reserve((struct dynamic_array *)array, array->count + 1, sizeof(array->items[0])))
//         return NULL;
//
//     item = &array->items[array->count++];
//     ZeroMemory(item, sizeof(*item));
//     return item;
// }
//
// static inline face *add_face(struct face_array *array)
// {
//     return &array->items[array->count++];
// }
//
// static struct triangulation *add_triangulation(struct triangulation_array *array)
// {
//     struct triangulation *item;
//
//     if (!reserve((struct dynamic_array *)array, array->count + 1, sizeof(array->items[0])))
//         return NULL;
//
//     item = &array->items[array->count++];
//     ZeroMemory(item, sizeof(*item));
//     return item;
// }
//
// static HRESULT add_vertex_index(struct word_array *array, WORD vertex_index)
// {
//     if (!reserve((struct dynamic_array *)array, array->count + 1, sizeof(array->items[0])))
//         return E_OUTOFMEMORY;
//
//     array->items[array->count++] = vertex_index;
//     return S_OK;
// }
//
// /* assume fixed point numbers can be converted to float point in place */
// C_ASSERT(sizeof(FIXED) == sizeof(float));
// C_ASSERT(sizeof(POINTFX) == sizeof(D3DXVECTOR2));
//
// static inline D3DXVECTOR2 *convert_fixed_to_float(POINTFX *pt, int count, unsigned int emsquare)
// {
//     D3DXVECTOR2 *ret = (D3DXVECTOR2*)pt;
//     while (count--) {
//         D3DXVECTOR2 *pt_flt = (D3DXVECTOR2*)pt;
//         pt_flt->x = (pt->x.value + pt->x.fract / (float)0x10000) / emsquare;
//         pt_flt->y = (pt->y.value + pt->y.fract / (float)0x10000) / emsquare;
//         pt++;
//     }
//     return ret;
// }
//
// static HRESULT add_bezier_points(struct outline *outline, const D3DXVECTOR2 *p1,
//                                  const D3DXVECTOR2 *p2, const D3DXVECTOR2 *p3,
//                                  float max_deviation_sq)
// {
//     D3DXVECTOR2 split1 = {0, 0}, split2 = {0, 0}, middle, vec;
//     float deviation_sq;
//
//     D3DXVec2Scale(&split1, D3DXVec2Add(&split1, p1, p2), 0.5f);
//     D3DXVec2Scale(&split2, D3DXVec2Add(&split2, p2, p3), 0.5f);
//     D3DXVec2Scale(&middle, D3DXVec2Add(&middle, &split1, &split2), 0.5f);
//
//     deviation_sq = D3DXVec2LengthSq(D3DXVec2Subtract(&vec, &middle, p2));
//     if (deviation_sq < max_deviation_sq) {
//         struct point2d *pt = add_points(outline, 1);
//         if (!pt) return E_OUTOFMEMORY;
//         pt->pos = *p2;
//         pt->corner = POINTTYPE_CURVE;
//         /* the end point is omitted because the end line merges into the next segment of
//          * the split bezier curve, and the end of the split bezier curve is added outside
//          * this recursive function. */
//     } else {
//         HRESULT hr = add_bezier_points(outline, p1, &split1, &middle, max_deviation_sq);
//         if (hr != S_OK) return hr;
//         hr = add_bezier_points(outline, &middle, &split2, p3, max_deviation_sq);
//         if (hr != S_OK) return hr;
//     }
//
//     return S_OK;
// }
//
// static inline BOOL is_direction_similar(D3DXVECTOR2 *dir1, D3DXVECTOR2 *dir2, float cos_theta)
// {
//     /* dot product = cos(theta) */
//     return D3DXVec2Dot(dir1, dir2) > cos_theta;
// }
//
// static inline D3DXVECTOR2 *unit_vec2(D3DXVECTOR2 *dir, const D3DXVECTOR2 *pt1, const D3DXVECTOR2 *pt2)
// {
//     return D3DXVec2Normalize(dir, D3DXVec2Subtract(dir, pt2, pt1));
// }
//
// struct cos_table
// {
//     float cos_half;
//     float cos_45;
//     float cos_90;
// };
//
// static BOOL attempt_line_merge(struct outline *outline,
//                                int pt_index,
//                                const D3DXVECTOR2 *nextpt,
//                                BOOL to_curve,
//                                const struct cos_table *table)
// {
//     D3DXVECTOR2 curdir, lastdir;
//     struct point2d *prevpt, *pt;
//     BOOL ret = FALSE;
//
//     pt = &outline->items[pt_index];
//     pt_index = (pt_index - 1 + outline->count) % outline->count;
//     prevpt = &outline->items[pt_index];
//
//     if (to_curve)
//         pt->corner = pt->corner != POINTTYPE_CORNER ? POINTTYPE_CURVE_MIDDLE : POINTTYPE_CURVE_START;
//
//     if (outline->count < 2)
//         return FALSE;
//
//     /* remove last point if the next line continues the last line */
//     unit_vec2(&lastdir, &prevpt->pos, &pt->pos);
//     unit_vec2(&curdir, &pt->pos, nextpt);
//     if (is_direction_similar(&lastdir, &curdir, table->cos_half))
//     {
//         outline->count--;
//         if (pt->corner == POINTTYPE_CURVE_END)
//             prevpt->corner = pt->corner;
//         if (prevpt->corner == POINTTYPE_CURVE_END && to_curve)
//             prevpt->corner = POINTTYPE_CURVE_MIDDLE;
//         pt = prevpt;
//
//         ret = TRUE;
//         if (outline->count < 2)
//             return ret;
//
//         pt_index = (pt_index - 1 + outline->count) % outline->count;
//         prevpt = &outline->items[pt_index];
//         unit_vec2(&lastdir, &prevpt->pos, &pt->pos);
//         unit_vec2(&curdir, &pt->pos, nextpt);
//     }
//     return ret;
// }
//
// static HRESULT create_outline(struct glyphinfo *glyph, void *raw_outline, int datasize,
//                               float max_deviation_sq, unsigned int emsquare,
//                               const struct cos_table *cos_table)
// {
//     TTPOLYGONHEADER *header = (TTPOLYGONHEADER *)raw_outline;
//
//     while ((char *)header < (char *)raw_outline + datasize)
//     {
//         TTPOLYCURVE *curve = (TTPOLYCURVE *)(header + 1);
//         struct point2d *lastpt, *pt;
//         D3DXVECTOR2 lastdir;
//         D3DXVECTOR2 *pt_flt;
//         int j;
//         struct outline *outline = add_outline(&glyph->outlines);
//
//         if (!outline)
//             return E_OUTOFMEMORY;
//
//         pt = add_points(outline, 1);
//         if (!pt)
//             return E_OUTOFMEMORY;
//         pt_flt = convert_fixed_to_float(&header->pfxStart, 1, emsquare);
//         pt->pos = *pt_flt;
//         pt->corner = POINTTYPE_CORNER;
//
//         if (header->dwType != TT_POLYGON_TYPE)
//             FIXME("Unknown header type %lu.\n", header->dwType);
//
//         while ((char *)curve < (char *)header + header->cb)
//         {
//             D3DXVECTOR2 bezier_start = outline->items[outline->count - 1].pos;
//             BOOL to_curve = curve->wType != TT_PRIM_LINE && curve->cpfx > 1;
//             unsigned int j2 = 0;
//
//             if (!curve->cpfx) {
//                 curve = (TTPOLYCURVE *)&curve->apfx[curve->cpfx];
//                 continue;
//             }
//
//             pt_flt = convert_fixed_to_float(curve->apfx, curve->cpfx, emsquare);
//
//             attempt_line_merge(outline, outline->count - 1, &pt_flt[0], to_curve, cos_table);
//
//             if (to_curve)
//             {
//                 HRESULT hr;
//                 int count = curve->cpfx;
//
//                 while (count > 2)
//                 {
//                     D3DXVECTOR2 bezier_end;
//
//                     D3DXVec2Scale(&bezier_end, D3DXVec2Add(&bezier_end, &pt_flt[j2], &pt_flt[j2+1]), 0.5f);
//                     hr = add_bezier_points(outline, &bezier_start, &pt_flt[j2], &bezier_end, max_deviation_sq);
//                     if (hr != S_OK)
//                         return hr;
//                     bezier_start = bezier_end;
//                     count--;
//                     j2++;
//                 }
//                 hr = add_bezier_points(outline, &bezier_start, &pt_flt[j2], &pt_flt[j2+1], max_deviation_sq);
//                 if (hr != S_OK)
//                     return hr;
//
//                 pt = add_points(outline, 1);
//                 if (!pt)
//                     return E_OUTOFMEMORY;
//                 j2++;
//                 pt->pos = pt_flt[j2];
//                 pt->corner = POINTTYPE_CURVE_END;
//             } else {
//                 pt = add_points(outline, curve->cpfx);
//                 if (!pt)
//                     return E_OUTOFMEMORY;
//                 for (j2 = 0; j2 < curve->cpfx; j2++)
//                 {
//                     pt->pos = pt_flt[j2];
//                     pt->corner = POINTTYPE_CORNER;
//                     pt++;
//                 }
//             }
//
//             curve = (TTPOLYCURVE *)&curve->apfx[curve->cpfx];
//         }
//
//         /* remove last point if the next line continues the last line */
//         if (outline->count >= 3) {
//             BOOL to_curve;
//
//             lastpt = &outline->items[outline->count - 1];
//             pt = &outline->items[0];
//             if (pt->pos.x == lastpt->pos.x && pt->pos.y == lastpt->pos.y) {
//                 if (lastpt->corner == POINTTYPE_CURVE_END)
//                 {
//                     if (pt->corner == POINTTYPE_CURVE_START)
//                         pt->corner = POINTTYPE_CURVE_MIDDLE;
//                     else
//                         pt->corner = POINTTYPE_CURVE_END;
//                 }
//                 outline->count--;
//             } else {
//                 /* outline closed with a line from end to start point */
//                 attempt_line_merge(outline, outline->count - 1, &pt->pos, FALSE, cos_table);
//             }
//             lastpt = &outline->items[0];
//             to_curve = lastpt->corner != POINTTYPE_CORNER && lastpt->corner != POINTTYPE_CURVE_END;
//             if (lastpt->corner == POINTTYPE_CURVE_START)
//                 lastpt->corner = POINTTYPE_CORNER;
//             pt = &outline->items[1];
//             if (attempt_line_merge(outline, 0, &pt->pos, to_curve, cos_table))
//                 *lastpt = outline->items[outline->count];
//         }
//
//         lastpt = &outline->items[outline->count - 1];
//         pt = &outline->items[0];
//         unit_vec2(&lastdir, &lastpt->pos, &pt->pos);
//         for (j = 0; j < outline->count; j++)
//         {
//             D3DXVECTOR2 curdir;
//
//             lastpt = pt;
//             pt = &outline->items[(j + 1) % outline->count];
//             unit_vec2(&curdir, &lastpt->pos, &pt->pos);
//
//             switch (lastpt->corner)
//             {
//                 case POINTTYPE_CURVE_START:
//                 case POINTTYPE_CURVE_END:
//                     if (!is_direction_similar(&lastdir, &curdir, cos_table->cos_45))
//                         lastpt->corner = POINTTYPE_CORNER;
//                     break;
//                 case POINTTYPE_CURVE_MIDDLE:
//                     if (!is_direction_similar(&lastdir, &curdir, cos_table->cos_90))
//                         lastpt->corner = POINTTYPE_CORNER;
//                     else
//                         lastpt->corner = POINTTYPE_CURVE;
//                     break;
//                 default:
//                     break;
//             }
//             lastdir = curdir;
//         }
//
//         header = (TTPOLYGONHEADER *)((char *)header + header->cb);
//     }
//     return S_OK;
// }
//
// /* Get the y-distance from a line to a point */
// static float get_line_to_point_y_distance(D3DXVECTOR2 *line_pt1,
//                                           D3DXVECTOR2 *line_pt2,
//                                           D3DXVECTOR2 *point)
// {
//     D3DXVECTOR2 line_vec = {0, 0};
//     float line_pt_dx;
//     float line_y;
//
//     D3DXVec2Subtract(&line_vec, line_pt2, line_pt1);
//     line_pt_dx = point->x - line_pt1->x;
//     line_y = line_pt1->y + (line_vec.y * line_pt_dx) / line_vec.x;
//     return point->y - line_y;
// }
//
// static D3DXVECTOR2 *get_indexed_point(struct point2d_index *pt_idx)
// {
//     return &pt_idx->outline->items[pt_idx->vertex].pos;
// }
//
// static D3DXVECTOR2 *get_ordered_vertex(struct glyphinfo *glyph, WORD index)
// {
//     return get_indexed_point(&glyph->ordered_vertices.items[index]);
// }
//
// static void remove_triangulation(struct triangulation_array *array, struct triangulation *item)
// {
//     free(item->vertex_stack.items);
//     MoveMemory(item, item + 1, (char*)&array->items[array->count] - (char*)(item + 1));
//     array->count--;
// }
//
// static HRESULT triangulation_add_point(struct triangulation **t_ptr,
//                                        struct triangulation_array *triangulations,
//                                        WORD vtx_idx,
//                                        BOOL to_top)
// {
//     struct glyphinfo *glyph = triangulations->glyph;
//     struct triangulation *t = *t_ptr;
//     HRESULT hr;
//     face *face;
//     int f1, f2;
//
//     if (t->last_on_top) {
//         f1 = 1;
//         f2 = 2;
//     } else {
//         f1 = 2;
//         f2 = 1;
//     }
//
//     if (t->last_on_top != to_top && t->vertex_stack.count > 1) {
//         /* consume all vertices on the stack */
//         WORD last_pt = t->vertex_stack.items[0];
//         int i;
//         for (i = 1; i < t->vertex_stack.count; i++)
//         {
//             face = add_face(&glyph->faces);
//             if (!face) return E_OUTOFMEMORY;
//             (*face)[0] = vtx_idx;
//             (*face)[f1] = last_pt;
//             (*face)[f2] = last_pt = t->vertex_stack.items[i];
//         }
//         t->vertex_stack.items[0] = last_pt;
//         t->vertex_stack.count = 1;
//     } else if (t->vertex_stack.count > 1) {
//         int i = t->vertex_stack.count - 1;
//         D3DXVECTOR2 *point = get_ordered_vertex(glyph, vtx_idx);
//         WORD top_idx = t->vertex_stack.items[i--];
//         D3DXVECTOR2 *top_pt = get_ordered_vertex(glyph, top_idx);
//
//         while (i >= 0)
//         {
//             WORD prev_idx = t->vertex_stack.items[i--];
//             D3DXVECTOR2 *prev_pt = get_ordered_vertex(glyph, prev_idx);
//
//             if (prev_pt->x != top_pt->x &&
//                 ((to_top && get_line_to_point_y_distance(prev_pt, top_pt, point) > 0) ||
//                  (!to_top && get_line_to_point_y_distance(prev_pt, top_pt, point) < 0)))
//                 break;
//
//             face = add_face(&glyph->faces);
//             if (!face) return E_OUTOFMEMORY;
//             (*face)[0] = vtx_idx;
//             (*face)[f1] = prev_idx;
//             (*face)[f2] = top_idx;
//
//             top_pt = prev_pt;
//             top_idx = prev_idx;
//             t->vertex_stack.count--;
//         }
//     }
//     t->last_on_top = to_top;
//
//     hr = add_vertex_index(&t->vertex_stack, vtx_idx);
//
//     if (hr == S_OK && t->merging) {
//         struct triangulation *t2;
//
//         t2 = to_top ? t - 1 : t + 1;
//         t2->merging = FALSE;
//         hr = triangulation_add_point(&t2, triangulations, vtx_idx, to_top);
//         if (hr != S_OK) return hr;
//         remove_triangulation(triangulations, t);
//         if (t2 > t)
//             t2--;
//         *t_ptr = t2;
//     }
//     return hr;
// }
//
// /* check if the point is next on the outline for either the top or bottom */
// static D3DXVECTOR2 *triangulation_get_next_point(struct triangulation *t, struct glyphinfo *glyph, BOOL on_top)
// {
//     int i = t->last_on_top == on_top ? t->vertex_stack.count - 1 : 0;
//     WORD idx = t->vertex_stack.items[i];
//     struct point2d_index *pt_idx = &glyph->ordered_vertices.items[idx];
//     struct outline *outline = pt_idx->outline;
//
//     if (on_top)
//         i = (pt_idx->vertex + outline->count - 1) % outline->count;
//     else
//         i = (pt_idx->vertex + 1) % outline->count;
//
//     return &outline->items[i].pos;
// }
//
// static int __cdecl compare_vertex_indices(const void *a, const void *b)
// {
//     const struct point2d_index *idx1 = a, *idx2 = b;
//     const D3DXVECTOR2 *p1 = &idx1->outline->items[idx1->vertex].pos;
//     const D3DXVECTOR2 *p2 = &idx2->outline->items[idx2->vertex].pos;
//     float diff = p1->x - p2->x;
//
//     if (diff == 0.0f)
//         diff = p1->y - p2->y;
//
//     return diff == 0.0f ? 0 : (diff > 0.0f ? -1 : 1);
// }
//
// static HRESULT triangulate(struct triangulation_array *triangulations)
// {
//     int sweep_idx;
//     HRESULT hr;
//     struct glyphinfo *glyph = triangulations->glyph;
//     int nb_vertices = 0;
//     int i;
//     struct point2d_index *idx_ptr;
//
//     /* Glyphs without outlines do not generate any vertices. */
//     if (!glyph->outlines.count)
//         return D3D_OK;
//
//     for (i = 0; i < glyph->outlines.count; i++)
//         nb_vertices += glyph->outlines.items[i].count;
//
//     glyph->ordered_vertices.items = malloc(nb_vertices * sizeof(*glyph->ordered_vertices.items));
//     if (!glyph->ordered_vertices.items)
//         return E_OUTOFMEMORY;
//
//     idx_ptr = glyph->ordered_vertices.items;
//     for (i = 0; i < glyph->outlines.count; i++)
//     {
//         struct outline *outline = &glyph->outlines.items[i];
//         int j;
//
//         idx_ptr->outline = outline;
//         idx_ptr->vertex = 0;
//         idx_ptr++;
//         for (j = outline->count - 1; j > 0; j--)
//         {
//             idx_ptr->outline = outline;
//             idx_ptr->vertex = j;
//             idx_ptr++;
//         }
//     }
//     glyph->ordered_vertices.count = nb_vertices;
//
//     /* Native implementation seems to try to create a triangle fan from
//      * the first outline point if the glyph only has one outline. */
//     if (glyph->outlines.count == 1)
//     {
//         struct outline *outline = glyph->outlines.items;
//         D3DXVECTOR2 *base = &outline->items[0].pos;
//         D3DXVECTOR2 *last = &outline->items[1].pos;
//         float ccw = 0;
//
//         for (i = 2; i < outline->count; i++)
//         {
//             D3DXVECTOR2 *next = &outline->items[i].pos;
//             D3DXVECTOR2 v1 = {0.0f, 0.0f};
//             D3DXVECTOR2 v2 = {0.0f, 0.0f};
//
//             D3DXVec2Subtract(&v1, base, last);
//             D3DXVec2Subtract(&v2, last, next);
//             ccw = D3DXVec2CCW(&v1, &v2);
//             if (ccw > 0.0f)
//                 break;
//
//             last = next;
//         }
//         if (ccw <= 0)
//         {
//             glyph->faces.items = malloc((outline->count - 2) * sizeof(glyph->faces.items[0]));
//             if (!glyph->faces.items)
//                 return E_OUTOFMEMORY;
//
//             glyph->faces.count = outline->count - 2;
//             for (i = 0; i < glyph->faces.count; i++)
//             {
//                 glyph->faces.items[i][0] = 0;
//                 glyph->faces.items[i][1] = i + 1;
//                 glyph->faces.items[i][2] = i + 2;
//             }
//             return S_OK;
//         }
//     }
//
//     /* Perform 2D polygon triangulation for complex glyphs.
//      * Triangulation is performed using a sweep line concept, from right to left,
//      * by processing vertices in sorted order. Complex polygons are split into
//      * monotone polygons which are triangulated separately. */
//     /* FIXME: The order of the faces is not consistent with the native implementation. */
//
//     /* Reserve space for maximum possible faces from triangulation.
//      * # faces for outer outlines = outline->count - 2
//      * # faces for inner outlines = outline->count + 2
//      * There must be at least 1 outer outline. */
//     glyph->faces.items = malloc((nb_vertices + glyph->outlines.count * 2 - 4) * sizeof(glyph->faces.items[0]));
//     if (!glyph->faces.items)
//         return E_OUTOFMEMORY;
//
//     qsort(glyph->ordered_vertices.items, nb_vertices,
//           sizeof(glyph->ordered_vertices.items[0]), compare_vertex_indices);
//     for (sweep_idx = 0; sweep_idx < glyph->ordered_vertices.count; sweep_idx++)
//     {
//         int start = 0;
//         int end = triangulations->count;
//
//         while (start < end)
//         {
//             D3DXVECTOR2 *sweep_vtx = get_ordered_vertex(glyph, sweep_idx);
//             int current = (start + end) / 2;
//             struct triangulation *t = &triangulations->items[current];
//             BOOL on_top_outline = FALSE;
//             D3DXVECTOR2 *top_next, *bottom_next;
//             WORD top_idx, bottom_idx;
//
//             if (t->merging && t->last_on_top)
//                 top_next = triangulation_get_next_point(t + 1, glyph, TRUE);
//             else
//                 top_next = triangulation_get_next_point(t, glyph, TRUE);
//             if (sweep_vtx == top_next)
//             {
//                 if (t->merging && t->last_on_top)
//                     t++;
//                 hr = triangulation_add_point(&t, triangulations, sweep_idx, TRUE);
//                 if (hr != S_OK) return hr;
//
//                 if (t + 1 < &triangulations->items[triangulations->count] &&
//                     triangulation_get_next_point(t + 1, glyph, FALSE) == sweep_vtx)
//                 {
//                     /* point also on bottom outline of higher triangulation */
//                     struct triangulation *t2 = t + 1;
//                     hr = triangulation_add_point(&t2, triangulations, sweep_idx, FALSE);
//                     if (hr != S_OK) return hr;
//
//                     t->merging = TRUE;
//                     t2->merging = TRUE;
//                 }
//                 on_top_outline = TRUE;
//             }
//
//             if (t->merging && !t->last_on_top)
//                 bottom_next = triangulation_get_next_point(t - 1, glyph, FALSE);
//             else
//                 bottom_next = triangulation_get_next_point(t, glyph, FALSE);
//             if (sweep_vtx == bottom_next)
//             {
//                 if (t->merging && !t->last_on_top)
//                     t--;
//                 if (on_top_outline) {
//                     /* outline finished */
//                     remove_triangulation(triangulations, t);
//                     break;
//                 }
//
//                 hr = triangulation_add_point(&t, triangulations, sweep_idx, FALSE);
//                 if (hr != S_OK) return hr;
//
//                 if (t > triangulations->items &&
//                     triangulation_get_next_point(t - 1, glyph, TRUE) == sweep_vtx)
//                 {
//                     struct triangulation *t2 = t - 1;
//                     /* point also on top outline of lower triangulation */
//                     hr = triangulation_add_point(&t2, triangulations, sweep_idx, TRUE);
//                     if (hr != S_OK) return hr;
//                     t = t2 + 1; /* t may be invalidated by triangulation merging */
//
//                     t->merging = TRUE;
//                     t2->merging = TRUE;
//                 }
//                 break;
//             }
//             if (on_top_outline)
//                 break;
//
//             if (t->last_on_top) {
//                 top_idx = t->vertex_stack.items[t->vertex_stack.count - 1];
//                 bottom_idx = t->vertex_stack.items[0];
//             } else {
//                 top_idx = t->vertex_stack.items[0];
//                 bottom_idx = t->vertex_stack.items[t->vertex_stack.count - 1];
//             }
//
//             /* check if the point is inside or outside this polygon */
//             if (get_line_to_point_y_distance(get_ordered_vertex(glyph, top_idx),
//                                              top_next, sweep_vtx) > 0)
//             { /* above */
//                 start = current + 1;
//             } else if (get_line_to_point_y_distance(get_ordered_vertex(glyph, bottom_idx),
//                                                     bottom_next, sweep_vtx) < 0)
//             { /* below */
//                 end = current;
//             } else if (t->merging) {
//                 /* inside, so cancel merging */
//                 struct triangulation *t2 = t->last_on_top ? t + 1 : t - 1;
//                 t->merging = FALSE;
//                 t2->merging = FALSE;
//                 hr = triangulation_add_point(&t, triangulations, sweep_idx, t->last_on_top);
//                 if (hr != S_OK) return hr;
//                 hr = triangulation_add_point(&t2, triangulations, sweep_idx, t2->last_on_top);
//                 if (hr != S_OK) return hr;
//                 break;
//             } else {
//                 /* inside, so split polygon into two monotone parts */
//                 struct triangulation *t2 = add_triangulation(triangulations);
//                 if (!t2) return E_OUTOFMEMORY;
//                 MoveMemory(t + 1, t, (char*)(t2 + 1) - (char*)t);
//                 if (t->last_on_top) {
//                     t2 = t + 1;
//                 } else {
//                     t2 = t;
//                     t++;
//                 }
//
//                 ZeroMemory(&t2->vertex_stack, sizeof(t2->vertex_stack));
//                 hr = add_vertex_index(&t2->vertex_stack, t->vertex_stack.items[t->vertex_stack.count - 1]);
//                 if (hr != S_OK) return hr;
//                 hr = add_vertex_index(&t2->vertex_stack, sweep_idx);
//                 if (hr != S_OK) return hr;
//                 t2->last_on_top = !t->last_on_top;
//
//                 hr = triangulation_add_point(&t, triangulations, sweep_idx, t->last_on_top);
//                 if (hr != S_OK) return hr;
//                 break;
//             }
//         }
//         if (start >= end)
//         {
//             struct triangulation *t;
//             struct triangulation *t2 = add_triangulation(triangulations);
//             if (!t2) return E_OUTOFMEMORY;
//             t = &triangulations->items[start];
//             MoveMemory(t + 1, t, (char*)(t2 + 1) - (char*)t);
//             ZeroMemory(t, sizeof(*t));
//             hr = add_vertex_index(&t->vertex_stack, sweep_idx);
//             if (hr != S_OK) return hr;
//         }
//     }
//     return S_OK;
// }
//
// HRESULT WINAPI D3DXCreateTextW(struct IDirect3DDevice9 *device, HDC hdc, const WCHAR *text, float deviation,
//         float extrusion, struct ID3DXMesh **mesh_ptr, struct ID3DXBuffer **adjacency, GLYPHMETRICSFLOAT *glyphmetrics)
// {
//     HRESULT hr;
//     ID3DXMesh *mesh = NULL;
//     DWORD nb_vertices, nb_faces;
//     DWORD nb_front_faces, nb_corners, nb_outline_points;
//     struct vertex *vertices = NULL;
//     face *faces = NULL;
//     int textlen = 0;
//     float offset_x;
//     LOGFONTW lf;
//     OUTLINETEXTMETRICW otm;
//     HFONT font = NULL, oldfont = NULL;
//     const MAT2 identity = {{0, 1}, {0, 0}, {0, 0}, {0, 1}};
//     void *raw_outline = NULL;
//     int bufsize = 0;
//     struct glyphinfo *glyphs = NULL;
//     GLYPHMETRICS gm;
//     struct triangulation_array triangulations = {0, 0, NULL};
//     int i;
//     struct vertex *vertex_ptr;
//     face *face_ptr;
//     float max_deviation_sq;
//     const struct cos_table cos_table = {
//         cosf(D3DXToRadian(0.5f)),
//         cosf(D3DXToRadian(45.0f)),
//         cosf(D3DXToRadian(90.0f)),
//     };
//     int f1, f2;
//
//     TRACE("(%p, %p, %s, %f, %f, %p, %p, %p)\n", device, hdc,
//           debugstr_w(text), deviation, extrusion, mesh_ptr, adjacency, glyphmetrics);
//
//     if (!device || !hdc || !text || !*text || deviation < 0.0f || extrusion < 0.0f || !mesh_ptr)
//         return D3DERR_INVALIDCALL;
//
//     if (adjacency)
//     {
//         FIXME("Case of adjacency != NULL not implemented.\n");
//         return E_NOTIMPL;
//     }
//
//     if (!GetObjectW(GetCurrentObject(hdc, OBJ_FONT), sizeof(lf), &lf) ||
//         !GetOutlineTextMetricsW(hdc, sizeof(otm), &otm))
//     {
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (deviation == 0.0f)
//         deviation = 1.0f / otm.otmEMSquare;
//     max_deviation_sq = deviation * deviation;
//
//     lf.lfHeight = otm.otmEMSquare;
//     lf.lfWidth = 0;
//     font = CreateFontIndirectW(&lf);
//     if (!font) {
//         hr = E_OUTOFMEMORY;
//         goto error;
//     }
//     oldfont = SelectObject(hdc, font);
//
//     textlen = lstrlenW(text);
//     for (i = 0; i < textlen; i++)
//     {
//         int datasize = GetGlyphOutlineW(hdc, text[i], GGO_NATIVE, &gm, 0, NULL, &identity);
//         if (datasize < 0)
//             return D3DERR_INVALIDCALL;
//         if (bufsize < datasize)
//             bufsize = datasize;
//     }
//     if (!bufsize) { /* e.g. text == " " */
//         hr = D3DERR_INVALIDCALL;
//         goto error;
//     }
//
//     glyphs = calloc(textlen, sizeof(*glyphs));
//     raw_outline = malloc(bufsize);
//     if (!glyphs || !raw_outline) {
//         hr = E_OUTOFMEMORY;
//         goto error;
//     }
//
//     offset_x = 0.0f;
//     for (i = 0; i < textlen; i++)
//     {
//         /* get outline points from data returned from GetGlyphOutline */
//         int datasize;
//
//         glyphs[i].offset_x = offset_x;
//
//         datasize = GetGlyphOutlineW(hdc, text[i], GGO_NATIVE, &gm, bufsize, raw_outline, &identity);
//         hr = create_outline(&glyphs[i], raw_outline, datasize,
//                             max_deviation_sq, otm.otmEMSquare, &cos_table);
//         if (hr != S_OK) goto error;
//
//         triangulations.glyph = &glyphs[i];
//         hr = triangulate(&triangulations);
//         if (hr != S_OK) goto error;
//         if (triangulations.count) {
//             ERR("%d incomplete triangulations of glyph (%u).\n", triangulations.count, text[i]);
//             triangulations.count = 0;
//         }
//
//         if (glyphmetrics)
//         {
//             glyphmetrics[i].gmfBlackBoxX = gm.gmBlackBoxX / (float)otm.otmEMSquare;
//             glyphmetrics[i].gmfBlackBoxY = gm.gmBlackBoxY / (float)otm.otmEMSquare;
//             glyphmetrics[i].gmfptGlyphOrigin.x = gm.gmptGlyphOrigin.x / (float)otm.otmEMSquare;
//             glyphmetrics[i].gmfptGlyphOrigin.y = gm.gmptGlyphOrigin.y / (float)otm.otmEMSquare;
//             glyphmetrics[i].gmfCellIncX = gm.gmCellIncX / (float)otm.otmEMSquare;
//             glyphmetrics[i].gmfCellIncY = gm.gmCellIncY / (float)otm.otmEMSquare;
//         }
//         offset_x += gm.gmCellIncX / (float)otm.otmEMSquare;
//     }
//
//     /* corner points need an extra vertex for the different side faces normals */
//     nb_corners = 0;
//     nb_outline_points = 0;
//     nb_front_faces = 0;
//     for (i = 0; i < textlen; i++)
//     {
//         int j;
//         nb_outline_points += glyphs[i].ordered_vertices.count;
//         nb_front_faces += glyphs[i].faces.count;
//         for (j = 0; j < glyphs[i].outlines.count; j++)
//         {
//             int k;
//             struct outline *outline = &glyphs[i].outlines.items[j];
//             nb_corners++; /* first outline point always repeated as a corner */
//             for (k = 1; k < outline->count; k++)
//                 if (outline->items[k].corner)
//                     nb_corners++;
//         }
//     }
//
//     nb_vertices = (nb_outline_points + nb_corners) * 2 + nb_outline_points * 2;
//     nb_faces = nb_outline_points * 2 + nb_front_faces * 2;
//
//
//     hr = D3DXCreateMeshFVF(nb_faces, nb_vertices, D3DXMESH_MANAGED,
//                            D3DFVF_XYZ | D3DFVF_NORMAL, device, &mesh);
//     if (FAILED(hr))
//         goto error;
//
//     if (FAILED(hr = mesh->lpVtbl->LockVertexBuffer(mesh, 0, (void **)&vertices)))
//         goto error;
//
//     if (FAILED(hr = mesh->lpVtbl->LockIndexBuffer(mesh, 0, (void **)&faces)))
//         goto error;
//
//     /* convert 2D vertices and faces into 3D mesh */
//     vertex_ptr = vertices;
//     face_ptr = faces;
//     if (extrusion == 0.0f) {
//         f1 = 1;
//         f2 = 2;
//     } else {
//         f1 = 2;
//         f2 = 1;
//     }
//     for (i = 0; i < textlen; i++)
//     {
//         int j;
//         int count;
//         struct vertex *back_vertices;
//         face *back_faces;
//
//         /* side vertices and faces */
//         for (j = 0; j < glyphs[i].outlines.count; j++)
//         {
//             struct vertex *outline_vertices = vertex_ptr;
//             struct outline *outline = &glyphs[i].outlines.items[j];
//             int k;
//             struct point2d *prevpt = &outline->items[outline->count - 1];
//             struct point2d *pt = &outline->items[0];
//
//             for (k = 1; k <= outline->count; k++)
//             {
//                 struct vertex vtx;
//                 struct point2d *nextpt = &outline->items[k % outline->count];
//                 WORD vtx_idx = vertex_ptr - vertices;
//                 D3DXVECTOR2 vec;
//
//                 if (pt->corner == POINTTYPE_CURVE_START)
//                     D3DXVec2Subtract(&vec, &pt->pos, &prevpt->pos);
//                 else if (pt->corner)
//                     D3DXVec2Subtract(&vec, &nextpt->pos, &pt->pos);
//                 else
//                     D3DXVec2Subtract(&vec, &nextpt->pos, &prevpt->pos);
//                 D3DXVec2Normalize(&vec, &vec);
//                 vtx.normal.x = -vec.y;
//                 vtx.normal.y = vec.x;
//                 vtx.normal.z = 0;
//
//                 vtx.position.x = pt->pos.x + glyphs[i].offset_x;
//                 vtx.position.y = pt->pos.y;
//                 vtx.position.z = 0;
//                 *vertex_ptr++ = vtx;
//
//                 vtx.position.z = -extrusion;
//                 *vertex_ptr++ = vtx;
//
//                 vtx.position.x = nextpt->pos.x + glyphs[i].offset_x;
//                 vtx.position.y = nextpt->pos.y;
//                 if (pt->corner && nextpt->corner && nextpt->corner != POINTTYPE_CURVE_END) {
//                     vtx.position.z = -extrusion;
//                     *vertex_ptr++ = vtx;
//                     vtx.position.z = 0;
//                     *vertex_ptr++ = vtx;
//
//                     (*face_ptr)[0] = vtx_idx;
//                     (*face_ptr)[1] = vtx_idx + 2;
//                     (*face_ptr)[2] = vtx_idx + 1;
//                     face_ptr++;
//
//                     (*face_ptr)[0] = vtx_idx;
//                     (*face_ptr)[1] = vtx_idx + 3;
//                     (*face_ptr)[2] = vtx_idx + 2;
//                     face_ptr++;
//                 } else {
//                     if (nextpt->corner) {
//                         if (nextpt->corner == POINTTYPE_CURVE_END) {
//                             D3DXVECTOR2 *nextpt2 = &outline->items[(k + 1) % outline->count].pos;
//                             D3DXVec2Subtract(&vec, nextpt2, &nextpt->pos);
//                         } else {
//                             D3DXVec2Subtract(&vec, &nextpt->pos, &pt->pos);
//                         }
//                         D3DXVec2Normalize(&vec, &vec);
//                         vtx.normal.x = -vec.y;
//                         vtx.normal.y = vec.x;
//
//                         vtx.position.z = 0;
//                         *vertex_ptr++ = vtx;
//                         vtx.position.z = -extrusion;
//                         *vertex_ptr++ = vtx;
//                     }
//
//                     (*face_ptr)[0] = vtx_idx;
//                     (*face_ptr)[1] = vtx_idx + 3;
//                     (*face_ptr)[2] = vtx_idx + 1;
//                     face_ptr++;
//
//                     (*face_ptr)[0] = vtx_idx;
//                     (*face_ptr)[1] = vtx_idx + 2;
//                     (*face_ptr)[2] = vtx_idx + 3;
//                     face_ptr++;
//                 }
//
//                 prevpt = pt;
//                 pt = nextpt;
//             }
//             if (!pt->corner) {
//                 *vertex_ptr++ = *outline_vertices++;
//                 *vertex_ptr++ = *outline_vertices++;
//             }
//         }
//
//         /* back vertices and faces */
//         back_faces = face_ptr;
//         back_vertices = vertex_ptr;
//         for (j = 0; j < glyphs[i].ordered_vertices.count; j++)
//         {
//             D3DXVECTOR2 *pt = get_ordered_vertex(&glyphs[i], j);
//             vertex_ptr->position.x = pt->x + glyphs[i].offset_x;
//             vertex_ptr->position.y = pt->y;
//             vertex_ptr->position.z = 0;
//             vertex_ptr->normal.x = 0;
//             vertex_ptr->normal.y = 0;
//             vertex_ptr->normal.z = 1;
//             vertex_ptr++;
//         }
//         count = back_vertices - vertices;
//         for (j = 0; j < glyphs[i].faces.count; j++)
//         {
//             face *f = &glyphs[i].faces.items[j];
//             (*face_ptr)[0] = (*f)[0] + count;
//             (*face_ptr)[1] = (*f)[1] + count;
//             (*face_ptr)[2] = (*f)[2] + count;
//             face_ptr++;
//         }
//
//         /* front vertices and faces */
//         j = count = vertex_ptr - back_vertices;
//         while (j--)
//         {
//             vertex_ptr->position.x = back_vertices->position.x;
//             vertex_ptr->position.y = back_vertices->position.y;
//             vertex_ptr->position.z = -extrusion;
//             vertex_ptr->normal.x = 0;
//             vertex_ptr->normal.y = 0;
//             vertex_ptr->normal.z = extrusion == 0.0f ? 1.0f : -1.0f;
//             vertex_ptr++;
//             back_vertices++;
//         }
//         j = face_ptr - back_faces;
//         while (j--)
//         {
//             (*face_ptr)[0] = (*back_faces)[0] + count;
//             (*face_ptr)[1] = (*back_faces)[f1] + count;
//             (*face_ptr)[2] = (*back_faces)[f2] + count;
//             face_ptr++;
//             back_faces++;
//         }
//     }
//
//     *mesh_ptr = mesh;
//     hr = D3D_OK;
// error:
//     if (mesh) {
//         if (faces) mesh->lpVtbl->UnlockIndexBuffer(mesh);
//         if (vertices) mesh->lpVtbl->UnlockVertexBuffer(mesh);
//         if (hr != D3D_OK) mesh->lpVtbl->Release(mesh);
//     }
//     if (glyphs) {
//         for (i = 0; i < textlen; i++)
//         {
//             int j;
//             for (j = 0; j < glyphs[i].outlines.count; j++)
//                 free(glyphs[i].outlines.items[j].items);
//             free(glyphs[i].outlines.items);
//             free(glyphs[i].faces.items);
//             free(glyphs[i].ordered_vertices.items);
//         }
//         free(glyphs);
//     }
//     if (triangulations.items) {
//         int i;
//         for (i = 0; i < triangulations.count; i++)
//             free(triangulations.items[i].vertex_stack.items);
//         free(triangulations.items);
//     }
//     free(raw_outline);
//     if (oldfont) SelectObject(hdc, oldfont);
//     if (font) DeleteObject(font);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXValidMesh(ID3DXMesh *mesh, const DWORD *adjacency, ID3DXBuffer **errors_and_warnings)
// {
//     FIXME("mesh %p, adjacency %p, errors_and_warnings %p stub.\n", mesh, adjacency, errors_and_warnings);
//
//     return E_NOTIMPL;
// }
//
// static BOOL weld_float1(void *to, void *from, FLOAT epsilon)
// {
//     FLOAT *v1 = to;
//     FLOAT *v2 = from;
//
//     if (fabsf(*v1 - *v2) <= epsilon)
//     {
//         *v1 = *v2;
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_float2(void *to, void *from, FLOAT epsilon)
// {
//     D3DXVECTOR2 *v1 = to;
//     D3DXVECTOR2 *v2 = from;
//     FLOAT diff_x = fabsf(v1->x - v2->x);
//     FLOAT diff_y = fabsf(v1->y - v2->y);
//     FLOAT max_abs_diff = max(diff_x, diff_y);
//
//     if (max_abs_diff <= epsilon)
//     {
//         memcpy(to, from, sizeof(D3DXVECTOR2));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_float3(void *to, void *from, FLOAT epsilon)
// {
//     D3DXVECTOR3 *v1 = to;
//     D3DXVECTOR3 *v2 = from;
//     FLOAT diff_x = fabsf(v1->x - v2->x);
//     FLOAT diff_y = fabsf(v1->y - v2->y);
//     FLOAT diff_z = fabsf(v1->z - v2->z);
//     FLOAT max_abs_diff = max(diff_x, diff_y);
//     max_abs_diff = max(diff_z, max_abs_diff);
//
//     if (max_abs_diff <= epsilon)
//     {
//         memcpy(to, from, sizeof(D3DXVECTOR3));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_float4(void *to, void *from, FLOAT epsilon)
// {
//     D3DXVECTOR4 *v1 = to;
//     D3DXVECTOR4 *v2 = from;
//     FLOAT diff_x = fabsf(v1->x - v2->x);
//     FLOAT diff_y = fabsf(v1->y - v2->y);
//     FLOAT diff_z = fabsf(v1->z - v2->z);
//     FLOAT diff_w = fabsf(v1->w - v2->w);
//     FLOAT max_abs_diff = max(diff_x, diff_y);
//     max_abs_diff = max(diff_z, max_abs_diff);
//     max_abs_diff = max(diff_w, max_abs_diff);
//
//     if (max_abs_diff <= epsilon)
//     {
//         memcpy(to, from, sizeof(D3DXVECTOR4));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_ubyte4(void *to, void *from, FLOAT epsilon)
// {
//     BYTE *b1 = to;
//     BYTE *b2 = from;
//     BYTE truncated_epsilon = (BYTE)epsilon;
//     BYTE diff_x = b1[0] > b2[0] ? b1[0] - b2[0] : b2[0] - b1[0];
//     BYTE diff_y = b1[1] > b2[1] ? b1[1] - b2[1] : b2[1] - b1[1];
//     BYTE diff_z = b1[2] > b2[2] ? b1[2] - b2[2] : b2[2] - b1[2];
//     BYTE diff_w = b1[3] > b2[3] ? b1[3] - b2[3] : b2[3] - b1[3];
//     BYTE max_diff = max(diff_x, diff_y);
//     max_diff = max(diff_z, max_diff);
//     max_diff = max(diff_w, max_diff);
//
//     if (max_diff <= truncated_epsilon)
//     {
//         memcpy(to, from, 4 * sizeof(BYTE));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_ubyte4n(void *to, void *from, FLOAT epsilon)
// {
//     return weld_ubyte4(to, from, epsilon * UCHAR_MAX);
// }
//
// static BOOL weld_d3dcolor(void *to, void *from, FLOAT epsilon)
// {
//     return weld_ubyte4n(to, from, epsilon);
// }
//
// static BOOL weld_short2(void *to, void *from, FLOAT epsilon)
// {
//     SHORT *s1 = to;
//     SHORT *s2 = from;
//     SHORT truncated_epsilon = (SHORT)epsilon;
//     SHORT diff_x = abs(s1[0] - s2[0]);
//     SHORT diff_y = abs(s1[1] - s2[1]);
//     SHORT max_abs_diff = max(diff_x, diff_y);
//
//     if (max_abs_diff <= truncated_epsilon)
//     {
//         memcpy(to, from, 2 * sizeof(SHORT));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_short2n(void *to, void *from, FLOAT epsilon)
// {
//     return weld_short2(to, from, epsilon * SHRT_MAX);
// }
//
// static BOOL weld_short4(void *to, void *from, FLOAT epsilon)
// {
//     SHORT *s1 = to;
//     SHORT *s2 = from;
//     SHORT truncated_epsilon = (SHORT)epsilon;
//     SHORT diff_x = abs(s1[0] - s2[0]);
//     SHORT diff_y = abs(s1[1] - s2[1]);
//     SHORT diff_z = abs(s1[2] - s2[2]);
//     SHORT diff_w = abs(s1[3] - s2[3]);
//     SHORT max_abs_diff = max(diff_x, diff_y);
//     max_abs_diff = max(diff_z, max_abs_diff);
//     max_abs_diff = max(diff_w, max_abs_diff);
//
//     if (max_abs_diff <= truncated_epsilon)
//     {
//         memcpy(to, from, 4 * sizeof(SHORT));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_short4n(void *to, void *from, FLOAT epsilon)
// {
//     return weld_short4(to, from, epsilon * SHRT_MAX);
// }
//
// static BOOL weld_ushort2n(void *to, void *from, FLOAT epsilon)
// {
//     USHORT *s1 = to;
//     USHORT *s2 = from;
//     USHORT scaled_epsilon = (USHORT)(epsilon * USHRT_MAX);
//     USHORT diff_x = s1[0] > s2[0] ? s1[0] - s2[0] : s2[0] - s1[0];
//     USHORT diff_y = s1[1] > s2[1] ? s1[1] - s2[1] : s2[1] - s1[1];
//     USHORT max_diff = max(diff_x, diff_y);
//
//     if (max_diff <= scaled_epsilon)
//     {
//         memcpy(to, from, 2 * sizeof(USHORT));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_ushort4n(void *to, void *from, FLOAT epsilon)
// {
//     USHORT *s1 = to;
//     USHORT *s2 = from;
//     USHORT scaled_epsilon = (USHORT)(epsilon * USHRT_MAX);
//     USHORT diff_x = s1[0] > s2[0] ? s1[0] - s2[0] : s2[0] - s1[0];
//     USHORT diff_y = s1[1] > s2[1] ? s1[1] - s2[1] : s2[1] - s1[1];
//     USHORT diff_z = s1[2] > s2[2] ? s1[2] - s2[2] : s2[2] - s1[2];
//     USHORT diff_w = s1[3] > s2[3] ? s1[3] - s2[3] : s2[3] - s1[3];
//     USHORT max_diff = max(diff_x, diff_y);
//     max_diff = max(diff_z, max_diff);
//     max_diff = max(diff_w, max_diff);
//
//     if (max_diff <= scaled_epsilon)
//     {
//         memcpy(to, from, 4 * sizeof(USHORT));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// struct udec3
// {
//     UINT x;
//     UINT y;
//     UINT z;
//     UINT w;
// };
//
// static struct udec3 dword_to_udec3(DWORD d)
// {
//     struct udec3 v;
//
//     v.x = d & 0x3ff;
//     v.y = (d & 0xffc00) >> 10;
//     v.z = (d & 0x3ff00000) >> 20;
//     v.w = (d & 0xc0000000) >> 30;
//
//     return v;
// }
//
// static BOOL weld_udec3(void *to, void *from, FLOAT epsilon)
// {
//     DWORD *d1 = to;
//     DWORD *d2 = from;
//     struct udec3 v1 = dword_to_udec3(*d1);
//     struct udec3 v2 = dword_to_udec3(*d2);
//     UINT truncated_epsilon = (UINT)epsilon;
//     UINT diff_x = v1.x > v2.x ? v1.x - v2.x : v2.x - v1.x;
//     UINT diff_y = v1.y > v2.y ? v1.y - v2.y : v2.y - v1.y;
//     UINT diff_z = v1.z > v2.z ? v1.z - v2.z : v2.z - v1.z;
//     UINT diff_w = v1.w > v2.w ? v1.w - v2.w : v2.w - v1.w;
//     UINT max_diff = max(diff_x, diff_y);
//     max_diff = max(diff_z, max_diff);
//     max_diff = max(diff_w, max_diff);
//
//     if (max_diff <= truncated_epsilon)
//     {
//         memcpy(to, from, sizeof(DWORD));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// struct dec3n
// {
//     INT x;
//     INT y;
//     INT z;
//     INT w;
// };
//
// static struct dec3n dword_to_dec3n(DWORD d)
// {
//     struct dec3n v;
//
//     v.x = d & 0x3ff;
//     v.y = (d & 0xffc00) >> 10;
//     v.z = (d & 0x3ff00000) >> 20;
//     v.w = (d & 0xc0000000) >> 30;
//
//     return v;
// }
//
// static BOOL weld_dec3n(void *to, void *from, FLOAT epsilon)
// {
//     const UINT MAX_DEC3N = 511;
//     DWORD *d1 = to;
//     DWORD *d2 = from;
//     struct dec3n v1 = dword_to_dec3n(*d1);
//     struct dec3n v2 = dword_to_dec3n(*d2);
//     INT scaled_epsilon = (INT)(epsilon * MAX_DEC3N);
//     INT diff_x = abs(v1.x - v2.x);
//     INT diff_y = abs(v1.y - v2.y);
//     INT diff_z = abs(v1.z - v2.z);
//     INT diff_w = abs(v1.w - v2.w);
//     INT max_abs_diff = max(diff_x, diff_y);
//     max_abs_diff = max(diff_z, max_abs_diff);
//     max_abs_diff = max(diff_w, max_abs_diff);
//
//     if (max_abs_diff <= scaled_epsilon)
//     {
//         memcpy(to, from, sizeof(DWORD));
//
//         return TRUE;
//     }
//
//     return FALSE;
// }
//
// static BOOL weld_float16_2(void *to, void *from, FLOAT epsilon)
// {
//     D3DXFLOAT16 *v1_float16 = to;
//     D3DXFLOAT16 *v2_float16 = from;
//     FLOAT diff_x;
//     FLOAT diff_y;
//     FLOAT max_abs_diff;
// #define NUM_ELEM 2
//     FLOAT v1[NUM_ELEM];
//     FLOAT v2[NUM_ELEM];
//
//     D3DXFloat16To32Array(v1, v1_float16, NUM_ELEM);
//     D3DXFloat16To32Array(v2, v2_float16, NUM_ELEM);
//
//     diff_x = fabsf(v1[0] - v2[0]);
//     diff_y = fabsf(v1[1] - v2[1]);
//     max_abs_diff = max(diff_x, diff_y);
//
//     if (max_abs_diff <= epsilon)
//     {
//         memcpy(to, from, NUM_ELEM * sizeof(D3DXFLOAT16));
//
//         return TRUE;
//     }
//
//     return FALSE;
// #undef NUM_ELEM
// }
//
// static BOOL weld_float16_4(void *to, void *from, FLOAT epsilon)
// {
//     D3DXFLOAT16 *v1_float16 = to;
//     D3DXFLOAT16 *v2_float16 = from;
//     FLOAT diff_x;
//     FLOAT diff_y;
//     FLOAT diff_z;
//     FLOAT diff_w;
//     FLOAT max_abs_diff;
// #define NUM_ELEM 4
//     FLOAT v1[NUM_ELEM];
//     FLOAT v2[NUM_ELEM];
//
//     D3DXFloat16To32Array(v1, v1_float16, NUM_ELEM);
//     D3DXFloat16To32Array(v2, v2_float16, NUM_ELEM);
//
//     diff_x = fabsf(v1[0] - v2[0]);
//     diff_y = fabsf(v1[1] - v2[1]);
//     diff_z = fabsf(v1[2] - v2[2]);
//     diff_w = fabsf(v1[3] - v2[3]);
//     max_abs_diff = max(diff_x, diff_y);
//     max_abs_diff = max(diff_z, max_abs_diff);
//     max_abs_diff = max(diff_w, max_abs_diff);
//
//     if (max_abs_diff <= epsilon)
//     {
//         memcpy(to, from, NUM_ELEM * sizeof(D3DXFLOAT16));
//
//         return TRUE;
//     }
//
//     return FALSE;
// #undef NUM_ELEM
// }
//
// /* Sets the vertex components to the same value if they are within epsilon. */
// static BOOL weld_component(void *to, void *from, D3DDECLTYPE type, FLOAT epsilon)
// {
//     /* Quiet FIXMEs as this is in a loop with potentially thousand of iterations. */
//     BOOL fixme_once_unused = FALSE;
//     BOOL fixme_once_unknown = FALSE;
//
//     switch (type)
//     {
//         case D3DDECLTYPE_FLOAT1:
//             return weld_float1(to, from, epsilon);
//
//         case D3DDECLTYPE_FLOAT2:
//             return weld_float2(to, from, epsilon);
//
//         case D3DDECLTYPE_FLOAT3:
//             return weld_float3(to, from, epsilon);
//
//         case D3DDECLTYPE_FLOAT4:
//             return weld_float4(to, from, epsilon);
//
//         case D3DDECLTYPE_D3DCOLOR:
//             return weld_d3dcolor(to, from, epsilon);
//
//         case D3DDECLTYPE_UBYTE4:
//             return weld_ubyte4(to, from, epsilon);
//
//         case D3DDECLTYPE_SHORT2:
//             return weld_short2(to, from, epsilon);
//
//         case D3DDECLTYPE_SHORT4:
//             return weld_short4(to, from, epsilon);
//
//         case D3DDECLTYPE_UBYTE4N:
//             return weld_ubyte4n(to, from, epsilon);
//
//         case D3DDECLTYPE_SHORT2N:
//             return weld_short2n(to, from, epsilon);
//
//         case D3DDECLTYPE_SHORT4N:
//             return weld_short4n(to, from, epsilon);
//
//         case D3DDECLTYPE_USHORT2N:
//             return weld_ushort2n(to, from, epsilon);
//
//         case D3DDECLTYPE_USHORT4N:
//             return weld_ushort4n(to, from, epsilon);
//
//         case D3DDECLTYPE_UDEC3:
//             return weld_udec3(to, from, epsilon);
//
//         case D3DDECLTYPE_DEC3N:
//             return weld_dec3n(to, from, epsilon);
//
//         case D3DDECLTYPE_FLOAT16_2:
//             return weld_float16_2(to, from, epsilon);
//
//         case D3DDECLTYPE_FLOAT16_4:
//             return weld_float16_4(to, from, epsilon);
//
//         case D3DDECLTYPE_UNUSED:
//             if (!fixme_once_unused++)
//                 FIXME("D3DDECLTYPE_UNUSED welding not implemented.\n");
//             break;
//
//         default:
//             if (!fixme_once_unknown++)
//                 FIXME("Welding of unknown declaration type %d is not implemented.\n", type);
//             break;
//     }
//
//     return FALSE;
// }
//
// static FLOAT get_component_epsilon(const D3DVERTEXELEMENT9 *decl_ptr, const D3DXWELDEPSILONS *epsilons)
// {
//     FLOAT epsilon = 0.0f;
//     /* Quiet FIXMEs as this is in a loop with potentially thousand of iterations. */
//     static BOOL fixme_once_blendindices = FALSE;
//     static BOOL fixme_once_positiont = FALSE;
//     static BOOL fixme_once_fog = FALSE;
//     static BOOL fixme_once_depth = FALSE;
//     static BOOL fixme_once_sample = FALSE;
//     static BOOL fixme_once_unknown = FALSE;
//
//     switch (decl_ptr->Usage)
//     {
//         case D3DDECLUSAGE_POSITION:
//             epsilon = epsilons->Position;
//             break;
//         case D3DDECLUSAGE_BLENDWEIGHT:
//             epsilon = epsilons->BlendWeights;
//             break;
//         case D3DDECLUSAGE_NORMAL:
//             epsilon = epsilons->Normals;
//             break;
//         case D3DDECLUSAGE_PSIZE:
//             epsilon = epsilons->PSize;
//             break;
//         case D3DDECLUSAGE_TEXCOORD:
//         {
//             BYTE usage_index = decl_ptr->UsageIndex;
//             if (usage_index > 7)
//                 usage_index = 7;
//             epsilon = epsilons->Texcoords[usage_index];
//             break;
//         }
//         case D3DDECLUSAGE_TANGENT:
//             epsilon = epsilons->Tangent;
//             break;
//         case D3DDECLUSAGE_BINORMAL:
//             epsilon = epsilons->Binormal;
//             break;
//         case D3DDECLUSAGE_TESSFACTOR:
//             epsilon = epsilons->TessFactor;
//             break;
//         case D3DDECLUSAGE_COLOR:
//             if (decl_ptr->UsageIndex == 0)
//                 epsilon = epsilons->Diffuse;
//             else if (decl_ptr->UsageIndex == 1)
//                 epsilon = epsilons->Specular;
//             else
//                 epsilon = 1e-6f;
//             break;
//         case D3DDECLUSAGE_BLENDINDICES:
//             if (!fixme_once_blendindices++)
//                 FIXME("D3DDECLUSAGE_BLENDINDICES welding not implemented.\n");
//             break;
//         case D3DDECLUSAGE_POSITIONT:
//             if (!fixme_once_positiont++)
//                 FIXME("D3DDECLUSAGE_POSITIONT welding not implemented.\n");
//             break;
//         case D3DDECLUSAGE_FOG:
//             if (!fixme_once_fog++)
//                 FIXME("D3DDECLUSAGE_FOG welding not implemented.\n");
//             break;
//         case D3DDECLUSAGE_DEPTH:
//             if (!fixme_once_depth++)
//                 FIXME("D3DDECLUSAGE_DEPTH welding not implemented.\n");
//             break;
//         case D3DDECLUSAGE_SAMPLE:
//             if (!fixme_once_sample++)
//                 FIXME("D3DDECLUSAGE_SAMPLE welding not implemented.\n");
//             break;
//         default:
//             if (!fixme_once_unknown++)
//                 FIXME("Unknown usage %x\n", decl_ptr->Usage);
//             break;
//     }
//
//     return epsilon;
// }
//
// /* Helper function for reading a 32-bit index buffer. */
// static inline DWORD read_ib(void *index_buffer, BOOL indices_are_32bit,
//                             DWORD index)
// {
//     if (indices_are_32bit)
//     {
//         DWORD *indices = index_buffer;
//         return indices[index];
//     }
//     else
//     {
//         WORD *indices = index_buffer;
//         return indices[index];
//     }
// }
//
// /* Helper function for writing to a 32-bit index buffer. */
// static inline void write_ib(void *index_buffer, BOOL indices_are_32bit,
//                             DWORD index, DWORD value)
// {
//     if (indices_are_32bit)
//     {
//         DWORD *indices = index_buffer;
//         indices[index] = value;
//     }
//     else
//     {
//         WORD *indices = index_buffer;
//         indices[index] = value;
//     }
// }
//
// /*************************************************************************
//  * D3DXWeldVertices    (D3DX9_36.@)
//  *
//  * Welds together similar vertices. The similarity between vert-
//  * ices can be the position and other components such as
//  * normal and color.
//  *
//  * PARAMS
//  *   mesh             [I] Mesh which vertices will be welded together.
//  *   flags            [I] D3DXWELDEPSILONSFLAGS specifying how to weld.
//  *   epsilons         [I] How similar a component needs to be for welding.
//  *   adjacency        [I] Which faces are adjacent to other faces.
//  *   adjacency_out    [O] Updated adjacency after welding.
//  *   face_remap_out   [O] Which faces the old faces have been mapped to.
//  *   vertex_remap_out [O] Which vertices the old vertices have been mapped to.
//  *
//  * RETURNS
//  *   Success: D3D_OK.
//  *   Failure: D3DERR_INVALIDCALL, E_OUTOFMEMORY.
//  *
//  * BUGS
//  *   Attribute sorting not implemented.
//  *
//  */
// HRESULT WINAPI D3DXWeldVertices(ID3DXMesh *mesh, DWORD flags, const D3DXWELDEPSILONS *epsilons,
//         const DWORD *adjacency, DWORD *adjacency_out, DWORD *face_remap_out, ID3DXBuffer **vertex_remap_out)
// {
//     DWORD *adjacency_generated = NULL;
//     const DWORD *adjacency_ptr;
//     DWORD *attributes = NULL;
//     const FLOAT DEFAULT_EPSILON = 1.0e-6f;
//     HRESULT hr;
//     DWORD i;
//     void *indices = NULL;
//     BOOL indices_are_32bit = mesh->lpVtbl->GetOptions(mesh) & D3DXMESH_32BIT;
//     DWORD optimize_flags;
//     DWORD *point_reps = NULL;
//     struct d3dx9_mesh *This = impl_from_ID3DXMesh(mesh);
//     DWORD *vertex_face_map = NULL;
//     BYTE *vertices = NULL;
//
//     TRACE("mesh %p, flags %#lx, epsilons %p, adjacency %p, adjacency_out %p, face_remap_out %p, "
//             "vertex_remap_out %p.\n",
//             mesh, flags, epsilons, adjacency, adjacency_out, face_remap_out, vertex_remap_out);
//
//     if (flags == 0)
//     {
//         WARN("No flags are undefined. Using D3DXWELDEPSILONS_WELDPARTIALMATCHES instead.\n");
//         flags = D3DXWELDEPSILONS_WELDPARTIALMATCHES;
//     }
//
//     if (adjacency) /* Use supplied adjacency. */
//     {
//         adjacency_ptr = adjacency;
//     }
//     else /* Adjacency has to be generated. */
//     {
//         adjacency_generated = malloc(3 * This->numfaces * sizeof(*adjacency_generated));
//         if (!adjacency_generated)
//         {
//             ERR("Couldn't allocate memory for adjacency_generated.\n");
//             hr = E_OUTOFMEMORY;
//             goto cleanup;
//         }
//         hr = mesh->lpVtbl->GenerateAdjacency(mesh, DEFAULT_EPSILON, adjacency_generated);
//         if (FAILED(hr))
//         {
//             ERR("Couldn't generate adjacency.\n");
//             goto cleanup;
//         }
//         adjacency_ptr = adjacency_generated;
//     }
//
//     /* Point representation says which vertices can be replaced. */
//     point_reps = malloc(This->numvertices * sizeof(*point_reps));
//     if (!point_reps)
//     {
//         hr = E_OUTOFMEMORY;
//         ERR("Couldn't allocate memory for point_reps.\n");
//         goto cleanup;
//     }
//     hr = mesh->lpVtbl->ConvertAdjacencyToPointReps(mesh, adjacency_ptr, point_reps);
//     if (FAILED(hr))
//     {
//         ERR("ConvertAdjacencyToPointReps failed.\n");
//         goto cleanup;
//     }
//
//     hr = mesh->lpVtbl->LockIndexBuffer(mesh, 0, &indices);
//     if (FAILED(hr))
//     {
//         ERR("Couldn't lock index buffer.\n");
//         goto cleanup;
//     }
//
//     hr = mesh->lpVtbl->LockAttributeBuffer(mesh, 0, &attributes);
//     if (FAILED(hr))
//     {
//         ERR("Couldn't lock attribute buffer.\n");
//         goto cleanup;
//     }
//     vertex_face_map = malloc(This->numvertices * sizeof(*vertex_face_map));
//     if (!vertex_face_map)
//     {
//         hr = E_OUTOFMEMORY;
//         ERR("Couldn't allocate memory for vertex_face_map.\n");
//         goto cleanup;
//     }
//     /* Build vertex face map, so that a vertex's face can be looked up. */
//     for (i = 0; i < This->numfaces; i++)
//     {
//         DWORD j;
//         for (j = 0; j < 3; j++)
//         {
//             DWORD index = read_ib(indices, indices_are_32bit, 3*i + j);
//             vertex_face_map[index] = i;
//         }
//     }
//
//     if (flags & D3DXWELDEPSILONS_WELDPARTIALMATCHES)
//     {
//         hr = mesh->lpVtbl->LockVertexBuffer(mesh, 0, (void**)&vertices);
//         if (FAILED(hr))
//         {
//             ERR("Couldn't lock vertex buffer.\n");
//             goto cleanup;
//         }
//         /* For each vertex that can be removed, compare its vertex components
//          * with the vertex components from the vertex that can replace it. A
//          * vertex is only fully replaced if all the components match and the
//          * flag D3DXWELDEPSILONS_DONOTREMOVEVERTICES is not set, and they
//          * belong to the same attribute group. Otherwise the vertex components
//          * that are within epsilon are set to the same value.
//          */
//         for (i = 0; i < 3 * This->numfaces; i++)
//         {
//             D3DVERTEXELEMENT9 *decl_ptr;
//             DWORD vertex_size = mesh->lpVtbl->GetNumBytesPerVertex(mesh);
//             DWORD num_vertex_components;
//             INT matches = 0;
//             BOOL all_match;
//             DWORD index = read_ib(indices, indices_are_32bit, i);
//
//             for (decl_ptr = This->cached_declaration, num_vertex_components = 0; decl_ptr->Stream != 0xFF; decl_ptr++, num_vertex_components++)
//             {
//                 BYTE *to = &vertices[vertex_size*index + decl_ptr->Offset];
//                 BYTE *from = &vertices[vertex_size*point_reps[index] + decl_ptr->Offset];
//                 FLOAT epsilon = get_component_epsilon(decl_ptr, epsilons);
//
//                 /* Don't weld self */
//                 if (index == point_reps[index])
//                 {
//                     matches++;
//                     continue;
//                 }
//
//                 if (weld_component(to, from, decl_ptr->Type, epsilon))
//                     matches++;
//             }
//
//             all_match = (num_vertex_components == matches);
//             if (all_match && !(flags & D3DXWELDEPSILONS_DONOTREMOVEVERTICES))
//             {
//                 DWORD to_face = vertex_face_map[index];
//                 DWORD from_face = vertex_face_map[point_reps[index]];
//                 if(attributes[to_face] != attributes[from_face] && !(flags & D3DXWELDEPSILONS_DONOTSPLIT))
//                     continue;
//                 write_ib(indices, indices_are_32bit, i, point_reps[index]);
//             }
//         }
//         mesh->lpVtbl->UnlockVertexBuffer(mesh);
//         vertices = NULL;
//     }
//     else if (flags & D3DXWELDEPSILONS_WELDALL)
//     {
//         for (i = 0; i < 3 * This->numfaces; i++)
//         {
//             DWORD index = read_ib(indices, indices_are_32bit, i);
//             DWORD to_face = vertex_face_map[index];
//             DWORD from_face = vertex_face_map[point_reps[index]];
//             if(attributes[to_face] != attributes[from_face] && !(flags & D3DXWELDEPSILONS_DONOTSPLIT))
//                 continue;
//             write_ib(indices, indices_are_32bit, i, point_reps[index]);
//         }
//     }
//     mesh->lpVtbl->UnlockAttributeBuffer(mesh);
//     attributes = NULL;
//     mesh->lpVtbl->UnlockIndexBuffer(mesh);
//     indices = NULL;
//
//     /* Compact mesh using OptimizeInplace */
//     optimize_flags = D3DXMESHOPT_COMPACT;
//     hr = mesh->lpVtbl->OptimizeInplace(mesh, optimize_flags, adjacency_ptr, adjacency_out, face_remap_out, vertex_remap_out);
//     if (FAILED(hr))
//     {
//         ERR("Couldn't compact mesh.\n");
//         goto cleanup;
//     }
//
//     hr = D3D_OK;
// cleanup:
//     free(adjacency_generated);
//     free(point_reps);
//     free(vertex_face_map);
//     if (attributes) mesh->lpVtbl->UnlockAttributeBuffer(mesh);
//     if (indices) mesh->lpVtbl->UnlockIndexBuffer(mesh);
//     if (vertices) mesh->lpVtbl->UnlockVertexBuffer(mesh);
//
//     return hr;
// }
//
// /*************************************************************************
//  * D3DXOptimizeFaces    (D3DX9_36.@)
//  *
//  * Re-orders the faces so the vertex cache is used optimally.
//  *
//  * PARAMS
//  *   indices           [I] Pointer to an index buffer belonging to a mesh.
//  *   num_faces         [I] Number of faces in the mesh.
//  *   num_vertices      [I] Number of vertices in the mesh.
//  *   indices_are_32bit [I] Specifies whether indices are 32- or 16-bit.
//  *   face_remap        [I/O] The new order the faces should be drawn in.
//  *
//  * RETURNS
//  *   Success: D3D_OK.
//  *   Failure: D3DERR_INVALIDCALL.
//  *
//  * BUGS
//  *   The face re-ordering does not use the vertex cache optimally.
//  *
//  */
// HRESULT WINAPI D3DXOptimizeFaces(const void *indices, UINT num_faces,
//         UINT num_vertices, BOOL indices_are_32bit, DWORD *face_remap)
// {
//     UINT i;
//     UINT j = num_faces - 1;
//     UINT limit_16_bit = 2 << 15; /* According to MSDN */
//     HRESULT hr = D3D_OK;
//
//     FIXME("indices %p, num_faces %u, num_vertices %u, indices_are_32bit %#x, face_remap %p semi-stub. "
//             "Face order will not be optimal.\n",
//             indices, num_faces, num_vertices, indices_are_32bit, face_remap);
//
//     if (!indices_are_32bit && num_faces >= limit_16_bit)
//     {
//         WARN("Number of faces must be less than %d when using 16-bit indices.\n",
//              limit_16_bit);
//         hr = D3DERR_INVALIDCALL;
//         goto error;
//     }
//
//     if (!face_remap)
//     {
//         WARN("Face remap pointer is NULL.\n");
//         hr = D3DERR_INVALIDCALL;
//         goto error;
//     }
//
//     /* The faces are drawn in reverse order for simple meshes. This ordering
//      * is not optimal for complicated meshes, but will not break anything
//      * either. The ordering should be changed to take advantage of the vertex
//      * cache on the graphics card.
//      *
//      * TODO Re-order to take advantage of vertex cache.
//      */
//     for (i = 0; i < num_faces; i++)
//     {
//         face_remap[i] = j--;
//     }
//
//     return D3D_OK;
//
// error:
//     return hr;
// }
//
// HRESULT WINAPI D3DXOptimizeVertices(const void *indices, UINT face_count, UINT vertex_count,
//         BOOL indices_are_32bit, DWORD *vertex_remap)
// {
//     unsigned int i;
//
//     FIXME("indices %p, face_count %u, vertex_count %u, indices_are_32bit %#x, vertex_remap %p semi-stub.\n",
//             indices, face_count, vertex_count, indices_are_32bit, vertex_remap);
//
//     if (!indices || !face_count || !vertex_count || !vertex_remap)
//         return D3DERR_INVALIDCALL;
//
//     for (i = 0; i < vertex_count; ++i)
//         vertex_remap[i] = i;
//
//     return D3D_OK;
// }
//
// static D3DXVECTOR3 *vertex_element_vec3(BYTE *vertices, const D3DVERTEXELEMENT9 *declaration,
//         DWORD vertex_stride, DWORD index)
// {
//     return (D3DXVECTOR3 *)(vertices + declaration->Offset + index * vertex_stride);
// }
//
// static D3DXVECTOR3 read_vec3(BYTE *vertices, const D3DVERTEXELEMENT9 *declaration,
//         DWORD vertex_stride, DWORD index)
// {
//     D3DXVECTOR3 vec3 = {0};
//     const D3DXVECTOR3 *src = vertex_element_vec3(vertices, declaration, vertex_stride, index);
//
//     switch (declaration->Type)
//     {
//         case D3DDECLTYPE_FLOAT1:
//             vec3.x = src->x;
//             break;
//         case D3DDECLTYPE_FLOAT2:
//             vec3.x = src->x;
//             vec3.y = src->y;
//             break;
//         case D3DDECLTYPE_FLOAT3:
//         case D3DDECLTYPE_FLOAT4:
//             vec3 = *src;
//             break;
//         default:
//             ERR("Cannot read vec3\n");
//             break;
//     }
//
//     return vec3;
// }
//
// /*************************************************************************
//  * D3DXComputeTangentFrameEx    (D3DX9_36.@)
//  */
// HRESULT WINAPI D3DXComputeTangentFrameEx(ID3DXMesh *mesh, DWORD texture_in_semantic, DWORD texture_in_index,
//         DWORD u_partial_out_semantic, DWORD u_partial_out_index, DWORD v_partial_out_semantic,
//         DWORD v_partial_out_index, DWORD normal_out_semantic, DWORD normal_out_index, DWORD options,
//         const DWORD *adjacency, float partial_edge_threshold, float singular_point_threshold,
//         float normal_edge_threshold, ID3DXMesh **mesh_out, ID3DXBuffer **vertex_mapping)
// {
//     HRESULT hr;
//     void *indices = NULL;
//     BYTE *vertices = NULL;
//     DWORD *point_reps = NULL;
//     size_t normal_size;
//     BOOL indices_are_32bit;
//     DWORD i, j, num_faces, num_vertices, vertex_stride;
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE] = {D3DDECL_END()};
//     D3DVERTEXELEMENT9 *position_declaration = NULL, *normal_declaration = NULL;
//     DWORD weighting_method = options & (D3DXTANGENT_WEIGHT_EQUAL | D3DXTANGENT_WEIGHT_BY_AREA);
//
//     TRACE("mesh %p, texture_in_semantic %lu, texture_in_index %lu, u_partial_out_semantic %lu, "
//             "u_partial_out_index %lu, v_partial_out_semantic %lu, v_partial_out_index %lu, "
//             "normal_out_semantic %lu, normal_out_index %lu, options %#lx, adjacency %p, "
//             "partial_edge_threshold %.8e, singular_point_threshold %.8e, normal_edge_threshold %.8e, "
//             "mesh_out %p, vertex_mapping %p.\n",
//             mesh, texture_in_semantic, texture_in_index, u_partial_out_semantic, u_partial_out_index,
//             v_partial_out_semantic, v_partial_out_index, normal_out_semantic, normal_out_index,
//             options, adjacency, partial_edge_threshold, singular_point_threshold,
//             normal_edge_threshold, mesh_out, vertex_mapping);
//
//     if (!mesh)
//     {
//         WARN("mesh is NULL\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (weighting_method == (D3DXTANGENT_WEIGHT_EQUAL | D3DXTANGENT_WEIGHT_BY_AREA))
//     {
//         WARN("D3DXTANGENT_WEIGHT_BY_AREA and D3DXTANGENT_WEIGHT_EQUAL are mutally exclusive\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (u_partial_out_semantic != D3DX_DEFAULT)
//     {
//         FIXME("tangent vectors computation is not supported\n");
//         return E_NOTIMPL;
//     }
//
//     if (v_partial_out_semantic != D3DX_DEFAULT)
//     {
//         FIXME("binormal vectors computation is not supported\n");
//         return E_NOTIMPL;
//     }
//
//     if (options & ~(D3DXTANGENT_GENERATE_IN_PLACE | D3DXTANGENT_CALCULATE_NORMALS
//             | D3DXTANGENT_WEIGHT_EQUAL | D3DXTANGENT_WEIGHT_BY_AREA))
//     {
//         FIXME("Unsupported options %#lx.\n", options);
//         return E_NOTIMPL;
//     }
//
//     if (!(options & D3DXTANGENT_CALCULATE_NORMALS))
//     {
//         FIXME("only normals computation is supported\n");
//         return E_NOTIMPL;
//     }
//
//     if (!(options & D3DXTANGENT_GENERATE_IN_PLACE) || mesh_out || vertex_mapping)
//     {
//         FIXME("only D3DXTANGENT_GENERATE_IN_PLACE is supported\n");
//         return E_NOTIMPL;
//     }
//
//     if (FAILED(hr = mesh->lpVtbl->GetDeclaration(mesh, declaration)))
//         return hr;
//
//     for (i = 0; declaration[i].Stream != 0xff; i++)
//     {
//         if (declaration[i].Usage == D3DDECLUSAGE_POSITION && !declaration[i].UsageIndex)
//             position_declaration = &declaration[i];
//         if (declaration[i].Usage == normal_out_semantic && declaration[i].UsageIndex == normal_out_index)
//             normal_declaration = &declaration[i];
//     }
//
//     if (!position_declaration || !normal_declaration)
//         return D3DERR_INVALIDCALL;
//
//     if (normal_declaration->Type == D3DDECLTYPE_FLOAT3)
//     {
//         normal_size = sizeof(D3DXVECTOR3);
//     }
//     else if (normal_declaration->Type == D3DDECLTYPE_FLOAT4)
//     {
//         normal_size = sizeof(D3DXVECTOR4);
//     }
//     else
//     {
//         WARN("unsupported normals type %u\n", normal_declaration->Type);
//         return D3DERR_INVALIDCALL;
//     }
//
//     num_faces = mesh->lpVtbl->GetNumFaces(mesh);
//     num_vertices = mesh->lpVtbl->GetNumVertices(mesh);
//     vertex_stride = mesh->lpVtbl->GetNumBytesPerVertex(mesh);
//     indices_are_32bit = mesh->lpVtbl->GetOptions(mesh) & D3DXMESH_32BIT;
//
//     point_reps = malloc(num_vertices * sizeof(*point_reps));
//     if (!point_reps)
//     {
//         hr = E_OUTOFMEMORY;
//         goto done;
//     }
//
//     if (adjacency)
//     {
//         if (FAILED(hr = mesh->lpVtbl->ConvertAdjacencyToPointReps(mesh, adjacency, point_reps)))
//             goto done;
//     }
//     else
//     {
//         for (i = 0; i < num_vertices; i++)
//             point_reps[i] = i;
//     }
//
//     if (FAILED(hr = mesh->lpVtbl->LockIndexBuffer(mesh, 0, &indices)))
//         goto done;
//
//     if (FAILED(hr = mesh->lpVtbl->LockVertexBuffer(mesh, 0, (void **)&vertices)))
//         goto done;
//
//     for (i = 0; i < num_vertices; i++)
//     {
//         static const D3DXVECTOR4 default_vector = {0.0f, 0.0f, 0.0f, 1.0f};
//         void *normal = vertices + normal_declaration->Offset + i * vertex_stride;
//
//         memcpy(normal, &default_vector, normal_size);
//     }
//
//     for (i = 0; i < num_faces; i++)
//     {
//         float denominator, weights[3];
//         D3DXVECTOR3 a, b, cross, face_normal;
//         const DWORD face_indices[3] =
//         {
//             read_ib(indices, indices_are_32bit, 3 * i + 0),
//             read_ib(indices, indices_are_32bit, 3 * i + 1),
//             read_ib(indices, indices_are_32bit, 3 * i + 2)
//         };
//         const D3DXVECTOR3 v0 = read_vec3(vertices, position_declaration, vertex_stride, face_indices[0]);
//         const D3DXVECTOR3 v1 = read_vec3(vertices, position_declaration, vertex_stride, face_indices[1]);
//         const D3DXVECTOR3 v2 = read_vec3(vertices, position_declaration, vertex_stride, face_indices[2]);
//
//         D3DXVec3Cross(&cross, D3DXVec3Subtract(&a, &v0, &v1), D3DXVec3Subtract(&b, &v0, &v2));
//
//         switch (weighting_method)
//         {
//             case D3DXTANGENT_WEIGHT_EQUAL:
//                 weights[0] = weights[1] = weights[2] = 1.0f;
//                 break;
//             case D3DXTANGENT_WEIGHT_BY_AREA:
//                 weights[0] = weights[1] = weights[2] = D3DXVec3Length(&cross);
//                 break;
//             default:
//                 /* weight by angle */
//                 denominator = D3DXVec3Length(&a) * D3DXVec3Length(&b);
//                 if (!denominator)
//                     weights[0] = 0.0f;
//                 else
//                     weights[0] = acosf(D3DXVec3Dot(&a, &b) / denominator);
//
//                 D3DXVec3Subtract(&a, &v1, &v0);
//                 D3DXVec3Subtract(&b, &v1, &v2);
//                 denominator = D3DXVec3Length(&a) * D3DXVec3Length(&b);
//                 if (!denominator)
//                     weights[1] = 0.0f;
//                 else
//                     weights[1] = acosf(D3DXVec3Dot(&a, &b) / denominator);
//
//                 D3DXVec3Subtract(&a, &v2, &v0);
//                 D3DXVec3Subtract(&b, &v2, &v1);
//                 denominator = D3DXVec3Length(&a) * D3DXVec3Length(&b);
//                 if (!denominator)
//                     weights[2] = 0.0f;
//                 else
//                     weights[2] = acosf(D3DXVec3Dot(&a, &b) / denominator);
//
//                 break;
//         }
//
//         D3DXVec3Normalize(&face_normal, &cross);
//
//         for (j = 0; j < 3; j++)
//         {
//             D3DXVECTOR3 normal;
//             DWORD rep_index = point_reps[face_indices[j]];
//             D3DXVECTOR3 *rep_normal = vertex_element_vec3(vertices, normal_declaration, vertex_stride, rep_index);
//
//             D3DXVec3Scale(&normal, &face_normal, weights[j]);
//             D3DXVec3Add(rep_normal, rep_normal, &normal);
//         }
//     }
//
//     for (i = 0; i < num_vertices; i++)
//     {
//         DWORD rep_index = point_reps[i];
//         D3DXVECTOR3 *normal = vertex_element_vec3(vertices, normal_declaration, vertex_stride, i);
//         D3DXVECTOR3 *rep_normal = vertex_element_vec3(vertices, normal_declaration, vertex_stride, rep_index);
//
//         if (i == rep_index)
//             D3DXVec3Normalize(rep_normal, rep_normal);
//         else
//             *normal = *rep_normal;
//     }
//
//     hr = D3D_OK;
//
// done:
//     if (vertices)
//         mesh->lpVtbl->UnlockVertexBuffer(mesh);
//
//     if (indices)
//         mesh->lpVtbl->UnlockIndexBuffer(mesh);
//
//     free(point_reps);
//
//     return hr;
// }
//
// /*************************************************************************
//  * D3DXComputeNormals    (D3DX9_36.@)
//  */
// HRESULT WINAPI D3DXComputeNormals(struct ID3DXBaseMesh *mesh, const DWORD *adjacency)
// {
//     TRACE("mesh %p, adjacency %p\n", mesh, adjacency);
//
//     if (mesh && (ID3DXMeshVtbl *)mesh->lpVtbl != &D3DXMesh_Vtbl)
//     {
//         ERR("Invalid virtual table\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     return D3DXComputeTangentFrameEx((ID3DXMesh *)mesh, D3DX_DEFAULT, 0,
//             D3DX_DEFAULT, 0, D3DX_DEFAULT, 0, D3DDECLUSAGE_NORMAL, 0,
//             D3DXTANGENT_GENERATE_IN_PLACE | D3DXTANGENT_CALCULATE_NORMALS,
//             adjacency, -1.01f, -0.01f, -1.01f, NULL, NULL);
// }
//
// static HRESULT d3dx_intersect(ID3DXBaseMesh *mesh, BOOL filter_by_attribute, DWORD attrib_id,
//         const D3DXVECTOR3 *ray_pos, const D3DXVECTOR3 *ray_dir, BOOL *hit, DWORD *face_index,
//         float *u, float *v, float *distance, ID3DXBuffer **all_hits, DWORD *count_of_hits)
// {
//     D3DVERTEXELEMENT9 declaration[MAX_FVF_DECL_SIZE];
//     DWORD pos_offset = 0, vertex_size, num_faces, hit_count = 0;
//     struct dynamic_array hits = { 0 };
//     D3DXINTERSECTINFO nearest_hit = { 0 };
//     DWORD face_start = 0, face_end, i;
//     BOOL found_position = FALSE, indices_32bit;
//     ID3DXBuffer *buffer = NULL;
//     const BYTE *vertices = NULL;
//     const void *indices = NULL;
//     HRESULT hr;
//
//     if (!mesh || !ray_pos || !ray_dir)
//         return D3DERR_INVALIDCALL;
//
//     if (!hit)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = mesh->lpVtbl->GetDeclaration(mesh, declaration)))
//         return hr;
//
//     for (i = 0; i < MAX_FVF_DECL_SIZE && declaration[i].Stream != 0xff; i++)
//     {
//         if (declaration[i].Usage == D3DDECLUSAGE_POSITION && !declaration[i].UsageIndex
//                 && declaration[i].Type == D3DDECLTYPE_FLOAT3)
//         {
//             pos_offset = declaration[i].Offset;
//             found_position = TRUE;
//             break;
//         }
//     }
//
//     if (!found_position)
//     {
//         WARN("Mesh has no float3 position element.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     num_faces = mesh->lpVtbl->GetNumFaces(mesh);
//     vertex_size = mesh->lpVtbl->GetNumBytesPerVertex(mesh);
//     indices_32bit = !!(mesh->lpVtbl->GetOptions(mesh) & D3DXMESH_32BIT);
//     face_end = num_faces;
//
//     if (filter_by_attribute)
//     {
//         D3DXATTRIBUTERANGE *attrib_table;
//         DWORD attrib_table_size = 0;
//
//         if (FAILED(hr = mesh->lpVtbl->GetAttributeTable(mesh, NULL, &attrib_table_size)))
//             return hr;
//
//         if (!attrib_table_size)
//         {
//             WARN("Mesh has no attribute table.\n");
//             return D3DERR_INVALIDCALL;
//         }
//
//         if (!(attrib_table = malloc(attrib_table_size * sizeof(*attrib_table))))
//             return E_OUTOFMEMORY;
//
//         if (SUCCEEDED(hr = mesh->lpVtbl->GetAttributeTable(mesh, attrib_table, &attrib_table_size)))
//         {
//             for (i = 0; i < attrib_table_size; i++)
//             {
//                 if (attrib_table[i].AttribId != attrib_id)
//                     continue;
//
//                 face_start = attrib_table[i].FaceStart;
//                 face_end = min(num_faces, face_start + attrib_table[i].FaceCount);
//                 break;
//             }
//         }
//         free(attrib_table);
//
//         if (FAILED(hr))
//             return hr;
//
//         if (i == attrib_table_size)
//         {
//             *hit = FALSE;
//             return D3D_OK;
//         }
//     }
//
//     if (FAILED(hr = mesh->lpVtbl->LockVertexBuffer(mesh, D3DLOCK_READONLY, (void **)&vertices)))
//         goto done;
//     if (FAILED(hr = mesh->lpVtbl->LockIndexBuffer(mesh, D3DLOCK_READONLY, (void **)&indices)))
//         goto done;
//
//     for (i = face_start; i < face_end; i++)
//     {
//         const D3DXVECTOR3 *vertex[3];
//         float face_u, face_v, face_dist;
//         unsigned int j;
//
//         for (j = 0; j < 3; j++)
//         {
//             DWORD index = indices_32bit ? ((const DWORD *)indices)[i * 3 + j]
//                     : ((const WORD *)indices)[i * 3 + j];
//
//             vertex[j] = (const D3DXVECTOR3 *)(vertices + index * vertex_size + pos_offset);
//         }
//
//         if (!D3DXIntersectTri(vertex[0], vertex[1], vertex[2], ray_pos, ray_dir, &face_u, &face_v, &face_dist))
//             continue;
//
//         if (all_hits)
//         {
//             D3DXINTERSECTINFO *info;
//
//             if (!reserve(&hits, hit_count + 1, sizeof(*info)))
//             {
//                 hr = E_OUTOFMEMORY;
//                 goto done;
//             }
//             info = &((D3DXINTERSECTINFO *)hits.items)[hit_count];
//             info->FaceIndex = i;
//             info->U = face_u;
//             info->V = face_v;
//             info->Dist = face_dist;
//         }
//
//         if (!hit_count || face_dist < nearest_hit.Dist)
//         {
//             nearest_hit.FaceIndex = i;
//             nearest_hit.U = face_u;
//             nearest_hit.V = face_v;
//             nearest_hit.Dist = face_dist;
//         }
//
//         hit_count++;
//     }
//
//     if (all_hits && hit_count)
//     {
//         if (FAILED(hr = D3DXCreateBuffer(hit_count * sizeof(D3DXINTERSECTINFO), &buffer)))
//             goto done;
//         memcpy(ID3DXBuffer_GetBufferPointer(buffer), hits.items, hit_count * sizeof(D3DXINTERSECTINFO));
//     }
//
//     *hit = !!hit_count;
//     if (count_of_hits)
//         *count_of_hits = hit_count;
//
//     if (hit_count)
//     {
//         if (face_index)
//             *face_index = nearest_hit.FaceIndex;
//         if (u)
//             *u = nearest_hit.U;
//         if (v)
//             *v = nearest_hit.V;
//         if (distance)
//             *distance = nearest_hit.Dist;
//     }
//
//     if (all_hits)
//     {
//         *all_hits = buffer;
//         buffer = NULL;
//     }
//
//     hr = D3D_OK;
//
// done:
//     if (buffer)
//         ID3DXBuffer_Release(buffer);
//     if (indices)
//         mesh->lpVtbl->UnlockIndexBuffer(mesh);
//     if (vertices)
//         mesh->lpVtbl->UnlockVertexBuffer(mesh);
//     free(hits.items);
//
//     return hr;
// }
//
// /*************************************************************************
//  * D3DXIntersect    (D3DX9_36.@)
//  */
// HRESULT WINAPI D3DXIntersect(ID3DXBaseMesh *mesh, const D3DXVECTOR3 *ray_pos, const D3DXVECTOR3 *ray_dir,
//         BOOL *hit, DWORD *face_index, float *u, float *v, float *distance, ID3DXBuffer **all_hits, DWORD *count_of_hits)
// {
//     TRACE("mesh %p, ray_pos %p, ray_dir %p, hit %p, face_index %p, u %p, v %p, distance %p, all_hits %p, "
//             "count_of_hits %p.\n", mesh, ray_pos, ray_dir, hit, face_index, u, v, distance, all_hits, count_of_hits);
//
//     return d3dx_intersect(mesh, FALSE, 0, ray_pos, ray_dir, hit, face_index, u, v, distance,
//             all_hits, count_of_hits);
// }
//
// /*************************************************************************
//  * D3DXIntersectSubset    (D3DX9_36.@)
//  */
// HRESULT WINAPI D3DXIntersectSubset(ID3DXBaseMesh *mesh, DWORD attrib_id, const D3DXVECTOR3 *ray_pos,
//         const D3DXVECTOR3 *ray_dir, BOOL *hit, DWORD *face_index, float *u, float *v, float *distance,
//         ID3DXBuffer **all_hits, DWORD *count_of_hits)
// {
//     TRACE("mesh %p, attrib_id %lu, ray_pos %p, ray_dir %p, hit %p, face_index %p, u %p, v %p, distance %p, "
//             "all_hits %p, count_of_hits %p.\n", mesh, attrib_id, ray_pos, ray_dir, hit, face_index, u, v,
//             distance, all_hits, count_of_hits);
//
//     return d3dx_intersect(mesh, TRUE, attrib_id, ray_pos, ray_dir, hit, face_index, u, v, distance,
//             all_hits, count_of_hits);
// }
//
// HRESULT WINAPI D3DXTessellateNPatches(ID3DXMesh *mesh, const DWORD *adjacency_in, float num_segs,
//         BOOL quadratic_normals, ID3DXMesh **mesh_out, ID3DXBuffer **adjacency_out)
// {
//     FIXME("mesh %p, adjacency_in %p, num_segs %f, quadratic_normals %d, mesh_out %p, adjacency_out %p stub.\n",
//             mesh, adjacency_in, num_segs, quadratic_normals, mesh_out, adjacency_out);
//
//     return E_NOTIMPL;
// }
//
// HRESULT WINAPI D3DXConvertMeshSubsetToSingleStrip(struct ID3DXBaseMesh *mesh_in, DWORD attribute_id,
//         DWORD ib_flags, struct IDirect3DIndexBuffer9 **index_buffer, DWORD *index_count)
// {
//     FIXME("mesh_in %p, attribute_id %lu, ib_flags %#lx, index_buffer %p, index_count %p stub.\n",
//             mesh_in, attribute_id, ib_flags, index_buffer, index_count);
//
//     return E_NOTIMPL;
// }
//
// struct frame_node
// {
//     struct list entry;
//     D3DXFRAME *frame;
// };
//
// static BOOL queue_frame_node(struct list *queue, D3DXFRAME *frame)
// {
//     struct frame_node *node;
//
//     if (!frame->pFrameFirstChild)
//         return TRUE;
//
//     node = malloc(sizeof(*node));
//     if (!node)
//         return FALSE;
//
//     node->frame = frame;
//     list_add_tail(queue, &node->entry);
//
//     return TRUE;
// }
//
// static void empty_frame_queue(struct list *queue)
// {
//     struct frame_node *cur, *cur2;
//     LIST_FOR_EACH_ENTRY_SAFE(cur, cur2, queue, struct frame_node, entry)
//     {
//         list_remove(&cur->entry);
//         free(cur);
//     }
// }
//
// D3DXFRAME *  D3DXFrameFind(const D3DXFRAME *root, const char *name)
// {
//     D3DXFRAME *found = NULL, *frame;
//     struct list queue;
//
//     TRACE("root frame %p, name %s.\n", root, debugstr_a(name));
//
//     if (!root)
//         return NULL;
//
//     list_init(&queue);
//
//     frame = (D3DXFRAME *)root;
//
//     for (;;)
//     {
//         struct frame_node *node;
//
//         while (frame)
//         {
//             if ((name && frame->Name && !strcmp(frame->Name, name)) || (!name && !frame->Name))
//             {
//                 found = frame;
//                 goto cleanup;
//             }
//
//             if (!queue_frame_node(&queue, frame))
//                 goto cleanup;
//
//             frame = frame->pFrameSibling;
//         }
//
//         if (list_empty(&queue))
//             break;
//
//         node = LIST_ENTRY(list_head(&queue), struct frame_node, entry);
//         list_remove(&node->entry);
//         frame = node->frame->pFrameFirstChild;
//         free(node);
//     }
//
// cleanup:
//     empty_frame_queue(&queue);
//
//     return found;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
