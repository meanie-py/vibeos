use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(dxgi)

#[allow(non_camel_case_types)]
pub type dxgi_mode_struct_version = i32;
pub const DXGI_MODE_STRUCT_VERSION_0: dxgi_mode_struct_version = 0;
pub const DXGI_MODE_STRUCT_VERSION_1: dxgi_mode_struct_version = 1;

unsafe extern "C" fn dxgi_mode_scanline_order_from_wined3d(ordering: wined3d_scanline_ordering) -> DXGI_MODE_SCANLINE_ORDER {
    return ordering as DXGI_MODE_SCANLINE_ORDER;
}

unsafe extern "C" fn dxgi_mode_rotation_from_wined3d(rotation: wined3d_display_rotation) -> DXGI_MODE_ROTATION {
    return rotation as DXGI_MODE_ROTATION;
}

unsafe extern "C" fn dxgi_mode_from_wined3d(
    mut mode: *mut DXGI_MODE_DESC,
    mut wined3d_mode: *const wined3d_display_mode,
) {
    (*mode).Width = (*wined3d_mode).width;
    (*mode).Height = (*wined3d_mode).height;
    (*mode).RefreshRate.Numerator = (*wined3d_mode).refresh_rate;
    (*mode).RefreshRate.Denominator = 1;
    (*mode).Format = dxgi_format_from_wined3dformat((*wined3d_mode).format_id);
    (*mode).ScanlineOrdering = dxgi_mode_scanline_order_from_wined3d((*wined3d_mode).scanline_ordering);
    (*mode).Scaling = DXGI_MODE_SCALING_UNSPECIFIED; /* FIXME */
}

unsafe extern "C" fn dxgi_mode1_from_wined3d(
    mode: *mut DXGI_MODE_DESC1,
    wined3d_mode: *const wined3d_display_mode,
) {
    (*mode).Width = (*wined3d_mode).width;
    (*mode).Height = (*wined3d_mode).height;
    (*mode).RefreshRate.Numerator = (*wined3d_mode).refresh_rate;
    (*mode).RefreshRate.Denominator = 1;
    (*mode).Format = dxgi_format_from_wined3dformat((*wined3d_mode).format_id);
    (*mode).ScanlineOrdering = dxgi_mode_scanline_order_from_wined3d((*wined3d_mode).scanline_ordering);
    (*mode).Scaling = DXGI_MODE_SCALING_UNSPECIFIED; /* FIXME */
    (*mode).Stereo = (FALSE as i32); /* FIXME */
}

unsafe extern "C" fn dxgi_output_find_closest_matching_mode(
    mut output: *mut dxgi_output,
    mut mode: *mut wined3d_display_mode,
    mut device: *mut IUnknown,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    if ((*mode).width == 0) as i32 != ((*mode).height == 0) as i32 {
        return DXGI_ERROR_INVALID_CALL;
    }
    if (*mode).format_id as u32 == WINED3DFMT_UNKNOWN as u32 && device.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }
    if (*mode).format_id as u32 == WINED3DFMT_UNKNOWN as u32 {
        FIXME!("Matching formats to device not implemented.\n");
        return E_NOTIMPL;
    }
    wined3d_mutex_lock();
    hr = wined3d_output_find_closest_matching_mode((*output).wined3d_output, mode);
    wined3d_mutex_unlock();
    return hr;
}

unsafe extern "C" fn dxgi_mode_desc_compare(l: *const ::core::ffi::c_void, r: *const ::core::ffi::c_void) -> ::core::ffi::c_int {
    let left: *const DXGI_MODE_DESC = l as *const DXGI_MODE_DESC;
    let right: *const DXGI_MODE_DESC = r as *const DXGI_MODE_DESC;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;

    if (*left).Width != (*right).Width {
        return (*left).Width.wrapping_sub((*right).Width) as ::core::ffi::c_int;
    }

    if (*left).Height != (*right).Height {
        return (*left).Height.wrapping_sub((*right).Height) as ::core::ffi::c_int;
    }

    a = (*left)
        .RefreshRate
        .Numerator
        .wrapping_mul((*right).RefreshRate.Denominator) as ::core::ffi::c_int;
    b = (*right)
        .RefreshRate
        .Numerator
        .wrapping_mul((*left).RefreshRate.Denominator) as ::core::ffi::c_int;
    if a != b {
        return a - b;
    }

    return 0;
}

