use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn D3D10CompileShader(
    data: *const core::ffi::c_char,
    data_size: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    entrypoint: *const core::ffi::c_char,
    profile: *const core::ffi::c_char,
    flags: UINT,
    shader: *mut *mut ID3D10Blob,
    error_messages: *mut *mut ID3D10Blob,
) -> HRESULT {
    return D3DCompileFromMemory(
        data as *const core::ffi::c_void,
        data_size,
        filename,
        defines as *const D3D_SHADER_MACRO,
        include as *mut ID3DInclude,
        entrypoint,
        profile,
        flags,
        0 as UINT,
        shader as *mut *mut ID3DBlob,
        error_messages as *mut *mut ID3DBlob,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3D10DisassembleShader(data: *const core::ffi::c_void, data_size: SIZE_T, color_code: BOOL, comments: *const core::ffi::c_char, disassembly: *mut *mut ID3D10Blob) -> HRESULT {
    return D3DDisassembleCode(data, data_size, if color_code != 0 { D3D_DISASM_ENABLE_COLOR_CODE } else { 0 }, comments, disassembly);
}
