use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// File-scope preamble of d3d10_1_main.c: no declarations to emit.
// `#define COBJMACROS` has no value and only enables C macros, so it is dropped.
// `WINE_DEFAULT_DEBUG_CHANNEL(d3d10)` is a debug-channel macro with no Rust equivalent.
// The `D3D10CoreCreateDevice` prototype is a forward declaration of a function translated separately.
// `#undef WINE_D3D10_TO_STR` has no effect on output.

unsafe extern "C" fn debug_d3d10_driver_type(
    driver_type: D3D10_DRIVER_TYPE,
) -> *const ::core::ffi::c_char {
    match driver_type as ::core::ffi::c_uint {
        D3D10_DRIVER_TYPE_HARDWARE => {
            return concat!(stringify!(D3D10_DRIVER_TYPE_HARDWARE), "\0").as_ptr()
                as *const ::core::ffi::c_char;
        }
        D3D10_DRIVER_TYPE_REFERENCE => {
            return concat!(stringify!(D3D10_DRIVER_TYPE_REFERENCE), "\0").as_ptr()
                as *const ::core::ffi::c_char;
        }
        D3D10_DRIVER_TYPE_NULL => {
            return concat!(stringify!(D3D10_DRIVER_TYPE_NULL), "\0").as_ptr()
                as *const ::core::ffi::c_char;
        }
        D3D10_DRIVER_TYPE_SOFTWARE => {
            return concat!(stringify!(D3D10_DRIVER_TYPE_SOFTWARE), "\0").as_ptr()
                as *const ::core::ffi::c_char;
        }
        D3D10_DRIVER_TYPE_WARP => {
            return concat!(stringify!(D3D10_DRIVER_TYPE_WARP), "\0").as_ptr()
                as *const ::core::ffi::c_char;
        }
        _ => {
            WINE_FIXME!("Unrecognized D3D10_DRIVER_TYPE %#x.\n", driver_type as ::core::ffi::c_uint);
            return b"unrecognized\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}

unsafe extern "C" fn debug_d3d10_feature_level(
    mut feature_level: D3D10_FEATURE_LEVEL1,
) -> *const ::core::ffi::c_char {
    match feature_level {
        D3D10_FEATURE_LEVEL_10_0 => {
            return concat!(stringify!(D3D10_FEATURE_LEVEL_10_0), "\0").as_ptr() as *const ::core::ffi::c_char;
        }
        D3D10_FEATURE_LEVEL_10_1 => {
            return concat!(stringify!(D3D10_FEATURE_LEVEL_10_1), "\0").as_ptr() as *const ::core::ffi::c_char;
        }
        D3D10_FEATURE_LEVEL_9_1 => {
            return concat!(stringify!(D3D10_FEATURE_LEVEL_9_1), "\0").as_ptr() as *const ::core::ffi::c_char;
        }
        D3D10_FEATURE_LEVEL_9_2 => {
            return concat!(stringify!(D3D10_FEATURE_LEVEL_9_2), "\0").as_ptr() as *const ::core::ffi::c_char;
        }
        D3D10_FEATURE_LEVEL_9_3 => {
            return concat!(stringify!(D3D10_FEATURE_LEVEL_9_3), "\0").as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            WINE_FIXME!("Unrecognized D3D10_FEATURE_LEVEL1 %#x.\n", feature_level as ::core::ffi::c_uint);
            return b"unrecognized\0" as *const u8 as *const ::core::ffi::c_char;
        }
    }
}

unsafe extern "C" fn d3d_feature_level_from_d3d10_1(level: D3D10_FEATURE_LEVEL1) -> D3D_FEATURE_LEVEL {
    return level as D3D_FEATURE_LEVEL;
}

unsafe extern "C" fn d3d10_create_device1(
    mut adapter: *mut IDXGIAdapter,
    mut driver_type: D3D10_DRIVER_TYPE,
    mut swrast: HMODULE,
    mut flags: UINT,
    mut hw_level: D3D10_FEATURE_LEVEL1,
    mut sdk_version: UINT,
    mut device: *mut *mut ID3D10Device1,
) -> HRESULT {
    let mut factory: *mut IDXGIFactory = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        "adapter %p, driver_type %s, swrast %p, flags %#x, hw_level %s, sdk_version %d, device %p.\n",
        adapter,
        debug_d3d10_driver_type(driver_type),
        swrast,
        flags,
        debug_d3d10_feature_level(hw_level),
        sdk_version,
        device
    );

    if device.is_null() {
        return E_INVALIDARG;
    }

    *device = core::ptr::null_mut();

    if hw_level as u64 == 0 {
        return E_INVALIDARG;
    }

    if !adapter.is_null() {
        hr = IDXGIAdapter_GetParent(
            adapter,
            &raw const IID_IDXGIFactory,
            &raw mut factory as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            WARN!("Failed to get dxgi factory, hr %#lx.\n", hr);
            return hr;
        }
        IDXGIAdapter_AddRef(adapter);
    } else {
        hr = CreateDXGIFactory(
            &raw const IID_IDXGIFactory,
            &raw mut factory as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            WARN!("Failed to create dxgi factory, hr %#lx.\n", hr);
            return hr;
        }

        // switch (driver_type): cases with fallthrough mapped to a route selector
        let route: u8 = match driver_type as core::ffi::c_uint {
            D3D10_DRIVER_TYPE_WARP => {
                FIXME!("WARP driver not implemented, falling back to hardware.\n");
                0
            }
            D3D10_DRIVER_TYPE_HARDWARE => 0,
            D3D10_DRIVER_TYPE_NULL => {
                FIXME!("NULL device not implemented, falling back to refrast.\n");
                1
            }
            D3D10_DRIVER_TYPE_REFERENCE => 1,
            D3D10_DRIVER_TYPE_SOFTWARE => 2,
            _ => {
                FIXME!("Unhandled driver type %#x.\n", driver_type as core::ffi::c_uint);
                IDXGIFactory_Release(factory);
                return E_FAIL;
            }
        };

        match route {
            0 => {
                hr = IDXGIFactory_EnumAdapters(factory, 0, &raw mut adapter);
                if hr < 0 {
                    WARN!("No adapters found, hr %#lx.\n", hr);
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            1 => {
                let mut refrast: HMODULE = core::ptr::null_mut();
                refrast = LoadLibraryA(b"d3d10ref.dll\0".as_ptr() as LPCSTR) as HMODULE;
                if refrast.is_null() {
                    WARN!("Failed to load refrast, returning E_FAIL.\n");
                    IDXGIFactory_Release(factory);
                    return E_FAIL;
                }
                hr = IDXGIFactory_CreateSoftwareAdapter(factory, refrast, &raw mut adapter);
                FreeLibrary(refrast);
                if hr < 0 {
                    WARN!("Failed to create a software adapter, hr %#lx.\n", hr);
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            2 => {
                if swrast.is_null() {
                    WARN!("Software device requested, but NULL swrast passed, returning E_FAIL.\n");
                    IDXGIFactory_Release(factory);
                    return E_FAIL;
                }
                hr = IDXGIFactory_CreateSoftwareAdapter(factory, swrast, &raw mut adapter);
                if hr < 0 {
                    WARN!("Failed to create a software adapter, hr %#lx.\n", hr);
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            _ => {}
        }
    }

    hr = D3D10CoreCreateDevice(
        factory,
        adapter,
        flags,
        d3d_feature_level_from_d3d10_1(hw_level),
        device as *mut *mut ID3D10Device,
    );
    IDXGIAdapter_Release(adapter);
    IDXGIFactory_Release(factory);
    if hr < 0 {
        WARN!("Failed to create a device, hr %#lx.\n", hr);
        return hr;
    }

    TRACE!("Created device %p.\n", *device);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateDevice1(
    adapter: *mut IDXGIAdapter,
    driver_type: D3D10_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    hw_level: D3D10_FEATURE_LEVEL1,
    sdk_version: UINT,
    device: *mut *mut ID3D10Device1,
) -> HRESULT {
    d3d10_create_device1(adapter, driver_type, swrast, flags, hw_level, sdk_version, device)
}

#[no_mangle]
pub unsafe extern "system" fn D3D10CreateDeviceAndSwapChain1(
    mut adapter: *mut IDXGIAdapter,
    driver_type: D3D10_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    feature_level: D3D10_FEATURE_LEVEL1,
    sdk_version: UINT,
    swapchain_desc: *mut DXGI_SWAP_CHAIN_DESC,
    swapchain: *mut *mut IDXGISwapChain,
    device: *mut *mut ID3D10Device1,
) -> HRESULT {
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut factory: *mut IDXGIFactory = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if !swapchain.is_null() {
        *swapchain = core::ptr::null_mut();
    }

    if device.is_null() {
        return E_INVALIDARG;
    }

    /* Avoid forwarding to D3D10CreateDevice1(), since it breaks applications
     * hooking these entry-points. */
    hr = d3d10_create_device1(
        adapter,
        driver_type,
        swrast,
        flags,
        feature_level,
        sdk_version,
        device,
    );
    if hr < 0 {
        WARN!("Failed to create a device, returning %#lx.\n", hr);
        *device = core::ptr::null_mut();
        return hr;
    }

    'cleanup: {
        if !swapchain.is_null() {
            hr = ID3D10Device1_QueryInterface(
                *device,
                core::ptr::addr_of!(IID_IDXGIDevice),
                core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                ERR!("Failed to get a dxgi device from the d3d10 device, returning %#lx.\n", hr);
                break 'cleanup;
            }

            hr = IDXGIDevice_GetAdapter(dxgi_device, core::ptr::addr_of_mut!(adapter));
            IDXGIDevice_Release(dxgi_device);
            if hr < 0 {
                ERR!("Failed to get the device adapter, returning %#lx.\n", hr);
                break 'cleanup;
            }

            hr = IDXGIAdapter_GetParent(
                adapter,
                core::ptr::addr_of!(IID_IDXGIFactory),
                core::ptr::addr_of_mut!(factory) as *mut *mut core::ffi::c_void,
            );
            IDXGIAdapter_Release(adapter);
            if hr < 0 {
                ERR!("Failed to get the adapter factory, returning %#lx.\n", hr);
                break 'cleanup;
            }

            hr = IDXGIFactory_CreateSwapChain(
                factory,
                *device as *mut IUnknown,
                swapchain_desc,
                swapchain,
            );
            IDXGIFactory_Release(factory);
            if hr < 0 {
                WARN!("Failed to create a swapchain, returning %#lx.\n", hr);
                break 'cleanup;
            }
        }

        return S_OK;
    }

    ID3D10Device1_Release(*device);
    *device = core::ptr::null_mut();
    return hr;
}