unsafe extern "C" fn dxgi_output_get_display_mode_list(
    output: *mut dxgi_output,
    format: DXGI_FORMAT,
    mode_count: *mut ::core::ffi::c_uint,
    modes: *mut ::core::ffi::c_void,
    struct_version: dxgi_mode_struct_version,
) -> HRESULT {
    let mut wined3d_format: wined3d_format_id = core::mem::zeroed();
    let mut mode: wined3d_display_mode = core::mem::zeroed();
    let mut i: ::core::ffi::c_uint = 0;
    let mut max_count: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    if mode_count.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    if format as ::core::ffi::c_uint == DXGI_FORMAT_UNKNOWN as ::core::ffi::c_uint {
        *mode_count = 0;
        return S_OK;
    }

    wined3d_format = wined3dformat_from_dxgi_format(format);

    wined3d_mutex_lock();
    max_count = wined3d_output_get_mode_count(
        (*output).wined3d_output,
        wined3d_format,
        WINED3D_SCANLINE_ORDERING_UNKNOWN,
        false,
    );

    if modes.is_null() {
        wined3d_mutex_unlock();
        *mode_count = max_count;
        return S_OK;
    }

    if max_count > *mode_count {
        wined3d_mutex_unlock();
        return DXGI_ERROR_MORE_DATA;
    }

    *mode_count = max_count;

    i = 0;
    while i < *mode_count {
        hr = wined3d_output_get_mode(
            (*output).wined3d_output,
            wined3d_format,
            WINED3D_SCANLINE_ORDERING_UNKNOWN,
            i,
            &raw mut mode,
            true,
        );
        if hr < 0 {
            WARN!("Failed to get output mode %u, hr %#lx.\n", i, hr);
            wined3d_mutex_unlock();
            return hr;
        }

        match (struct_version as ::core::ffi::c_uint) as i32 {
            DXGI_MODE_STRUCT_VERSION_0 => {
                let desc: *mut DXGI_MODE_DESC = modes as *mut DXGI_MODE_DESC;
                dxgi_mode_from_wined3d(desc.add(i as usize), &raw mut mode);
            }
            DXGI_MODE_STRUCT_VERSION_1 => {
                let desc: *mut DXGI_MODE_DESC1 = modes as *mut DXGI_MODE_DESC1;
                dxgi_mode1_from_wined3d(desc.add(i as usize), &raw mut mode);
            }
            _ => {}
        }
        i = i.wrapping_add(1);
    }
    wined3d_mutex_unlock();

    match (struct_version as ::core::ffi::c_uint) as i32 {
        DXGI_MODE_STRUCT_VERSION_0 => {
            qsort(
                modes,
                *mode_count as size_t,
                core::mem::size_of::<DXGI_MODE_DESC>() as size_t,
                Some(dxgi_mode_desc_compare),
            );
        }
        DXGI_MODE_STRUCT_VERSION_1 => {
            qsort(
                modes,
                *mode_count as size_t,
                core::mem::size_of::<DXGI_MODE_DESC1>() as size_t,
                Some(dxgi_mode_desc_compare),
            );
        }
        _ => {}
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IDXGIOutput6(iface: *mut IDXGIOutput6) -> *mut dxgi_output {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(dxgi_output, IDXGIOutput6_iface))) as *mut dxgi_output;
}

unsafe extern "system" fn dxgi_output_QueryInterface(iface: *mut IDXGIOutput6, iid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput6)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput5)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput4)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput3)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput2)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput1)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIOutput)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGIObject)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false
    {
        IUnknown_AddRef((iface).cast());
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn dxgi_output_AddRef(iface: *mut IDXGIOutput6) -> ULONG {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let refcount: ULONG = InterlockedIncrement(
        &raw mut (*output).refcount as *mut ::core::ffi::c_long as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p increasing refcount to %lu.\n", output, refcount);

    return refcount;
}

unsafe extern "system" fn dxgi_output_Release(iface: *mut IDXGIOutput6) -> ULONG {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*output).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*output).private_store));
        IWineDXGIAdapter_Release(core::ptr::addr_of_mut!((*(*output).adapter).IWineDXGIAdapter_iface));
        free(output as *mut core::ffi::c_void);
    }

    return refcount;
}
unsafe extern "system" fn dxgi_output_SetPrivateData(iface: *mut IDXGIOutput6, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);

    return dxgi_set_private_data(core::ptr::addr_of_mut!((*output).private_store), guid, data_size, data);
}

