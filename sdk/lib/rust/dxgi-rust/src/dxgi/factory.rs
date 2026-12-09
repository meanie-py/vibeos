use crate::dxgi::adapter::dxgi_adapter_create;
use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn impl_from_IWineDXGIFactory(iface: *mut IWineDXGIFactory) -> *mut dxgi_factory {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dxgi_factory, IWineDXGIFactory_iface)) as *mut dxgi_factory;
}
unsafe extern "system" fn dxgi_factory_QueryInterface(iface: *mut IWineDXGIFactory, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IWineDXGIFactory)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory7)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory6)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory5)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory4)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory3)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory2)) != false
        || ((*factory).extended != 0 && IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory1)) != false)
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIFactory)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIObject)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IUnknown_AddRef((iface).cast());
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn dxgi_factory_AddRef(iface: *mut IWineDXGIFactory) -> ULONG {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*factory).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}
unsafe extern "system" fn dxgi_factory_Release(iface: *mut IWineDXGIFactory) -> ULONG {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*factory).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        if !(*factory).device_window.is_null() {
            DestroyWindow((*factory).device_window);
        }

        wined3d_decref((*factory).wined3d);
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*factory).private_store));
        free(factory as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dxgi_factory_SetPrivateData(
    iface: *mut IWineDXGIFactory,
    guid: *const GUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_set_private_data(
        core::ptr::addr_of_mut!((*factory).private_store),
        guid,
        data_size,
        data,
    );
}
unsafe extern "system" fn dxgi_factory_SetPrivateDataInterface(
    iface: *mut IWineDXGIFactory,
    guid: *const GUID,
    object: *const IUnknown,
) -> HRESULT {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    WINE_TRACE!("iface %p, guid %s, object %p.\n", iface, debugstr_guid(guid as *const _GUID), object);
    return dxgi_set_private_data_interface(&raw mut (*factory).private_store, guid, object);
}
unsafe extern "system" fn dxgi_factory_GetPrivateData(
    mut iface: *mut IWineDXGIFactory,
    guid: *const GUID,
    mut data_size: *mut UINT,
    mut data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_get_private_data(
        core::ptr::addr_of_mut!((*factory).private_store),
        guid,
        data_size,
        data,
    );
}

unsafe extern "system" fn dxgi_factory_GetParent(iface: *mut IWineDXGIFactory, iid: *const IID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    WARN!("iface %p, iid %s, parent %p.\n", iface, debugstr_guid(iid), parent);

    *parent = core::ptr::null_mut();

    return E_NOINTERFACE;
}

unsafe extern "system" fn dxgi_factory_EnumAdapters1(
    iface: *mut IWineDXGIFactory,
    adapter_idx: UINT,
    adapter: *mut *mut IDXGIAdapter1,
) -> HRESULT {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    let mut adapter_object: *mut dxgi_adapter = core::ptr::null_mut();
    let mut adapter_count: UINT;
    let mut hr: HRESULT;

    if adapter.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    wined3d_mutex_lock();
    adapter_count = wined3d_get_adapter_count((*factory).wined3d);
    wined3d_mutex_unlock();

    if adapter_idx >= adapter_count {
        *adapter = core::ptr::null_mut();
        return DXGI_ERROR_NOT_FOUND;
    }

    hr = dxgi_adapter_create(factory, adapter_idx, &raw mut adapter_object);
    if hr < 0 {
        *adapter = core::ptr::null_mut();
        return hr;
    }

    *adapter = &raw mut (*adapter_object).IWineDXGIAdapter_iface as *mut IDXGIAdapter1;

    return S_OK;
}
unsafe extern "system" fn dxgi_factory_EnumAdapters(
    iface: *mut IWineDXGIFactory,
    adapter_idx: UINT,
    adapter: *mut *mut IDXGIAdapter,
) -> HRESULT {
    WINE_TRACE!("iface %p, adapter_idx %u, adapter %p.\n", iface, adapter_idx, adapter);
    return dxgi_factory_EnumAdapters1(iface, adapter_idx, adapter as *mut *mut IDXGIAdapter1);
}

unsafe extern "system" fn dxgi_factory_MakeWindowAssociation(
    iface: *mut IWineDXGIFactory,
    window: HWND,
    flags: UINT,
) -> HRESULT {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);

    if flags > DXGI_MWA_VALID {
        return DXGI_ERROR_INVALID_CALL;
    }

    if window.is_null() {
        wined3d_unregister_windows((*factory).wined3d);
        return S_OK;
    }

    if wined3d_register_window((*factory).wined3d, window, core::ptr::null_mut(), flags) == 0 {
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn dxgi_factory_GetWindowAssociation(
    iface: *mut IWineDXGIFactory,
    window: *mut HWND,
) -> HRESULT {
    WINE_TRACE!("iface %p, window %p.\n", iface, window);

    if window.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    /* The tests show that this always returns NULL for some unknown reason. */
    *window = core::ptr::null_mut();

    return S_OK;
}
unsafe extern "system" fn dxgi_factory_CreateSwapChain(
    iface: *mut IWineDXGIFactory,
    device: *mut IUnknown,
    desc: *mut DXGI_SWAP_CHAIN_DESC,
    swapchain: *mut *mut IDXGISwapChain,
) -> HRESULT {
    let factory: *mut dxgi_factory = impl_from_IWineDXGIFactory(iface);
    let mut fullscreen_desc: DXGI_SWAP_CHAIN_FULLSCREEN_DESC = DXGI_SWAP_CHAIN_FULLSCREEN_DESC {
        RefreshRate: DXGI_RATIONAL {
            Numerator: 0,
            Denominator: 0,
        },
        ScanlineOrdering: DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED,
        Scaling: DXGI_MODE_SCALING_UNSPECIFIED,
        Windowed: 0,
    };
    let mut swapchain_desc: DXGI_SWAP_CHAIN_DESC1 = DXGI_SWAP_CHAIN_DESC1 {
        Width: 0,
        Height: 0,
        Format: DXGI_FORMAT_UNKNOWN,
        Stereo: 0,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 0,
            Quality: 0,
        },
        BufferUsage: 0,
        BufferCount: 0,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
        AlphaMode: DXGI_ALPHA_MODE_UNSPECIFIED,
        Flags: 0,
    };

    if desc.is_null() {
        WARN!("Invalid pointer.\n");
        return DXGI_ERROR_INVALID_CALL;
    }

    swapchain_desc.Width = (*desc).BufferDesc.Width;
    swapchain_desc.Height = (*desc).BufferDesc.Height;
    swapchain_desc.Format = (*desc).BufferDesc.Format;
    swapchain_desc.Stereo = (FALSE as i32);
    swapchain_desc.SampleDesc = (*desc).SampleDesc;
    swapchain_desc.BufferUsage = (*desc).BufferUsage;
    swapchain_desc.BufferCount = (*desc).BufferCount;
    swapchain_desc.Scaling = DXGI_SCALING_STRETCH;
    swapchain_desc.SwapEffect = (*desc).SwapEffect;
    swapchain_desc.AlphaMode = DXGI_ALPHA_MODE_IGNORE;
    swapchain_desc.Flags = (*desc).Flags;

    fullscreen_desc.RefreshRate = (*desc).BufferDesc.RefreshRate;
    fullscreen_desc.ScanlineOrdering = (*desc).BufferDesc.ScanlineOrdering;
    fullscreen_desc.Scaling = (*desc).BufferDesc.Scaling;
    fullscreen_desc.Windowed = (*desc).Windowed;

    return IWineDXGIFactory_CreateSwapChainForHwnd(
        core::ptr::addr_of_mut!((*factory).IWineDXGIFactory_iface),
        device,
        (*desc).OutputWindow,
        &mut swapchain_desc,
        &mut fullscreen_desc,
        core::ptr::null_mut::<IDXGIOutput>(),
        swapchain as *mut *mut IDXGISwapChain1,
    );
}
unsafe extern "system" fn dxgi_factory_CreateSoftwareAdapter(
    iface: *mut IWineDXGIFactory,
    swrast: HMODULE,
    adapter: *mut *mut IDXGIAdapter,
) -> HRESULT {
    // FIXME("iface %p, swrast %p, adapter %p stub!\n", iface, swrast, adapter);
    E_NOTIMPL
}

unsafe extern "system" fn dxgi_factory_IsCurrent(iface: *mut IWineDXGIFactory) -> BOOL {
    static mut once: BOOL = (FALSE as i32);

    let fresh = once;
    once = once + 1;
    if fresh == 0 {
        FIXME!("iface %p stub!\n", iface);
    } else {
        WARN!("iface %p stub!\n", iface);
    }

    return (TRUE) as BOOL;
}
unsafe extern "system" fn dxgi_factory_IsWindowedStereoEnabled(
    iface: *mut IWineDXGIFactory,
) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
pub unsafe extern "system" fn dxgi_factory_CreateSwapChainForHwnd(iface: *mut IWineDXGIFactory, device: *mut IUnknown, window: HWND, desc: *const DXGI_SWAP_CHAIN_DESC1, mut fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC, output: *mut IDXGIOutput, swapchain: *mut *mut IDXGISwapChain1) -> HRESULT {
    let mut windowed_fullscreen_desc: DXGI_SWAP_CHAIN_FULLSCREEN_DESC = core::mem::zeroed();
    let mut swapchain_factory: *mut IWineDXGISwapChainFactory = core::ptr::null_mut();
    let mut command_queue: *mut ID3D12CommandQueue = core::ptr::null_mut();
    let mut hr: HRESULT;

    if device.is_null() || window.is_null() || desc.is_null() || swapchain.is_null() {
        WARN!(b"Invalid pointer.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return DXGI_ERROR_INVALID_CALL;
    }

    if (*desc).Stereo != 0 {
        FIXME!(b"Stereo swapchains are not supported.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return DXGI_ERROR_UNSUPPORTED;
    }

    if dxgi_validate_swapchain_desc(desc) == 0 {
        return DXGI_ERROR_INVALID_CALL;
    }

    if fullscreen_desc.is_null() || dxgi_validate_swapchain_fullscreen_desc(fullscreen_desc) == 0 {
        if !fullscreen_desc.is_null() {
            windowed_fullscreen_desc = *fullscreen_desc;
        }
        windowed_fullscreen_desc.Windowed = (TRUE as i32);
        fullscreen_desc = &raw const windowed_fullscreen_desc;
    }

    if !output.is_null() {
        FIXME!(b"Ignoring output %p.\n\0".as_ptr() as *const ::core::ffi::c_char, output);
    }

    if IUnknown_QueryInterface(
        device,
        &raw const IID_IWineDXGISwapChainFactory,
        &raw mut swapchain_factory as *mut *mut ::core::ffi::c_void,
    ) >= 0
    {
        hr = IWineDXGISwapChainFactory_create_swapchain(
            swapchain_factory,
            iface as *mut IDXGIFactory,
            window,
            desc,
            fullscreen_desc,
            output,
            swapchain,
        );
        IWineDXGISwapChainFactory_Release(swapchain_factory);
        return hr;
    }

    if IUnknown_QueryInterface(
        device,
        &raw const IID_ID3D12CommandQueue,
        &raw mut command_queue as *mut *mut ::core::ffi::c_void,
    ) >= 0
    {
        hr = d3d12_swapchain_create(iface, command_queue, window, desc, fullscreen_desc, swapchain);
        ID3D12CommandQueue_Release(command_queue);
        return hr;
    }

    ERR!(b"This is not the device we're looking for.\n\0".as_ptr() as *const ::core::ffi::c_char);
    return DXGI_ERROR_UNSUPPORTED;
}
unsafe extern "system" fn dxgi_factory_CreateSwapChainForCoreWindow(
    iface: *mut IWineDXGIFactory,
    device: *mut IUnknown,
    window: *mut IUnknown,
    desc: *const DXGI_SWAP_CHAIN_DESC1,
    output: *mut IDXGIOutput,
    swapchain: *mut *mut IDXGISwapChain1,
) -> HRESULT {
    // FIXME("iface %p, device %p, window %p, desc %p, output %p, swapchain %p stub!\n", iface, device, window, desc, output, swapchain);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_GetSharedResourceAdapterLuid(
    iface: *mut IWineDXGIFactory,
    resource: HANDLE,
    luid: *mut LUID,
) -> HRESULT {
    // FIXME("iface %p, resource %p, luid %p stub!\n", iface, resource, luid);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_RegisterOcclusionStatusWindow(
    iface: *mut IWineDXGIFactory,
    window: HWND,
    message: UINT,
    cookie: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, window %p, message %#x, cookie %p stub!\n", iface, window, message, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_RegisterStereoStatusEvent(
    iface: *mut IWineDXGIFactory,
    event: HANDLE,
    cookie: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, event %p, cookie %p stub!\n", iface, event, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_UnregisterStereoStatus(
    iface: *mut IWineDXGIFactory,
    cookie: DWORD,
) {
    // FIXME("iface %p, cookie %#lx stub!\n", iface, cookie);
}
unsafe extern "system" fn dxgi_factory_RegisterStereoStatusWindow(
    iface: *mut IWineDXGIFactory,
    window: HWND,
    message: UINT,
    cookie: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, window %p, message %#x, cookie %p stub!\n", iface, window, message, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_RegisterOcclusionStatusEvent(
    iface: *mut IWineDXGIFactory,
    event: HANDLE,
    cookie: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, event %p, cookie %p stub!\n", iface, event, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_UnregisterOcclusionStatus(
    iface: *mut IWineDXGIFactory,
    cookie: DWORD,
) {
    // FIXME("iface %p, cookie %#lx stub!\n", iface, cookie);
}
unsafe extern "system" fn dxgi_factory_CreateSwapChainForComposition(
    iface: *mut IWineDXGIFactory,
    device: *mut IUnknown,
    desc: *const DXGI_SWAP_CHAIN_DESC1,
    output: *mut IDXGIOutput,
    swapchain: *mut *mut IDXGISwapChain1,
) -> HRESULT {
    // FIXME("iface %p, device %p, desc %p, output %p, swapchain %p stub!\n", iface, device, desc, output, swapchain);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_GetCreationFlags(iface: *mut IWineDXGIFactory) -> UINT {
    // FIXME("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn dxgi_factory_EnumAdapterByLuid(iface: *mut IWineDXGIFactory, luid: LUID, iid: *const IID, adapter: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut adapter_index: core::ffi::c_uint;
    let mut desc: DXGI_ADAPTER_DESC1 = core::mem::zeroed();
    let mut adapter1: *mut IDXGIAdapter1 = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!("iface %p, luid %08lx:%08lx, iid %s, adapter %p.\n", iface, luid.HighPart, luid.LowPart, debugstr_guid(iid as *const _), adapter);

    if adapter.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    adapter_index = 0;
    loop {
        hr = dxgi_factory_EnumAdapters1(iface, adapter_index as UINT, core::ptr::addr_of_mut!(adapter1));
        if !(hr == S_OK) {
            break;
        }
        hr = IDXGIAdapter1_GetDesc1(adapter1, core::ptr::addr_of_mut!(desc));
        if hr < 0 {
            WARN!("Failed to get adapter %u desc, hr %#lx.\n", adapter_index, hr);
            adapter_index = adapter_index.wrapping_add(1);
            continue;
        }

        if desc.AdapterLuid.LowPart == luid.LowPart
            && desc.AdapterLuid.HighPart == luid.HighPart
        {
            hr = IDXGIAdapter1_QueryInterface(adapter1, iid, adapter);
            IDXGIAdapter1_Release(adapter1);
            return hr;
        }

        IDXGIAdapter1_Release(adapter1);
        adapter_index = adapter_index.wrapping_add(1);
    }
    if hr != DXGI_ERROR_NOT_FOUND {
        WARN!("Failed to enumerate adapters, hr %#lx.\n", hr);
    }

    WARN!("Adapter could not be found.\n");
    return DXGI_ERROR_NOT_FOUND;
}
pub unsafe extern "system" fn dxgi_factory_EnumWarpAdapter(
    iface: *mut IWineDXGIFactory,
    iid: *const IID,
    adapter: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut adapter_object: *mut IDXGIAdapter1 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if adapter.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    hr = dxgi_factory_EnumAdapters1(iface, 0, &raw mut adapter_object);
    if hr < 0 {
        return hr;
    }

    hr = IDXGIAdapter1_QueryInterface(adapter_object, iid, adapter);
    IDXGIAdapter1_Release(adapter_object);
    hr
}
unsafe extern "system" fn dxgi_factory_CheckFeatureSupport(
    iface: *mut IWineDXGIFactory,
    feature: DXGI_FEATURE,
    feature_data: *mut ::core::ffi::c_void,
    data_size: UINT,
) -> HRESULT {
    match feature as ::core::ffi::c_uint {
        DXGI_FEATURE_PRESENT_ALLOW_TEARING => {
            if data_size as usize != ::core::mem::size_of::<BOOL>() as usize {
                return DXGI_ERROR_INVALID_CALL;
            }
            *(feature_data as *mut BOOL) = (TRUE as i32);
            return S_OK;
        }
        _ => {
            WARN!("Unsupported feature %#x.\n", feature);
            return DXGI_ERROR_INVALID_CALL;
        }
    }
}

unsafe extern "system" fn dxgi_factory_EnumAdapterByGpuPreference(
    iface: *mut IWineDXGIFactory,
    adapter_idx: UINT,
    gpu_preference: DXGI_GPU_PREFERENCE,
    iid: *const IID,
    adapter: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut adapter_object: *mut IDXGIAdapter1 = core::ptr::null_mut();
    let mut hr: HRESULT;

    if (gpu_preference as u32) != DXGI_GPU_PREFERENCE_UNSPECIFIED {
        FIXME!("Ignoring GPU preference %#x.\n", gpu_preference);
    }

    if {
        hr = dxgi_factory_EnumAdapters1(iface, adapter_idx, core::ptr::addr_of_mut!(adapter_object));
        hr
    } < 0
    {
        return hr;
    }

    hr = IDXGIAdapter1_QueryInterface(adapter_object, iid, adapter);
    IDXGIAdapter1_Release(adapter_object);
    return hr;
}
unsafe extern "system" fn dxgi_factory_RegisterAdaptersChangedEvent(
    iface: *mut IWineDXGIFactory,
    event: HANDLE,
    cookie: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, event %p, cookie %p stub!\n", iface, event, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_factory_UnregisterAdaptersChangedEvent(
    iface: *mut IWineDXGIFactory,
    cookie: DWORD,
) -> HRESULT {
    // FIXME("iface %p, cookie %#lx stub!\n", iface, cookie);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDXGIFactory(iface: *mut IDXGIFactory) -> *mut dxgi_factory {
    let mut wine_factory: *mut IWineDXGIFactory = core::ptr::null_mut();
    let mut factory: *mut dxgi_factory = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if iface.is_null() {
        return core::ptr::null_mut();
    }
    hr = IDXGIFactory_QueryInterface(
        iface,
        core::ptr::addr_of!(IID_IWineDXGIFactory),
        core::ptr::addr_of_mut!(wine_factory) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("Failed to get IWineDXGIFactory interface, hr %#lx.\n", hr);
        return core::ptr::null_mut();
    }
    assert!((*wine_factory).lpVtbl == core::ptr::addr_of!(dxgi_factory_vtbl));
    factory = (wine_factory as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(dxgi_factory, IWineDXGIFactory_iface) as ULONG_PTR,
    ) as *mut dxgi_factory;
    IWineDXGIFactory_Release(wine_factory);
    return factory;
}

unsafe extern "C" fn dxgi_factory_init(factory: *mut dxgi_factory, extended: BOOL) -> HRESULT {
    (*factory).IWineDXGIFactory_iface.lpVtbl =
        core::ptr::addr_of!(dxgi_factory_vtbl) as *const IWineDXGIFactoryVtbl;
    (*factory).refcount = 1;
    wined3d_private_store_init(core::ptr::addr_of_mut!((*factory).private_store));

    wined3d_mutex_lock();
    (*factory).wined3d = wined3d_create(0);
    if (*factory).wined3d.is_null() {
        (*factory).wined3d = wined3d_create(WINED3D_NO3D);
    }
    wined3d_mutex_unlock();
    if (*factory).wined3d.is_null() {
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*factory).private_store));
        return DXGI_ERROR_UNSUPPORTED;
    }

    (*factory).extended = extended;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_factory_create(riid: REFIID, factory: *mut *mut core::ffi::c_void, extended: BOOL) -> HRESULT {
    let mut object: *mut dxgi_factory = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1 as size_t, core::mem::size_of::<dxgi_factory>() as size_t) as *mut dxgi_factory;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = dxgi_factory_init(object, extended);
    if hr < 0 {
        WARN!("Failed to initialize factory, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = IWineDXGIFactory_QueryInterface(&raw mut (*object).IWineDXGIFactory_iface, riid, factory);
    IWineDXGIFactory_Release(&raw mut (*object).IWineDXGIFactory_iface);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_factory_get_device_window(factory: *mut dxgi_factory) -> HWND {
    wined3d_mutex_lock();

    if (*factory).device_window.is_null() {
        (*factory).device_window = CreateWindowA!(
            b"static\0".as_ptr() as LPCSTR,
            b"DXGI device window\0".as_ptr() as LPCSTR,
            WS_DISABLED,
            0,
            0,
            0,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if (*factory).device_window.is_null() {
            wined3d_mutex_unlock();
            ERR!(b"Failed to create a window.\n\0".as_ptr() as *const core::ffi::c_char);
            return core::ptr::null_mut();
        }
        SetWindowPos(
            (*factory).device_window,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }

    wined3d_mutex_unlock();

    (*factory).device_window
}

// COM vtable tables — generated from factory.c by vtbl_gen.py
/// factory.c:503 `static const IWineDXGIFactoryVtbl dxgi_factory_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_factory_vtbl: IWineDXGIFactoryVtbl = IWineDXGIFactoryVtbl {
    QueryInterface: Some(dxgi_factory_QueryInterface),
    AddRef: Some(dxgi_factory_AddRef),
    Release: Some(dxgi_factory_Release),
    SetPrivateData: Some(dxgi_factory_SetPrivateData),
    SetPrivateDataInterface: Some(dxgi_factory_SetPrivateDataInterface),
    GetPrivateData: Some(dxgi_factory_GetPrivateData),
    GetParent: Some(dxgi_factory_GetParent),
    EnumAdapters: Some(dxgi_factory_EnumAdapters),
    MakeWindowAssociation: Some(dxgi_factory_MakeWindowAssociation),
    GetWindowAssociation: Some(dxgi_factory_GetWindowAssociation),
    CreateSwapChain: Some(dxgi_factory_CreateSwapChain),
    CreateSoftwareAdapter: Some(dxgi_factory_CreateSoftwareAdapter),
    EnumAdapters1: Some(dxgi_factory_EnumAdapters1),
    IsCurrent: Some(dxgi_factory_IsCurrent),
    IsWindowedStereoEnabled: Some(dxgi_factory_IsWindowedStereoEnabled),
    CreateSwapChainForHwnd: Some(dxgi_factory_CreateSwapChainForHwnd),
    CreateSwapChainForCoreWindow: Some(dxgi_factory_CreateSwapChainForCoreWindow),
    GetSharedResourceAdapterLuid: Some(dxgi_factory_GetSharedResourceAdapterLuid),
    RegisterStereoStatusWindow: Some(dxgi_factory_RegisterStereoStatusWindow),
    RegisterStereoStatusEvent: Some(dxgi_factory_RegisterStereoStatusEvent),
    UnregisterStereoStatus: Some(dxgi_factory_UnregisterStereoStatus),
    RegisterOcclusionStatusWindow: Some(dxgi_factory_RegisterOcclusionStatusWindow),
    RegisterOcclusionStatusEvent: Some(dxgi_factory_RegisterOcclusionStatusEvent),
    UnregisterOcclusionStatus: Some(dxgi_factory_UnregisterOcclusionStatus),
    CreateSwapChainForComposition: Some(dxgi_factory_CreateSwapChainForComposition),
    GetCreationFlags: Some(dxgi_factory_GetCreationFlags),
    EnumAdapterByLuid: Some(dxgi_factory_EnumAdapterByLuid),
    EnumWarpAdapter: Some(dxgi_factory_EnumWarpAdapter),
    CheckFeatureSupport: Some(dxgi_factory_CheckFeatureSupport),
    EnumAdapterByGpuPreference: Some(dxgi_factory_EnumAdapterByGpuPreference),
    RegisterAdaptersChangedEvent: Some(dxgi_factory_RegisterAdaptersChangedEvent),
    UnregisterAdaptersChangedEvent: Some(dxgi_factory_UnregisterAdaptersChangedEvent),
};
