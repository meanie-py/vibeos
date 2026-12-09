use crate::dxgi::adapter::unsafe_impl_from_IDXGIAdapter;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut dxgi_null_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            dxgi_null_wined3d_object_destroyed,
        ),
    }
};
unsafe extern "system" fn dxgi_null_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {}

unsafe extern "C" fn impl_from_IWineDXGIDevice(iface: *mut IWineDXGIDevice) -> *mut dxgi_device {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dxgi_device, IWineDXGIDevice_iface)) as *mut dxgi_device;
}

unsafe extern "system" fn dxgi_device_QueryInterface(iface: *mut IWineDXGIDevice, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIObject)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIDevice)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIDevice1)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIDevice2)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIDevice3)) != false
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWineDXGIDevice)) != false
    {
        IUnknown_AddRef((iface).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IWineDXGISwapChainFactory)) != false
    {
        IUnknown_AddRef((iface).cast());
        *object = core::ptr::addr_of_mut!((*device).IWineDXGISwapChainFactory_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    if !(*device).child_layer.is_null() {
        return IUnknown_QueryInterface((*device).child_layer, riid, object);
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn dxgi_device_AddRef(iface: *mut IWineDXGIDevice) -> ULONG {
    let device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*device).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu\n", device, refcount);

    return refcount;
}

unsafe extern "system" fn dxgi_device_Release(iface: *mut IWineDXGIDevice) -> ULONG {
    let device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*device).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("%p decreasing refcount to %lu.\n", device, refcount);

    if refcount == 0 {
        if !(*device).child_layer.is_null() {
            IUnknown_Release((*device).child_layer);
        }
        wined3d_mutex_lock();
        wined3d_swapchain_decref((*device).implicit_swapchain);
        wined3d_device_decref((*device).wined3d_device);
        wined3d_mutex_unlock();
        IWineDXGIAdapter_Release((*device).adapter);
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*device).private_store));
        free(device as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dxgi_device_SetPrivateData(iface: *mut IWineDXGIDevice, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);

    return dxgi_set_private_data(core::ptr::addr_of_mut!((*device).private_store), guid, data_size, data);
}

unsafe extern "system" fn dxgi_device_SetPrivateDataInterface(iface: *mut IWineDXGIDevice, guid: REFGUID, object: *const IUnknown) -> HRESULT {
    let mut device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);

    return dxgi_set_private_data_interface(core::ptr::addr_of_mut!((*device).private_store), guid, object);
}
unsafe extern "system" fn dxgi_device_GetPrivateData(iface: *mut IWineDXGIDevice, guid: *const GUID, data_size: *mut UINT, data: *mut ::core::ffi::c_void) -> HRESULT {
    let mut device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);

    return dxgi_get_private_data(&raw mut (*device).private_store, guid, data_size, data);
}

