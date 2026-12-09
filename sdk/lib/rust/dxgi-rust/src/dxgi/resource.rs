use crate::prelude::*;
use core::ffi::c_void;


unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut dxgi_resource {
    return CONTAINING_RECORD!(iface, dxgi_resource, IUnknown_iface);
}
unsafe extern "system" fn dxgi_resource_inner_QueryInterface(iface: *mut IUnknown, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IUnknown(iface);

    if (IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGISurface1))
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGISurface))) && !(*resource).IDXGISurface1_iface.lpVtbl.is_null()
    {
        IDXGISurface1_AddRef(core::ptr::addr_of_mut!((*resource).IDXGISurface1_iface));
        *out = core::ptr::addr_of_mut!((*resource).IDXGISurface1_iface) as *mut core::ffi::c_void;
        return S_OK;
    }
    else if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIResource))
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIDeviceSubObject))
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IDXGIObject))
            || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        IDXGIResource_AddRef(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface));
        *out = core::ptr::addr_of_mut!((*resource).IDXGIResource_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE\n", debugstr_guid(riid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn dxgi_resource_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*resource).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", resource, refcount);
    return refcount;
}
unsafe extern "system" fn dxgi_resource_inner_Release(iface: *mut IUnknown) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*resource).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*resource).private_store));
        free(resource as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "C" fn impl_from_IDXGISurface1(iface: *mut IDXGISurface1) -> *mut dxgi_resource {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dxgi_resource, IDXGISurface1_iface)) as *mut dxgi_resource;
}

unsafe extern "system" fn dxgi_surface_QueryInterface(
    iface: *mut IDXGISurface1,
    riid: *const IID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_QueryInterface(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface), riid, object);
}

unsafe extern "system" fn dxgi_surface_AddRef(iface: *mut IDXGISurface1) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_AddRef(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface));
}

unsafe extern "system" fn dxgi_surface_Release(iface: *mut IDXGISurface1) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_Release(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface));
}

unsafe extern "system" fn dxgi_surface_SetPrivateData(
    iface: *mut IDXGISurface1,
    guid: *const GUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_SetPrivateData(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface), guid, data_size, data);
}

unsafe extern "system" fn dxgi_surface_SetPrivateDataInterface(
    iface: *mut IDXGISurface1,
    guid: REFGUID,
    object: *const IUnknown,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_SetPrivateDataInterface(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface), guid, object);
}
unsafe extern "system" fn dxgi_surface_GetPrivateData(
    mut iface: *mut IDXGISurface1,
    guid: *const GUID,
    mut data_size: *mut UINT,
    mut data: *mut ::core::ffi::c_void,
) -> HRESULT {
    let mut resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_GetPrivateData(
        &raw mut (*resource).IDXGIResource_iface,
        guid,
        data_size,
        data,
    );
}

unsafe extern "system" fn dxgi_surface_GetParent(iface: *mut IDXGISurface1, riid: REFIID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_GetParent(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface), riid, parent);
}

unsafe extern "system" fn dxgi_surface_GetDevice(iface: *mut IDXGISurface1, riid: *const IID, device: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    return IDXGIResource_GetDevice(core::ptr::addr_of_mut!((*resource).IDXGIResource_iface), riid, device);
}
unsafe extern "system" fn dxgi_surface_GetDesc(iface: *mut IDXGISurface1, desc: *mut DXGI_SURFACE_DESC) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    let mut wined3d_desc: wined3d_resource_desc = core::mem::zeroed();

    WINE_TRACE!("iface %p, desc %p.\n", iface, desc);
    wined3d_mutex_lock();
    wined3d_resource_get_desc((*resource).wined3d_resource, core::ptr::addr_of_mut!(wined3d_desc));
    wined3d_mutex_unlock();
    (*desc).Width = wined3d_desc.width as UINT;
    (*desc).Height = wined3d_desc.height as UINT;
    (*desc).Format = dxgi_format_from_wined3dformat(wined3d_desc.format);
    dxgi_sample_desc_from_wined3d(
        core::ptr::addr_of_mut!((*desc).SampleDesc),
        wined3d_desc.multisample_type,
        wined3d_desc.multisample_quality,
    );

    return S_OK;
}

