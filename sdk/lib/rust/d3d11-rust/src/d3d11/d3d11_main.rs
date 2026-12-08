// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;
unsafe extern "C" fn debug_d3d_driver_type(driver_type: D3D_DRIVER_TYPE) -> *const core::ffi::c_char {
    match driver_type {
        D3D_DRIVER_TYPE_UNKNOWN => concat!(stringify!(D3D_DRIVER_TYPE_UNKNOWN), "\0").as_ptr() as *const core::ffi::c_char,
        D3D_DRIVER_TYPE_HARDWARE => concat!(stringify!(D3D_DRIVER_TYPE_HARDWARE), "\0").as_ptr() as *const core::ffi::c_char,
        D3D_DRIVER_TYPE_REFERENCE => concat!(stringify!(D3D_DRIVER_TYPE_REFERENCE), "\0").as_ptr() as *const core::ffi::c_char,
        D3D_DRIVER_TYPE_NULL => concat!(stringify!(D3D_DRIVER_TYPE_NULL), "\0").as_ptr() as *const core::ffi::c_char,
        D3D_DRIVER_TYPE_SOFTWARE => concat!(stringify!(D3D_DRIVER_TYPE_SOFTWARE), "\0").as_ptr() as *const core::ffi::c_char,
        D3D_DRIVER_TYPE_WARP => concat!(stringify!(D3D_DRIVER_TYPE_WARP), "\0").as_ptr() as *const core::ffi::c_char,
        _ => wine_dbg_sprintf(
            b"Unrecognized D3D_DRIVER_TYPE %#x\n\0".as_ptr() as *const core::ffi::c_char,
            driver_type as core::ffi::c_uint,
        ),
    }
}

unsafe extern "system" fn layer_init(id: dxgi_device_layer_id, count: *mut DWORD, values: *mut DWORD) -> HRESULT {
    WINE_TRACE!("id %#x, count %p, values %p\n", id as ::core::ffi::c_uint, count, values);
    if id as ::core::ffi::c_uint != DXGI_DEVICE_LAYER_D3D10_DEVICE as ::core::ffi::c_uint {
        WINE_WARN!("Unknown layer id %#x\n", id as ::core::ffi::c_uint);
        return E_NOTIMPL;
    }
    return S_OK;
}

unsafe extern "system" fn layer_get_size(
    mut id: dxgi_device_layer_id,
    mut args: *mut layer_get_size_args,
    mut unknown0: DWORD,
) -> UINT {
    WINE_TRACE!("id %#x, args %p, unknown0 %#lx.\n", id as ::core::ffi::c_uint, args, unknown0);
    if id as ::core::ffi::c_uint != DXGI_DEVICE_LAYER_D3D10_DEVICE as ::core::ffi::c_uint {
        WINE_WARN!("Unknown layer id %#x\n", id as ::core::ffi::c_uint);
        return 0 as UINT;
    }
    return ::core::mem::size_of::<d3d_device>() as UINT;
}

