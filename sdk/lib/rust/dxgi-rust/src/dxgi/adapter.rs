use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn dxgi_video_memory_info_from_wined3d(
    info: *mut DXGI_QUERY_VIDEO_MEMORY_INFO,
    wined3d_info: *const wined3d_video_memory_info,
) {
    (*info).Budget = (*wined3d_info).budget;
    (*info).CurrentUsage = (*wined3d_info).current_usage;
    (*info).CurrentReservation = (*wined3d_info).current_reservation;
    (*info).AvailableForReservation = (*wined3d_info).available_reservation;
}

unsafe extern "C" fn impl_from_IWineDXGIAdapter(
    iface: *mut IWineDXGIAdapter,
) -> *mut dxgi_adapter {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(dxgi_adapter, IWineDXGIAdapter_iface),
    ) as *mut dxgi_adapter;
}

unsafe extern "system" fn dxgi_adapter_QueryInterface(iface: *mut IWineDXGIAdapter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IWineDXGIAdapter)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIAdapter4)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIAdapter3)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIAdapter2)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIAdapter1)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIAdapter)) != false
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

unsafe extern "system" fn dxgi_adapter_AddRef(iface: *mut IWineDXGIAdapter) -> ULONG {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*adapter).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);

    return refcount;
}

unsafe extern "system" fn dxgi_adapter_Release(iface: *mut IWineDXGIAdapter) -> ULONG {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*adapter).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*adapter).private_store));
        IWineDXGIFactory_Release(core::ptr::addr_of_mut!((*(*adapter).factory).IWineDXGIFactory_iface));
        free(adapter as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn dxgi_adapter_SetPrivateData(iface: *mut IWineDXGIAdapter, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);

    return dxgi_set_private_data(core::ptr::addr_of_mut!((*adapter).private_store), guid, data_size, data);
}
unsafe extern "system" fn dxgi_adapter_SetPrivateDataInterface(
    mut iface: *mut IWineDXGIAdapter,
    guid: *const GUID,
    mut object: *const IUnknown,
) -> HRESULT {
    let mut adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    WINE_TRACE!("iface %p, guid %s, object %p.\n", iface, debugstr_guid(guid as *const _GUID), object);
    return dxgi_set_private_data_interface(&raw mut (*adapter).private_store, guid, object);
}

unsafe extern "system" fn dxgi_adapter_GetPrivateData(
    mut iface: *mut IWineDXGIAdapter,
    guid: *const GUID,
    mut data_size: *mut UINT,
    mut data: *mut core::ffi::c_void,
) -> HRESULT {
    let mut adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return dxgi_get_private_data(
        core::ptr::addr_of_mut!((*adapter).private_store),
        guid,
        data_size,
        data,
    );
}
unsafe extern "system" fn dxgi_adapter_GetParent(iface: *mut IWineDXGIAdapter, iid: *const IID, parent: *mut *mut core::ffi::c_void) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);

    return IWineDXGIFactory_QueryInterface(&raw mut (*(*adapter).factory).IWineDXGIFactory_iface, iid, parent);
}

unsafe extern "system" fn dxgi_adapter_EnumOutputs(
    iface: *mut IWineDXGIAdapter,
    output_idx: UINT,
    output: *mut *mut IDXGIOutput,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut output_object: *mut dxgi_output = core::ptr::null_mut();
    let mut output_count: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, output_idx %u, output %p.\n", iface, output_idx, output);
    if output.is_null() {
        return E_INVALIDARG;
    }
    output_count = wined3d_adapter_get_output_count((*adapter).wined3d_adapter);
    if output_idx >= output_count {
        *output = core::ptr::null_mut();
        return DXGI_ERROR_NOT_FOUND;
    }
    hr = dxgi_output_create(
        adapter,
        output_idx as core::ffi::c_uint,
        core::ptr::addr_of_mut!(output_object),
    );
    if hr < 0 {
        *output = core::ptr::null_mut();
        return hr;
    }
    *output = core::ptr::addr_of_mut!((*output_object).IDXGIOutput6_iface) as *mut IDXGIOutput;
    WINE_TRACE!("Returning output %p.\n", *output);
    return S_OK;
}