unsafe extern "system" fn dxgi_surface_Map(
    iface: *mut IDXGISurface1,
    mapped_rect: *mut DXGI_MAPPED_RECT,
    flags: UINT,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    let mut wined3d_map_desc: wined3d_map_desc = core::mem::zeroed();
    let mut wined3d_map_flags: DWORD = 0;
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, mapped_rect %p, flags %#x.\n", iface, mapped_rect, flags);

    if (flags & DXGI_MAP_READ) != 0 {
        wined3d_map_flags |= WINED3D_MAP_READ;
    }
    if (flags & DXGI_MAP_WRITE) != 0 {
        wined3d_map_flags |= WINED3D_MAP_WRITE;
    }
    if (flags & DXGI_MAP_DISCARD) != 0 {
        wined3d_map_flags |= WINED3D_MAP_DISCARD;
    }

    hr = wined3d_resource_map(
        (*resource).wined3d_resource,
        0,
        core::ptr::addr_of_mut!(wined3d_map_desc),
        core::ptr::null::<wined3d_box>(),
        wined3d_map_flags,
    );
    if hr >= 0 {
        (*mapped_rect).Pitch = wined3d_map_desc.row_pitch as INT;
        (*mapped_rect).pBits = wined3d_map_desc.data as *mut BYTE;
    }

    return hr;
}

unsafe extern "system" fn dxgi_surface_Unmap(iface: *mut IDXGISurface1) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    TRACE!("iface %p.\n", iface);
    wined3d_resource_unmap((*resource).wined3d_resource, 0);
    return S_OK;
}

unsafe extern "system" fn dxgi_surface_GetDC(iface: *mut IDXGISurface1, discard: BOOL, hdc: *mut HDC) -> HRESULT {
    let mut resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    let mut hr: HRESULT = 0;

    FIXME!("iface %p, discard %d, hdc %p semi-stub!\n", iface, discard, hdc);

    if hdc.is_null() {
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    hr = wined3d_texture_get_dc(wined3d_texture_from_resource((*resource).wined3d_resource), 0, hdc);
    wined3d_mutex_unlock();

    if hr >= 0 {
        (*resource).dc = *hdc;
    }

    return hr;
}

unsafe extern "system" fn dxgi_surface_ReleaseDC(iface: *mut IDXGISurface1, dirty_rect: *mut RECT) -> HRESULT {
    let mut resource: *mut dxgi_resource = impl_from_IDXGISurface1(iface);
    let mut hr: HRESULT;

    if IsRectEmpty(dirty_rect as LPCRECT) == 0 {
        FIXME!("dirty rectangle is ignored.\n");
    }

    wined3d_mutex_lock();
    hr = wined3d_texture_release_dc(wined3d_texture_from_resource((*resource).wined3d_resource), 0, (*resource).dc);
    wined3d_mutex_unlock();

    return hr;
}

unsafe extern "C" fn impl_from_IDXGIResource(iface: *mut IDXGIResource) -> *mut dxgi_resource {
    return CONTAINING_RECORD!(iface, dxgi_resource, IDXGIResource_iface);
}

unsafe extern "system" fn dxgi_resource_QueryInterface(
    iface: *mut IDXGIResource,
    riid: *const IID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mut resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);
    WINE_TRACE!("Forwarding to outer IUnknown\n");
    return IUnknown_QueryInterface((*resource).outer_unknown, riid, object);
}
unsafe extern "system" fn dxgi_resource_AddRef(iface: *mut IDXGIResource) -> ULONG {
    let mut resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);
    TRACE!("Forwarding to outer IUnknown\n");
    return IUnknown_AddRef((*resource).outer_unknown);
}