unsafe extern "system" fn dxgi_output_SetPrivateDataInterface(iface: *mut IDXGIOutput6, guid: REFGUID, object: *const IUnknown) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);

    return dxgi_set_private_data_interface(core::ptr::addr_of_mut!((*output).private_store), guid, object);
}

unsafe extern "system" fn dxgi_output_GetPrivateData(
    iface: *mut IDXGIOutput6,
    guid: *const GUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);

    return dxgi_get_private_data(core::ptr::addr_of_mut!((*output).private_store), guid, data_size, data);
}
unsafe extern "system" fn dxgi_output_GetParent(
    iface: *mut IDXGIOutput6,
    riid: *const IID,
    parent: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    WINE_TRACE!("iface %p, riid %s, parent %p.\n", iface, debugstr_guid(riid as *const _GUID), parent);
    return IWineDXGIAdapter_QueryInterface(
        &raw mut (*(*output).adapter).IWineDXGIAdapter_iface,
        riid,
        parent,
    );
}
unsafe extern "system" fn dxgi_output_GetDesc(
    iface: *mut IDXGIOutput6,
    desc: *mut DXGI_OUTPUT_DESC,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut wined3d_desc: wined3d_output_desc = core::mem::zeroed();
    let mut rotation: wined3d_display_rotation = core::mem::zeroed();
    let mut mode: wined3d_display_mode = core::mem::zeroed();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    hr = wined3d_output_get_desc((*output).wined3d_output, &raw mut wined3d_desc);
    if hr < 0 {
        WARN!("Failed to get output desc, hr %#lx.\n", hr);
        wined3d_mutex_unlock();
        return hr;
    }

    hr = wined3d_output_get_display_mode((*output).wined3d_output, &raw mut mode, &raw mut rotation);
    if hr < 0 {
        WARN!("Failed to get output display mode, hr %#lx.\n", hr);
        wined3d_mutex_unlock();
        return hr;
    }
    wined3d_mutex_unlock();

    memcpy(
        &raw mut (*desc).DeviceName as *mut WCHAR as *mut core::ffi::c_void,
        &raw mut wined3d_desc.device_name as *mut WCHAR as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 32]>() as size_t,
    );
    (*desc).DesktopCoordinates = wined3d_desc.desktop_rect;
    (*desc).AttachedToDesktop = wined3d_desc.attached_to_desktop;
    (*desc).Rotation = dxgi_mode_rotation_from_wined3d(rotation);
    (*desc).Monitor = wined3d_desc.monitor;

    return S_OK;
}

unsafe extern "system" fn dxgi_output_GetDisplayModeList(
    iface: *mut IDXGIOutput6,
    format: DXGI_FORMAT,
    flags: UINT,
    mode_count: *mut UINT,
    modes: *mut DXGI_MODE_DESC,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    WINE_FIXME!("iface %p, format %s, flags %#x, mode_count %p, modes %p partial stub!\n", iface, debug_dxgi_format(format), flags, mode_count, modes);
    return dxgi_output_get_display_mode_list(
        output,
        format,
        mode_count as *mut ::core::ffi::c_uint,
        modes as *mut ::core::ffi::c_void,
        DXGI_MODE_STRUCT_VERSION_0,
    );
}

unsafe extern "system" fn dxgi_output_FindClosestMatchingMode(
    iface: *mut IDXGIOutput6,
    mode: *const DXGI_MODE_DESC,
    closest_match: *mut DXGI_MODE_DESC,
    device: *mut IUnknown,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut wined3d_mode: wined3d_display_mode = core::mem::zeroed();
    let mut hr: HRESULT;

    WINE_TRACE!("iface %p, mode %p, closest_match %p, device %p.\n", iface, mode, closest_match, device);
    WINE_TRACE!("Mode: %s.\n", debug_dxgi_mode(mode));
    wined3d_display_mode_from_dxgi(&raw mut wined3d_mode, mode);
    hr = dxgi_output_find_closest_matching_mode(output, &raw mut wined3d_mode, device);
    if hr >= 0 {
        dxgi_mode_from_wined3d(closest_match, &raw mut wined3d_mode);
        WINE_TRACE!("Returning %s.\n", debug_dxgi_mode(closest_match));
    }

    return hr;
}
unsafe extern "system" fn dxgi_output_WaitForVBlank(iface: *mut IDXGIOutput6) -> HRESULT {
    #[allow(non_upper_case_globals)]
    static mut once: BOOL = (FALSE as i32);

    let fresh = once;
    once = once + 1;
    if fresh == 0 {
        FIXME!("iface %p stub!\n", iface);
    } else {
        TRACE!("iface %p stub!\n", iface);
    }

    return E_NOTIMPL;
}

