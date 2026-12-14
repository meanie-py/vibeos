use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut IID_ID3D10ShaderReflection: GUID = _GUID {
    Data1: 0xd40e20b6 as ::core::ffi::c_uint,
    Data2: 0xf8f7 as ::core::ffi::c_ushort,
    Data3: 0x42ad as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x15 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};


#[no_mangle]
pub unsafe extern "system" fn D3DReflect(
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    riid: REFIID,
    reflector: *mut *mut core::ffi::c_void,
) -> HRESULT {
    vkd3d_D3DReflectVKD3D(data, data_size, riid, reflector, d3d_compiler_version())
}