unsafe extern "system" fn dxgi_resource_Release(iface: *mut IDXGIResource) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);
    return IUnknown_Release((*resource).outer_unknown);
}
unsafe extern "system" fn dxgi_resource_SetPrivateData(
    iface: *mut IDXGIResource,
    guid: REFGUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let mut resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_set_private_data(
        core::ptr::addr_of_mut!((*resource).private_store),
        guid,
        data_size,
        data,
    );
}
unsafe extern "system" fn dxgi_resource_SetPrivateDataInterface(iface: *mut IDXGIResource, guid: REFGUID, object: *const IUnknown) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);

    return dxgi_set_private_data_interface(core::ptr::addr_of_mut!((*resource).private_store), guid, object);
}
unsafe extern "system" fn dxgi_resource_GetPrivateData(
    iface: *mut IDXGIResource,
    guid: *const GUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_get_private_data(
        core::ptr::addr_of_mut!((*resource).private_store),
        guid,
        data_size,
        data,
    );
}

unsafe extern "system" fn dxgi_resource_GetParent(iface: *mut IDXGIResource, riid: REFIID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);

    return IDXGIDevice_QueryInterface((*resource).device, riid, parent);
}

unsafe extern "system" fn dxgi_resource_GetDevice(iface: *mut IDXGIResource, riid: REFIID, device: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);

    return IDXGIDevice_QueryInterface((*resource).device, riid, device);
}
unsafe extern "system" fn dxgi_resource_GetSharedHandle(
    iface: *mut IDXGIResource,
    shared_handle: *mut HANDLE,
) -> HRESULT {
    // FIXME("iface %p, shared_handle %p stub!\n", iface, shared_handle);
    E_NOTIMPL
}

unsafe extern "system" fn dxgi_resource_GetUsage(iface: *mut IDXGIResource, usage: *mut DXGI_USAGE) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource(iface);
    let mut resource_desc: wined3d_resource_desc = core::mem::zeroed();

    wined3d_resource_get_desc((*resource).wined3d_resource, core::ptr::addr_of_mut!(resource_desc));

    *usage = dxgi_usage_from_wined3d_bind_flags(resource_desc.bind_flags);

    if resource_desc.resource_type != WINED3D_RTYPE_BUFFER {
        let texture: *mut wined3d_texture = wined3d_texture_from_resource((*resource).wined3d_resource);
        let mut swapchain_desc: wined3d_swapchain_desc = core::mem::zeroed();
        let mut swapchain: *mut wined3d_swapchain;

        swapchain = wined3d_texture_get_swapchain(texture);
        if !swapchain.is_null() {
            *usage |= DXGI_USAGE_BACK_BUFFER;

            wined3d_swapchain_get_desc(swapchain, core::ptr::addr_of_mut!(swapchain_desc));
            if swapchain_desc.swap_effect == WINED3D_SWAP_EFFECT_DISCARD {
                *usage |= DXGI_USAGE_DISCARD_ON_PRESENT;
            }

            if wined3d_swapchain_get_back_buffer(swapchain, 0) != texture {
                *usage |= DXGI_USAGE_READ_ONLY;
            }
        }
    }

    return S_OK;
}
unsafe extern "system" fn dxgi_resource_SetEvictionPriority(
    iface: *mut IDXGIResource,
    eviction_priority: UINT,
) -> HRESULT {
    // FIXME("iface %p, eviction_priority %u stub!\n", iface, eviction_priority);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_resource_GetEvictionPriority(
    iface: *mut IDXGIResource,
    eviction_priority: *mut UINT,
) -> HRESULT {
    // FIXME("iface %p, eviction_priority %p stub!\n", iface, eviction_priority);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_resource_init(resource: *mut dxgi_resource, device: *mut IDXGIDevice, outer: *mut IUnknown, needs_surface: BOOL, wined3d_resource: *mut wined3d_resource) -> HRESULT {
    let mut desc: wined3d_resource_desc = core::mem::zeroed();

    wined3d_resource_get_desc(wined3d_resource, core::ptr::addr_of_mut!(desc));
    if (desc.resource_type == WINED3D_RTYPE_TEXTURE_1D || desc.resource_type == WINED3D_RTYPE_TEXTURE_2D)
        && needs_surface != 0
    {
        (*resource).IDXGISurface1_iface.lpVtbl = core::ptr::addr_of!(dxgi_surface_vtbl) as *const IDXGISurface1Vtbl;
    } else {
        (*resource).IDXGISurface1_iface.lpVtbl = core::ptr::null::<IDXGISurface1Vtbl>();
    }
    (*resource).IDXGIResource_iface.lpVtbl = core::ptr::addr_of!(dxgi_resource_vtbl) as *const IDXGIResourceVtbl;
    (*resource).IUnknown_iface.lpVtbl = core::ptr::addr_of!(dxgi_resource_inner_unknown_vtbl) as *const IUnknownVtbl;
    (*resource).refcount = 1 as LONG;
    wined3d_private_store_init(core::ptr::addr_of_mut!((*resource).private_store));
    (*resource).outer_unknown = if !outer.is_null() {
        outer
    } else {
        core::ptr::addr_of_mut!((*resource).IUnknown_iface) as *mut IUnknown
    };
    (*resource).device = device;
    (*resource).wined3d_resource = wined3d_resource;
    (*resource).dc = core::ptr::null_mut();

    return S_OK;
}

