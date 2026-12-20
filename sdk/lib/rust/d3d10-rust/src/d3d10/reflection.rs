//! dll/directx/wine/d3dcompiler_43/reflection.c as d3d10 compiles it (D3D_COMPILER_VERSION 0):
//! the `#if !D3D_COMPILER_VERSION` arm, D3D10ReflectShader. The other arm, D3DReflect, is
//! d3dcompiler_43-rust's reflection.rs. blob.c and utils.c come from d3dcompiler-common-rust.
use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    // vkd3d-utils (reflection.c declares it itself).
    fn vkd3d_D3DReflectVKD3D(
        data: *const c_void,
        data_size: SIZE_T,
        iid: REFIID,
        reflection: *mut *mut c_void,
        version: ::core::ffi::c_uint,
    ) -> HRESULT;
}

extern "C" {
    /// d3d10shader.h's IID; reflection.c defines it through initguid.h, and d3d10's dx10guid
    /// library carries the same storage, so the Rust takes it from there.
    static IID_ID3D10ShaderReflection: GUID;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10ReflectShader(
    data: *const c_void,
    data_size: SIZE_T,
    reflector: *mut *mut ID3D10ShaderReflection,
) -> HRESULT {
    TRACE!("data %p, data_size %Iu, reflector %p.\n", data, data_size, reflector);

    vkd3d_D3DReflectVKD3D(
        data,
        data_size,
        core::ptr::addr_of!(IID_ID3D10ShaderReflection),
        reflector as *mut *mut c_void,
        0,
    )
}
