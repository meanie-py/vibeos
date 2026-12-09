use crate::prelude::*;
use core::ffi::c_void;


unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut dxgi_resource {
    return CONTAINING_RECORD!(iface, dxgi_resource, IUnknown_iface);
}
pub unsafe extern "system" fn dxgi_resource_inner_QueryInterface(iface: *mut IUnknown, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IUnknown(iface);
    let is_subresource: bool = !(*resource).parent_resource.is_null();
    if (IsEqualGUID!(riid, &IID_IDXGISurface2)
        || IsEqualGUID!(riid, &IID_IDXGISurface1)
        || IsEqualGUID!(riid, &IID_IDXGISurface))
        && !(*resource).IDXGISurface2_iface.lpVtbl.is_null()
    {
        IDXGISurface2_AddRef(core::ptr::addr_of_mut!((*resource).IDXGISurface2_iface));
        *out = core::ptr::addr_of_mut!((*resource).IDXGISurface2_iface) as *mut core::ffi::c_void;
        return S_OK;
    } else if (!is_subresource
        && (IsEqualGUID!(riid, &IID_IDXGIResource) || IsEqualGUID!(riid, &IID_IDXGIResource1)))
        || IsEqualGUID!(riid, &IID_IDXGIDeviceSubObject)
        || IsEqualGUID!(riid, &IID_IDXGIObject)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        IDXGIResource1_AddRef(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface));
        *out = core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE\n\0".as_ptr() as PCHAR,
        debugstr_guid(riid),
    );

    *out = core::ptr::null_mut();
    E_NOINTERFACE
}
unsafe extern "system" fn dxgi_resource_inner_AddRef(iface: *mut IUnknown) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*resource).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", resource, refcount);
    return refcount;
}
pub unsafe extern "system" fn dxgi_resource_inner_Release(iface: *mut IUnknown) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*resource).refcount as *mut ::core::ffi::c_long) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", resource, refcount);

    if refcount == 0 {
        if !(*resource).parent_resource.is_null() {
            IDXGIResource1_Release((*resource).parent_resource);
        }
        wined3d_private_store_cleanup(&raw mut (*resource).private_store);
        free(resource as *mut ::core::ffi::c_void);
    }

    refcount
}


pub unsafe extern "system" fn dxgi_surface_QueryInterface(iface: *mut IDXGISurface2, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_QueryInterface(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface), riid, object);
}

pub unsafe extern "system" fn dxgi_surface_AddRef(iface: *mut IDXGISurface2) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    IDXGIResource1_AddRef(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface))
}

pub unsafe extern "system" fn dxgi_surface_Release(iface: *mut IDXGISurface2) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_Release(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface));
}

pub unsafe extern "system" fn dxgi_surface_SetPrivateData(iface: *mut IDXGISurface2, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_SetPrivateData(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface), guid, data_size, data);
}

pub unsafe extern "system" fn dxgi_surface_SetPrivateDataInterface(iface: *mut IDXGISurface2, guid: *const GUID, object: *const IUnknown) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_SetPrivateDataInterface(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface), guid, object);
}
pub unsafe extern "system" fn dxgi_surface_GetPrivateData(iface: *mut IDXGISurface2, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_GetPrivateData(&raw mut (*resource).IDXGIResource1_iface, guid, data_size, data);
}

pub unsafe extern "system" fn dxgi_surface_GetParent(iface: *mut IDXGISurface2, riid: *const IID, parent: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_GetParent(core::ptr::addr_of_mut!((*resource).IDXGIResource1_iface), riid, parent);
}

