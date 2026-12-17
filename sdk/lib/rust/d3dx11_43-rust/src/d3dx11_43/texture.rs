use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateShaderResourceViewFromMemory(
    device: *mut ID3D11Device,
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    load_info: *mut D3DX11_IMAGE_LOAD_INFO,
    pump: *mut ID3DX11ThreadPump,
    view: *mut *mut ID3D11ShaderResourceView,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("device %p, data %p, data_size %Iu, load_info %p, pump %p, view %p, hresult %p stub!\n", device, data, data_size, load_info, pump, view, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateTextureFromFileA(
    device: *mut ID3D11Device,
    filename: *const i8,
    load_info: *mut D3DX11_IMAGE_LOAD_INFO,
    pump: *mut ID3DX11ThreadPump,
    texture: *mut *mut ID3D11Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("device %p, filename %s, load_info %p, pump %p, texture %p, hresult %p stub.\n", device, debugstr_a(filename), load_info, pump, texture, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateTextureFromFileW(
    device: *mut ID3D11Device,
    filename: *const WCHAR,
    load_info: *mut D3DX11_IMAGE_LOAD_INFO,
    pump: *mut ID3DX11ThreadPump,
    texture: *mut *mut ID3D11Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("device %p, filename %s, load_info %p, pump %p, texture %p, hresult %p stub.\n", device, debugstr_w(filename), load_info, pump, texture, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11CreateTextureFromMemory(
    device: *mut ID3D11Device,
    data: *const core::ffi::c_void,
    data_size: SIZE_T,
    load_info: *mut D3DX11_IMAGE_LOAD_INFO,
    pump: *mut ID3DX11ThreadPump,
    texture: *mut *mut ID3D11Resource,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("device %p, data %p, data_size %Iu, load_info %p, pump %p, texture %p, hresult %p stub.\n", device, data, data_size, load_info, pump, texture, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11SaveTextureToFileW(
    context: *mut ID3D11DeviceContext,
    texture: *mut ID3D11Resource,
    format: D3DX11_IMAGE_FILE_FORMAT,
    filename: *const WCHAR,
) -> HRESULT {
    FIXME!("context %p, texture %p, format %u, filename %s stub!\n", context, texture, format, debugstr_w(filename));
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11SaveTextureToFileA(
    context: *mut ID3D11DeviceContext,
    texture: *mut ID3D11Resource,
    format: D3DX11_IMAGE_FILE_FORMAT,
    filename: *const i8,
) -> HRESULT {
    FIXME!("context %p, texture %p, format %u, filename %s stub!\n", context, texture, format, debugstr_a(filename));
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11SaveTextureToMemory(
    context: *mut ID3D11DeviceContext,
    texture: *mut ID3D11Resource,
    format: D3DX11_IMAGE_FILE_FORMAT,
    buffer: *mut *mut ID3D10Blob,
    flags: UINT,
) -> HRESULT {
    FIXME!("context %p, texture %p, format %u, buffer %p, flags %#x stub!\n", context, texture, format, buffer, flags);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11LoadTextureFromTexture(
    context: *mut ID3D11DeviceContext,
    src_texture: *mut ID3D11Resource,
    info: *mut D3DX11_TEXTURE_LOAD_INFO,
    dst_texture: *mut ID3D11Resource,
) -> HRESULT {
    FIXME!("context %p, src_texture %p, info %p, dst_texture %p stub!\n", context, src_texture, info, dst_texture);
    E_NOTIMPL
}
