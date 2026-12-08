use crate::prelude::*;
use core::ffi::c_void;
unsafe extern "C" fn debug_d3d10_driver_type(driver_type: D3D10_DRIVER_TYPE) -> *const ::core::ffi::c_char {
    match driver_type {
        D3D10_DRIVER_TYPE_HARDWARE => return stringify!(D3D10_DRIVER_TYPE_HARDWARE).as_ptr() as *const ::core::ffi::c_char,
        D3D10_DRIVER_TYPE_REFERENCE => return stringify!(D3D10_DRIVER_TYPE_REFERENCE).as_ptr() as *const ::core::ffi::c_char,
        D3D10_DRIVER_TYPE_NULL => return stringify!(D3D10_DRIVER_TYPE_NULL).as_ptr() as *const ::core::ffi::c_char,
        D3D10_DRIVER_TYPE_SOFTWARE => return stringify!(D3D10_DRIVER_TYPE_SOFTWARE).as_ptr() as *const ::core::ffi::c_char,
        D3D10_DRIVER_TYPE_WARP => return stringify!(D3D10_DRIVER_TYPE_WARP).as_ptr() as *const ::core::ffi::c_char,
        _ => {
            WINE_FIXME!("Unrecognised D3D10_DRIVER_TYPE %#x.\n", driver_type as ::core::ffi::c_uint);
            return b"unrecognised\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}
unsafe extern "C" fn d3d10_create_device(
    mut adapter: *mut IDXGIAdapter,
    driver_type: D3D10_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    sdk_version: UINT,
    device: *mut *mut ID3D10Device,
) -> HRESULT {
    let mut factory: *mut IDXGIFactory = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if sdk_version != D3D10_SDK_VERSION {
        WARN!(
            b"Invalid SDK version %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            sdk_version,
        );
        return E_INVALIDARG;
    }

    if !adapter.is_null() {
        IDXGIAdapter_AddRef(adapter);
        hr = IDXGIAdapter_GetParent(
            adapter,
            &raw const IID_IDXGIFactory,
            &raw mut factory as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            WARN!(
                b"Failed to get dxgi factory, returning %#lx.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                hr,
            );
            return hr;
        }
    } else {
        hr = CreateDXGIFactory(
            &raw const IID_IDXGIFactory,
            &raw mut factory as *mut *mut ::core::ffi::c_void,
        );
        if hr < 0 {
            WARN!(
                b"Failed to create dxgi factory, returning %#lx.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                hr,
            );
            return hr;
        }

        let mut path: u32 = 0;
        match driver_type as ::core::ffi::c_uint {
            D3D10_DRIVER_TYPE_WARP => {
                FIXME!(
                    b"WARP driver not implemented, falling back to hardware.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                path = 1;
            }
            D3D10_DRIVER_TYPE_HARDWARE => {
                path = 1;
            }
            D3D10_DRIVER_TYPE_NULL => {
                FIXME!(
                    b"NULL device not implemented, falling back to refrast.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                path = 2;
            }
            D3D10_DRIVER_TYPE_REFERENCE => {
                path = 2;
            }
            D3D10_DRIVER_TYPE_SOFTWARE => {
                path = 3;
            }
            _ => {
                FIXME!(
                    b"Unhandled driver type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    driver_type as ::core::ffi::c_uint,
                );
                IDXGIFactory_Release(factory);
                return E_FAIL;
            }
        }

        if path == 1 {
            hr = IDXGIFactory_EnumAdapters(factory, 0, &raw mut adapter);
            if hr < 0 {
                WARN!(
                    b"No adapters found, returning %#lx.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    hr,
                );
                IDXGIFactory_Release(factory);
                return hr;
            }
        } else if path == 2 {
            let refrast: HMODULE =
                LoadLibraryA(b"d3d10ref.dll\0".as_ptr() as LPCSTR) as HMODULE;
            if refrast.is_null() {
                WARN!(
                    b"Failed to load refrast, returning E_FAIL.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                IDXGIFactory_Release(factory);
                return E_FAIL;
            }
            hr = IDXGIFactory_CreateSoftwareAdapter(factory, refrast, &raw mut adapter);
            FreeLibrary(refrast);
            if hr < 0 {
                WARN!(
                    b"Failed to create a software adapter, returning %#lx.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    hr,
                );
                IDXGIFactory_Release(factory);
                return hr;
            }
        } else {
            if swrast.is_null() {
                WARN!(
                    b"Software device requested, but NULL swrast passed, returning E_FAIL.\n\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                );
                IDXGIFactory_Release(factory);
                return E_FAIL;
            }
            hr = IDXGIFactory_CreateSoftwareAdapter(factory, swrast, &raw mut adapter);
            if hr < 0 {
                WARN!(
                    b"Failed to create a software adapter, returning %#lx.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    hr,
                );
                IDXGIFactory_Release(factory);
                return hr;
            }
        }
    }

    hr = D3D10CoreCreateDevice(
        factory,
        adapter,
        flags,
        D3D_FEATURE_LEVEL_10_0,
        device,
    );
    IDXGIAdapter_Release(adapter);
    IDXGIFactory_Release(factory);
    if hr < 0 {
        WARN!(
            b"Failed to create a device, returning %#lx.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            hr,
        );
        return hr;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateDevice(
    adapter: *mut IDXGIAdapter,
    driver_type: D3D10_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    sdk_version: UINT,
    device: *mut *mut ID3D10Device,
) -> HRESULT {
    d3d10_create_device(adapter, driver_type, swrast, flags, sdk_version, device)
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateDeviceAndSwapChain(
    mut adapter: *mut IDXGIAdapter,
    mut driver_type: D3D10_DRIVER_TYPE,
    mut swrast: HMODULE,
    mut flags: UINT,
    mut sdk_version: UINT,
    mut swapchain_desc: *mut DXGI_SWAP_CHAIN_DESC,
    mut swapchain: *mut *mut IDXGISwapChain,
    mut device: *mut *mut ID3D10Device,
) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut::<IDXGIDevice>();
    let mut factory: *mut IDXGIFactory = core::ptr::null_mut::<IDXGIFactory>();
    let mut hr: HRESULT = 0;
    WINE_TRACE!("adapter %p, driver_type %s, swrast %p, flags %#x, sdk_version %d, swapchain_desc %p, swapchain %p, device %p\n", adapter, debug_d3d10_driver_type(driver_type), swrast, flags, sdk_version, swapchain_desc, swapchain, device);

    hr = d3d10_create_device(adapter, driver_type, swrast, flags, sdk_version, device);
    if hr < 0 {
        WINE_WARN!("Failed to create a device, returning %#lx.\n", hr);
        *device = core::ptr::null_mut::<ID3D10Device>();
        return hr;
    }

    WINE_TRACE!("Created ID3D10Device %p\n", *device);

    hr = ID3D10Device_QueryInterface(
        *device,
        &raw const IID_IDXGIDevice,
        &raw mut dxgi_device as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        WINE_ERR!("Failed to get a dxgi device from the d3d10 device, returning %#lx.\n", hr);
        ID3D10Device_Release(*device);
        *device = core::ptr::null_mut::<ID3D10Device>();
        return hr;
    }

    hr = IDXGIDevice_GetAdapter(dxgi_device, &raw mut adapter);
    IDXGIDevice_Release(dxgi_device);
    if hr < 0 {
        WINE_ERR!("Failed to get the device adapter, returning %#lx.\n", hr);
        ID3D10Device_Release(*device);
        *device = core::ptr::null_mut::<ID3D10Device>();
        return hr;
    }

    hr = IDXGIAdapter_GetParent(
        adapter,
        &raw const IID_IDXGIFactory,
        &raw mut factory as *mut *mut ::core::ffi::c_void,
    );
    IDXGIAdapter_Release(adapter);
    if hr < 0 {
        WINE_ERR!("Failed to get the adapter factory, returning %#lx.\n", hr);
        ID3D10Device_Release(*device);
        *device = core::ptr::null_mut::<ID3D10Device>();
        return hr;
    }

    hr = IDXGIFactory_CreateSwapChain(factory, *device as *mut IUnknown, swapchain_desc, swapchain);
    IDXGIFactory_Release(factory);
    if hr < 0 {
        ID3D10Device_Release(*device);
        *device = core::ptr::null_mut::<ID3D10Device>();

        WINE_WARN!("Failed to create a swapchain, returning %#lx.\n", hr);
        return hr;
    }

    WINE_TRACE!("Created IDXGISwapChain %p\n", *swapchain);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CompileEffectFromMemory(
    data: *mut core::ffi::c_void,
    data_size: SIZE_T,
    filename: *const core::ffi::c_char,
    defines: *const D3D10_SHADER_MACRO,
    include: *mut ID3D10Include,
    hlsl_flags: UINT,
    fx_flags: UINT,
    effect: *mut *mut ID3D10Blob,
    errors: *mut *mut ID3D10Blob,
) -> HRESULT {
    D3DCompileFromMemory(
        data,
        data_size,
        filename,
        defines,
        include,
        core::ptr::null_mut(),
        b"fx_4_0\0".as_ptr() as *const core::ffi::c_char,
        hlsl_flags,
        fx_flags,
        effect,
        errors,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3D10GetVertexShaderProfile(device: *mut ID3D10Device) -> *const core::ffi::c_char {
    WINE_FIXME!("device %p stub!\n", device);
    return b"vs_4_0\0".as_ptr() as *const core::ffi::c_char;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10GetGeometryShaderProfile(
    device: *mut ID3D10Device,
) -> *const ::core::ffi::c_char {
    WINE_FIXME!("device %p stub!\n", device);
    return b"gs_4_0\0" as *const u8 as *const ::core::ffi::c_char;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10GetPixelShaderProfile(
    mut device: *mut ID3D10Device,
) -> *const core::ffi::c_char {
    WINE_FIXME!("device %p stub!\n", device);
    return b"ps_4_0\0" as *const u8 as *const core::ffi::c_char;
}