pub unsafe extern "system" fn dxgi_surface_GetDevice(iface: *mut IDXGISurface2, riid: *const IID, device: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    return IDXGIResource1_GetDevice(&raw mut (*resource).IDXGIResource1_iface, riid, device);
}
pub unsafe extern "system" fn dxgi_surface_GetDesc(iface: *mut IDXGISurface2, desc: *mut DXGI_SURFACE_DESC) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    let mut is_subresource: bool = !(*resource).parent_resource.is_null();
    let mut is_buffer: bool = false;
    let mut subresource_desc: wined3d_sub_resource_desc = core::mem::zeroed();
    let mut resource_desc: wined3d_resource_desc = core::mem::zeroed();

    WINE_TRACE!("iface %p, desc %p.\n", iface, desc);
    wined3d_mutex_lock();
    wined3d_resource_get_sub_resource_desc(
        (*resource).wined3d_resource,
        (*resource).subresource_idx,
        &raw mut subresource_desc,
    );
    if is_subresource {
        wined3d_resource_get_desc((*resource).wined3d_resource, &raw mut resource_desc);
        is_buffer = resource_desc.resource_type == WINED3D_RTYPE_BUFFER;
    }
    wined3d_mutex_unlock();
    (*desc).Width = subresource_desc.width;
    (*desc).Height = subresource_desc.height;
    (*desc).Format = if is_buffer {
        DXGI_FORMAT_UNKNOWN
    } else {
        dxgi_format_from_wined3dformat(subresource_desc.format)
    };
    dxgi_sample_desc_from_wined3d(
        &raw mut (*desc).SampleDesc,
        subresource_desc.multisample_type,
        subresource_desc.multisample_quality,
    );

    S_OK
}

pub unsafe extern "system" fn dxgi_surface_Map(
    iface: *mut IDXGISurface2,
    mapped_rect: *mut DXGI_MAPPED_RECT,
    flags: UINT,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    let mut wined3d_map_desc: wined3d_map_desc = wined3d_map_desc {
        row_pitch: 0,
        slice_pitch: 0,
        data: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut wined3d_map_flags: DWORD = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, mapped_rect %p, flags %#x.\n", iface, mapped_rect, flags);
    if (flags & (DXGI_MAP_READ as UINT)) != 0 {
        wined3d_map_flags |= WINED3D_MAP_READ as DWORD;
    }
    if (flags & (DXGI_MAP_WRITE as UINT)) != 0 {
        wined3d_map_flags |= WINED3D_MAP_WRITE as DWORD;
    }
    if (flags & (DXGI_MAP_DISCARD as UINT)) != 0 {
        wined3d_map_flags |= WINED3D_MAP_DISCARD as DWORD;
    }
    hr = wined3d_resource_map(
        (*resource).wined3d_resource,
        (*resource).subresource_idx,
        &raw mut wined3d_map_desc,
        core::ptr::null::<wined3d_box>(),
        wined3d_map_flags as uint32_t,
    );
    if hr >= 0 {
        (*mapped_rect).Pitch = wined3d_map_desc.row_pitch as INT;
        (*mapped_rect).pBits = wined3d_map_desc.data as *mut BYTE;
    }
    return hr;
}

pub unsafe extern "system" fn dxgi_surface_Unmap(iface: *mut IDXGISurface2) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    wined3d_resource_unmap((*resource).wined3d_resource, (*resource).subresource_idx);
    return S_OK;
}

pub unsafe extern "system" fn dxgi_surface_GetDC(iface: *mut IDXGISurface2, discard: BOOL, hdc: *mut HDC) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    let mut hr: HRESULT = 0;
    WINE_FIXME!("iface %p, discard %d, hdc %p semi-stub!\n", iface, discard, hdc);
    if hdc.is_null() {
        return E_INVALIDARG;
    }
    wined3d_mutex_lock();
    hr = wined3d_texture_get_dc(
        wined3d_texture_from_resource((*resource).wined3d_resource),
        (*resource).subresource_idx,
        hdc,
    );
    wined3d_mutex_unlock();
    if hr >= 0 {
        (*resource).dc = *hdc;
    }
    return hr;
}