// COM vtable tables — generated from resource.c by vtbl_gen.py
/// resource.c:240 `static const IDXGISurface1Vtbl dxgi_surface_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_surface_vtbl: IDXGISurface1Vtbl = IDXGISurface1Vtbl {
    QueryInterface: Some(dxgi_surface_QueryInterface),
    AddRef: Some(dxgi_surface_AddRef),
    Release: Some(dxgi_surface_Release),
    SetPrivateData: Some(dxgi_surface_SetPrivateData),
    SetPrivateDataInterface: Some(dxgi_surface_SetPrivateDataInterface),
    GetPrivateData: Some(dxgi_surface_GetPrivateData),
    GetParent: Some(dxgi_surface_GetParent),
    GetDevice: Some(dxgi_surface_GetDevice),
    GetDesc: Some(dxgi_surface_GetDesc),
    Map: Some(dxgi_surface_Map),
    Unmap: Some(dxgi_surface_Unmap),
    GetDC: Some(dxgi_surface_GetDC),
    ReleaseDC: Some(dxgi_surface_ReleaseDC),
};

/// resource.c:398 `static const IDXGIResourceVtbl dxgi_resource_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_resource_vtbl: IDXGIResourceVtbl = IDXGIResourceVtbl {
    QueryInterface: Some(dxgi_resource_QueryInterface),
    AddRef: Some(dxgi_resource_AddRef),
    Release: Some(dxgi_resource_Release),
    SetPrivateData: Some(dxgi_resource_SetPrivateData),
    SetPrivateDataInterface: Some(dxgi_resource_SetPrivateDataInterface),
    GetPrivateData: Some(dxgi_resource_GetPrivateData),
    GetParent: Some(dxgi_resource_GetParent),
    GetDevice: Some(dxgi_resource_GetDevice),
    GetSharedHandle: Some(dxgi_resource_GetSharedHandle),
    GetUsage: Some(dxgi_resource_GetUsage),
    SetEvictionPriority: Some(dxgi_resource_SetEvictionPriority),
    GetEvictionPriority: Some(dxgi_resource_GetEvictionPriority),
};

/// resource.c:418 `static const IUnknownVtbl dxgi_resource_inner_unknown_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static dxgi_resource_inner_unknown_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(dxgi_resource_inner_QueryInterface),
    AddRef: Some(dxgi_resource_inner_AddRef),
    Release: Some(dxgi_resource_inner_Release),
};