unsafe extern "system" fn dxgi_device_GetParent(iface: *mut IWineDXGIDevice, riid: REFIID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut adapter: *mut IDXGIAdapter = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IWineDXGIDevice_GetAdapter(iface, core::ptr::addr_of_mut!(adapter));
    if hr < 0 {
        ERR!("Failed to get adapter, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDXGIAdapter_QueryInterface(adapter, riid, parent);
    IDXGIAdapter_Release(adapter);

    return hr;
}

unsafe extern "system" fn dxgi_device_GetAdapter(iface: *mut IWineDXGIDevice, adapter: *mut *mut IDXGIAdapter) -> HRESULT {
    let mut device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);
    TRACE!("iface %p, adapter %p.\n", iface, adapter);
    *adapter = (*device).adapter as *mut IDXGIAdapter;
    IDXGIAdapter_AddRef(*adapter);
    return S_OK;
}

pub unsafe extern "system" fn dxgi_device_CreateSurface(
    iface: *mut IWineDXGIDevice,
    desc: *const DXGI_SURFACE_DESC,
    surface_count: UINT,
    usage: DXGI_USAGE,
    shared_resource: *const DXGI_SHARED_RESOURCE,
    surface: *mut *mut IDXGISurface,
) -> HRESULT {
    let device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);
    let mut surface_desc: wined3d_resource_desc = core::mem::zeroed();
    let mut dxgi_device_parent: *mut IWineDXGIDeviceParent = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut i: UINT = 0;
    let mut j: UINT = 0;

    hr = IWineDXGIDevice_QueryInterface(
        iface,
        &raw const IID_IWineDXGIDeviceParent,
        &raw mut dxgi_device_parent as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!(b"Device should implement IWineDXGIDeviceParent.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    surface_desc.resource_type = WINED3D_RTYPE_TEXTURE_2D;
    surface_desc.format = wined3dformat_from_dxgi_format((*desc).Format);
    wined3d_sample_desc_from_dxgi(
        core::ptr::addr_of_mut!(surface_desc.multisample_type),
        core::ptr::addr_of_mut!(surface_desc.multisample_quality),
        core::ptr::addr_of!((*desc).SampleDesc),
    );
    surface_desc.bind_flags = wined3d_bind_flags_from_dxgi_usage(usage);
    surface_desc.usage = 0;
    surface_desc.access = WINED3D_RESOURCE_ACCESS_GPU;
    surface_desc.width = (*desc).Width;
    surface_desc.height = (*desc).Height;
    surface_desc.depth = 1;
    surface_desc.size = 0;

    wined3d_mutex_lock();
    memset(
        surface as *mut core::ffi::c_void,
        0,
        (surface_count as size_t).wrapping_mul(core::mem::size_of::<*mut IDXGISurface>() as size_t),
    );
    i = 0;
    'fail: {
        loop {
            if !(i < surface_count) {
                break;
            }
            let mut wined3d_texture: *mut wined3d_texture = core::ptr::null_mut();

            hr = wined3d_texture_create(
                (*device).wined3d_device,
                &raw mut surface_desc,
                1,
                1,
                0,
                core::ptr::null(),
                core::ptr::null_mut(),
                &raw const dxgi_null_wined3d_parent_ops,
                &raw mut wined3d_texture,
            );
            if hr < 0 {
                ERR!(b"Failed to create wined3d texture, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
                break 'fail;
            }

            hr = IWineDXGIDeviceParent_register_swapchain_texture(
                dxgi_device_parent,
                wined3d_texture,
                0,
                surface.offset(i as isize) as *mut *mut IDXGISurface,
            );
            if hr < 0 {
                wined3d_texture_decref(wined3d_texture);
                ERR!(b"Failed to create parent swapchain texture, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
                break 'fail;
            }
            wined3d_texture_decref(wined3d_texture);

            i = i.wrapping_add(1);
        }
        wined3d_mutex_unlock();
        IWineDXGIDeviceParent_Release(dxgi_device_parent);

        return S_OK;
    }

    wined3d_mutex_unlock();
    j = 0;
    while j < i {
        IDXGISurface_Release(*surface.offset(j as isize));
        j = j.wrapping_add(1);
    }
    IWineDXGIDeviceParent_Release(dxgi_device_parent);
    return hr;
}
unsafe extern "system" fn dxgi_device_QueryResourceResidency(
    iface: *mut IWineDXGIDevice,
    resources: *const *mut IUnknown,
    residency: *mut DXGI_RESIDENCY,
    resource_count: UINT,
) -> HRESULT {
    // FIXME("iface %p, resources %p, residency %p, resource_count %u stub!\n", iface, resources, residency, resource_count);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_device_SetGPUThreadPriority(
    iface: *mut IWineDXGIDevice,
    priority: INT,
) -> HRESULT {
    // FIXME("iface %p, priority %d stub!\n", iface, priority);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_device_GetGPUThreadPriority(
    iface: *mut IWineDXGIDevice,
    priority: *mut INT,
) -> HRESULT {
    // FIXME("iface %p, priority %p stub!\n", iface, priority);
    E_NOTIMPL
}

unsafe extern "system" fn dxgi_device_SetMaximumFrameLatency(iface: *mut IWineDXGIDevice, max_latency: UINT) -> HRESULT {
    let device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);

    if max_latency > DXGI_FRAME_LATENCY_MAX {
        return DXGI_ERROR_INVALID_CALL;
    }

    wined3d_mutex_lock();
    wined3d_device_set_max_frame_latency((*device).wined3d_device, max_latency);
    wined3d_mutex_unlock();

    return S_OK;
}

unsafe extern "system" fn dxgi_device_GetMaximumFrameLatency(mut iface: *mut IWineDXGIDevice, mut max_latency: *mut UINT) -> HRESULT {
    let mut device: *mut dxgi_device = impl_from_IWineDXGIDevice(iface);

    if max_latency.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    wined3d_mutex_lock();
    *max_latency = wined3d_device_get_max_frame_latency((*device).wined3d_device) as UINT;
    wined3d_mutex_unlock();

    return S_OK;
}
unsafe extern "system" fn dxgi_device_OfferResources(
    iface: *mut IWineDXGIDevice,
    resource_count: UINT,
    resources: *const *mut IDXGIResource,
    priority: DXGI_OFFER_RESOURCE_PRIORITY,
) -> HRESULT {
    // FIXME("iface %p, resource_count %u, resources %p, priority %u stub!\n", iface, resource_count, resources, priority);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_device_ReclaimResources(
    iface: *mut IWineDXGIDevice,
    resource_count: UINT,
    resources: *const *mut IDXGIResource,
    discarded: *mut BOOL,
) -> HRESULT {
    // FIXME("iface %p, resource_count %u, resources %p, discarded %p stub!\n", iface, resource_count, resources, discarded);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_device_EnqueueSetEvent(
    iface: *mut IWineDXGIDevice,
    event: HANDLE,
) -> HRESULT {
    // FIXME("iface %p, event %p stub!\n", iface, event);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_device_Trim(iface: *mut IWineDXGIDevice) {
    // FIXME("iface %p stub!\n", iface);
}

pub unsafe extern "system" fn dxgi_device_create_resource(
    iface: *mut IWineDXGIDevice,
    wined3d_resource: *mut wined3d_resource,
    usage: DXGI_USAGE,
    shared_resource: *const DXGI_SHARED_RESOURCE,
    outer: *mut IUnknown,
    needs_surface: BOOL,
    resource: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut object: *mut dxgi_resource = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1 as size_t, core::mem::size_of::<dxgi_resource>() as size_t) as *mut dxgi_resource;
    if object.is_null() {
        ERR!("Failed to allocate DXGI resource object memory.\n");
        return E_OUTOFMEMORY;
    }

    hr = dxgi_resource_init(
        object,
        iface as *mut IDXGIDevice,
        outer,
        needs_surface,
        wined3d_resource,
        core::ptr::null_mut::<IDXGIResource1>(),
        0,
    );
    if hr < 0 {
        WARN!("Failed to initialize resource, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *resource = (if !outer.is_null() {
        core::ptr::addr_of_mut!((*object).IUnknown_iface)
    } else {
        core::ptr::addr_of_mut!((*object).IDXGIResource1_iface) as *mut IUnknown
    }) as *mut core::ffi::c_void;

    return S_OK;
}

unsafe extern "C" fn impl_from_IWineDXGISwapChainFactory(
    iface: *mut IWineDXGISwapChainFactory,
) -> *mut dxgi_device {
    return (iface as *mut u8)
        .sub(core::mem::offset_of!(dxgi_device, IWineDXGISwapChainFactory_iface))
        as *mut dxgi_device;
}
unsafe extern "system" fn dxgi_swapchain_factory_QueryInterface(mut iface: *mut IWineDXGISwapChainFactory, iid: *const IID, mut out: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let mut device: *mut dxgi_device = impl_from_IWineDXGISwapChainFactory(iface);
    WINE_TRACE!("iface %p, iid %s, out %p.\n", iface, debugstr_guid(iid), out);
    return dxgi_device_QueryInterface(core::ptr::addr_of_mut!((*device).IWineDXGIDevice_iface), iid, out);
}

unsafe extern "system" fn dxgi_swapchain_factory_AddRef(iface: *mut IWineDXGISwapChainFactory) -> ULONG {
    let mut device: *mut dxgi_device = impl_from_IWineDXGISwapChainFactory(iface);

    // WINE_TRACE("iface %p.\n", iface) from the anchor is not emitted: the TRACE macro
    // is not among the available diagnostics, and the C source has it compiled out.

    return dxgi_device_AddRef(core::ptr::addr_of_mut!((*device).IWineDXGIDevice_iface));
}
unsafe extern "system" fn dxgi_swapchain_factory_Release(iface: *mut IWineDXGISwapChainFactory) -> ULONG {
    let device: *mut dxgi_device = impl_from_IWineDXGISwapChainFactory(iface);

    TRACE!("iface %p.\n", iface);

    return dxgi_device_Release(core::ptr::addr_of_mut!((*device).IWineDXGIDevice_iface));
}

pub unsafe extern "system" fn dxgi_swapchain_factory_create_swapchain(
    iface: *mut IWineDXGISwapChainFactory,
    factory: *mut IDXGIFactory,
    window: HWND,
    desc: *const DXGI_SWAP_CHAIN_DESC1,
    fullscreen_desc: *const DXGI_SWAP_CHAIN_FULLSCREEN_DESC,
    output: *mut IDXGIOutput,
    swapchain: *mut *mut IDXGISwapChain1,
) -> HRESULT {
    let device: *mut dxgi_device = impl_from_IWineDXGISwapChainFactory(iface);
    let mut wined3d_desc: wined3d_swapchain_desc = core::mem::zeroed();
    let mut containing_output: *mut IDXGIOutput = core::ptr::null_mut();
    let mut dxgi_factory: *mut dxgi_factory = core::ptr::null_mut();
    let mut object: *mut d3d11_swapchain = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    dxgi_factory = unsafe_impl_from_IDXGIFactory(factory);
    if dxgi_factory.is_null() {
        WARN!(
            b"Factory %p is not a valid dxgi factory.\n\0".as_ptr() as PCHAR,
            factory,
        );
        return E_FAIL;
    }

    hr = dxgi_get_output_from_window(
        core::ptr::addr_of_mut!((*dxgi_factory).IWineDXGIFactory_iface),
        window,
        core::ptr::addr_of_mut!(containing_output),
    );
    if hr < 0 {
        WARN!(
            b"Failed to get output from window %p, hr %#lx.\n\0".as_ptr() as PCHAR,
            window,
            hr,
        );
        return hr;
    }

    hr = wined3d_swapchain_desc_from_dxgi(
        core::ptr::addr_of_mut!(wined3d_desc),
        containing_output,
        window,
        desc,
        fullscreen_desc,
    );
    IDXGIOutput_Release(containing_output);
    if hr < 0 {
        return hr;
    }

    object = calloc(
        1,
        core::mem::size_of::<d3d11_swapchain>() as size_t,
    ) as *mut d3d11_swapchain;
    if object.is_null() {
        ERR!(b"Failed to allocate swapchain memory.\n\0".as_ptr() as PCHAR);
        return E_OUTOFMEMORY;
    }

    hr = d3d11_swapchain_init(
        object,
        device,
        core::ptr::addr_of_mut!(wined3d_desc),
        fullscreen_desc,
    );
    if hr < 0 {
        WARN!(
            b"Failed to initialise swapchain, hr %#lx.\n\0".as_ptr() as PCHAR,
            hr,
        );
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *swapchain = core::ptr::addr_of_mut!((*object).IDXGISwapChain4_iface) as *mut IDXGISwapChain1;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_device_init(device: *mut dxgi_device, layer: *mut dxgi_device_layer, factory: *mut IDXGIFactory, adapter: *mut IDXGIAdapter, flags: ::core::ffi::c_uint, feature_levels: *const D3D_FEATURE_LEVEL, level_count: ::core::ffi::c_uint) -> HRESULT {
    let mut wined3d_device_parent: *mut wined3d_device_parent = core::ptr::null_mut();
    let mut swapchain_desc: wined3d_swapchain_desc = core::mem::zeroed();
    let mut dxgi_device_parent: *mut IWineDXGIDeviceParent = core::ptr::null_mut();
    let mut dxgi_adapter: *mut dxgi_adapter = core::ptr::null_mut();
    let mut dxgi_factory: *mut dxgi_factory = core::ptr::null_mut();
    let mut dxgi_output: *mut dxgi_output = core::ptr::null_mut();
    let mut output: *mut IDXGIOutput = core::ptr::null_mut();
    let mut layer_base: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut window: HWND = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    dxgi_factory = unsafe_impl_from_IDXGIFactory(factory);
    if dxgi_factory.is_null() {
        WARN!(b"This is not the factory we're looking for.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    dxgi_adapter = unsafe_impl_from_IDXGIAdapter(adapter);
    if dxgi_adapter.is_null() {
        WARN!(b"This is not the adapter we're looking for.\n\0".as_ptr() as PCHAR);
        return E_FAIL;
    }

    if (flags & (D3D11_CREATE_DEVICE_VIDEO_SUPPORT as ::core::ffi::c_uint)) != 0
        && wined3d_adapter_get_decode_profile_count((*dxgi_adapter).wined3d_adapter) == 0
    {
        WARN!(b"Device does not support video decode; returning DXGI_ERROR_UNSUPPORTED.\n\0".as_ptr() as PCHAR);
        return DXGI_ERROR_UNSUPPORTED;
    }

    (*device).IWineDXGIDevice_iface.lpVtbl = &raw const dxgi_device_vtbl as *const IWineDXGIDeviceVtbl;
    (*device).IWineDXGISwapChainFactory_iface.lpVtbl =
        &raw const dxgi_swapchain_factory_vtbl as *const IWineDXGISwapChainFactoryVtbl;
    (*device).refcount = 1 as LONG;
    wined3d_mutex_lock();
    wined3d_private_store_init(&raw mut (*device).private_store);

    layer_base = device.offset(1 as isize) as *mut ::core::ffi::c_void;

    hr = (*layer).create.unwrap_unchecked()(
        (*layer).id,
        &raw mut layer_base,
        0 as DWORD,
        device as *mut ::core::ffi::c_void,
        &raw const IID_IUnknown,
        &raw mut (*device).child_layer as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        WARN!(b"Failed to create device, returning %#lx.\n\0".as_ptr() as PCHAR, hr);
        wined3d_private_store_cleanup(&raw mut (*device).private_store);
        wined3d_mutex_unlock();
        return hr;
    }

    hr = IWineDXGIDevice_QueryInterface(
        &raw mut (*device).IWineDXGIDevice_iface,
        &raw const IID_IWineDXGIDeviceParent,
        &raw mut dxgi_device_parent as *mut *mut ::core::ffi::c_void,
    );
    if hr < 0 {
        ERR!(b"DXGI device should implement IWineDXGIDeviceParent.\n\0".as_ptr() as PCHAR);
        IUnknown_Release((*device).child_layer);
        wined3d_private_store_cleanup(&raw mut (*device).private_store);
        wined3d_mutex_unlock();
        return hr;
    }
    wined3d_device_parent = IWineDXGIDeviceParent_get_wined3d_device_parent(dxgi_device_parent);
    IWineDXGIDeviceParent_Release(dxgi_device_parent);

    hr = wined3d_device_create(
        (*dxgi_factory).wined3d,
        (*dxgi_adapter).wined3d_adapter,
        WINED3D_DEVICE_TYPE_HAL,
        core::ptr::null_mut(),
        0 as ::core::ffi::c_uint,
        4 as BYTE,
        feature_levels as *const wined3d_feature_level,
        level_count,
        wined3d_device_parent,
        &raw mut (*device).wined3d_device,
    );
    if hr < 0 {
        WARN!(b"Failed to create a wined3d device, returning %#lx.\n\0".as_ptr() as PCHAR, hr);
        IUnknown_Release((*device).child_layer);
        wined3d_private_store_cleanup(&raw mut (*device).private_store);
        wined3d_mutex_unlock();
        return hr;
    }

    window = dxgi_factory_get_device_window(dxgi_factory);
    hr = dxgi_get_output_from_window(&raw mut (*dxgi_factory).IWineDXGIFactory_iface, window, &raw mut output);
    if hr < 0 {
        ERR!(b"Failed to get output from window %p.\n\0".as_ptr() as PCHAR, window);
        wined3d_device_decref((*device).wined3d_device);
        IUnknown_Release((*device).child_layer);
        wined3d_private_store_cleanup(&raw mut (*device).private_store);
        wined3d_mutex_unlock();
        return hr;
    }
    dxgi_output = unsafe_impl_from_IDXGIOutput(output);

    memset(
        &raw mut swapchain_desc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<wined3d_swapchain_desc>(),
    );
    swapchain_desc.swap_effect = WINED3D_SWAP_EFFECT_DISCARD;
    swapchain_desc.device_window = window;
    swapchain_desc.windowed = TRUE as BOOL;
    swapchain_desc.flags = WINED3D_SWAPCHAIN_IMPLICIT as uint32_t;
    swapchain_desc.output = (*dxgi_output).wined3d_output;
    IDXGIOutput_Release(output);

    hr = wined3d_swapchain_create(
        (*device).wined3d_device,
        &raw mut swapchain_desc,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        &raw const dxgi_null_wined3d_parent_ops,
        &raw mut (*device).implicit_swapchain,
    );
    if hr < 0 {
        ERR!(b"Failed to create implicit swapchain, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        wined3d_device_decref((*device).wined3d_device);
        IUnknown_Release((*device).child_layer);
        wined3d_private_store_cleanup(&raw mut (*device).private_store);
        wined3d_mutex_unlock();
        return E_OUTOFMEMORY;
    }

    wined3d_mutex_unlock();

    (*device).adapter = &raw mut (*dxgi_adapter).IWineDXGIAdapter_iface;
    IWineDXGIAdapter_AddRef((*device).adapter);

    return S_OK;
}

// COM vtable tables — generated from device.c by vtbl_gen.py
/// device.c:363 `static const IWineDXGIDeviceVtbl dxgi_device_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_device_vtbl: IWineDXGIDeviceVtbl = IWineDXGIDeviceVtbl {
    QueryInterface: Some(dxgi_device_QueryInterface),
    AddRef: Some(dxgi_device_AddRef),
    Release: Some(dxgi_device_Release),
    SetPrivateData: Some(dxgi_device_SetPrivateData),
    SetPrivateDataInterface: Some(dxgi_device_SetPrivateDataInterface),
    GetPrivateData: Some(dxgi_device_GetPrivateData),
    GetParent: Some(dxgi_device_GetParent),
    GetAdapter: Some(dxgi_device_GetAdapter),
    CreateSurface: Some(dxgi_device_CreateSurface),
    QueryResourceResidency: Some(dxgi_device_QueryResourceResidency),
    SetGPUThreadPriority: Some(dxgi_device_SetGPUThreadPriority),
    GetGPUThreadPriority: Some(dxgi_device_GetGPUThreadPriority),
    SetMaximumFrameLatency: Some(dxgi_device_SetMaximumFrameLatency),
    GetMaximumFrameLatency: Some(dxgi_device_GetMaximumFrameLatency),
    OfferResources: Some(dxgi_device_OfferResources),
    ReclaimResources: Some(dxgi_device_ReclaimResources),
    EnqueueSetEvent: Some(dxgi_device_EnqueueSetEvent),
    Trim: Some(dxgi_device_Trim),
    create_resource: Some(dxgi_device_create_resource),
};

/// device.c:478 `static const IWineDXGISwapChainFactoryVtbl dxgi_swapchain_factory_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_swapchain_factory_vtbl: IWineDXGISwapChainFactoryVtbl = IWineDXGISwapChainFactoryVtbl {
    QueryInterface: Some(dxgi_swapchain_factory_QueryInterface),
    AddRef: Some(dxgi_swapchain_factory_AddRef),
    Release: Some(dxgi_swapchain_factory_Release),
    create_swapchain: Some(dxgi_swapchain_factory_create_swapchain),
};