pub unsafe extern "system" fn dxgi_surface_ReleaseDC(iface: *mut IDXGISurface2, dirty_rect: *mut RECT) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, rect %s\n", iface, wine_dbgstr_rect(dirty_rect));
    if IsRectEmpty(dirty_rect as LPCRECT) == 0 {
        WINE_FIXME!("dirty rectangle is ignored.\n");
    }
    wined3d_mutex_lock();
    hr = wined3d_texture_release_dc(
        wined3d_texture_from_resource((*resource).wined3d_resource),
        (*resource).subresource_idx,
        (*resource).dc,
    );
    wined3d_mutex_unlock();

    return hr;
}


pub unsafe extern "system" fn dxgi_resource_QueryInterface(iface: *mut IDXGIResource1, riid: *const IID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    IUnknown_QueryInterface((*resource).outer_unknown, riid, object)
}
pub unsafe extern "system" fn dxgi_resource_AddRef(iface: *mut IDXGIResource1) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    return IUnknown_AddRef((*resource).outer_unknown);
}

pub unsafe extern "system" fn dxgi_resource_Release(iface: *mut IDXGIResource1) -> ULONG {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    IUnknown_Release((*resource).outer_unknown)
}
pub unsafe extern "system" fn dxgi_resource_SetPrivateData(iface: *mut IDXGIResource1, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);

    return dxgi_set_private_data(core::ptr::addr_of_mut!((*resource).private_store), guid, data_size, data);
}
pub unsafe extern "system" fn dxgi_resource_SetPrivateDataInterface(iface: *mut IDXGIResource1, guid: *const GUID, object: *const IUnknown) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);

    return dxgi_set_private_data_interface(core::ptr::addr_of_mut!((*resource).private_store), guid, object);
}
pub unsafe extern "system" fn dxgi_resource_GetPrivateData(iface: *mut IDXGIResource1, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);

    return dxgi_get_private_data(core::ptr::addr_of_mut!((*resource).private_store), guid, data_size, data);
}

pub unsafe extern "system" fn dxgi_resource_GetParent(iface: *mut IDXGIResource1, riid: *const IID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    return IDXGIDevice_QueryInterface((*resource).device, riid, parent);
}

pub unsafe extern "system" fn dxgi_resource_GetDevice(iface: *mut IDXGIResource1, riid: *const IID, device: *mut *mut core::ffi::c_void) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    return IDXGIDevice_QueryInterface((*resource).device, riid, device);
}
pub unsafe extern "system" fn dxgi_resource_GetSharedHandle(
    iface: *mut IDXGIResource1,
    shared_handle: *mut HANDLE,
) -> HRESULT {
    // FIXME("iface %p, shared_handle %p stub!\n", iface, shared_handle);
    E_NOTIMPL
}