unsafe extern "C" fn dxgi_adapter_get_desc(
    adapter: *mut dxgi_adapter,
    desc: *mut DXGI_ADAPTER_DESC3,
) -> HRESULT {
    let mut description: [::core::ffi::c_char; 128] = [0; 128];
    let mut adapter_id: wined3d_adapter_identifier = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    adapter_id.driver_size = 0 as ::core::ffi::c_uint;
    adapter_id.description = core::ptr::addr_of_mut!(description) as *mut ::core::ffi::c_char;
    adapter_id.description_size =
        core::mem::size_of::<[::core::ffi::c_char; 128]>() as ::core::ffi::c_uint;

    hr = wined3d_adapter_get_identifier(
        (*adapter).wined3d_adapter,
        0 as uint32_t,
        core::ptr::addr_of_mut!(adapter_id),
    );
    if hr < 0 {
        return hr;
    }

    if MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        core::ptr::addr_of_mut!(description) as *mut ::core::ffi::c_char as LPCSTR,
        -1 as ::core::ffi::c_int,
        core::ptr::addr_of_mut!((*desc).Description) as LPWSTR,
        ARRAY_SIZE!((*desc).Description) as ::core::ffi::c_int,
    ) == 0
    {
        let err: DWORD = GetLastError();
        ERR!(
            "Failed to translate description %s (%#lx).\n",
            debugstr_a(core::ptr::addr_of_mut!(description) as *mut ::core::ffi::c_char),
            err
        );
        hr = E_FAIL;
    }

    (*desc).VendorId = adapter_id.vendor_id as UINT;
    (*desc).DeviceId = adapter_id.device_id as UINT;
    (*desc).SubSysId = adapter_id.subsystem_id as UINT;
    (*desc).Revision = adapter_id.revision as UINT;
    (*desc).DedicatedVideoMemory = adapter_id.video_memory;
    (*desc).DedicatedSystemMemory = 0 as SIZE_T; /* FIXME */
    (*desc).SharedSystemMemory = adapter_id.shared_system_memory;
    (*desc).AdapterLuid = adapter_id.adapter_luid;
    (*desc).Flags = 0;
    (*desc).GraphicsPreemptionGranularity = 0; /* FIXME */
    (*desc).ComputePreemptionGranularity = 0; /* FIXME */

    return hr;
}

unsafe extern "system" fn dxgi_adapter_GetDesc(
    iface: *mut IWineDXGIAdapter,
    desc: *mut DXGI_ADAPTER_DESC,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut desc3: DXGI_ADAPTER_DESC3 = core::mem::zeroed();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    hr = dxgi_adapter_get_desc(adapter, core::ptr::addr_of_mut!(desc3));
    if hr >= 0 {
        memcpy(
            desc as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(desc3) as *const core::ffi::c_void,
            core::mem::size_of::<DXGI_ADAPTER_DESC>(),
        );
    }

    return hr;
}

unsafe extern "system" fn dxgi_adapter_CheckInterfaceSupport(
    iface: *mut IWineDXGIAdapter,
    guid: *const GUID,
    umd_version: *mut LARGE_INTEGER,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut adapter_id: wined3d_adapter_identifier = core::mem::zeroed();
    let mut caps: wined3d_caps = core::mem::zeroed();
    let mut hr: HRESULT;

    /* This method works only for D3D10 interfaces. */
    if !(IsEqualGUID!(guid, core::ptr::addr_of!(IID_IDXGIDevice))
        || IsEqualGUID!(guid, core::ptr::addr_of!(IID_ID3D10Device))
        || IsEqualGUID!(guid, core::ptr::addr_of!(IID_ID3D10Device1)))
    {
        WARN!("Returning DXGI_ERROR_UNSUPPORTED for %s.\n", debugstr_guid(guid));
        return DXGI_ERROR_UNSUPPORTED;
    }

    adapter_id.driver_size = 0;
    adapter_id.description_size = 0;

    wined3d_mutex_lock();
    hr = wined3d_get_device_caps(
        (*adapter).wined3d_adapter,
        WINED3D_DEVICE_TYPE_HAL,
        core::ptr::addr_of_mut!(caps),
    );
    if hr >= 0 {
        hr = wined3d_adapter_get_identifier(
            (*adapter).wined3d_adapter,
            0,
            core::ptr::addr_of_mut!(adapter_id),
        );
    }
    wined3d_mutex_unlock();

    if hr < 0 {
        return hr;
    }
    if (caps.max_feature_level as core::ffi::c_uint) < WINED3D_FEATURE_LEVEL_10 as core::ffi::c_uint {
        return DXGI_ERROR_UNSUPPORTED;
    }

    if !umd_version.is_null() {
        *umd_version = adapter_id.driver_version;
    }

    return S_OK;
}