unsafe extern "system" fn dxgi_output_TakeOwnership(iface: *mut IDXGIOutput6, device: *mut IUnknown, exclusive: BOOL) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut hr: HRESULT;

    TRACE!("iface %p, device %p, exclusive %d.\n", iface, device, exclusive);

    if device.is_null() {
        return DXGI_ERROR_INVALID_CALL;
    }

    wined3d_mutex_lock();
    hr = wined3d_output_take_ownership((*output).wined3d_output, exclusive);
    wined3d_mutex_unlock();

    return hr;
}
unsafe extern "system" fn dxgi_output_ReleaseOwnership(iface: *mut IDXGIOutput6) {
    let mut output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    WINE_TRACE!("iface %p.\n", iface);
    wined3d_mutex_lock();
    wined3d_output_release_ownership((*output).wined3d_output);
    wined3d_mutex_unlock();
}

unsafe extern "system" fn dxgi_output_GetGammaControlCapabilities(
    iface: *mut IDXGIOutput6,
    gamma_caps: *mut DXGI_GAMMA_CONTROL_CAPABILITIES,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint = 0;

    if gamma_caps.is_null() {
        return E_INVALIDARG;
    }

    (*gamma_caps).ScaleAndOffsetSupported = FALSE as BOOL;
    (*gamma_caps).MaxConvertedValue = 1.0f32;
    (*gamma_caps).MinConvertedValue = 0.0f32;
    (*gamma_caps).NumGammaControlPoints = 256 as UINT;

    i = 0 as ::core::ffi::c_uint;
    while i < (*gamma_caps).NumGammaControlPoints {
        (*gamma_caps).ControlPointPositions[i as usize] = i as ::core::ffi::c_float / 255.0f32;
        i = i.wrapping_add(1);
    }

    return S_OK;
}

unsafe extern "C" fn uint16_from_float(mut f: f32) -> WORD {
    f *= 65535.0f32;
    if f < 0.0f32 {
        f = 0.0f32;
    } else if f > 65535.0f32 {
        f = 65535.0f32;
    }
    return (f + 0.5f32) as WORD;
}