pub unsafe extern "system" fn dxgi_resource_GetUsage(iface: *mut IDXGIResource1, usage: *mut DXGI_USAGE) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    let mut resource_desc: wined3d_resource_desc = core::mem::zeroed();

    wined3d_resource_get_desc((*resource).wined3d_resource, &mut resource_desc);

    *usage = dxgi_usage_from_wined3d_bind_flags(resource_desc.bind_flags);

    if resource_desc.resource_type != WINED3D_RTYPE_BUFFER {
        let texture: *mut wined3d_texture = wined3d_texture_from_resource((*resource).wined3d_resource);
        let mut swapchain_desc: wined3d_swapchain_desc = core::mem::zeroed();
        let mut swapchain: *mut wined3d_swapchain;

        swapchain = wined3d_texture_get_swapchain(texture);
        if !swapchain.is_null() {
            *usage |= DXGI_USAGE_BACK_BUFFER;

            wined3d_swapchain_get_desc(swapchain, &mut swapchain_desc);
            if swapchain_desc.swap_effect == WINED3D_SWAP_EFFECT_DISCARD {
                *usage |= DXGI_USAGE_DISCARD_ON_PRESENT;
            }

            if wined3d_swapchain_get_back_buffer(swapchain, 0) != texture {
                *usage |= DXGI_USAGE_READ_ONLY;
            }
        }
    }

    S_OK
}
pub unsafe extern "system" fn dxgi_resource_SetEvictionPriority(
    iface: *mut IDXGIResource1,
    eviction_priority: UINT,
) -> HRESULT {
    // FIXME("iface %p, eviction_priority %u stub!\n", iface, eviction_priority);
    E_NOTIMPL
}
pub unsafe extern "system" fn dxgi_resource_GetEvictionPriority(
    iface: *mut IDXGIResource1,
    eviction_priority: *mut UINT,
) -> HRESULT {
    // FIXME("iface %p, eviction_priority %p stub!\n", iface, eviction_priority);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_resource_init(
    resource: *mut dxgi_resource,
    device: *mut IDXGIDevice,
    outer: *mut IUnknown,
    needs_surface: BOOL,
    wined3d_resource: *mut wined3d_resource,
    parent_resource: *mut IDXGIResource1,
    subresource_index: ::core::ffi::c_uint,
) -> HRESULT {
    let mut desc: wined3d_resource_desc = core::mem::zeroed();
    let mut is_subresource: bool;

    is_subresource = !parent_resource.is_null();
    wined3d_resource_get_desc(wined3d_resource, core::ptr::addr_of_mut!(desc));
    if ((desc.resource_type as ::core::ffi::c_uint == WINED3D_RTYPE_TEXTURE_1D as ::core::ffi::c_uint
        || desc.resource_type as ::core::ffi::c_uint == WINED3D_RTYPE_TEXTURE_2D as ::core::ffi::c_uint)
        && needs_surface != 0)
        || is_subresource
    {
        (*resource).IDXGISurface2_iface.lpVtbl =
            core::ptr::addr_of!(dxgi_surface_vtbl) as *const IDXGISurface2Vtbl;
    } else {
        (*resource).IDXGISurface2_iface.lpVtbl = core::ptr::null::<IDXGISurface2Vtbl>();
    }
    (*resource).IDXGIResource1_iface.lpVtbl =
        core::ptr::addr_of!(dxgi_resource_vtbl) as *const IDXGIResource1Vtbl;
    (*resource).IUnknown_iface.lpVtbl =
        core::ptr::addr_of!(dxgi_resource_inner_unknown_vtbl) as *const IUnknownVtbl;
    (*resource).refcount = 1 as LONG;
    wined3d_private_store_init(core::ptr::addr_of_mut!((*resource).private_store));
    (*resource).outer_unknown = if !outer.is_null() {
        outer
    } else {
        core::ptr::addr_of_mut!((*resource).IUnknown_iface)
    };
    (*resource).device = device;
    (*resource).wined3d_resource = wined3d_resource;
    (*resource).dc = core::ptr::null_mut();
    if is_subresource {
        (*resource).parent_resource = parent_resource;
        IDXGIResource1_AddRef(parent_resource);
        (*resource).subresource_idx = subresource_index;
    } else {
        (*resource).parent_resource = core::ptr::null_mut();
        (*resource).subresource_idx = 0 as ::core::ffi::c_uint;
    }

    return S_OK;
}