unsafe extern "system" fn dxgi_adapter_GetDesc1(
    iface: *mut IWineDXGIAdapter,
    desc: *mut DXGI_ADAPTER_DESC1,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut desc3: DXGI_ADAPTER_DESC3 = core::mem::zeroed();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    hr = dxgi_adapter_get_desc(adapter, core::ptr::addr_of_mut!(desc3));
    if hr >= 0 {
        memcpy(
            desc as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(desc3) as *const core::ffi::c_void,
            core::mem::size_of::<DXGI_ADAPTER_DESC1>() as usize,
        );
    }

    return hr;
}
unsafe extern "system" fn dxgi_adapter_GetDesc2(iface: *mut IWineDXGIAdapter, desc: *mut DXGI_ADAPTER_DESC2) -> HRESULT {
    let mut adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut desc3: DXGI_ADAPTER_DESC3 = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    hr = dxgi_adapter_get_desc(adapter, core::ptr::addr_of_mut!(desc3));
    if hr >= 0 {
        memcpy(
            desc as *mut core::ffi::c_void,
            core::ptr::addr_of!(desc3) as *const core::ffi::c_void,
            core::mem::size_of::<DXGI_ADAPTER_DESC2>() as size_t,
        );
    }

    return hr;
}
unsafe extern "system" fn dxgi_adapter_RegisterHardwareContentProtectionTeardownStatusEvent(
    iface: *mut IWineDXGIAdapter,
    event: HANDLE,
    cookie: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, event %p, cookie %p stub!\n", iface, event, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_adapter_UnregisterHardwareContentProtectionTeardownStatus(
    iface: *mut IWineDXGIAdapter,
    cookie: DWORD,
) {
    // FIXME("iface %p, cookie %#lx stub!\n", iface, cookie);
}

unsafe extern "system" fn dxgi_adapter_QueryVideoMemoryInfo(
    iface: *mut IWineDXGIAdapter,
    node_index: UINT,
    segment_group: DXGI_MEMORY_SEGMENT_GROUP,
    info: *mut DXGI_QUERY_VIDEO_MEMORY_INFO,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut wined3d_info: wined3d_video_memory_info = core::mem::zeroed();
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, node_index %u, segment_group %#x, info %p.\n",
        iface,
        node_index,
        segment_group as u32,
        info
    );

    hr = wined3d_adapter_get_video_memory_info(
        (*adapter).wined3d_adapter,
        node_index,
        segment_group as wined3d_memory_segment_group,
        &mut wined3d_info,
    );
    if hr >= 0 {
        dxgi_video_memory_info_from_wined3d(info, &mut wined3d_info);

        TRACE!(
            "Budget 0x%s, usage 0x%s, available for reservation 0x%s, reservation 0x%s.\n",
            wine_dbgstr_longlong((*info).Budget as ULONGLONG),
            wine_dbgstr_longlong((*info).CurrentUsage as ULONGLONG),
            wine_dbgstr_longlong((*info).AvailableForReservation as ULONGLONG),
            wine_dbgstr_longlong((*info).CurrentReservation as ULONGLONG)
        );
    }

    return hr;
}
unsafe extern "system" fn dxgi_adapter_SetVideoMemoryReservation(
    iface: *mut IWineDXGIAdapter,
    node_index: UINT,
    segment_group: DXGI_MEMORY_SEGMENT_GROUP,
    reservation: UINT64,
) -> HRESULT {
    // FIXME("iface %p, node_index %u, segment_group %#x, reservation 0x%s stub!\n", iface, node_index, segment_group, wine_dbgstr_longlong(reservation));
    S_OK
}

unsafe extern "system" fn dxgi_adapter_RegisterVideoMemoryBudgetChangeNotificationEvent(
    iface: *mut IWineDXGIAdapter,
    event: HANDLE,
    cookie: *mut DWORD,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    TRACE!("iface %p, event %p, cookie %p.\n", iface, event, cookie);
    if event.is_null() || cookie.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }
    return wined3d_adapter_register_budget_change_notification((*adapter).wined3d_adapter, event, cookie);
}

unsafe extern "system" fn dxgi_adapter_UnregisterVideoMemoryBudgetChangeNotification(
    mut iface: *mut IWineDXGIAdapter,
    mut cookie: DWORD,
) {
    wined3d_adapter_unregister_budget_change_notification(cookie);
}

unsafe extern "system" fn dxgi_adapter_GetDesc3(iface: *mut IWineDXGIAdapter, desc: *mut DXGI_ADAPTER_DESC3) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);

    if desc.is_null() {
        return E_INVALIDARG;
    }

    return dxgi_adapter_get_desc(adapter, desc);
}