unsafe extern "system" fn dxgi_output_SetGammaControl(
    mut iface: *mut IDXGIOutput6,
    mut gamma_control: *const DXGI_GAMMA_CONTROL,
) -> HRESULT {
    let mut output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut ramp: wined3d_gamma_ramp = wined3d_gamma_ramp {
        red: [0; 256],
        green: [0; 256],
        blue: [0; 256],
    };
    let mut p: *const DXGI_RGB = ::core::ptr::null::<DXGI_RGB>();
    let mut i: ::core::ffi::c_uint = 0;
    WINE_TRACE!("iface %p, gamma_control %p.\n", iface, gamma_control);
    if (*gamma_control).Scale.Red != 1.0f32
        || (*gamma_control).Scale.Green != 1.0f32
        || (*gamma_control).Scale.Blue != 1.0f32
    {
        WINE_FIXME!("Ignoring unhandled scale {%.8e, %.8e, %.8e}.\n", (*gamma_control).Scale.Red as ::core::ffi::c_double, (*gamma_control).Scale.Green as ::core::ffi::c_double, (*gamma_control).Scale.Blue as ::core::ffi::c_double);
    }
    if (*gamma_control).Offset.Red != 0.0f32
        || (*gamma_control).Offset.Green != 0.0f32
        || (*gamma_control).Offset.Blue != 0.0f32
    {
        WINE_FIXME!("Ignoring unhandled offset {%.8e, %.8e, %.8e}.\n", (*gamma_control).Offset.Red as ::core::ffi::c_double, (*gamma_control).Offset.Green as ::core::ffi::c_double, (*gamma_control).Offset.Blue as ::core::ffi::c_double);
    }
    i = 0;
    while i < 256 {
        p = (core::ptr::addr_of!((*gamma_control).GammaCurve) as *const DXGI_RGB)
            .offset(i as isize) as *const DXGI_RGB;
        ramp.red[i as usize] = uint16_from_float((*p).Red);
        ramp.green[i as usize] = uint16_from_float((*p).Green);
        ramp.blue[i as usize] = uint16_from_float((*p).Blue);
        i = i.wrapping_add(1);
    }

    wined3d_mutex_lock();
    wined3d_output_set_gamma_ramp((*output).wined3d_output, &raw mut ramp);
    wined3d_mutex_unlock();

    return S_OK;
}
unsafe extern "system" fn dxgi_output_GetGammaControl(
    iface: *mut IDXGIOutput6,
    gamma_control: *mut DXGI_GAMMA_CONTROL,
) -> HRESULT {
    // FIXME("iface %p, gamma_control %p stub!\n", iface, gamma_control);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_SetDisplaySurface(
    iface: *mut IDXGIOutput6,
    surface: *mut IDXGISurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_GetDisplaySurfaceData(
    iface: *mut IDXGIOutput6,
    surface: *mut IDXGISurface,
) -> HRESULT {
    // FIXME("iface %p, surface %p stub!\n", iface, surface);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_GetFrameStatistics(
    iface: *mut IDXGIOutput6,
    stats: *mut DXGI_FRAME_STATISTICS,
) -> HRESULT {
    // FIXME("iface %p, stats %p stub!\n", iface, stats);
    E_NOTIMPL
}

unsafe extern "system" fn dxgi_output_GetDisplayModeList1(
    iface: *mut IDXGIOutput6,
    format: DXGI_FORMAT,
    flags: UINT,
    mode_count: *mut UINT,
    modes: *mut DXGI_MODE_DESC1,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    WINE_FIXME!("iface %p, format %s, flags %#x, mode_count %p, modes %p partial stub!\n", iface, debug_dxgi_format(format), flags, mode_count, modes);
    return dxgi_output_get_display_mode_list(
        output,
        format,
        mode_count as *mut ::core::ffi::c_uint,
        modes as *mut ::core::ffi::c_void,
        DXGI_MODE_STRUCT_VERSION_1,
    );
}
unsafe extern "system" fn dxgi_output_FindClosestMatchingMode1(
    mut iface: *mut IDXGIOutput6,
    mut mode: *const DXGI_MODE_DESC1,
    mut closest_match: *mut DXGI_MODE_DESC1,
    mut device: *mut IUnknown,
) -> HRESULT {
    let mut output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut wined3d_mode: wined3d_display_mode = wined3d_display_mode {
        width: 0,
        height: 0,
        refresh_rate: 0,
        format_id: WINED3DFMT_UNKNOWN,
        scanline_ordering: WINED3D_SCANLINE_ORDERING_UNKNOWN,
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, mode %p, closest_match %p, device %p.\n", iface, mode, closest_match, device);
    WINE_TRACE!("Mode: %s.\n", debug_dxgi_mode1(mode));
    wined3d_display_mode_from_dxgi1(&raw mut wined3d_mode, mode);
    hr = dxgi_output_find_closest_matching_mode(output, &raw mut wined3d_mode, device);
    if hr >= 0 {
        dxgi_mode1_from_wined3d(closest_match, &raw mut wined3d_mode);
        WINE_TRACE!("Returning %s.\n", debug_dxgi_mode1(closest_match));
    }
    return hr;
}
unsafe extern "system" fn dxgi_output_GetDisplaySurfaceData1(
    iface: *mut IDXGIOutput6,
    resource: *mut IDXGIResource,
) -> HRESULT {
    // FIXME("iface %p, resource %p stub!\n", iface, resource);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_DuplicateOutput(
    iface: *mut IDXGIOutput6,
    device: *mut IUnknown,
    output_duplication: *mut *mut IDXGIOutputDuplication,
) -> HRESULT {
    // FIXME("iface %p, device %p, output_duplication %p stub!\n", iface, device, output_duplication);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_SupportsOverlays(iface: *mut IDXGIOutput6) -> BOOL {
    // FIXME("iface %p stub!\n", iface);
    (FALSE as i32)
}
unsafe extern "system" fn dxgi_output_CheckOverlaySupport(
    iface: *mut IDXGIOutput6,
    format: DXGI_FORMAT,
    device: *mut IUnknown,
    flags: *mut UINT,
) -> HRESULT {
    // FIXME("iface %p, format %#x, device %p, flags %p stub!\n", iface, format, device, flags);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_CheckOverlayColorSpaceSupport(
    iface: *mut IDXGIOutput6,
    format: DXGI_FORMAT,
    color_space: DXGI_COLOR_SPACE_TYPE,
    device: *mut IUnknown,
    flags: *mut UINT,
) -> HRESULT {
    // FIXME("iface %p, format %#x, color_space %#x, device %p, flags %p stub!\n", iface, format, color_space, device, flags);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_DuplicateOutput1(
    iface: *mut IDXGIOutput6,
    device: *mut IUnknown,
    flags: UINT,
    format_count: UINT,
    formats: *const DXGI_FORMAT,
    output_duplication: *mut *mut IDXGIOutputDuplication,
) -> HRESULT {
    // FIXME("iface %p, device %p, flags %#x, format_count %u, formats %p, output_duplication %p stub!\n", iface, device, flags, format_count, formats, output_duplication);
    E_NOTIMPL
}
unsafe extern "system" fn dxgi_output_GetDesc1(
    iface: *mut IDXGIOutput6,
    desc: *mut DXGI_OUTPUT_DESC1,
) -> HRESULT {
    let output: *mut dxgi_output = impl_from_IDXGIOutput6(iface);
    let mut wined3d_desc: wined3d_output_desc = core::mem::zeroed();
    let mut rotation: wined3d_display_rotation = core::mem::zeroed();
    let mut mode: wined3d_display_mode = core::mem::zeroed();
    let mut hr: HRESULT;

    if desc.is_null() {
        return E_INVALIDARG;
    }

    wined3d_mutex_lock();
    hr = wined3d_output_get_desc((*output).wined3d_output, core::ptr::addr_of_mut!(wined3d_desc));
    if hr < 0 {
        WARN!("Failed to get output desc, hr %#lx.\n", hr);
        wined3d_mutex_unlock();
        return hr;
    }

    hr = wined3d_output_get_display_mode(
        (*output).wined3d_output,
        core::ptr::addr_of_mut!(mode),
        core::ptr::addr_of_mut!(rotation),
    );
    if hr < 0 {
        WARN!("Failed to get output display mode, hr %#lx.\n", hr);
        wined3d_mutex_unlock();
        return hr;
    }
    wined3d_mutex_unlock();

    if hr < 0 {
        WARN!("Failed to get output desc, hr %#lx.\n", hr);
        return hr;
    }

    memcpy(
        core::ptr::addr_of_mut!((*desc).DeviceName) as *mut core::ffi::c_void,
        core::ptr::addr_of!(wined3d_desc.device_name) as *const core::ffi::c_void,
        core::mem::size_of::<[WCHAR; 32]>() as size_t,
    );
    (*desc).DesktopCoordinates = wined3d_desc.desktop_rect;
    (*desc).AttachedToDesktop = wined3d_desc.attached_to_desktop;
    (*desc).Rotation = dxgi_mode_rotation_from_wined3d(rotation);
    (*desc).Monitor = wined3d_desc.monitor;

    /* FIXME: fill this from monitor EDID */
    (*desc).BitsPerColor = 0;
    (*desc).ColorSpace = DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709;
    (*desc).RedPrimary[0] = 0.0f32 as FLOAT;
    (*desc).RedPrimary[1] = 0.0f32 as FLOAT;
    (*desc).GreenPrimary[0] = 0.0f32 as FLOAT;
    (*desc).GreenPrimary[1] = 0.0f32 as FLOAT;
    (*desc).BluePrimary[0] = 0.0f32 as FLOAT;
    (*desc).BluePrimary[1] = 0.0f32 as FLOAT;
    (*desc).WhitePoint[0] = 0.0f32 as FLOAT;
    (*desc).WhitePoint[1] = 0.0f32 as FLOAT;
    (*desc).MinLuminance = 0.0f32 as FLOAT;
    (*desc).MaxLuminance = 0.0f32 as FLOAT;
    (*desc).MaxFullFrameLuminance = 0.0f32 as FLOAT;

    return S_OK;
}
unsafe extern "system" fn dxgi_output_CheckHardwareCompositionSupport(
    iface: *mut IDXGIOutput6,
    flags: *mut UINT,
) -> HRESULT {
    // FIXME("iface %p, flags %p stub!\n", iface, flags);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDXGIOutput(iface: *mut IDXGIOutput) -> *mut dxgi_output {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(
        ((*iface).lpVtbl == core::ptr::addr_of!(dxgi_output_vtbl) as *mut IDXGIOutputVtbl)
            as core::ffi::c_int,
    );
    return (iface as usize).wrapping_sub(core::mem::offset_of!(dxgi_output, IDXGIOutput6_iface))
        as *mut dxgi_output;
}

unsafe extern "C" fn dxgi_output_init(
    output: *mut dxgi_output,
    output_idx: ::core::ffi::c_uint,
    adapter: *mut dxgi_adapter,
) {
    (*output).IDXGIOutput6_iface.lpVtbl = &raw const dxgi_output_vtbl as *const IDXGIOutput6Vtbl;
    (*output).refcount = 1 as LONG;
    (*output).wined3d_output = wined3d_adapter_get_output((*adapter).wined3d_adapter, output_idx);
    wined3d_private_store_init(&raw mut (*output).private_store);
    (*output).adapter = adapter;
    IWineDXGIAdapter_AddRef(&raw mut (*(*output).adapter).IWineDXGIAdapter_iface);
}
#[no_mangle]
pub unsafe extern "C" fn dxgi_output_create(
    adapter: *mut dxgi_adapter,
    output_idx: ::core::ffi::c_uint,
    output: *mut *mut dxgi_output,
) -> HRESULT {
    *output = calloc(
        1 as size_t,
        ::core::mem::size_of::<dxgi_output>() as size_t,
    ) as *mut dxgi_output;
    if (*output).is_null() {
        return E_OUTOFMEMORY;
    }
    dxgi_output_init(*output, output_idx, adapter);
    return S_OK;
}

// COM vtable tables — generated from output.c by vtbl_gen.py
/// output.c:665 `static const IDXGIOutput6Vtbl dxgi_output_vtbl`  (slot order: rust:types_amd64.rs)
pub static dxgi_output_vtbl: IDXGIOutput6Vtbl = IDXGIOutput6Vtbl {
    QueryInterface: Some(dxgi_output_QueryInterface),
    AddRef: Some(dxgi_output_AddRef),
    Release: Some(dxgi_output_Release),
    SetPrivateData: Some(dxgi_output_SetPrivateData),
    SetPrivateDataInterface: Some(dxgi_output_SetPrivateDataInterface),
    GetPrivateData: Some(dxgi_output_GetPrivateData),
    GetParent: Some(dxgi_output_GetParent),
    GetDesc: Some(dxgi_output_GetDesc),
    GetDisplayModeList: Some(dxgi_output_GetDisplayModeList),
    FindClosestMatchingMode: Some(dxgi_output_FindClosestMatchingMode),
    WaitForVBlank: Some(dxgi_output_WaitForVBlank),
    TakeOwnership: Some(dxgi_output_TakeOwnership),
    ReleaseOwnership: Some(dxgi_output_ReleaseOwnership),
    GetGammaControlCapabilities: Some(dxgi_output_GetGammaControlCapabilities),
    SetGammaControl: Some(dxgi_output_SetGammaControl),
    GetGammaControl: Some(dxgi_output_GetGammaControl),
    SetDisplaySurface: Some(dxgi_output_SetDisplaySurface),
    GetDisplaySurfaceData: Some(dxgi_output_GetDisplaySurfaceData),
    GetFrameStatistics: Some(dxgi_output_GetFrameStatistics),
    GetDisplayModeList1: Some(dxgi_output_GetDisplayModeList1),
    FindClosestMatchingMode1: Some(dxgi_output_FindClosestMatchingMode1),
    GetDisplaySurfaceData1: Some(dxgi_output_GetDisplaySurfaceData1),
    DuplicateOutput: Some(dxgi_output_DuplicateOutput),
    SupportsOverlays: Some(dxgi_output_SupportsOverlays),
    CheckOverlaySupport: Some(dxgi_output_CheckOverlaySupport),
    CheckOverlayColorSpaceSupport: Some(dxgi_output_CheckOverlayColorSpaceSupport),
    DuplicateOutput1: Some(dxgi_output_DuplicateOutput1),
    GetDesc1: Some(dxgi_output_GetDesc1),
    CheckHardwareCompositionSupport: Some(dxgi_output_CheckHardwareCompositionSupport),
};