// COM vtable tables — generated from resource.c by vtbl_gen.py
static mut dxgi_surface_vtbl: IDXGISurface2Vtbl = unsafe {
    IDXGISurface2Vtbl {
        QueryInterface: Some(
            dxgi_surface_QueryInterface
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        AddRef: Some(dxgi_surface_AddRef as unsafe extern "system" fn(*mut IDXGISurface2) -> ULONG),
        Release: Some(dxgi_surface_Release as unsafe extern "system" fn(*mut IDXGISurface2) -> ULONG),
        SetPrivateData: Some(
            dxgi_surface_SetPrivateData
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const GUID,
                    UINT,
                    *const ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        SetPrivateDataInterface: Some(
            dxgi_surface_SetPrivateDataInterface
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const GUID,
                    *const IUnknown,
                ) -> HRESULT,
        ),
        GetPrivateData: Some(
            dxgi_surface_GetPrivateData
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const GUID,
                    *mut UINT,
                    *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetParent: Some(
            dxgi_surface_GetParent
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetDevice: Some(
            dxgi_surface_GetDevice
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetDesc: Some(
            dxgi_surface_GetDesc
                as unsafe extern "system" fn(*mut IDXGISurface2, *mut DXGI_SURFACE_DESC) -> HRESULT,
        ),
        Map: Some(
            dxgi_surface_Map
                as unsafe extern "system" fn(*mut IDXGISurface2, *mut DXGI_MAPPED_RECT, UINT) -> HRESULT,
        ),
        Unmap: Some(dxgi_surface_Unmap as unsafe extern "system" fn(*mut IDXGISurface2) -> HRESULT),
        GetDC: Some(
            dxgi_surface_GetDC
                as unsafe extern "system" fn(*mut IDXGISurface2, BOOL, *mut HDC) -> HRESULT,
        ),
        ReleaseDC: Some(
            dxgi_surface_ReleaseDC
                as unsafe extern "system" fn(*mut IDXGISurface2, *mut RECT) -> HRESULT,
        ),
        GetResource: Some(
            dxgi_surface_GetResource
                as unsafe extern "system" fn(
                    *mut IDXGISurface2,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                    *mut UINT,
                ) -> HRESULT,
        ),
    }
};

static mut dxgi_resource_vtbl: IDXGIResource1Vtbl = unsafe {
    IDXGIResource1Vtbl {
        QueryInterface: Some(
            dxgi_resource_QueryInterface
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        AddRef: Some(dxgi_resource_AddRef as unsafe extern "system" fn(*mut IDXGIResource1) -> ULONG),
        Release: Some(dxgi_resource_Release as unsafe extern "system" fn(*mut IDXGIResource1) -> ULONG),
        SetPrivateData: Some(
            dxgi_resource_SetPrivateData
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const GUID,
                    UINT,
                    *const ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        SetPrivateDataInterface: Some(
            dxgi_resource_SetPrivateDataInterface
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const GUID,
                    *const IUnknown,
                ) -> HRESULT,
        ),
        GetPrivateData: Some(
            dxgi_resource_GetPrivateData
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const GUID,
                    *mut UINT,
                    *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetParent: Some(
            dxgi_resource_GetParent
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetDevice: Some(
            dxgi_resource_GetDevice
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        GetSharedHandle: Some(
            dxgi_resource_GetSharedHandle
                as unsafe extern "system" fn(*mut IDXGIResource1, *mut HANDLE) -> HRESULT,
        ),
        GetUsage: Some(
            dxgi_resource_GetUsage
                as unsafe extern "system" fn(*mut IDXGIResource1, *mut DXGI_USAGE) -> HRESULT,
        ),
        SetEvictionPriority: Some(
            dxgi_resource_SetEvictionPriority
                as unsafe extern "system" fn(*mut IDXGIResource1, UINT) -> HRESULT,
        ),
        GetEvictionPriority: Some(
            dxgi_resource_GetEvictionPriority
                as unsafe extern "system" fn(*mut IDXGIResource1, *mut UINT) -> HRESULT,
        ),
        CreateSubresourceSurface: Some(
            dxgi_resource_CreateSubresourceSurface
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    UINT,
                    *mut *mut IDXGISurface2,
                ) -> HRESULT,
        ),
        CreateSharedHandle: Some(
            dxgi_resource_CreateSharedHandle
                as unsafe extern "system" fn(
                    *mut IDXGIResource1,
                    *const SECURITY_ATTRIBUTES,
                    DWORD,
                    *const WCHAR,
                    *mut HANDLE,
                ) -> HRESULT,
        ),
    }
};

/// resource.c:418 `static const IUnknownVtbl dxgi_resource_inner_unknown_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static dxgi_resource_inner_unknown_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(dxgi_resource_inner_QueryInterface),
    AddRef: Some(dxgi_resource_inner_AddRef),
    Release: Some(dxgi_resource_inner_Release),
};

unsafe extern "C" fn impl_from_IDXGISurface2(iface: *mut IDXGISurface2) -> *mut dxgi_resource {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(dxgi_resource, IDXGISurface2_iface)) as *mut dxgi_resource
}

pub unsafe extern "system" fn dxgi_surface_GetResource(iface: *mut IDXGISurface2, iid: REFIID, parent_resource: *mut *mut core::ffi::c_void, subresource_idx: *mut UINT) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGISurface2(iface);
    let mut hr: HRESULT;
    if parent_resource.is_null() {
        return E_POINTER;
    }
    if !(*resource).parent_resource.is_null() {
        hr = IDXGIResource1_QueryInterface((*resource).parent_resource, iid, parent_resource);
    } else {
        hr = IDXGIResource1_QueryInterface(&raw mut (*resource).IDXGIResource1_iface, iid, parent_resource);
    }
    if hr >= 0 {
        *subresource_idx = (*resource).subresource_idx as UINT;
    } else {
        *parent_resource = core::ptr::null_mut();
    }
    hr
}

unsafe extern "C" fn impl_from_IDXGIResource1(iface: *mut IDXGIResource1) -> *mut dxgi_resource {
    CONTAINING_RECORD!(iface, dxgi_resource, IDXGIResource1_iface)
}

pub unsafe extern "system" fn dxgi_resource_CreateSubresourceSurface(
    iface: *mut IDXGIResource1,
    index: UINT,
    surface: *mut *mut IDXGISurface2,
) -> HRESULT {
    let resource: *mut dxgi_resource = impl_from_IDXGIResource1(iface);
    let mut subresource: *mut dxgi_resource;
    let mut desc: wined3d_resource_desc = core::mem::zeroed();
    let subresource_count: ::core::ffi::c_uint;
    let mut hr: HRESULT;

    wined3d_mutex_lock();
    wined3d_resource_get_desc((*resource).wined3d_resource, &mut desc);
    subresource_count = wined3d_resource_get_sub_resource_count((*resource).wined3d_resource);
    wined3d_mutex_unlock();

    if (desc.resource_type == WINED3D_RTYPE_TEXTURE_3D && desc.depth > 1)
        || index >= subresource_count
    {
        return E_INVALIDARG;
    }

    subresource = calloc(
        1 as size_t,
        core::mem::size_of::<dxgi_resource>() as size_t,
    ) as *mut dxgi_resource;
    if subresource.is_null() {
        ERR!("Failed to allocate DXGI subresource surface object memory.\n");
        return E_OUTOFMEMORY;
    }

    hr = dxgi_resource_init(
        subresource,
        (*resource).device,
        core::ptr::null_mut(),
        TRUE as BOOL,
        (*resource).wined3d_resource,
        iface,
        index,
    );
    if hr < 0 {
        WARN!("Failed to initialise resource, hr %#lx.\n", hr);
        free(subresource as *mut ::core::ffi::c_void);
        return hr;
    }

    *surface = core::ptr::addr_of_mut!((*subresource).IDXGISurface2_iface) as *mut IDXGISurface2;
    return S_OK;
}

pub unsafe extern "system" fn dxgi_resource_CreateSharedHandle(
    iface: *mut IDXGIResource1,
    attributes: *const SECURITY_ATTRIBUTES,
    access: DWORD,
    name: *const WCHAR,
    handle: *mut HANDLE,
) -> HRESULT {
    // FIXME("iface %p, attributes %p, access %#lx, name %s, handle %p stub!\n", iface, attributes, access, wine_dbgstr_w(name), handle);
    E_NOTIMPL
}