unsafe extern "system" fn dxgi_adapter_get_adapter_info(
    iface: *mut IWineDXGIAdapter,
    info: *mut wine_dxgi_adapter_info,
) -> HRESULT {
    let adapter: *mut dxgi_adapter = impl_from_IWineDXGIAdapter(iface);
    let mut adapter_id: wined3d_adapter_identifier = core::mem::zeroed();
    let mut hr: HRESULT;

    memset(
        core::ptr::addr_of_mut!(adapter_id) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<wined3d_adapter_identifier>(),
    );
    hr = wined3d_adapter_get_identifier(
        (*adapter).wined3d_adapter,
        0,
        core::ptr::addr_of_mut!(adapter_id),
    );
    if hr >= 0 {
        (*info).driver_uuid = adapter_id.driver_uuid;
        (*info).device_uuid = adapter_id.device_uuid;
        (*info).vendor_id = adapter_id.vendor_id;
        (*info).device_id = adapter_id.device_id;
        (*info).luid = adapter_id.adapter_luid;
    }

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDXGIAdapter(iface: *mut IDXGIAdapter) -> *mut dxgi_adapter {
    let mut wine_adapter: *mut IWineDXGIAdapter = core::ptr::null_mut();
    let mut adapter: *mut dxgi_adapter = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    if iface.is_null() {
        return core::ptr::null_mut();
    }
    hr = IDXGIAdapter_QueryInterface(
        iface,
        core::ptr::addr_of!(IID_IWineDXGIAdapter),
        core::ptr::addr_of_mut!(wine_adapter) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        ERR!("Failed to get IWineDXGIAdapter interface, hr %#lx.\n", hr);
        return core::ptr::null_mut();
    }
    assert!((*wine_adapter).lpVtbl == core::ptr::addr_of!(dxgi_adapter_vtbl));
    adapter = (wine_adapter as ULONG_PTR)
        .wrapping_sub(core::mem::offset_of!(dxgi_adapter, IWineDXGIAdapter_iface) as ULONG_PTR)
        as *mut dxgi_adapter;
    IWineDXGIAdapter_Release(wine_adapter);
    return adapter;
}

unsafe extern "C" fn dxgi_adapter_init(adapter: *mut dxgi_adapter, factory: *mut dxgi_factory, ordinal: UINT) {
    (*adapter).IWineDXGIAdapter_iface.lpVtbl =
        core::ptr::addr_of!(dxgi_adapter_vtbl) as *const IWineDXGIAdapterVtbl;
    (*adapter).refcount = 1;
    (*adapter).wined3d_adapter = wined3d_get_adapter((*factory).wined3d, ordinal);
    wined3d_private_store_init(core::ptr::addr_of_mut!((*adapter).private_store));
    (*adapter).ordinal = ordinal;
    (*adapter).factory = factory;
    IWineDXGIFactory_AddRef(core::ptr::addr_of_mut!((*(*adapter).factory).IWineDXGIFactory_iface));
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_adapter_create(factory: *mut dxgi_factory, ordinal: UINT, adapter: *mut *mut dxgi_adapter) -> HRESULT {
    *adapter = malloc(core::mem::size_of::<dxgi_adapter>()) as *mut dxgi_adapter;
    if (*adapter).is_null() {
        return E_OUTOFMEMORY;
    }
    dxgi_adapter_init(*adapter, factory, ordinal);
    return S_OK;
}

// COM vtable tables — generated from adapter.c by vtbl_gen.py
/// adapter.c:388 `static const IWineDXGIAdapterVtbl dxgi_adapter_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_adapter_vtbl: IWineDXGIAdapterVtbl = IWineDXGIAdapterVtbl {
    QueryInterface: Some(dxgi_adapter_QueryInterface),
    AddRef: Some(dxgi_adapter_AddRef),
    Release: Some(dxgi_adapter_Release),
    SetPrivateData: Some(dxgi_adapter_SetPrivateData),
    SetPrivateDataInterface: Some(dxgi_adapter_SetPrivateDataInterface),
    GetPrivateData: Some(dxgi_adapter_GetPrivateData),
    GetParent: Some(dxgi_adapter_GetParent),
    EnumOutputs: Some(dxgi_adapter_EnumOutputs),
    GetDesc: Some(dxgi_adapter_GetDesc),
    CheckInterfaceSupport: Some(dxgi_adapter_CheckInterfaceSupport),
    GetDesc1: Some(dxgi_adapter_GetDesc1),
    GetDesc2: Some(dxgi_adapter_GetDesc2),
    RegisterHardwareContentProtectionTeardownStatusEvent: Some(dxgi_adapter_RegisterHardwareContentProtectionTeardownStatusEvent),
    UnregisterHardwareContentProtectionTeardownStatus: Some(dxgi_adapter_UnregisterHardwareContentProtectionTeardownStatus),
    QueryVideoMemoryInfo: Some(dxgi_adapter_QueryVideoMemoryInfo),
    SetVideoMemoryReservation: Some(dxgi_adapter_SetVideoMemoryReservation),
    RegisterVideoMemoryBudgetChangeNotificationEvent: Some(dxgi_adapter_RegisterVideoMemoryBudgetChangeNotificationEvent),
    UnregisterVideoMemoryBudgetChangeNotification: Some(dxgi_adapter_UnregisterVideoMemoryBudgetChangeNotification),
    GetDesc3: Some(dxgi_adapter_GetDesc3),
    get_adapter_info: Some(dxgi_adapter_get_adapter_info),
};