unsafe extern "system" fn layer_create(id: dxgi_device_layer_id, layer_base: *mut *mut ::core::ffi::c_void, unknown0: DWORD, device_object: *mut ::core::ffi::c_void, riid: REFIID, device_layer: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let _ = unknown0;
    let _ = riid;
    let mut object: *mut d3d_device = ::core::ptr::null_mut::<d3d_device>();
    if id as ::core::ffi::c_uint != DXGI_DEVICE_LAYER_D3D10_DEVICE as ::core::ffi::c_uint {
        WARN!(b"Unknown layer id %#x\n\0".as_ptr() as PCHAR, id as ::core::ffi::c_uint);
        *device_layer = core::ptr::null_mut();
        return E_NOTIMPL;
    }
    object = *layer_base as *mut d3d_device;
    d3d_device_init(object, device_object);
    *device_layer = &raw mut (*object).IUnknown_inner as *mut ::core::ffi::c_void;
    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3D11CoreRegisterLayers() -> HRESULT {
    static layers: [dxgi_device_layer; 1] = [dxgi_device_layer {
        id: DXGI_DEVICE_LAYER_D3D10_DEVICE,
        init: Some(layer_init),
        get_size: Some(layer_get_size),
        create: Some(layer_create),
    }];

    DXGID3D10RegisterLayers(
        core::ptr::addr_of!(layers) as *const dxgi_device_layer,
        ARRAY_SIZE!(layers) as UINT,
    );

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3D11CoreCreateDevice(
    factory: *mut IDXGIFactory,
    adapter: *mut IDXGIAdapter,
    flags: UINT,
    feature_levels: *const D3D_FEATURE_LEVEL,
    levels: UINT,
    device: *mut *mut ID3D11Device,
) -> HRESULT {
    let mut d3d_device: *mut d3d_device = core::ptr::null_mut();
    let mut dxgi_device: *mut IUnknown = core::ptr::null_mut();
    let mut d3d11: HMODULE = core::ptr::null_mut();
    let mut hr: HRESULT;

    d3d11 = GetModuleHandleA(b"d3d11.dll\0".as_ptr() as LPCSTR);
    hr = DXGID3D10CreateDevice(
        d3d11,
        factory,
        adapter,
        flags,
        feature_levels,
        levels,
        &mut dxgi_device as *mut *mut IUnknown as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!(b"Failed to create device, returning %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }

    hr = IUnknown_QueryInterface(
        dxgi_device,
        &IID_ID3D11Device,
        device as *mut *mut core::ffi::c_void,
    );
    IUnknown_Release(dxgi_device);
    if hr < 0 {
        ERR!(b"Failed to query ID3D11Device interface, returning E_FAIL.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    d3d_device = impl_from_ID3D11Device(*device);
    if d3d_device.is_null() {
        ERR!(b"Failed to retrieve device impl, returning E_FAIL.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }
    (*d3d_device).d3d11_only = (TRUE as i32);

    return S_OK;
}
unsafe extern "C" fn d3d11_create_device(
    mut adapter: *mut IDXGIAdapter,
    driver_type: D3D_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    mut feature_levels: *const D3D_FEATURE_LEVEL,
    mut levels: UINT,
    sdk_version: UINT,
    device_out: *mut *mut ID3D11Device,
    obtained_feature_level: *mut D3D_FEATURE_LEVEL,
    immediate_context: *mut *mut ID3D11DeviceContext,
) -> HRESULT {
    static mut default_feature_levels: [D3D_FEATURE_LEVEL; 6] = [
        D3D_FEATURE_LEVEL_11_0,
        D3D_FEATURE_LEVEL_10_1,
        D3D_FEATURE_LEVEL_10_0,
        D3D_FEATURE_LEVEL_9_3,
        D3D_FEATURE_LEVEL_9_2,
        D3D_FEATURE_LEVEL_9_1,
    ];
    let mut factory: *mut IDXGIFactory = core::ptr::null_mut();
    let mut device: *mut ID3D11Device = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        b"adapter %p, driver_type %s, swrast %p, flags %#x, feature_levels %p, levels %u, sdk_version %u, device %p, obtained_feature_level %p, immediate_context %p.\n\0"
            .as_ptr() as *const core::ffi::c_char,
        adapter,
        debug_d3d_driver_type(driver_type),
        swrast,
        flags,
        feature_levels,
        levels,
        sdk_version,
        device_out,
        obtained_feature_level,
        immediate_context,
    );

    if !device_out.is_null() {
        *device_out = core::ptr::null_mut();
    }
    if !obtained_feature_level.is_null() {
        *obtained_feature_level = 0;
    }
    if !immediate_context.is_null() {
        *immediate_context = core::ptr::null_mut();
    }

    if !adapter.is_null() {
        IDXGIAdapter_AddRef(adapter);
        hr = IDXGIAdapter_GetParent(
            adapter,
            &IID_IDXGIFactory,
            &mut factory as *mut *mut IDXGIFactory as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            WARN!(
                b"Failed to get dxgi factory, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                hr,
            );
            return hr;
        }
    } else {
        hr = CreateDXGIFactory1(
            &IID_IDXGIFactory,
            &mut factory as *mut *mut IDXGIFactory as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            WARN!(
                b"Failed to create dxgi factory, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                hr,
            );
            return hr;
        }

        match driver_type {
            D3D_DRIVER_TYPE_WARP => {
                FIXME!(
                    b"WARP driver not implemented, falling back to hardware.\n\0".as_ptr() as *const core::ffi::c_char,
                );
                hr = IDXGIFactory_EnumAdapters(factory, 0, &mut adapter);
                if hr < 0 {
                    WARN!(
                        b"No adapters found, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                        hr,
                    );
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            D3D_DRIVER_TYPE_HARDWARE => {
                hr = IDXGIFactory_EnumAdapters(factory, 0, &mut adapter);
                if hr < 0 {
                    WARN!(
                        b"No adapters found, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                        hr,
                    );
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            D3D_DRIVER_TYPE_NULL => {
                FIXME!(
                    b"NULL device not implemented, falling back to refrast.\n\0".as_ptr() as *const core::ffi::c_char,
                );
                let refrast: HMODULE =
                    LoadLibraryA(b"d3d11ref.dll\0".as_ptr() as LPCSTR) as HMODULE;
                if refrast.is_null() {
                    WARN!(
                        b"Failed to load refrast, returning E_FAIL.\n\0".as_ptr() as *const core::ffi::c_char,
                    );
                    IDXGIFactory_Release(factory);
                    return E_FAIL;
                }
                hr = IDXGIFactory_CreateSoftwareAdapter(factory, refrast, &mut adapter);
                FreeLibrary(refrast);
                if hr < 0 {
                    WARN!(
                        b"Failed to create a software adapter, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                        hr,
                    );
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            D3D_DRIVER_TYPE_REFERENCE => {
                let refrast: HMODULE =
                    LoadLibraryA(b"d3d11ref.dll\0".as_ptr() as LPCSTR) as HMODULE;
                if refrast.is_null() {
                    WARN!(
                        b"Failed to load refrast, returning E_FAIL.\n\0".as_ptr() as *const core::ffi::c_char,
                    );
                    IDXGIFactory_Release(factory);
                    return E_FAIL;
                }
                hr = IDXGIFactory_CreateSoftwareAdapter(factory, refrast, &mut adapter);
                FreeLibrary(refrast);
                if hr < 0 {
                    WARN!(
                        b"Failed to create a software adapter, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                        hr,
                    );
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            D3D_DRIVER_TYPE_SOFTWARE => {
                if swrast.is_null() {
                    WARN!(
                        b"Software device requested, but NULL swrast passed, returning E_FAIL.\n\0".as_ptr() as *const core::ffi::c_char,
                    );
                    IDXGIFactory_Release(factory);
                    return E_FAIL;
                }
                hr = IDXGIFactory_CreateSoftwareAdapter(factory, swrast, &mut adapter);
                if hr < 0 {
                    WARN!(
                        b"Failed to create a software adapter, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                        hr,
                    );
                    IDXGIFactory_Release(factory);
                    return hr;
                }
            }
            _ => {
                FIXME!(
                    b"Unhandled driver type %#x.\n\0".as_ptr() as *const core::ffi::c_char,
                    driver_type as core::ffi::c_uint,
                );
                IDXGIFactory_Release(factory);
                return E_FAIL;
            }
        }
    }

    if feature_levels.is_null() {
        feature_levels = core::ptr::addr_of!(default_feature_levels) as *const D3D_FEATURE_LEVEL;
        levels = ARRAY_SIZE!(default_feature_levels) as UINT;
    }
    hr = D3D11CoreCreateDevice(
        factory,
        adapter,
        flags,
        feature_levels,
        levels,
        &mut device,
    );
    IDXGIAdapter_Release(adapter);
    IDXGIFactory_Release(factory);
    if hr < 0 {
        WARN!(
            b"Failed to create a device, returning %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
            hr,
        );
        return hr;
    }

    TRACE!(
        b"Created ID3D11Device %p.\n\0".as_ptr() as *const core::ffi::c_char,
        device,
    );

    if !obtained_feature_level.is_null() {
        *obtained_feature_level = ID3D11Device_GetFeatureLevel(device);
    }

    if !immediate_context.is_null() {
        ID3D11Device_GetImmediateContext(device, immediate_context);
    }

    if !device_out.is_null() {
        *device_out = device;
    } else {
        ID3D11Device_Release(device);
    }

    if !device_out.is_null() || !immediate_context.is_null() {
        S_OK
    } else {
        S_FALSE
    }
}

#[no_mangle]
pub unsafe extern "system" fn D3D11CreateDevice(
    adapter: *mut IDXGIAdapter,
    driver_type: D3D_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    feature_levels: *const D3D_FEATURE_LEVEL,
    levels: UINT,
    sdk_version: UINT,
    device_out: *mut *mut ID3D11Device,
    obtained_feature_level: *mut D3D_FEATURE_LEVEL,
    immediate_context: *mut *mut ID3D11DeviceContext,
) -> HRESULT {
    d3d11_create_device(adapter, driver_type, swrast, flags, feature_levels, levels, sdk_version, device_out, obtained_feature_level, immediate_context)
}

#[no_mangle]
pub unsafe extern "system" fn D3D11CreateDeviceAndSwapChain(
    mut adapter: *mut IDXGIAdapter,
    driver_type: D3D_DRIVER_TYPE,
    swrast: HMODULE,
    flags: UINT,
    feature_levels: *const D3D_FEATURE_LEVEL,
    levels: UINT,
    sdk_version: UINT,
    swapchain_desc: *const DXGI_SWAP_CHAIN_DESC,
    swapchain: *mut *mut IDXGISwapChain,
    device_out: *mut *mut ID3D11Device,
    obtained_feature_level: *mut D3D_FEATURE_LEVEL,
    immediate_context: *mut *mut ID3D11DeviceContext,
) -> HRESULT {
    let mut desc: DXGI_SWAP_CHAIN_DESC = core::mem::zeroed();
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut factory: *mut IDXGIFactory = core::ptr::null_mut();
    let mut device: *mut ID3D11Device = core::ptr::null_mut();
    let mut hr: HRESULT;

    if !swapchain.is_null() {
        *swapchain = core::ptr::null_mut();
    }
    if !device_out.is_null() {
        *device_out = core::ptr::null_mut();
    }

    hr = d3d11_create_device(
        adapter,
        driver_type,
        swrast,
        flags,
        feature_levels,
        levels,
        sdk_version,
        core::ptr::addr_of_mut!(device),
        obtained_feature_level,
        immediate_context,
    );
    if hr < 0 {
        WARN!(
            b"Failed to create a device, returning %#lx.\n\0" as *const u8 as *const core::ffi::c_char,
            hr,
        );
        return hr;
    }

    let ok: bool = 'swap: {
        if !swapchain.is_null() {
            hr = ID3D11Device_QueryInterface(
                device,
                core::ptr::addr_of!(IID_IDXGIDevice),
                core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void,
            );
            if hr < 0 {
                ERR!(
                    b"Failed to get a dxgi device from the d3d11 device, returning %#lx.\n\0" as *const u8 as *const core::ffi::c_char,
                    hr,
                );
                break 'swap false;
            }

            hr = IDXGIDevice_GetAdapter(dxgi_device, core::ptr::addr_of_mut!(adapter));
            IDXGIDevice_Release(dxgi_device);
            if hr < 0 {
                ERR!(
                    b"Failed to get the device adapter, returning %#lx.\n\0" as *const u8 as *const core::ffi::c_char,
                    hr,
                );
                break 'swap false;
            }

            hr = IDXGIAdapter_GetParent(
                adapter,
                core::ptr::addr_of!(IID_IDXGIFactory),
                core::ptr::addr_of_mut!(factory) as *mut *mut core::ffi::c_void,
            );
            IDXGIAdapter_Release(adapter);
            if hr < 0 {
                ERR!(
                    b"Failed to get the adapter factory, returning %#lx.\n\0" as *const u8 as *const core::ffi::c_char,
                    hr,
                );
                break 'swap false;
            }

            desc = *swapchain_desc;
            hr = IDXGIFactory_CreateSwapChain(
                factory,
                device as *mut IUnknown,
                core::ptr::addr_of_mut!(desc),
                swapchain,
            );
            IDXGIFactory_Release(factory);
            if hr < 0 {
                WARN!(
                    b"Failed to create a swapchain, returning %#lx.\n\0" as *const u8 as *const core::ffi::c_char,
                    hr,
                );
                break 'swap false;
            }
        }
        true
    };

    if !ok {
        ID3D11Device_Release(device);
        if !obtained_feature_level.is_null() {
            *obtained_feature_level = 0;
        }
        if !immediate_context.is_null() {
            ID3D11DeviceContext_Release(*immediate_context);
            *immediate_context = core::ptr::null_mut();
        }
        return hr;
    }

    if !device_out.is_null() {
        *device_out = device;
    } else {
        ID3D11Device_Release(device);
    }

    return if !swapchain.is_null() || !device_out.is_null() || !immediate_context.is_null() {
        S_OK
    } else {
        S_FALSE
    };
}

#[no_mangle]
pub unsafe extern "system" fn D3D11On12CreateDevice(
    device: *mut IUnknown,
    flags: UINT,
    feature_levels: *const D3D_FEATURE_LEVEL,
    feature_level_count: UINT,
    queues: *mut *const IUnknown,
    queue_count: UINT,
    node_mask: UINT,
    d3d11_device: *mut *mut ID3D11Device,
    d3d11_immediate_context: *mut *mut ID3D11DeviceContext,
    obtained_feature_level: *mut D3D_FEATURE_LEVEL,
) -> HRESULT {
    FIXME!("device %p, flags %#x, feature_levels %p, feature_level_count %u, queues %p, queue_count %u, node_mask 0x%08x, d3d11_device %p, d3d11_immediate_context %p, obtained_feature_level %p stub!\n", device, flags, feature_levels, feature_level_count, queues, queue_count, node_mask, d3d11_device, d3d11_immediate_context, obtained_feature_level);
    E_NOTIMPL
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Direct3D 11
//  *
//  * Copyright 2008 Henri Verbeet for CodeWeavers
//  * Copyright 2013 Austin English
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
//  *
//  */
//
// #define D3D11_INIT_GUID
// #include "d3d11_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3d11);
//
// static const char *debug_d3d_driver_type(D3D_DRIVER_TYPE driver_type)
// {
//     switch (driver_type)
//     {
//
//         case D3D_DRIVER_TYPE_UNKNOWN: return #D3D_DRIVER_TYPE_UNKNOWN;
//         case D3D_DRIVER_TYPE_HARDWARE: return #D3D_DRIVER_TYPE_HARDWARE;
//         case D3D_DRIVER_TYPE_REFERENCE: return #D3D_DRIVER_TYPE_REFERENCE;
//         case D3D_DRIVER_TYPE_NULL: return #D3D_DRIVER_TYPE_NULL;
//         case D3D_DRIVER_TYPE_SOFTWARE: return #D3D_DRIVER_TYPE_SOFTWARE;
//         case D3D_DRIVER_TYPE_WARP: return #D3D_DRIVER_TYPE_WARP;
// #undef D3D11_TO_STR
//         default:
//             return wine_dbg_sprintf("Unrecognized D3D_DRIVER_TYPE %#x\n", driver_type);
//     }
// }
//
// static HRESULT WINAPI layer_init(enum dxgi_device_layer_id id, DWORD *count, DWORD *values)
// {
//     TRACE("id %#x, count %p, values %p\n", id, count, values);
//
//     if (id != DXGI_DEVICE_LAYER_D3D10_DEVICE)
//     {
//         WARN("Unknown layer id %#x\n", id);
//         return E_NOTIMPL;
//     }
//
//     return S_OK;
// }
//
// static UINT WINAPI layer_get_size(enum dxgi_device_layer_id id, struct layer_get_size_args *args, DWORD unknown0)
// {
//     TRACE("id %#x, args %p, unknown0 %#lx.\n", id, args, unknown0);
//
//     if (id != DXGI_DEVICE_LAYER_D3D10_DEVICE)
//     {
//         WARN("Unknown layer id %#x\n", id);
//         return 0;
//     }
//
//     return sizeof(struct d3d_device);
// }
//
// static HRESULT WINAPI layer_create(enum dxgi_device_layer_id id, void **layer_base, DWORD unknown0,
//         void *device_object, REFIID riid, void **device_layer)
// {
//     struct d3d_device *object;
//
//     TRACE("id %#x, layer_base %p, unknown0 %#lx, device_object %p, riid %s, device_layer %p.\n",
//             id, layer_base, unknown0, device_object, debugstr_guid(riid), device_layer);
//
//     if (id != DXGI_DEVICE_LAYER_D3D10_DEVICE)
//     {
//         WARN("Unknown layer id %#x\n", id);
//         *device_layer = NULL;
//         return E_NOTIMPL;
//     }
//
//     object = *layer_base;
//     d3d_device_init(object, device_object);
//     *device_layer = &object->IUnknown_inner;
//
//     TRACE("Created d3d10 device at %p\n", object);
//
//     return S_OK;
// }
//
// HRESULT WINAPI D3D11CoreRegisterLayers(void)
// {
//     static const struct dxgi_device_layer layers[] =
//     {
//         {DXGI_DEVICE_LAYER_D3D10_DEVICE, layer_init, layer_get_size, layer_create},
//     };
//
//     DXGID3D10RegisterLayers(layers, ARRAY_SIZE(layers));
//
//     return S_OK;
// }
//
// HRESULT WINAPI D3D11CoreCreateDevice(IDXGIFactory *factory, IDXGIAdapter *adapter, UINT flags,
//         const D3D_FEATURE_LEVEL *feature_levels, UINT levels, ID3D11Device **device)
// {
//     struct d3d_device *d3d_device;
//     IUnknown *dxgi_device;
//     HMODULE d3d11;
//     HRESULT hr;
//
//     TRACE("factory %p, adapter %p, flags %#x, feature_levels %p, levels %u, device %p.\n",
//             factory, adapter, flags, feature_levels, levels, device);
//
//     d3d11 = GetModuleHandleA("d3d11.dll");
//     hr = DXGID3D10CreateDevice(d3d11, factory, adapter, flags, feature_levels, levels, (void **)&dxgi_device);
//     if (FAILED(hr))
//     {
//         WARN("Failed to create device, returning %#lx.\n", hr);
//         return hr;
//     }
//
//     hr = IUnknown_QueryInterface(dxgi_device, &IID_ID3D11Device, (void **)device);
//     IUnknown_Release(dxgi_device);
//     if (FAILED(hr))
//     {
//         ERR("Failed to query ID3D11Device interface, returning E_FAIL.\n");
//         return E_FAIL;
//     }
//
//     if (!(d3d_device = impl_from_ID3D11Device(*device)))
//     {
//         ERR("Failed to retrieve device impl, returning E_FAIL.\n");
//         return E_FAIL;
//     }
//     d3d_device->d3d11_only = TRUE;
//
//     return S_OK;
// }
//
// static HRESULT d3d11_create_device(IDXGIAdapter *adapter, D3D_DRIVER_TYPE driver_type, HMODULE swrast, UINT flags,
//         const D3D_FEATURE_LEVEL *feature_levels, UINT levels, UINT sdk_version, ID3D11Device **device_out,
//         D3D_FEATURE_LEVEL *obtained_feature_level, ID3D11DeviceContext **immediate_context)
// {
//     static const D3D_FEATURE_LEVEL default_feature_levels[] =
//     {
//         D3D_FEATURE_LEVEL_11_0,
//         D3D_FEATURE_LEVEL_10_1,
//         D3D_FEATURE_LEVEL_10_0,
//         D3D_FEATURE_LEVEL_9_3,
//         D3D_FEATURE_LEVEL_9_2,
//         D3D_FEATURE_LEVEL_9_1,
//     };
//     IDXGIFactory *factory;
//     ID3D11Device *device;
//     HRESULT hr;
//
//     TRACE("adapter %p, driver_type %s, swrast %p, flags %#x, feature_levels %p, levels %u, sdk_version %u, "
//             "device %p, obtained_feature_level %p, immediate_context %p.\n",
//             adapter, debug_d3d_driver_type(driver_type), swrast, flags, feature_levels, levels, sdk_version,
//             device_out, obtained_feature_level, immediate_context);
//
//     if (device_out)
//         *device_out = NULL;
//     if (obtained_feature_level)
//         *obtained_feature_level = 0;
//     if (immediate_context)
//         *immediate_context = NULL;
//
//     if (adapter)
//     {
//         IDXGIAdapter_AddRef(adapter);
//         hr = IDXGIAdapter_GetParent(adapter, &IID_IDXGIFactory, (void **)&factory);
//         if (FAILED(hr))
//         {
//             WARN("Failed to get dxgi factory, returning %#lx.\n", hr);
//             return hr;
//         }
//     }
//     else
//     {
//         hr = CreateDXGIFactory1(&IID_IDXGIFactory, (void **)&factory);
//         if (FAILED(hr))
//         {
//             WARN("Failed to create dxgi factory, returning %#lx.\n", hr);
//             return hr;
//         }
//
//         switch(driver_type)
//         {
//             case D3D_DRIVER_TYPE_WARP:
//                 FIXME("WARP driver not implemented, falling back to hardware.\n");
//             case D3D_DRIVER_TYPE_HARDWARE:
//             {
//                 hr = IDXGIFactory_EnumAdapters(factory, 0, &adapter);
//                 if (FAILED(hr))
//                 {
//                     WARN("No adapters found, returning %#lx.\n", hr);
//                     IDXGIFactory_Release(factory);
//                     return hr;
//                 }
//                 break;
//             }
//
//             case D3D_DRIVER_TYPE_NULL:
//                 FIXME("NULL device not implemented, falling back to refrast.\n");
//                 /* fall through, for now */
//             case D3D_DRIVER_TYPE_REFERENCE:
//             {
//                 HMODULE refrast = LoadLibraryA("d3d11ref.dll");
//                 if (!refrast)
//                 {
//                     WARN("Failed to load refrast, returning E_FAIL.\n");
//                     IDXGIFactory_Release(factory);
//                     return E_FAIL;
//                 }
//                 hr = IDXGIFactory_CreateSoftwareAdapter(factory, refrast, &adapter);
//                 FreeLibrary(refrast);
//                 if (FAILED(hr))
//                 {
//                     WARN("Failed to create a software adapter, returning %#lx.\n", hr);
//                     IDXGIFactory_Release(factory);
//                     return hr;
//                 }
//                 break;
//             }
//
//             case D3D_DRIVER_TYPE_SOFTWARE:
//             {
//                 if (!swrast)
//                 {
//                     WARN("Software device requested, but NULL swrast passed, returning E_FAIL.\n");
//                     IDXGIFactory_Release(factory);
//                     return E_FAIL;
//                 }
//                 hr = IDXGIFactory_CreateSoftwareAdapter(factory, swrast, &adapter);
//                 if (FAILED(hr))
//                 {
//                     WARN("Failed to create a software adapter, returning %#lx.\n", hr);
//                     IDXGIFactory_Release(factory);
//                     return hr;
//                 }
//                 break;
//             }
//
//             default:
//                 FIXME("Unhandled driver type %#x.\n", driver_type);
//                 IDXGIFactory_Release(factory);
//                 return E_FAIL;
//         }
//     }
//
//     if (!feature_levels)
//     {
//         feature_levels = default_feature_levels;
//         levels = ARRAY_SIZE(default_feature_levels);
//     }
//     hr = D3D11CoreCreateDevice(factory, adapter, flags, feature_levels, levels, &device);
//     IDXGIAdapter_Release(adapter);
//     IDXGIFactory_Release(factory);
//     if (FAILED(hr))
//     {
//         WARN("Failed to create a device, returning %#lx.\n", hr);
//         return hr;
//     }
//
//     TRACE("Created ID3D11Device %p.\n", device);
//
//     if (obtained_feature_level)
//         *obtained_feature_level = ID3D11Device_GetFeatureLevel(device);
//
//     if (immediate_context)
//         ID3D11Device_GetImmediateContext(device, immediate_context);
//
//     if (device_out)
//         *device_out = device;
//     else
//         ID3D11Device_Release(device);
//
//     return (device_out || immediate_context) ? S_OK : S_FALSE;
// }
//
// HRESULT WINAPI D3D11CreateDevice(IDXGIAdapter *adapter, D3D_DRIVER_TYPE driver_type, HMODULE swrast, UINT flags,
//         const D3D_FEATURE_LEVEL *feature_levels, UINT levels, UINT sdk_version, ID3D11Device **device_out,
//         D3D_FEATURE_LEVEL *obtained_feature_level, ID3D11DeviceContext **immediate_context)
// {
//     return d3d11_create_device(adapter, driver_type, swrast, flags, feature_levels,
//             levels, sdk_version, device_out, obtained_feature_level, immediate_context);
// }
//
// HRESULT WINAPI D3D11CreateDeviceAndSwapChain(IDXGIAdapter *adapter, D3D_DRIVER_TYPE driver_type,
//         HMODULE swrast, UINT flags, const D3D_FEATURE_LEVEL *feature_levels, UINT levels,
//         UINT sdk_version, const DXGI_SWAP_CHAIN_DESC *swapchain_desc, IDXGISwapChain **swapchain,
//         ID3D11Device **device_out, D3D_FEATURE_LEVEL *obtained_feature_level, ID3D11DeviceContext **immediate_context)
// {
//     DXGI_SWAP_CHAIN_DESC desc;
//     IDXGIDevice *dxgi_device;
//     IDXGIFactory *factory;
//     ID3D11Device *device;
//     HRESULT hr;
//
//     TRACE("adapter %p, driver_type %s, swrast %p, flags %#x, feature_levels %p, levels %u, sdk_version %u, "
//             "swapchain_desc %p, swapchain %p, device %p, obtained_feature_level %p, immediate_context %p.\n",
//             adapter, debug_d3d_driver_type(driver_type), swrast, flags, feature_levels, levels, sdk_version,
//             swapchain_desc, swapchain, device_out, obtained_feature_level, immediate_context);
//
//     if (swapchain)
//         *swapchain = NULL;
//     if (device_out)
//         *device_out = NULL;
//
//     /* Avoid forwarding to D3D11CreateDevice(), since it breaks applications
//      * hooking these entry-points. */
//     if (FAILED(hr = d3d11_create_device(adapter, driver_type, swrast, flags, feature_levels,
//             levels, sdk_version, &device, obtained_feature_level, immediate_context)))
//     {
//         WARN("Failed to create a device, returning %#lx.\n", hr);
//         return hr;
//     }
//
//     if (swapchain)
//     {
//         if (FAILED(hr = ID3D11Device_QueryInterface(device, &IID_IDXGIDevice, (void **)&dxgi_device)))
//         {
//             ERR("Failed to get a dxgi device from the d3d11 device, returning %#lx.\n", hr);
//             goto cleanup;
//         }
//
//         hr = IDXGIDevice_GetAdapter(dxgi_device, &adapter);
//         IDXGIDevice_Release(dxgi_device);
//         if (FAILED(hr))
//         {
//             ERR("Failed to get the device adapter, returning %#lx.\n", hr);
//             goto cleanup;
//         }
//
//         hr = IDXGIAdapter_GetParent(adapter, &IID_IDXGIFactory, (void **)&factory);
//         IDXGIAdapter_Release(adapter);
//         if (FAILED(hr))
//         {
//             ERR("Failed to get the adapter factory, returning %#lx.\n", hr);
//             goto cleanup;
//         }
//
//         desc = *swapchain_desc;
//         hr = IDXGIFactory_CreateSwapChain(factory, (IUnknown *)device, &desc, swapchain);
//         IDXGIFactory_Release(factory);
//         if (FAILED(hr))
//         {
//             WARN("Failed to create a swapchain, returning %#lx.\n", hr);
//             goto cleanup;
//         }
//
//         TRACE("Created IDXGISwapChain %p.\n", *swapchain);
//     }
//
//     if (device_out)
//         *device_out = device;
//     else
//         ID3D11Device_Release(device);
//
//     return (swapchain || device_out || immediate_context) ? S_OK : S_FALSE;
//
// cleanup:
//     ID3D11Device_Release(device);
//     if (obtained_feature_level)
//         *obtained_feature_level = 0;
//     if (immediate_context)
//     {
//         ID3D11DeviceContext_Release(*immediate_context);
//         *immediate_context = NULL;
//     }
//
//     return hr;
// }
//
// HRESULT WINAPI D3D11On12CreateDevice(IUnknown *device, UINT flags,
//         const D3D_FEATURE_LEVEL *feature_levels, UINT feature_level_count,
//         IUnknown * const *queues, UINT queue_count, UINT node_mask,
//         ID3D11Device **d3d11_device, ID3D11DeviceContext **d3d11_immediate_context,
//         D3D_FEATURE_LEVEL *obtained_feature_level)
// {
//     FIXME("device %p, flags %#x, feature_levels %p, feature_level_count %u, "
//             "queues %p, queue_count %u, node_mask 0x%08x, "
//             "d3d11_device %p, d3d11_immediate_context %p, obtained_feature_level %p stub!\n",
//             device, flags, feature_levels, feature_level_count, queues, queue_count,
//             node_mask, d3d11_device, d3d11_immediate_context, obtained_feature_level);
//
//     return E_NOTIMPL;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
