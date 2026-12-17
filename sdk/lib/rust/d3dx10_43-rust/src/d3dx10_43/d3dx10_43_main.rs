use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn D3DX10CheckVersion(d3dsdkvers: u32, d3dxsdkvers: u32) -> i32 {
    if (d3dsdkvers == D3D10_SDK_VERSION) && (d3dxsdkvers == 43) {
        return (TRUE as i32);
    }

    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateEffectPoolFromMemory(
    data: *const core::ffi::c_void,
    datasize: SIZE_T,
    filename: *const i8,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    profile: *const i8,
    hlslflags: UINT,
    fxflags: UINT,
    device: *mut ID3D10Device,
    pump: *mut ID3DX10ThreadPump,
    effectpool: *mut *mut ID3D10EffectPool,
    errors: *mut *mut ID3D10Blob,
    hresult: *mut HRESULT,
) -> HRESULT {
    FIXME!("data %p, datasize %Iu, filename %s, defines %p, include %p, profile %s, hlslflags %#x, fxflags %#x, device %p, pump %p, effectpool %p, errors %p, hresult %p.\n", data, datasize, debugstr_a(filename), defines, include, debugstr_a(profile), hlslflags, fxflags, device, pump, effectpool, errors, hresult);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10UnsetAllDeviceObjects(device: *mut ID3D10Device) -> HRESULT {
    static mut VIEWS: [*mut ID3D10ShaderResourceView; (D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as _)] =
        [core::ptr::null_mut(); (D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT as _)];
    static mut TARGET_VIEWS: [*mut ID3D10RenderTargetView; (D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as _)] =
        [core::ptr::null_mut(); (D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT as _)];
    static mut SAMPLER_STATES: [*mut ID3D10SamplerState; (D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as _)] =
        [core::ptr::null_mut(); (D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT as _)];
    static mut BUFFERS: [*mut ID3D10Buffer; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)] =
        [core::ptr::null_mut(); (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)];
    static SO_OFFSETS: [u32; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)] = [
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
        !0,
    ];
    static STRIDES: [u32; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)] = [0; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)];
    static OFFSETS: [u32; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)] = [0; (D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT as _)];
    static BLEND_FACTORS: [f32; 4] = [0.0; 4];

    if device.is_null() {
        return E_INVALIDARG;
    }

    ID3D10Device_VSSetConstantBuffers(device, 0, D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, core::ptr::addr_of!(BUFFERS) as *const *mut ID3D10Buffer);
    ID3D10Device_PSSetConstantBuffers(device, 0, D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, core::ptr::addr_of!(BUFFERS) as *const *mut ID3D10Buffer);
    ID3D10Device_GSSetConstantBuffers(device, 0, D3D10_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT, core::ptr::addr_of!(BUFFERS) as *const *mut ID3D10Buffer);

    ID3D10Device_VSSetSamplers(device, 0, D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT, core::ptr::addr_of!(SAMPLER_STATES) as *const *mut ID3D10SamplerState);
    ID3D10Device_PSSetSamplers(device, 0, D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT, core::ptr::addr_of!(SAMPLER_STATES) as *const *mut ID3D10SamplerState);
    ID3D10Device_GSSetSamplers(device, 0, D3D10_COMMONSHADER_SAMPLER_SLOT_COUNT, core::ptr::addr_of!(SAMPLER_STATES) as *const *mut ID3D10SamplerState);

    ID3D10Device_VSSetShaderResources(device, 0, D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, core::ptr::addr_of!(VIEWS) as *const *mut ID3D10ShaderResourceView);
    ID3D10Device_PSSetShaderResources(device, 0, D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, core::ptr::addr_of!(VIEWS) as *const *mut ID3D10ShaderResourceView);
    ID3D10Device_GSSetShaderResources(device, 0, D3D10_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT, core::ptr::addr_of!(VIEWS) as *const *mut ID3D10ShaderResourceView);

    ID3D10Device_VSSetShader(device, core::ptr::null_mut());
    ID3D10Device_PSSetShader(device, core::ptr::null_mut());
    ID3D10Device_GSSetShader(device, core::ptr::null_mut());

    ID3D10Device_OMSetRenderTargets(device, D3D10_SIMULTANEOUS_RENDER_TARGET_COUNT, core::ptr::addr_of!(TARGET_VIEWS) as *const *mut ID3D10RenderTargetView, core::ptr::null_mut());

    ID3D10Device_IASetIndexBuffer(device, core::ptr::null_mut(), DXGI_FORMAT_R32_UINT, 0);
    ID3D10Device_IASetInputLayout(device, core::ptr::null_mut());
    ID3D10Device_IASetVertexBuffers(device, 0, D3D10_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT, core::ptr::addr_of!(BUFFERS) as *const *mut ID3D10Buffer, core::ptr::addr_of!(STRIDES) as *const u32, core::ptr::addr_of!(OFFSETS) as *const u32);

    ID3D10Device_SOSetTargets(device, D3D10_SO_BUFFER_SLOT_COUNT, core::ptr::addr_of!(BUFFERS) as *const *mut ID3D10Buffer, core::ptr::addr_of!(SO_OFFSETS) as *const u32);

    ID3D10Device_OMSetBlendState(device, core::ptr::null_mut(), core::ptr::addr_of!(BLEND_FACTORS) as *const f32, 0);
    ID3D10Device_OMSetDepthStencilState(device, core::ptr::null_mut(), 0);

    ID3D10Device_RSSetState(device, core::ptr::null_mut());

    ID3D10Device_SetPredication(device, core::ptr::null_mut(), (FALSE) as BOOL);

    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateDevice(
    adapter: *mut IDXGIAdapter,
    driver_type: D3D10_DRIVER_TYPE,
    swrast: HMODULE,
    flags: u32,
    device: *mut *mut ID3D10Device,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = D3D10CreateDevice1(
        adapter,
        driver_type,
        swrast,
        flags,
        D3D10_FEATURE_LEVEL_10_1,
        D3D10_SDK_VERSION,
        device as *mut *mut ID3D10Device1,
    );
    if hr >= 0 {
        return hr;
    }

    hr = D3D10CreateDevice1(
        adapter,
        driver_type,
        swrast,
        flags,
        D3D10_FEATURE_LEVEL_10_0,
        D3D10_SDK_VERSION,
        device as *mut *mut ID3D10Device1,
    );
    if hr >= 0 {
        return hr;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10CreateDeviceAndSwapChain(
    adapter: *mut IDXGIAdapter,
    driver_type: D3D10_DRIVER_TYPE,
    swrast: HMODULE,
    flags: u32,
    desc: *mut DXGI_SWAP_CHAIN_DESC,
    swapchain: *mut *mut IDXGISwapChain,
    device: *mut *mut ID3D10Device,
) -> HRESULT {
    let mut hr: HRESULT;

    hr = D3D10CreateDeviceAndSwapChain1(adapter, driver_type, swrast, flags, D3D10_FEATURE_LEVEL_10_1,
        D3D10_1_SDK_VERSION, desc, swapchain, device as *mut *mut ID3D10Device1);
    if ((hr) >= 0) {
        return hr;
    }

    return D3D10CreateDeviceAndSwapChain1(adapter, driver_type, swrast, flags, D3D10_FEATURE_LEVEL_10_0,
        D3D10_1_SDK_VERSION, desc, swapchain, device as *mut *mut ID3D10Device1);
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10FilterTexture(
    texture: *mut ID3D10Resource,
    src_level: UINT,
    filter: UINT,
) -> HRESULT {
    FIXME!("texture %p, src_level %u, filter %#x stub!\n", texture, src_level, filter);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10GetFeatureLevel1(
    device: *mut ID3D10Device,
    device1: *mut *mut ID3D10Device1,
) -> HRESULT {
    ID3D10Device_QueryInterface(
        device,
        core::ptr::addr_of!(IID_ID3D10Device1),
        device1 as *mut *mut core::ffi::c_void,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCpuOptimizations(enable: BOOL) -> D3DX_CPU_OPTIMIZATION {
    FIXME!("enable %#x stub.\n", enable);
    D3DX_NOT_OPTIMIZED
}

#[no_mangle]
pub unsafe extern "system" fn D3DX10LoadTextureFromTexture(
    src_texture: *mut ID3D10Resource,
    load_info: *mut D3DX10_TEXTURE_LOAD_INFO,
    dst_texture: *mut ID3D10Resource,
) -> HRESULT {
    FIXME!("src_texture %p, load_info %p, dst_texture %p stub!\n", src_texture, load_info, dst_texture);
    E_NOTIMPL
}
