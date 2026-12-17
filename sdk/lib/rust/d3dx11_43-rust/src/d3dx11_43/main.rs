use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn D3DX11CheckVersion(d3d_sdk_ver: UINT, d3dx_sdk_ver: UINT) -> BOOL {
    return (d3d_sdk_ver == D3D11_SDK_VERSION && d3dx_sdk_ver == d3dx11_sdk_version()) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11FilterTexture(
    context: *mut ID3D11DeviceContext,
    texture: *mut ID3D11Resource,
    src_level: UINT,
    filter: UINT,
) -> HRESULT {
    FIXME!("context %p, texture %p, src_level %u, filter %#x stub!\n", context, texture, src_level, filter);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11GetImageInfoFromFileA(
    filename: *const i8,
    pump: *mut ID3DX11ThreadPump,
    img_info: *mut D3DX11_IMAGE_INFO,
    hresult: *mut HRESULT,
) -> HRESULT {
    WINE_FIXME!("filename %s, pump %p, img_info %p, hresult %p stub!\n", debugstr_a(filename), pump, img_info, hresult);
    if filename.is_null() {
        return E_FAIL;
    }
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11GetImageInfoFromFileW(
    filename: *const u16,
    pump: *mut ID3DX11ThreadPump,
    img_info: *mut D3DX11_IMAGE_INFO,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!(
        "filename %s, pump %p, img_info %p, hresult %p stub!\n",
        debugstr_w(filename),
        pump,
        img_info,
        hresult
    );
    if filename.is_null() {
        return E_FAIL;
    }
    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn D3DX11GetImageInfoFromMemory(
    src_data: *const core::ffi::c_void,
    src_data_size: SIZE_T,
    pump: *mut ID3DX11ThreadPump,
    img_info: *mut D3DX11_IMAGE_INFO,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("src_data %p, src_data_size %Iu, pump %p, img_info %p, hresult %p stub!\n", src_data, src_data_size, pump, img_info, hresult);
    E_NOTIMPL
}
