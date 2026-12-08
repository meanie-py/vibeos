// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d3d_vertex_shader_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_vertex_shader_wined3d_object_destroyed,
        ),
    }
};

static mut d3d11_hull_shader_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d11_hull_shader_wined3d_object_destroyed,
        ),
    }
};

static mut d3d11_domain_shader_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d11_domain_shader_wined3d_object_destroyed,
        ),
    }
};

static mut d3d_geometry_shader_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_geometry_shader_wined3d_object_destroyed,
        ),
    }
};

static mut d3d_pixel_shader_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_pixel_shader_wined3d_object_destroyed,
        ),
    }
};

static mut d3d11_compute_shader_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d11_compute_shader_wined3d_object_destroyed,
        ),
    }
};
unsafe extern "C" fn impl_from_ID3D11VertexShader(iface: *mut ID3D11VertexShader) -> *mut d3d_vertex_shader {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d_vertex_shader, ID3D11VertexShader_iface)) as *mut d3d_vertex_shader
}

unsafe extern "system" fn d3d11_vertex_shader_QueryInterface(iface: *mut ID3D11VertexShader, riid: *const IID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);

    if IsEqualGUID!(riid, &raw const IID_ID3D11VertexShader)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        ID3D11VertexShader_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_ID3D10VertexShader)
        || IsEqualGUID!(riid, &raw const IID_ID3D10DeviceChild)
    {
        IUnknown_AddRef((&raw mut (*shader).ID3D10VertexShader_iface).cast());
        *object = &raw mut (*shader).ID3D10VertexShader_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_vertex_shader_AddRef(iface: *mut ID3D11VertexShader) -> ULONG {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*shader).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*shader).device);
        wined3d_shader_incref((*shader).wined3d_shader);
    }

    refcount
}

unsafe extern "system" fn d3d11_vertex_shader_Release(iface: *mut ID3D11VertexShader) -> ULONG {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*shader).refcount)) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*shader).device;

        wined3d_shader_decref((*shader).wined3d_shader);
        ID3D11Device2_Release(device);
    }

    refcount
}

unsafe extern "system" fn d3d11_vertex_shader_GetDevice(iface: *mut ID3D11VertexShader, device: *mut *mut ID3D11Device) {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);

    *device = (*shader).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_vertex_shader_GetPrivateData(iface: *mut ID3D11VertexShader, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_vertex_shader_SetPrivateData(iface: *mut ID3D11VertexShader, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_vertex_shader_SetPrivateDataInterface(iface: *mut ID3D11VertexShader, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D11VertexShader(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "C" fn impl_from_ID3D10VertexShader(iface: *mut ID3D10VertexShader) -> *mut d3d_vertex_shader {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3d_vertex_shader, ID3D10VertexShader_iface)
            as usize,
    ) as *mut d3d_vertex_shader
}

unsafe extern "system" fn d3d10_vertex_shader_QueryInterface(iface: *mut ID3D10VertexShader, riid: *const IID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);
    return d3d11_vertex_shader_QueryInterface(core::ptr::addr_of_mut!((*shader).ID3D11VertexShader_iface), riid, object);
}

unsafe extern "system" fn d3d10_vertex_shader_AddRef(iface: *mut ID3D10VertexShader) -> ULONG {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);

    return d3d11_vertex_shader_AddRef(core::ptr::addr_of_mut!((*shader).ID3D11VertexShader_iface));
}

unsafe extern "system" fn d3d10_vertex_shader_Release(iface: *mut ID3D10VertexShader) -> ULONG {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);

    return d3d11_vertex_shader_Release(core::ptr::addr_of_mut!((*shader).ID3D11VertexShader_iface));
}

unsafe extern "system" fn d3d10_vertex_shader_GetDevice(iface: *mut ID3D10VertexShader, device: *mut *mut ID3D10Device) {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);
    ID3D11Device2_QueryInterface((*shader).device, &raw const IID_ID3D10Device, device as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_vertex_shader_GetPrivateData(iface: *mut ID3D10VertexShader, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}
unsafe extern "system" fn d3d10_vertex_shader_SetPrivateData(iface: *mut ID3D10VertexShader, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);

    d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data)
}

unsafe extern "system" fn d3d10_vertex_shader_SetPrivateDataInterface(iface: *mut ID3D10VertexShader, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d_vertex_shader = impl_from_ID3D10VertexShader(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "system" fn d3d_vertex_shader_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let shader: *mut d3d_vertex_shader = parent as *mut d3d_vertex_shader;

    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
    free(parent);
}
unsafe extern "C" fn d3d_vertex_shader_init(
    shader: *mut d3d_vertex_shader,
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
) -> HRESULT {
    let mut desc: wined3d_shader_desc = wined3d_shader_desc {
        byte_code: core::ptr::null::<DWORD>(),
        byte_code_size: 0,
    };
    let mut hr: HRESULT;

    (*shader).ID3D11VertexShader_iface.lpVtbl =
        &raw const d3d11_vertex_shader_vtbl as *const ID3D11VertexShaderVtbl;
    (*shader).ID3D10VertexShader_iface.lpVtbl =
        &raw const d3d10_vertex_shader_vtbl as *const ID3D10VertexShaderVtbl;
    (*shader).refcount = 1 as LONG;
    wined3d_mutex_lock();
    wined3d_private_store_init(&raw mut (*shader).private_store);

    desc.byte_code = byte_code as *const DWORD;
    desc.byte_code_size = byte_code_length as size_t;
    hr = wined3d_shader_create_vs(
        (*device).wined3d_device,
        &raw mut desc,
        shader as *mut core::ffi::c_void,
        &raw const d3d_vertex_shader_wined3d_parent_ops,
        &raw mut (*shader).wined3d_shader,
    );
    if hr < 0 {
        WARN!("Failed to create wined3d vertex shader, hr %#lx.\n", hr);
        wined3d_private_store_cleanup(&raw mut (*shader).private_store);
        wined3d_mutex_unlock();
        return E_INVALIDARG;
    }
    wined3d_mutex_unlock();

    (*shader).device = &raw mut (*device).ID3D11Device2_iface;
    ID3D11Device2_AddRef((*shader).device);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_vertex_shader_create(
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    shader: *mut *mut d3d_vertex_shader,
) -> HRESULT {
    let mut object: *mut d3d_vertex_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d_vertex_shader>() as SIZE_T) as u32) as *mut d3d_vertex_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_vertex_shader_init(object, device, byte_code, byte_code_length);
    if hr < 0 {
        WARN!(b"Failed to initialise vertex shader, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *shader = object;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11VertexShader(iface: *mut ID3D11VertexShader) -> *mut d3d_vertex_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_vertex_shader_vtbl);

    return impl_from_ID3D11VertexShader(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10VertexShader(iface: *mut ID3D10VertexShader) -> *mut d3d_vertex_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl as *const _ == &raw const d3d10_vertex_shader_vtbl as *const _);

    return impl_from_ID3D10VertexShader(iface);
}
unsafe extern "C" fn impl_from_ID3D11HullShader(iface: *mut ID3D11HullShader) -> *mut d3d11_hull_shader {
    CONTAINING_RECORD!(iface, d3d11_hull_shader, ID3D11HullShader_iface)
}

unsafe extern "system" fn d3d11_hull_shader_QueryInterface(iface: *mut ID3D11HullShader, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3D11HullShader) != false
        || IsEqualGUID!(riid, &IID_ID3D11DeviceChild) != false
        || IsEqualGUID!(riid, &IID_IUnknown) != false
    {
        ID3D11HullShader_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_hull_shader_AddRef(iface: *mut ID3D11HullShader) -> ULONG {
    let shader: *mut d3d11_hull_shader = impl_from_ID3D11HullShader(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*shader).refcount) as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*shader).device);
        wined3d_shader_incref((*shader).wined3d_shader);
    }

    refcount
}

unsafe extern "system" fn d3d11_hull_shader_Release(iface: *mut ID3D11HullShader) -> ULONG {
    let shader: *mut d3d11_hull_shader = impl_from_ID3D11HullShader(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*shader).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*shader).device;
        wined3d_shader_decref((*shader).wined3d_shader);
        ID3D11Device2_Release(device);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_hull_shader_GetDevice(iface: *mut ID3D11HullShader, device: *mut *mut ID3D11Device) {
    let shader: *mut d3d11_hull_shader = impl_from_ID3D11HullShader(iface);
    *device = (*shader).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_hull_shader_GetPrivateData(iface: *mut ID3D11HullShader, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d11_hull_shader = impl_from_ID3D11HullShader(iface);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_hull_shader_SetPrivateData(iface: *mut ID3D11HullShader, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d11_hull_shader = impl_from_ID3D11HullShader(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_hull_shader_SetPrivateDataInterface(
    iface: *mut ID3D11HullShader,
    guid: *const GUID,
    data: *const IUnknown,
) -> HRESULT {
    let shader: *mut d3d11_hull_shader = impl_from_ID3D11HullShader(iface);
    WINE_TRACE!("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data);
    return d3d_set_private_data_interface(&raw mut (*shader).private_store, guid, data);
}
unsafe extern "system" fn d3d11_hull_shader_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let shader: *mut d3d11_hull_shader = parent as *mut d3d11_hull_shader;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
    free(parent);
}
unsafe extern "C" fn d3d11_hull_shader_init(
    shader: *mut d3d11_hull_shader,
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
) -> HRESULT {
    let mut desc: wined3d_shader_desc = core::mem::zeroed();
    let mut hr: HRESULT;

    (*shader).ID3D11HullShader_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_hull_shader_vtbl) as *const ID3D11HullShaderVtbl;
    (*shader).refcount = 1;
    wined3d_mutex_lock();
    wined3d_private_store_init(core::ptr::addr_of_mut!((*shader).private_store));

    desc.byte_code = byte_code as *const DWORD;
    desc.byte_code_size = byte_code_length as size_t;
    hr = wined3d_shader_create_hs(
        (*device).wined3d_device,
        core::ptr::addr_of_mut!(desc),
        shader as *mut core::ffi::c_void,
        core::ptr::addr_of!(d3d11_hull_shader_wined3d_parent_ops),
        core::ptr::addr_of_mut!((*shader).wined3d_shader),
    );
    if hr < 0 {
        WARN!("Failed to create wined3d hull shader, hr %#lx.\n", hr);
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
        wined3d_mutex_unlock();
        return E_INVALIDARG;
    }
    wined3d_mutex_unlock();

    (*shader).device = core::ptr::addr_of_mut!((*device).ID3D11Device2_iface);
    ID3D11Device2_AddRef((*shader).device);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d11_hull_shader_create(
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    shader: *mut *mut d3d11_hull_shader,
) -> HRESULT {
    let mut object: *mut d3d11_hull_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d11_hull_shader>() as SIZE_T) as u32) as *mut d3d11_hull_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d11_hull_shader_init(object, device, byte_code, byte_code_length);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *shader = object;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11HullShader(iface: *mut ID3D11HullShader) -> *mut d3d11_hull_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_hull_shader_vtbl);

    return impl_from_ID3D11HullShader(iface);
}
unsafe extern "C" fn impl_from_ID3D11DomainShader(iface: *mut ID3D11DomainShader) -> *mut d3d11_domain_shader {
    return (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(d3d11_domain_shader, ID3D11DomainShader_iface)
            as ULONG_PTR,
    ) as *mut d3d11_domain_shader;
}
unsafe extern "system" fn d3d11_domain_shader_QueryInterface(iface: *mut ID3D11DomainShader, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ID3D11DomainShader)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        ID3D11DomainShader_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_domain_shader_AddRef(iface: *mut ID3D11DomainShader) -> ULONG {
    let shader: *mut d3d11_domain_shader = impl_from_ID3D11DomainShader(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*shader).refcount) as *mut _) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*shader).device);
        wined3d_shader_incref((*shader).wined3d_shader);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_domain_shader_Release(iface: *mut ID3D11DomainShader) -> ULONG {
    let shader: *mut d3d11_domain_shader = impl_from_ID3D11DomainShader(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*shader).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*shader).device;
        wined3d_shader_decref((*shader).wined3d_shader);
        ID3D11Device2_Release(device);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_domain_shader_GetDevice(iface: *mut ID3D11DomainShader, device: *mut *mut ID3D11Device) {
    let shader: *mut d3d11_domain_shader = impl_from_ID3D11DomainShader(iface);
    *device = (*shader).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}
unsafe extern "system" fn d3d11_domain_shader_GetPrivateData(iface: *mut ID3D11DomainShader, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d11_domain_shader = impl_from_ID3D11DomainShader(iface);

    d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data)
}

unsafe extern "system" fn d3d11_domain_shader_SetPrivateData(iface: *mut ID3D11DomainShader, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d11_domain_shader = impl_from_ID3D11DomainShader(iface);
    return d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_domain_shader_SetPrivateDataInterface(iface: *mut ID3D11DomainShader, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d11_domain_shader = impl_from_ID3D11DomainShader(iface);
    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "system" fn d3d11_domain_shader_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let shader: *mut d3d11_domain_shader = parent as *mut d3d11_domain_shader;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
    free(parent);
}
unsafe extern "C" fn d3d11_domain_shader_init(
    shader: *mut d3d11_domain_shader,
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
) -> HRESULT {
    let mut desc: wined3d_shader_desc = wined3d_shader_desc {
        byte_code: core::ptr::null::<DWORD>(),
        byte_code_size: 0,
    };
    let mut hr: HRESULT;

    (*shader).ID3D11DomainShader_iface.lpVtbl =
        &d3d11_domain_shader_vtbl as *const _ as *const ID3D11DomainShaderVtbl;
    (*shader).refcount = 1 as LONG;
    wined3d_mutex_lock();
    wined3d_private_store_init(core::ptr::addr_of_mut!((*shader).private_store));

    desc.byte_code = byte_code as *const DWORD;
    desc.byte_code_size = byte_code_length as size_t;
    hr = wined3d_shader_create_ds(
        (*device).wined3d_device,
        &mut desc,
        shader as *mut core::ffi::c_void,
        core::ptr::addr_of!(d3d11_domain_shader_wined3d_parent_ops),
        core::ptr::addr_of_mut!((*shader).wined3d_shader),
    );
    if hr < 0 as HRESULT {
        WARN!(
            b"Failed to create wined3d domain shader, hr %#lx.\n\0".as_ptr() as PCHAR,
            hr,
        );
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
        wined3d_mutex_unlock();
        return E_INVALIDARG as HRESULT;
    }
    wined3d_mutex_unlock();

    (*shader).device = core::ptr::addr_of_mut!((*device).ID3D11Device2_iface);
    ID3D11Device2_AddRef((*shader).device);

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn d3d11_domain_shader_create(
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    shader: *mut *mut d3d11_domain_shader,
) -> HRESULT {
    let mut object: *mut d3d11_domain_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d11_domain_shader>() as SIZE_T) as u32) as *mut d3d11_domain_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d11_domain_shader_init(object, device, byte_code, byte_code_length);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *shader = object;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11DomainShader(iface: *mut ID3D11DomainShader) -> *mut d3d11_domain_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_domain_shader_vtbl);

    return impl_from_ID3D11DomainShader(iface);
}
unsafe extern "C" fn impl_from_ID3D11GeometryShader(iface: *mut ID3D11GeometryShader) -> *mut d3d_geometry_shader {
    (iface as *mut u8).sub(core::mem::offset_of!(d3d_geometry_shader, ID3D11GeometryShader_iface)) as *mut d3d_geometry_shader
}

unsafe extern "system" fn d3d11_geometry_shader_QueryInterface(iface: *mut ID3D11GeometryShader, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);
    if IsEqualGUID!(riid, &IID_ID3D11GeometryShader)
        || IsEqualGUID!(riid, &IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        ID3D11GeometryShader_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    if IsEqualGUID!(riid, &IID_ID3D10GeometryShader)
        || IsEqualGUID!(riid, &IID_ID3D10DeviceChild)
    {
        ID3D10GeometryShader_AddRef(core::ptr::addr_of_mut!((*shader).ID3D10GeometryShader_iface));
        *object = core::ptr::addr_of_mut!((*shader).ID3D10GeometryShader_iface) as *mut core::ffi::c_void;
        return S_OK;
    }
    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR,
        debugstr_guid(riid),
    );
    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_geometry_shader_AddRef(iface: *mut ID3D11GeometryShader) -> ULONG {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);
    let refcount: ULONG = InterlockedIncrement(
        core::ptr::addr_of_mut!((*shader).refcount) as *mut core::ffi::c_long,
    ) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*shader).device);
        wined3d_shader_incref((*shader).wined3d_shader);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_geometry_shader_Release(iface: *mut ID3D11GeometryShader) -> ULONG {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*shader).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*shader).device;
        wined3d_shader_decref((*shader).wined3d_shader);
        ID3D11Device2_Release(device);
    }

    refcount
}
unsafe extern "system" fn d3d11_geometry_shader_GetDevice(iface: *mut ID3D11GeometryShader, device: *mut *mut ID3D11Device) {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);
    *device = (*shader).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_geometry_shader_GetPrivateData(iface: *mut ID3D11GeometryShader, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_geometry_shader_SetPrivateData(iface: *mut ID3D11GeometryShader, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_geometry_shader_SetPrivateDataInterface(iface: *mut ID3D11GeometryShader, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D11GeometryShader(iface);

    return d3d_set_private_data_interface(&raw mut (*shader).private_store, guid, data);
}
unsafe extern "C" fn impl_from_ID3D10GeometryShader(iface: *mut ID3D10GeometryShader) -> *mut d3d_geometry_shader {
    (iface as *mut u8).sub(core::mem::offset_of!(d3d_geometry_shader, ID3D10GeometryShader_iface)) as *mut d3d_geometry_shader
}

unsafe extern "system" fn d3d10_geometry_shader_QueryInterface(iface: *mut ID3D10GeometryShader, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);

    return d3d11_geometry_shader_QueryInterface(core::ptr::addr_of_mut!((*shader).ID3D11GeometryShader_iface), riid, object);
}

unsafe extern "system" fn d3d10_geometry_shader_AddRef(iface: *mut ID3D10GeometryShader) -> ULONG {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);

    return d3d11_geometry_shader_AddRef(core::ptr::addr_of_mut!((*shader).ID3D11GeometryShader_iface));
}

unsafe extern "system" fn d3d10_geometry_shader_Release(iface: *mut ID3D10GeometryShader) -> ULONG {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);

    return d3d11_geometry_shader_Release(core::ptr::addr_of_mut!((*shader).ID3D11GeometryShader_iface));
}
unsafe extern "system" fn d3d10_geometry_shader_GetDevice(iface: *mut ID3D10GeometryShader, device: *mut *mut ID3D10Device) {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);

    ID3D11Device2_QueryInterface((*shader).device, &IID_ID3D10Device, device as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_geometry_shader_GetPrivateData(iface: *mut ID3D10GeometryShader, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_geometry_shader_SetPrivateData(
    iface: *mut ID3D10GeometryShader,
    guid: REFGUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return d3d_set_private_data(
        core::ptr::addr_of_mut!((*shader).private_store),
        guid,
        data_size,
        data,
    );
}

unsafe extern "system" fn d3d10_geometry_shader_SetPrivateDataInterface(iface: *mut ID3D10GeometryShader, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d_geometry_shader = impl_from_ID3D10GeometryShader(iface);
    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "system" fn d3d_geometry_shader_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let shader: *mut d3d_geometry_shader = parent as *mut d3d_geometry_shader;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
    free(parent);
}
unsafe extern "C" fn validate_stream_output_entries(
    entries: *const D3D11_SO_DECLARATION_ENTRY,
    entry_count: ::core::ffi::c_uint,
    buffer_strides: *const ::core::ffi::c_uint,
    buffer_stride_count: ::core::ffi::c_uint,
    feature_level: D3D_FEATURE_LEVEL,
) -> HRESULT {
    let mut i: ::core::ffi::c_uint;
    let mut j: ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < entry_count {
        let e: *const D3D11_SO_DECLARATION_ENTRY = entries.add(i as usize);
        if (*e).Stream >= D3D11_SO_STREAM_COUNT as UINT {
            WARN!(b"Invalid stream %u.\n\0".as_ptr() as PCHAR, (*e).Stream);
            return E_INVALIDARG;
        }
        if (*e).Stream != 0 && (feature_level as ::core::ffi::c_uint) < D3D_FEATURE_LEVEL_11_0 as ::core::ffi::c_uint {
            WARN!(
                b"Invalid stream %u for feature level %#x.\n\0".as_ptr() as PCHAR,
                (*e).Stream,
                feature_level as ::core::ffi::c_uint,
            );
            return E_INVALIDARG;
        }
        if (*e).Stream != 0 {
            return E_INVALIDARG;
        }
        if ((*e).OutputSlot) as u32 >= D3D11_SO_BUFFER_SLOT_COUNT as UINT {
            WARN!(b"Invalid output slot %u.\n\0".as_ptr() as PCHAR, (*e).OutputSlot as core::ffi::c_uint);
            return E_INVALIDARG;
        }
        if (*e).SemanticName.is_null() {
            if (*e).SemanticIndex != 0 {
                WARN!(
                    b"Invalid semantic idx %u for stream output gap.\n\0".as_ptr() as PCHAR,
                    (*e).SemanticIndex,
                );
                return E_INVALIDARG;
            }
            if (*e).StartComponent != 0 || (*e).ComponentCount == 0 {
                WARN!(
                    b"Invalid stream output gap %u-%u.\n\0".as_ptr() as PCHAR,
                    (*e).StartComponent as core::ffi::c_uint,
                    (*e).ComponentCount as core::ffi::c_uint,
                );
                return E_INVALIDARG;
            }
        } else if ((*e).StartComponent) as u32 > 3 as UINT
            || ((*e).ComponentCount) as u32 > 4 as UINT
            || (*e).ComponentCount == 0
            || ((*e).StartComponent + (*e).ComponentCount) as u32 > 4 as UINT
        {
            WARN!(
                b"Invalid component range %u-%u.\n\0".as_ptr() as PCHAR,
                (*e).StartComponent as core::ffi::c_uint,
                (*e).ComponentCount as core::ffi::c_uint,
            );
            return E_INVALIDARG;
        }
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < entry_count {
        let e1: *const D3D11_SO_DECLARATION_ENTRY = entries.add(i as usize);
        'outer: {
            if (*e1).SemanticName.is_null() {
                break 'outer;
            }
            j = i.wrapping_add(1 as ::core::ffi::c_uint);
            while j < entry_count {
                let e2: *const D3D11_SO_DECLARATION_ENTRY = entries.add(j as usize);
                'inner: {
                    if (*e2).SemanticName.is_null() {
                        break 'inner;
                    }
                    if (*e1).Stream == (*e2).Stream
                        && stricmp(
                            (*e1).SemanticName as *const ::core::ffi::c_char,
                            (*e2).SemanticName as *const ::core::ffi::c_char,
                        ) == 0
                        && (*e1).SemanticIndex == (*e2).SemanticIndex
                        && (*e1).StartComponent < (*e2).StartComponent + (*e2).ComponentCount
                        && (*e1).StartComponent + (*e1).ComponentCount > (*e2).StartComponent
                    {
                        WARN!(
                            b"Stream output elements %u and %u overlap.\n\0".as_ptr() as PCHAR,
                            i,
                            j,
                        );
                        return E_INVALIDARG;
                    }
                }
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }

    i = 0 as ::core::ffi::c_uint;
    while i < D3D11_SO_STREAM_COUNT as ::core::ffi::c_uint {
        let mut current_stride: [::core::ffi::c_uint; (D3D11_SO_BUFFER_SLOT_COUNT as _)] = [0; (D3D11_SO_BUFFER_SLOT_COUNT as _)];
        let mut element_count: [::core::ffi::c_uint; (D3D11_SO_BUFFER_SLOT_COUNT as _)] = [0; (D3D11_SO_BUFFER_SLOT_COUNT as _)];
        let mut gap_count: [::core::ffi::c_uint; (D3D11_SO_BUFFER_SLOT_COUNT as _)] = [0; (D3D11_SO_BUFFER_SLOT_COUNT as _)];

        j = 0 as ::core::ffi::c_uint;
        while j < entry_count {
            let e: *const D3D11_SO_DECLARATION_ENTRY = entries.add(j as usize);
            'body: {
                if (*e).Stream != i {
                    break 'body;
                }
                current_stride[(*e).OutputSlot as usize] = current_stride[(*e).OutputSlot as usize]
                    .wrapping_add(
                        (4 as ::core::ffi::c_uint)
                            .wrapping_mul((*e).ComponentCount as ::core::ffi::c_uint),
                    );
                element_count[(*e).OutputSlot as usize] =
                    element_count[(*e).OutputSlot as usize].wrapping_add(1);
                if (*e).SemanticName.is_null() {
                    gap_count[(*e).OutputSlot as usize] =
                        gap_count[(*e).OutputSlot as usize].wrapping_add(1);
                }
            }
            j = j.wrapping_add(1);
        }

        j = 0 as ::core::ffi::c_uint;
        while j < D3D11_SO_BUFFER_SLOT_COUNT as ::core::ffi::c_uint {
            'slot: {
                if element_count[j as usize] == 0 {
                    break 'slot;
                }
                if element_count[j as usize] == gap_count[j as usize] {
                    WARN!(
                        b"Stream %u, output slot %u contains only gaps.\n\0".as_ptr() as PCHAR,
                        i,
                        j,
                    );
                    return E_INVALIDARG;
                }
                if buffer_stride_count != 0 {
                    if buffer_stride_count <= j {
                        WARN!(b"Buffer strides are required for all buffer slots.\n\0".as_ptr() as PCHAR);
                        return E_INVALIDARG;
                    }
                    if *buffer_strides.add(j as usize) < current_stride[j as usize]
                        || *buffer_strides.add(j as usize)
                            % (4 as ::core::ffi::c_uint)
                            != 0
                    {
                        WARN!(
                            b"Invalid stride %u for buffer slot %u.\n\0".as_ptr() as PCHAR,
                            *buffer_strides.add(j as usize),
                            j,
                        );
                        return E_INVALIDARG;
                    }
                }
            }
            j = j.wrapping_add(1);
        }

        if i == 0
            && (feature_level as ::core::ffi::c_uint) < D3D_FEATURE_LEVEL_11_0 as ::core::ffi::c_uint
            && element_count[0 as usize] != entry_count
        {
            j = 0 as ::core::ffi::c_uint;
            while (j as usize) < ARRAY_SIZE!(element_count) as usize {
                if element_count[j as usize] > 1 as ::core::ffi::c_uint {
                    WARN!(b"Only one element per output slot is allowed.\n\0".as_ptr() as PCHAR);
                    return E_INVALIDARG;
                }
                j = j.wrapping_add(1);
            }
        }
        i = i.wrapping_add(1);
    }

    S_OK
}
unsafe extern "C" fn d3d_geometry_shader_init(
    shader: *mut d3d_geometry_shader,
    device: *mut d3d_device,
    byte_code: *const ::core::ffi::c_void,
    byte_code_length: SIZE_T,
    so_entries: *const D3D11_SO_DECLARATION_ENTRY,
    so_entry_count: ::core::ffi::c_uint,
    buffer_strides: *const ::core::ffi::c_uint,
    buffer_stride_count: ::core::ffi::c_uint,
    rasterizer_stream: ::core::ffi::c_uint,
) -> HRESULT {
    let mut so_desc: wined3d_stream_output_desc = wined3d_stream_output_desc {
        elements: ::core::ptr::null::<wined3d_stream_output_element>(),
        element_count: 0,
        buffer_strides: [0; 4],
        buffer_stride_count: 0,
        rasterizer_stream_idx: 0,
    };
    let mut desc: wined3d_shader_desc = wined3d_shader_desc {
        byte_code: ::core::ptr::null::<DWORD>(),
        byte_code_size: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    if so_entry_count
        > (D3D11_SO_OUTPUT_COMPONENT_COUNT as ::core::ffi::c_uint)
    {
        WARN!(
            b"Entry count %u is greater than %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
            so_entry_count,
            D3D11_SO_OUTPUT_COMPONENT_COUNT as ::core::ffi::c_uint,
        );
        return E_INVALIDARG as HRESULT;
    }
    if !so_entries.is_null() && so_entry_count == 0 {
        WARN!(
            b"Invalid SO entry count %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
            so_entry_count,
        );
        return E_INVALIDARG as HRESULT;
    }
    if rasterizer_stream != (D3D11_SO_NO_RASTERIZED_STREAM as ::core::ffi::c_uint)
        && rasterizer_stream >= (D3D11_SO_STREAM_COUNT as ::core::ffi::c_uint)
    {
        WARN!(
            b"Invalid rasterizer stream %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
            rasterizer_stream,
        );
        return E_INVALIDARG as HRESULT;
    }
    if ((*(*device).state).feature_level as ::core::ffi::c_uint)
        < (D3D_FEATURE_LEVEL_11_0 as ::core::ffi::c_uint)
    {
        if rasterizer_stream != 0 {
            WARN!(
                b"Invalid rasterizer stream %u for feature level %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                rasterizer_stream,
                (*(*device).state).feature_level as ::core::ffi::c_uint,
            );
            return E_INVALIDARG as HRESULT;
        }
        if buffer_stride_count != 0
            && buffer_stride_count != (1 as ::core::ffi::c_uint)
        {
            WARN!(
                b"Invalid buffer stride count %u for feature level %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                buffer_stride_count,
                (*(*device).state).feature_level as ::core::ffi::c_uint,
            );
            return E_INVALIDARG as HRESULT;
        }
    }

    if ({
        hr = validate_stream_output_entries(
            so_entries,
            so_entry_count,
            buffer_strides,
            buffer_stride_count,
            (*(*device).state).feature_level,
        );
        hr
    } < (0 as HRESULT))
    {
        return hr;
    }

    desc.byte_code = byte_code as *const DWORD;
    desc.byte_code_size = byte_code_length as size_t;

    memset(
        core::ptr::addr_of_mut!(so_desc) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<wined3d_stream_output_desc>() as size_t,
    );
    if !so_entries.is_null() {
        so_desc.elements = so_entries as *const wined3d_stream_output_element;
        so_desc.element_count = so_entry_count;
        i = 0 as ::core::ffi::c_uint;
        while (i as usize)
            < min!(
                buffer_stride_count as usize,
                ARRAY_SIZE!(so_desc.buffer_strides) as usize,
            )
        {
            so_desc.buffer_strides[i as usize] = *buffer_strides.offset(i as isize);
            i = i.wrapping_add(1);
        }
        so_desc.buffer_stride_count = buffer_stride_count;
        so_desc.rasterizer_stream_idx = rasterizer_stream;
    }

    (*shader).ID3D11GeometryShader_iface.lpVtbl =
        &raw const d3d11_geometry_shader_vtbl as *const ID3D11GeometryShaderVtbl;
    (*shader).ID3D10GeometryShader_iface.lpVtbl =
        &raw const d3d10_geometry_shader_vtbl as *const ID3D10GeometryShaderVtbl;
    (*shader).refcount = 1 as LONG;
    wined3d_mutex_lock();
    wined3d_private_store_init(&raw mut (*shader).private_store);

    if ({
        hr = wined3d_shader_create_gs(
            (*device).wined3d_device,
            &raw mut desc,
            (if !so_entries.is_null() {
                &raw mut so_desc
            } else {
                ::core::ptr::null_mut::<wined3d_stream_output_desc>()
            }),
            shader as *mut ::core::ffi::c_void,
            &raw const d3d_geometry_shader_wined3d_parent_ops,
            &raw mut (*shader).wined3d_shader,
        );
        hr
    } < (0 as HRESULT))
    {
        WARN!(
            b"Failed to create wined3d geometry shader, hr %#lx.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            hr,
        );
        wined3d_private_store_cleanup(&raw mut (*shader).private_store);
        wined3d_mutex_unlock();
        return E_INVALIDARG as HRESULT;
    }
    wined3d_mutex_unlock();

    ID3D11Device2_AddRef({
        (*shader).device = &raw mut (*device).ID3D11Device2_iface;
        (*shader).device
    });

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_geometry_shader_create(
    device: *mut d3d_device,
    byte_code: *const ::core::ffi::c_void,
    byte_code_length: SIZE_T,
    so_entries: *const D3D11_SO_DECLARATION_ENTRY,
    so_entry_count: ::core::ffi::c_uint,
    buffer_strides: *const ::core::ffi::c_uint,
    buffer_stride_count: ::core::ffi::c_uint,
    rasterizer_stream: ::core::ffi::c_uint,
    shader: *mut *mut d3d_geometry_shader,
) -> HRESULT {
    let mut object: *mut d3d_geometry_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d_geometry_shader>() as SIZE_T) as u32) as *mut d3d_geometry_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_geometry_shader_init(
        object,
        device,
        byte_code,
        byte_code_length,
        so_entries,
        so_entry_count,
        buffer_strides,
        buffer_stride_count,
        rasterizer_stream,
    );
    if hr < 0 {
        WARN!(b"Failed to initialise geometry shader, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(object as *mut ::core::ffi::c_void);
        return hr;
    }

    *shader = object;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11GeometryShader(iface: *mut ID3D11GeometryShader) -> *mut d3d_geometry_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_geometry_shader_vtbl);

    impl_from_ID3D11GeometryShader(iface)
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10GeometryShader(iface: *mut ID3D10GeometryShader) -> *mut d3d_geometry_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d10_geometry_shader_vtbl);
    return impl_from_ID3D10GeometryShader(iface);
}
unsafe extern "C" fn impl_from_ID3D11PixelShader(iface: *mut ID3D11PixelShader) -> *mut d3d_pixel_shader {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_pixel_shader, ID3D11PixelShader_iface))
        as *mut d3d_pixel_shader
}

unsafe extern "system" fn d3d11_pixel_shader_QueryInterface(iface: *mut ID3D11PixelShader, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);

    if IsEqualGUID!(riid, &raw const IID_ID3D11PixelShader)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        ID3D11PixelShader_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_ID3D10PixelShader)
        || IsEqualGUID!(riid, &raw const IID_ID3D10DeviceChild)
    {
        IUnknown_AddRef((&raw mut (*shader).ID3D10PixelShader_iface).cast());
        *object = &raw mut (*shader).ID3D10PixelShader_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_pixel_shader_AddRef(iface: *mut ID3D11PixelShader) -> ULONG {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*shader).refcount)) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*shader).device);
        wined3d_shader_incref((*shader).wined3d_shader);
    }

    refcount
}

unsafe extern "system" fn d3d11_pixel_shader_Release(iface: *mut ID3D11PixelShader) -> ULONG {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*shader).refcount)) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*shader).device;
        wined3d_shader_decref((*shader).wined3d_shader);
        ID3D11Device2_Release(device);
    }

    refcount
}
unsafe extern "system" fn d3d11_pixel_shader_GetDevice(iface: *mut ID3D11PixelShader, device: *mut *mut ID3D11Device) {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);

    *device = (*shader).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_pixel_shader_GetPrivateData(iface: *mut ID3D11PixelShader, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}
unsafe extern "system" fn d3d11_pixel_shader_SetPrivateData(iface: *mut ID3D11PixelShader, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);

    d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data)
}

unsafe extern "system" fn d3d11_pixel_shader_SetPrivateDataInterface(iface: *mut ID3D11PixelShader, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D11PixelShader(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "C" fn impl_from_ID3D10PixelShader(iface: *mut ID3D10PixelShader) -> *mut d3d_pixel_shader {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3d_pixel_shader, ID3D10PixelShader_iface)
            as usize,
    ) as *mut d3d_pixel_shader
}

unsafe extern "system" fn d3d10_pixel_shader_QueryInterface(iface: *mut ID3D10PixelShader, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);
    d3d11_pixel_shader_QueryInterface(core::ptr::addr_of_mut!((*shader).ID3D11PixelShader_iface), riid, object)
}

unsafe extern "system" fn d3d10_pixel_shader_AddRef(iface: *mut ID3D10PixelShader) -> ULONG {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);

    return d3d11_pixel_shader_AddRef(core::ptr::addr_of_mut!((*shader).ID3D11PixelShader_iface));
}

unsafe extern "system" fn d3d10_pixel_shader_Release(iface: *mut ID3D10PixelShader) -> ULONG {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);

    return d3d11_pixel_shader_Release(core::ptr::addr_of_mut!((*shader).ID3D11PixelShader_iface));
}

unsafe extern "system" fn d3d10_pixel_shader_GetDevice(iface: *mut ID3D10PixelShader, device: *mut *mut ID3D10Device) {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);

    let _ = ID3D11Device2_QueryInterface((*shader).device, &IID_ID3D10Device, device as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_pixel_shader_GetPrivateData(iface: *mut ID3D10PixelShader, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_pixel_shader_SetPrivateData(iface: *mut ID3D10PixelShader, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);

    d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data)
}

unsafe extern "system" fn d3d10_pixel_shader_SetPrivateDataInterface(iface: *mut ID3D10PixelShader, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let shader: *mut d3d_pixel_shader = impl_from_ID3D10PixelShader(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "system" fn d3d_pixel_shader_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let shader: *mut d3d_pixel_shader = parent as *mut d3d_pixel_shader;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
    free(parent);
}
unsafe extern "C" fn d3d_pixel_shader_init(
    shader: *mut d3d_pixel_shader,
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
) -> HRESULT {
    let mut desc: wined3d_shader_desc = core::mem::zeroed();
    let mut hr: HRESULT;

    (*shader).ID3D11PixelShader_iface.lpVtbl = &raw const d3d11_pixel_shader_vtbl as *const ID3D11PixelShaderVtbl;
    (*shader).ID3D10PixelShader_iface.lpVtbl = &raw const d3d10_pixel_shader_vtbl as *const ID3D10PixelShaderVtbl;
    (*shader).refcount = 1 as LONG;
    wined3d_mutex_lock();
    wined3d_private_store_init(core::ptr::addr_of_mut!((*shader).private_store));

    desc.byte_code = byte_code as *const DWORD;
    desc.byte_code_size = byte_code_length as size_t;
    hr = wined3d_shader_create_ps(
        (*device).wined3d_device,
        &raw mut desc,
        shader as *mut core::ffi::c_void,
        &raw const d3d_pixel_shader_wined3d_parent_ops,
        &raw mut (*shader).wined3d_shader,
    );
    if hr < 0 as HRESULT {
        WARN!(
            b"Failed to create wined3d pixel shader, hr %#lx.\n\0".as_ptr() as PCHAR,
            hr,
        );
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
        wined3d_mutex_unlock();
        return E_INVALIDARG as HRESULT;
    }
    wined3d_mutex_unlock();

    (*shader).device = &raw mut (*device).ID3D11Device2_iface;
    ID3D11Device2_AddRef((*shader).device);

    return S_OK as HRESULT;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_pixel_shader_create(
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    shader: *mut *mut d3d_pixel_shader,
) -> HRESULT {
    let mut object: *mut d3d_pixel_shader = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(
        (1 as SIZE_T) as u32,
        (core::mem::size_of::<d3d_pixel_shader>() as SIZE_T) as u32,
    ) as *mut d3d_pixel_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_pixel_shader_init(object, device, byte_code, byte_code_length);
    if hr < 0 {
        WARN!(b"Failed to initialise pixel shader, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *shader = object;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11PixelShader(iface: *mut ID3D11PixelShader) -> *mut d3d_pixel_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_pixel_shader_vtbl);

    return impl_from_ID3D11PixelShader(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10PixelShader(iface: *mut ID3D10PixelShader) -> *mut d3d_pixel_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == core::ptr::addr_of!(d3d10_pixel_shader_vtbl));
    impl_from_ID3D10PixelShader(iface)
}
unsafe extern "C" fn impl_from_ID3D11ComputeShader(iface: *mut ID3D11ComputeShader) -> *mut d3d11_compute_shader {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d11_compute_shader, ID3D11ComputeShader_iface)) as *mut d3d11_compute_shader
}

unsafe extern "system" fn d3d11_compute_shader_QueryInterface(
    iface: *mut ID3D11ComputeShader,
    riid: *const IID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ID3D11ComputeShader)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *object = iface as *mut core::ffi::c_void;
        ID3D11ComputeShader_AddRef(*object as *mut ID3D11ComputeShader);
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as *const core::ffi::c_char,
        debugstr_guid(riid),
    );

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_compute_shader_AddRef(iface: *mut ID3D11ComputeShader) -> ULONG {
    let shader: *mut d3d11_compute_shader = impl_from_ID3D11ComputeShader(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*shader).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*shader).device);
        wined3d_shader_incref((*shader).wined3d_shader);
    }

    refcount
}

unsafe extern "system" fn d3d11_compute_shader_Release(iface: *mut ID3D11ComputeShader) -> ULONG {
    let shader: *mut d3d11_compute_shader = impl_from_ID3D11ComputeShader(iface);
    let refcount: ULONG = InterlockedDecrement(&raw mut (*shader).refcount as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*shader).device;
        wined3d_shader_decref((*shader).wined3d_shader);
        ID3D11Device2_Release(device);
    }

    refcount
}
unsafe extern "system" fn d3d11_compute_shader_GetDevice(iface: *mut ID3D11ComputeShader, device: *mut *mut ID3D11Device) {
    let shader: *mut d3d11_compute_shader = impl_from_ID3D11ComputeShader(iface);
    *device = (*shader).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_compute_shader_GetPrivateData(
    iface: *mut ID3D11ComputeShader,
    guid: *const GUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let shader: *mut d3d11_compute_shader = impl_from_ID3D11ComputeShader(iface);

    d3d_get_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data)
}
unsafe extern "system" fn d3d11_compute_shader_SetPrivateData(iface: *mut ID3D11ComputeShader, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let shader: *mut d3d11_compute_shader = impl_from_ID3D11ComputeShader(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*shader).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_compute_shader_SetPrivateDataInterface(
    iface: *mut ID3D11ComputeShader,
    guid: *const GUID,
    data: *const IUnknown,
) -> HRESULT {
    let shader: *mut d3d11_compute_shader = impl_from_ID3D11ComputeShader(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*shader).private_store), guid, data);
}
unsafe extern "system" fn d3d11_compute_shader_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let shader: *mut d3d11_compute_shader = parent as *mut d3d11_compute_shader;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
    free(parent);
}
unsafe extern "C" fn d3d11_compute_shader_init(
    shader: *mut d3d11_compute_shader,
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
) -> HRESULT {
    let mut desc: wined3d_shader_desc = core::mem::zeroed();
    let mut hr: HRESULT;

    (*shader).ID3D11ComputeShader_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_compute_shader_vtbl) as *const ID3D11ComputeShaderVtbl;
    (*shader).refcount = 1;
    wined3d_mutex_lock();
    wined3d_private_store_init(core::ptr::addr_of_mut!((*shader).private_store));

    desc.byte_code = byte_code as *const DWORD;
    desc.byte_code_size = byte_code_length as size_t;
    hr = wined3d_shader_create_cs(
        (*device).wined3d_device,
        core::ptr::addr_of_mut!(desc),
        shader as *mut core::ffi::c_void,
        core::ptr::addr_of!(d3d11_compute_shader_wined3d_parent_ops),
        core::ptr::addr_of_mut!((*shader).wined3d_shader),
    );
    if hr < 0 {
        WARN!(
            b"Failed to create wined3d compute shader, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
            hr,
        );
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*shader).private_store));
        wined3d_mutex_unlock();
        return E_INVALIDARG;
    }
    wined3d_mutex_unlock();

    ID3D11Device2_AddRef({
        (*shader).device = core::ptr::addr_of_mut!((*device).ID3D11Device2_iface);
        (*shader).device
    });

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3d11_compute_shader_create(
    device: *mut d3d_device,
    byte_code: *const core::ffi::c_void,
    byte_code_length: SIZE_T,
    shader: *mut *mut d3d11_compute_shader,
) -> HRESULT {
    let mut object: *mut d3d11_compute_shader;
    let mut hr: HRESULT;

    object = calloc(
        1,
        (core::mem::size_of::<d3d11_compute_shader>() as SIZE_T) as u32,
    ) as *mut d3d11_compute_shader;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d11_compute_shader_init(object, device, byte_code, byte_code_length);
    if hr < 0 {
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *shader = object;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11ComputeShader(iface: *mut ID3D11ComputeShader) -> *mut d3d11_compute_shader {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl == &d3d11_compute_shader_vtbl as *const _ as _) as core::ffi::c_int);

    return impl_from_ID3D11ComputeShader(iface);
}
unsafe extern "C" fn impl_from_ID3D11ClassLinkage(iface: *mut ID3D11ClassLinkage) -> *mut d3d11_class_linkage {
    (iface as *mut u8).sub(core::mem::offset_of!(d3d11_class_linkage, ID3D11ClassLinkage_iface)) as *mut d3d11_class_linkage
}

unsafe extern "system" fn d3d11_class_linkage_QueryInterface(
    iface: *mut ID3D11ClassLinkage,
    riid: *const IID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ID3D11ClassLinkage) != false
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *object = iface as *mut core::ffi::c_void;
        ID3D11ClassLinkage_AddRef(*object as *mut ID3D11ClassLinkage);
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR,
        debugstr_guid(riid),
    );

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_class_linkage_AddRef(iface: *mut ID3D11ClassLinkage) -> ULONG {
    let class_linkage: *mut d3d11_class_linkage = impl_from_ID3D11ClassLinkage(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*class_linkage).refcount) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}

unsafe extern "system" fn d3d11_class_linkage_Release(iface: *mut ID3D11ClassLinkage) -> ULONG {
    let class_linkage: *mut d3d11_class_linkage = impl_from_ID3D11ClassLinkage(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*class_linkage).refcount) as *mut LONG) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*class_linkage).device;

        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*class_linkage).private_store));
        free(class_linkage as *mut core::ffi::c_void);

        ID3D11Device2_Release(device);
    }

    refcount
}

unsafe extern "system" fn d3d11_class_linkage_GetDevice(iface: *mut ID3D11ClassLinkage, device: *mut *mut ID3D11Device) {
    let class_linkage: *mut d3d11_class_linkage = impl_from_ID3D11ClassLinkage(iface);
    *device = (*class_linkage).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_class_linkage_GetPrivateData(iface: *mut ID3D11ClassLinkage, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let class_linkage: *mut d3d11_class_linkage = impl_from_ID3D11ClassLinkage(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*class_linkage).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_class_linkage_SetPrivateData(iface: *mut ID3D11ClassLinkage, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let class_linkage: *mut d3d11_class_linkage = impl_from_ID3D11ClassLinkage(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*class_linkage).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_class_linkage_SetPrivateDataInterface(iface: *mut ID3D11ClassLinkage, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let class_linkage: *mut d3d11_class_linkage = impl_from_ID3D11ClassLinkage(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*class_linkage).private_store), guid, data);
}
unsafe extern "system" fn d3d11_class_linkage_GetClassInstance(
    iface: *mut ID3D11ClassLinkage,
    instance_name: *const i8,
    instance_index: UINT,
    class_instance: *mut *mut ID3D11ClassInstance,
) -> HRESULT {
    FIXME!("iface %p, instance_name %s, instance_index %u, class_instance %p stub!\n", iface, debugstr_a(instance_name), instance_index, class_instance);
    E_NOTIMPL
}
unsafe extern "system" fn d3d11_class_linkage_CreateClassInstance(
    iface: *mut ID3D11ClassLinkage,
    type_name: *const i8,
    cb_offset: UINT,
    cb_vector_offset: UINT,
    texture_offset: UINT,
    sampler_offset: UINT,
    class_instance: *mut *mut ID3D11ClassInstance,
) -> HRESULT {
    FIXME!("iface %p, type_name %s, cb_offset %u, cb_vector_offset %u, texture_offset %u, sampler_offset %u, class_instance %p stub!\n", iface, debugstr_a(type_name), cb_offset, cb_vector_offset, texture_offset, sampler_offset, class_instance);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn d3d11_class_linkage_create(
    device: *mut d3d_device,
    class_linkage: *mut *mut d3d11_class_linkage,
) -> HRESULT {
    let mut object: *mut d3d11_class_linkage = core::ptr::null_mut();

    object = calloc(
        1,
        (core::mem::size_of::<d3d11_class_linkage>() as size_t) as _,
    ) as *mut d3d11_class_linkage;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ID3D11ClassLinkage_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_class_linkage_vtbl) as *const ID3D11ClassLinkageVtbl;
    (*object).refcount = 1 as LONG;
    wined3d_private_store_init(core::ptr::addr_of_mut!((*object).private_store));

    (*object).device = core::ptr::addr_of_mut!((*device).ID3D11Device2_iface);
    ID3D11Device2_AddRef((*object).device);

    *class_linkage = object;

    return S_OK;
}

// COM vtable tables — generated from shader.c by vtbl_gen.py
/// shader.c:139 `static const ID3D11VertexShaderVtbl d3d11_vertex_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_vertex_shader_vtbl: ID3D11VertexShaderVtbl = ID3D11VertexShaderVtbl {
    QueryInterface: Some(d3d11_vertex_shader_QueryInterface),
    AddRef: Some(d3d11_vertex_shader_AddRef),
    Release: Some(d3d11_vertex_shader_Release),
    GetDevice: Some(d3d11_vertex_shader_GetDevice),
    GetPrivateData: Some(d3d11_vertex_shader_GetPrivateData),
    SetPrivateData: Some(d3d11_vertex_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_vertex_shader_SetPrivateDataInterface),
};

/// shader.c:232 `static const ID3D10VertexShaderVtbl d3d10_vertex_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_vertex_shader_vtbl: ID3D10VertexShaderVtbl = ID3D10VertexShaderVtbl {
    QueryInterface: Some(d3d10_vertex_shader_QueryInterface),
    AddRef: Some(d3d10_vertex_shader_AddRef),
    Release: Some(d3d10_vertex_shader_Release),
    GetDevice: Some(d3d10_vertex_shader_GetDevice),
    GetPrivateData: Some(d3d10_vertex_shader_GetPrivateData),
    SetPrivateData: Some(d3d10_vertex_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_vertex_shader_SetPrivateDataInterface),
};

/// shader.c:430 `static const ID3D11HullShaderVtbl d3d11_hull_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_hull_shader_vtbl: ID3D11HullShaderVtbl = ID3D11HullShaderVtbl {
    QueryInterface: Some(d3d11_hull_shader_QueryInterface),
    AddRef: Some(d3d11_hull_shader_AddRef),
    Release: Some(d3d11_hull_shader_Release),
    GetDevice: Some(d3d11_hull_shader_GetDevice),
    GetPrivateData: Some(d3d11_hull_shader_GetPrivateData),
    SetPrivateData: Some(d3d11_hull_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_hull_shader_SetPrivateDataInterface),
};

/// shader.c:617 `static const ID3D11DomainShaderVtbl d3d11_domain_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_domain_shader_vtbl: ID3D11DomainShaderVtbl = ID3D11DomainShaderVtbl {
    QueryInterface: Some(d3d11_domain_shader_QueryInterface),
    AddRef: Some(d3d11_domain_shader_AddRef),
    Release: Some(d3d11_domain_shader_Release),
    GetDevice: Some(d3d11_domain_shader_GetDevice),
    GetPrivateData: Some(d3d11_domain_shader_GetPrivateData),
    SetPrivateData: Some(d3d11_domain_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_domain_shader_SetPrivateDataInterface),
};

/// shader.c:814 `static const ID3D11GeometryShaderVtbl d3d11_geometry_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_geometry_shader_vtbl: ID3D11GeometryShaderVtbl = ID3D11GeometryShaderVtbl {
    QueryInterface: Some(d3d11_geometry_shader_QueryInterface),
    AddRef: Some(d3d11_geometry_shader_AddRef),
    Release: Some(d3d11_geometry_shader_Release),
    GetDevice: Some(d3d11_geometry_shader_GetDevice),
    GetPrivateData: Some(d3d11_geometry_shader_GetPrivateData),
    SetPrivateData: Some(d3d11_geometry_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_geometry_shader_SetPrivateDataInterface),
};

/// shader.c:907 `static const ID3D10GeometryShaderVtbl d3d10_geometry_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_geometry_shader_vtbl: ID3D10GeometryShaderVtbl = ID3D10GeometryShaderVtbl {
    QueryInterface: Some(d3d10_geometry_shader_QueryInterface),
    AddRef: Some(d3d10_geometry_shader_AddRef),
    Release: Some(d3d10_geometry_shader_Release),
    GetDevice: Some(d3d10_geometry_shader_GetDevice),
    GetPrivateData: Some(d3d10_geometry_shader_GetPrivateData),
    SetPrivateData: Some(d3d10_geometry_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_geometry_shader_SetPrivateDataInterface),
};

/// shader.c:1312 `static const ID3D11PixelShaderVtbl d3d11_pixel_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_pixel_shader_vtbl: ID3D11PixelShaderVtbl = ID3D11PixelShaderVtbl {
    QueryInterface: Some(d3d11_pixel_shader_QueryInterface),
    AddRef: Some(d3d11_pixel_shader_AddRef),
    Release: Some(d3d11_pixel_shader_Release),
    GetDevice: Some(d3d11_pixel_shader_GetDevice),
    GetPrivateData: Some(d3d11_pixel_shader_GetPrivateData),
    SetPrivateData: Some(d3d11_pixel_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_pixel_shader_SetPrivateDataInterface),
};

/// shader.c:1405 `static const ID3D10PixelShaderVtbl d3d10_pixel_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_pixel_shader_vtbl: ID3D10PixelShaderVtbl = ID3D10PixelShaderVtbl {
    QueryInterface: Some(d3d10_pixel_shader_QueryInterface),
    AddRef: Some(d3d10_pixel_shader_AddRef),
    Release: Some(d3d10_pixel_shader_Release),
    GetDevice: Some(d3d10_pixel_shader_GetDevice),
    GetPrivateData: Some(d3d10_pixel_shader_GetPrivateData),
    SetPrivateData: Some(d3d10_pixel_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_pixel_shader_SetPrivateDataInterface),
};

/// shader.c:1601 `static const ID3D11ComputeShaderVtbl d3d11_compute_shader_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_compute_shader_vtbl: ID3D11ComputeShaderVtbl = ID3D11ComputeShaderVtbl {
    QueryInterface: Some(d3d11_compute_shader_QueryInterface),
    AddRef: Some(d3d11_compute_shader_AddRef),
    Release: Some(d3d11_compute_shader_Release),
    GetDevice: Some(d3d11_compute_shader_GetDevice),
    GetPrivateData: Some(d3d11_compute_shader_GetPrivateData),
    SetPrivateData: Some(d3d11_compute_shader_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_compute_shader_SetPrivateDataInterface),
};

/// shader.c:1802 `static const ID3D11ClassLinkageVtbl d3d11_class_linkage_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_class_linkage_vtbl: ID3D11ClassLinkageVtbl = ID3D11ClassLinkageVtbl {
    QueryInterface: Some(d3d11_class_linkage_QueryInterface),
    AddRef: Some(d3d11_class_linkage_AddRef),
    Release: Some(d3d11_class_linkage_Release),
    GetDevice: Some(d3d11_class_linkage_GetDevice),
    GetPrivateData: Some(d3d11_class_linkage_GetPrivateData),
    SetPrivateData: Some(d3d11_class_linkage_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_class_linkage_SetPrivateDataInterface),
    GetClassInstance: Some(d3d11_class_linkage_GetClassInstance),
    CreateClassInstance: Some(d3d11_class_linkage_CreateClassInstance),
};


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2009 Henri Verbeet for CodeWeavers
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
// #include "d3d11_private.h"
// #include "winternl.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3d11);
//
// /* ID3D11VertexShader methods */
//
// static inline struct d3d_vertex_shader *impl_from_ID3D11VertexShader(ID3D11VertexShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_vertex_shader, ID3D11VertexShader_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_vertex_shader_QueryInterface(ID3D11VertexShader *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11VertexShader)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11VertexShader_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10VertexShader)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         IUnknown_AddRef(&shader->ID3D10VertexShader_iface);
//         *object = &shader->ID3D10VertexShader_iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_vertex_shader_AddRef(ID3D11VertexShader *iface)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//     ULONG refcount = InterlockedIncrement(&shader->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", shader, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(shader->device);
//         wined3d_shader_incref(shader->wined3d_shader);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_vertex_shader_Release(ID3D11VertexShader *iface)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//     ULONG refcount = InterlockedDecrement(&shader->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", shader, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = shader->device;
//
//         wined3d_shader_decref(shader->wined3d_shader);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_vertex_shader_GetDevice(ID3D11VertexShader *iface,
//         ID3D11Device **device)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)shader->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_vertex_shader_GetPrivateData(ID3D11VertexShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_vertex_shader_SetPrivateData(ID3D11VertexShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_vertex_shader_SetPrivateDataInterface(ID3D11VertexShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D11VertexShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D11VertexShaderVtbl d3d11_vertex_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_vertex_shader_QueryInterface,
//     d3d11_vertex_shader_AddRef,
//     d3d11_vertex_shader_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_vertex_shader_GetDevice,
//     d3d11_vertex_shader_GetPrivateData,
//     d3d11_vertex_shader_SetPrivateData,
//     d3d11_vertex_shader_SetPrivateDataInterface,
// };
//
// /* ID3D10VertexShader methods */
//
// static inline struct d3d_vertex_shader *impl_from_ID3D10VertexShader(ID3D10VertexShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_vertex_shader, ID3D10VertexShader_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_vertex_shader_QueryInterface(ID3D10VertexShader *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     return d3d11_vertex_shader_QueryInterface(&shader->ID3D11VertexShader_iface, riid, object);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_vertex_shader_AddRef(ID3D10VertexShader *iface)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_vertex_shader_AddRef(&shader->ID3D11VertexShader_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_vertex_shader_Release(ID3D10VertexShader *iface)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_vertex_shader_Release(&shader->ID3D11VertexShader_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_vertex_shader_GetDevice(ID3D10VertexShader *iface, ID3D10Device **device)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(shader->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_vertex_shader_GetPrivateData(ID3D10VertexShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_vertex_shader_SetPrivateData(ID3D10VertexShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_vertex_shader_SetPrivateDataInterface(ID3D10VertexShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_vertex_shader *shader = impl_from_ID3D10VertexShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D10VertexShaderVtbl d3d10_vertex_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_vertex_shader_QueryInterface,
//     d3d10_vertex_shader_AddRef,
//     d3d10_vertex_shader_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_vertex_shader_GetDevice,
//     d3d10_vertex_shader_GetPrivateData,
//     d3d10_vertex_shader_SetPrivateData,
//     d3d10_vertex_shader_SetPrivateDataInterface,
// };
//
// static void STDMETHODCALLTYPE d3d_vertex_shader_wined3d_object_destroyed(void *parent)
// {
//     struct d3d_vertex_shader *shader = parent;
//
//     wined3d_private_store_cleanup(&shader->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_vertex_shader_wined3d_parent_ops =
// {
//     d3d_vertex_shader_wined3d_object_destroyed,
// };
//
// static HRESULT d3d_vertex_shader_init(struct d3d_vertex_shader *shader, struct d3d_device *device,
//         const void *byte_code, SIZE_T byte_code_length)
// {
//     struct wined3d_shader_desc desc;
//     HRESULT hr;
//
//     shader->ID3D11VertexShader_iface.lpVtbl = &d3d11_vertex_shader_vtbl;
//     shader->ID3D10VertexShader_iface.lpVtbl = &d3d10_vertex_shader_vtbl;
//     shader->refcount = 1;
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&shader->private_store);
//
//     desc.byte_code = byte_code;
//     desc.byte_code_size = byte_code_length;
//     if (FAILED(hr = wined3d_shader_create_vs(device->wined3d_device, &desc, shader,
//             &d3d_vertex_shader_wined3d_parent_ops, &shader->wined3d_shader)))
//     {
//         WARN("Failed to create wined3d vertex shader, hr %#lx.\n", hr);
//         wined3d_private_store_cleanup(&shader->private_store);
//         wined3d_mutex_unlock();
//         return E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(shader->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_vertex_shader_create(struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         struct d3d_vertex_shader **shader)
// {
//     struct d3d_vertex_shader *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_vertex_shader_init(object, device, byte_code, byte_code_length)))
//     {
//         WARN("Failed to initialise vertex shader, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created vertex shader %p.\n", object);
//     *shader = object;
//
//     return S_OK;
// }
//
// struct d3d_vertex_shader *unsafe_impl_from_ID3D11VertexShader(ID3D11VertexShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_vertex_shader_vtbl);
//
//     return impl_from_ID3D11VertexShader(iface);
// }
//
// struct d3d_vertex_shader *unsafe_impl_from_ID3D10VertexShader(ID3D10VertexShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d10_vertex_shader_vtbl);
//
//     return impl_from_ID3D10VertexShader(iface);
// }
//
// /* ID3D11HullShader methods */
//
// static inline struct d3d11_hull_shader *impl_from_ID3D11HullShader(ID3D11HullShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_hull_shader, ID3D11HullShader_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_hull_shader_QueryInterface(ID3D11HullShader *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11HullShader)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11HullShader_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_hull_shader_AddRef(ID3D11HullShader *iface)
// {
//     struct d3d11_hull_shader *shader = impl_from_ID3D11HullShader(iface);
//     ULONG refcount = InterlockedIncrement(&shader->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", shader, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(shader->device);
//         wined3d_shader_incref(shader->wined3d_shader);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_hull_shader_Release(ID3D11HullShader *iface)
// {
//     struct d3d11_hull_shader *shader = impl_from_ID3D11HullShader(iface);
//     ULONG refcount = InterlockedDecrement(&shader->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", shader, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = shader->device;
//         wined3d_shader_decref(shader->wined3d_shader);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_hull_shader_GetDevice(ID3D11HullShader *iface,
//         ID3D11Device **device)
// {
//     struct d3d11_hull_shader *shader = impl_from_ID3D11HullShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)shader->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_hull_shader_GetPrivateData(ID3D11HullShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d11_hull_shader *shader = impl_from_ID3D11HullShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_hull_shader_SetPrivateData(ID3D11HullShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d11_hull_shader *shader = impl_from_ID3D11HullShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_hull_shader_SetPrivateDataInterface(ID3D11HullShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_hull_shader *shader = impl_from_ID3D11HullShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D11HullShaderVtbl d3d11_hull_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_hull_shader_QueryInterface,
//     d3d11_hull_shader_AddRef,
//     d3d11_hull_shader_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_hull_shader_GetDevice,
//     d3d11_hull_shader_GetPrivateData,
//     d3d11_hull_shader_SetPrivateData,
//     d3d11_hull_shader_SetPrivateDataInterface,
// };
//
// static void STDMETHODCALLTYPE d3d11_hull_shader_wined3d_object_destroyed(void *parent)
// {
//     struct d3d11_hull_shader *shader = parent;
//
//     wined3d_private_store_cleanup(&shader->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d11_hull_shader_wined3d_parent_ops =
// {
//     d3d11_hull_shader_wined3d_object_destroyed,
// };
//
// static HRESULT d3d11_hull_shader_init(struct d3d11_hull_shader *shader, struct d3d_device *device,
//         const void *byte_code, SIZE_T byte_code_length)
// {
//     struct wined3d_shader_desc desc;
//     HRESULT hr;
//
//     shader->ID3D11HullShader_iface.lpVtbl = &d3d11_hull_shader_vtbl;
//     shader->refcount = 1;
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&shader->private_store);
//
//     desc.byte_code = byte_code;
//     desc.byte_code_size = byte_code_length;
//     if (FAILED(hr = wined3d_shader_create_hs(device->wined3d_device, &desc, shader,
//             &d3d11_hull_shader_wined3d_parent_ops, &shader->wined3d_shader)))
//     {
//         WARN("Failed to create wined3d hull shader, hr %#lx.\n", hr);
//         wined3d_private_store_cleanup(&shader->private_store);
//         wined3d_mutex_unlock();
//         return E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(shader->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d11_hull_shader_create(struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         struct d3d11_hull_shader **shader)
// {
//     struct d3d11_hull_shader *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d11_hull_shader_init(object, device, byte_code, byte_code_length)))
//     {
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created hull shader %p.\n", object);
//     *shader = object;
//
//     return S_OK;
// }
//
// struct d3d11_hull_shader *unsafe_impl_from_ID3D11HullShader(ID3D11HullShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_hull_shader_vtbl);
//
//     return impl_from_ID3D11HullShader(iface);
// }
//
// /* ID3D11DomainShader methods */
//
// static inline struct d3d11_domain_shader *impl_from_ID3D11DomainShader(ID3D11DomainShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_domain_shader, ID3D11DomainShader_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_domain_shader_QueryInterface(ID3D11DomainShader *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11DomainShader)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11DomainShader_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_domain_shader_AddRef(ID3D11DomainShader *iface)
// {
//     struct d3d11_domain_shader *shader = impl_from_ID3D11DomainShader(iface);
//     ULONG refcount = InterlockedIncrement(&shader->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", shader, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(shader->device);
//         wined3d_shader_incref(shader->wined3d_shader);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_domain_shader_Release(ID3D11DomainShader *iface)
// {
//     struct d3d11_domain_shader *shader = impl_from_ID3D11DomainShader(iface);
//     ULONG refcount = InterlockedDecrement(&shader->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", shader, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = shader->device;
//         wined3d_shader_decref(shader->wined3d_shader);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_domain_shader_GetDevice(ID3D11DomainShader *iface,
//         ID3D11Device **device)
// {
//     struct d3d11_domain_shader *shader = impl_from_ID3D11DomainShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)shader->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_domain_shader_GetPrivateData(ID3D11DomainShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d11_domain_shader *shader = impl_from_ID3D11DomainShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_domain_shader_SetPrivateData(ID3D11DomainShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d11_domain_shader *shader = impl_from_ID3D11DomainShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_domain_shader_SetPrivateDataInterface(ID3D11DomainShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_domain_shader *shader = impl_from_ID3D11DomainShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D11DomainShaderVtbl d3d11_domain_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_domain_shader_QueryInterface,
//     d3d11_domain_shader_AddRef,
//     d3d11_domain_shader_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_domain_shader_GetDevice,
//     d3d11_domain_shader_GetPrivateData,
//     d3d11_domain_shader_SetPrivateData,
//     d3d11_domain_shader_SetPrivateDataInterface,
// };
//
// static void STDMETHODCALLTYPE d3d11_domain_shader_wined3d_object_destroyed(void *parent)
// {
//     struct d3d11_domain_shader *shader = parent;
//
//     wined3d_private_store_cleanup(&shader->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d11_domain_shader_wined3d_parent_ops =
// {
//     d3d11_domain_shader_wined3d_object_destroyed,
// };
//
// static HRESULT d3d11_domain_shader_init(struct d3d11_domain_shader *shader, struct d3d_device *device,
//         const void *byte_code, SIZE_T byte_code_length)
// {
//     struct wined3d_shader_desc desc;
//     HRESULT hr;
//
//     shader->ID3D11DomainShader_iface.lpVtbl = &d3d11_domain_shader_vtbl;
//     shader->refcount = 1;
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&shader->private_store);
//
//     desc.byte_code = byte_code;
//     desc.byte_code_size = byte_code_length;
//     if (FAILED(hr = wined3d_shader_create_ds(device->wined3d_device, &desc, shader,
//             &d3d11_domain_shader_wined3d_parent_ops, &shader->wined3d_shader)))
//     {
//         WARN("Failed to create wined3d domain shader, hr %#lx.\n", hr);
//         wined3d_private_store_cleanup(&shader->private_store);
//         wined3d_mutex_unlock();
//         return E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(shader->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d11_domain_shader_create(struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         struct d3d11_domain_shader **shader)
// {
//     struct d3d11_domain_shader *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d11_domain_shader_init(object, device, byte_code, byte_code_length)))
//     {
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created domain shader %p.\n", object);
//     *shader = object;
//
//     return S_OK;
// }
//
// struct d3d11_domain_shader *unsafe_impl_from_ID3D11DomainShader(ID3D11DomainShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_domain_shader_vtbl);
//
//     return impl_from_ID3D11DomainShader(iface);
// }
//
// /* ID3D11GeometryShader methods */
//
// static inline struct d3d_geometry_shader *impl_from_ID3D11GeometryShader(ID3D11GeometryShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_geometry_shader, ID3D11GeometryShader_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_geometry_shader_QueryInterface(ID3D11GeometryShader *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11GeometryShader)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11GeometryShader_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10GeometryShader)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         ID3D10GeometryShader_AddRef(&shader->ID3D10GeometryShader_iface);
//         *object = &shader->ID3D10GeometryShader_iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_geometry_shader_AddRef(ID3D11GeometryShader *iface)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//     ULONG refcount = InterlockedIncrement(&shader->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", shader, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(shader->device);
//         wined3d_shader_incref(shader->wined3d_shader);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_geometry_shader_Release(ID3D11GeometryShader *iface)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//     ULONG refcount = InterlockedDecrement(&shader->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", shader, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = shader->device;
//         wined3d_shader_decref(shader->wined3d_shader);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_geometry_shader_GetDevice(ID3D11GeometryShader *iface,
//         ID3D11Device **device)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)shader->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_geometry_shader_GetPrivateData(ID3D11GeometryShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_geometry_shader_SetPrivateData(ID3D11GeometryShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_geometry_shader_SetPrivateDataInterface(ID3D11GeometryShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D11GeometryShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D11GeometryShaderVtbl d3d11_geometry_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_geometry_shader_QueryInterface,
//     d3d11_geometry_shader_AddRef,
//     d3d11_geometry_shader_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_geometry_shader_GetDevice,
//     d3d11_geometry_shader_GetPrivateData,
//     d3d11_geometry_shader_SetPrivateData,
//     d3d11_geometry_shader_SetPrivateDataInterface,
// };
//
// /* ID3D10GeometryShader methods */
//
// static inline struct d3d_geometry_shader *impl_from_ID3D10GeometryShader(ID3D10GeometryShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_geometry_shader, ID3D10GeometryShader_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_geometry_shader_QueryInterface(ID3D10GeometryShader *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     return d3d11_geometry_shader_QueryInterface(&shader->ID3D11GeometryShader_iface, riid, object);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_geometry_shader_AddRef(ID3D10GeometryShader *iface)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_geometry_shader_AddRef(&shader->ID3D11GeometryShader_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_geometry_shader_Release(ID3D10GeometryShader *iface)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_geometry_shader_Release(&shader->ID3D11GeometryShader_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_geometry_shader_GetDevice(ID3D10GeometryShader *iface, ID3D10Device **device)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(shader->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_geometry_shader_GetPrivateData(ID3D10GeometryShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_geometry_shader_SetPrivateData(ID3D10GeometryShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_geometry_shader_SetPrivateDataInterface(ID3D10GeometryShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_geometry_shader *shader = impl_from_ID3D10GeometryShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D10GeometryShaderVtbl d3d10_geometry_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_geometry_shader_QueryInterface,
//     d3d10_geometry_shader_AddRef,
//     d3d10_geometry_shader_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_geometry_shader_GetDevice,
//     d3d10_geometry_shader_GetPrivateData,
//     d3d10_geometry_shader_SetPrivateData,
//     d3d10_geometry_shader_SetPrivateDataInterface,
// };
//
// static void STDMETHODCALLTYPE d3d_geometry_shader_wined3d_object_destroyed(void *parent)
// {
//     struct d3d_geometry_shader *shader = parent;
//
//     wined3d_private_store_cleanup(&shader->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_geometry_shader_wined3d_parent_ops =
// {
//     d3d_geometry_shader_wined3d_object_destroyed,
// };
//
// static HRESULT validate_stream_output_entries(const D3D11_SO_DECLARATION_ENTRY *entries, unsigned int entry_count,
//         const unsigned int *buffer_strides, unsigned int buffer_stride_count, D3D_FEATURE_LEVEL feature_level)
// {
//     unsigned int i, j;
//
//     for (i = 0; i < entry_count; ++i)
//     {
//         const D3D11_SO_DECLARATION_ENTRY *e = &entries[i];
//
//         TRACE("Stream: %u, semantic: %s, semantic idx: %u, start component: %u, "
//                 "component count %u, output slot %u.\n",
//                 e->Stream, debugstr_a(e->SemanticName), e->SemanticIndex,
//                 e->StartComponent, e->ComponentCount, e->OutputSlot);
//
//         if (e->Stream >= D3D11_SO_STREAM_COUNT)
//         {
//             WARN("Invalid stream %u.\n", e->Stream);
//             return E_INVALIDARG;
//         }
//         if (e->Stream && feature_level < D3D_FEATURE_LEVEL_11_0)
//         {
//             WARN("Invalid stream %u for feature level %#x.\n", e->Stream, feature_level);
//             return E_INVALIDARG;
//         }
//         if (e->Stream)
//         {
//             FIXME("Streams not implemented yet.\n");
//             return E_INVALIDARG;
//         }
//         if (e->OutputSlot >= D3D11_SO_BUFFER_SLOT_COUNT)
//         {
//             WARN("Invalid output slot %u.\n", e->OutputSlot);
//             return E_INVALIDARG;
//         }
//
//         if (!e->SemanticName)
//         {
//             if (e->SemanticIndex)
//             {
//                 WARN("Invalid semantic idx %u for stream output gap.\n", e->SemanticIndex);
//                 return E_INVALIDARG;
//             }
//             if (e->StartComponent || !e->ComponentCount)
//             {
//                 WARN("Invalid stream output gap %u-%u.\n", e->StartComponent, e->ComponentCount);
//                 return E_INVALIDARG;
//             }
//         }
//         else
//         {
//             if (e->StartComponent > 3 || e->ComponentCount > 4 || !e->ComponentCount
//                     || e->StartComponent + e->ComponentCount > 4)
//             {
//                 WARN("Invalid component range %u-%u.\n", e->StartComponent, e->ComponentCount);
//                 return E_INVALIDARG;
//             }
//         }
//     }
//
//     for (i = 0; i < entry_count; ++i)
//     {
//         const D3D11_SO_DECLARATION_ENTRY *e1 = &entries[i];
//         if (!e1->SemanticName) /* gap */
//             continue;
//
//         for (j = i + 1; j < entry_count; ++j)
//         {
//             const D3D11_SO_DECLARATION_ENTRY *e2 = &entries[j];
//             if (!e2->SemanticName) /* gap */
//                 continue;
//
//             if (e1->Stream == e2->Stream
//                     && !stricmp(e1->SemanticName, e2->SemanticName)
//                     && e1->SemanticIndex == e2->SemanticIndex
//                     && e1->StartComponent < e2->StartComponent + e2->ComponentCount
//                     && e1->StartComponent + e1->ComponentCount > e2->StartComponent)
//             {
//                 WARN("Stream output elements %u and %u overlap.\n", i, j);
//                 return E_INVALIDARG;
//             }
//         }
//     }
//
//     for (i = 0; i < D3D11_SO_STREAM_COUNT; ++i)
//     {
//         unsigned int current_stride[D3D11_SO_BUFFER_SLOT_COUNT] = {0};
//         unsigned int element_count[D3D11_SO_BUFFER_SLOT_COUNT] = {0};
//         unsigned int gap_count[D3D11_SO_BUFFER_SLOT_COUNT] = {0};
//
//         for (j = 0; j < entry_count; ++j)
//         {
//             const D3D11_SO_DECLARATION_ENTRY *e = &entries[j];
//
//             if (e->Stream != i)
//                 continue;
//             current_stride[e->OutputSlot] += 4 * e->ComponentCount;
//             ++element_count[e->OutputSlot];
//             if (!e->SemanticName)
//                 ++gap_count[e->OutputSlot];
//         }
//
//         for (j = 0; j < D3D11_SO_BUFFER_SLOT_COUNT; ++j)
//         {
//             if (!element_count[j])
//                 continue;
//             if (element_count[j] == gap_count[j])
//             {
//                 WARN("Stream %u, output slot %u contains only gaps.\n", i, j);
//                 return E_INVALIDARG;
//             }
//             if (buffer_stride_count)
//             {
//                 if (buffer_stride_count <= j)
//                 {
//                     WARN("Buffer strides are required for all buffer slots.\n");
//                     return E_INVALIDARG;
//                 }
//                 if (buffer_strides[j] < current_stride[j] || buffer_strides[j] % 4)
//                 {
//                     WARN("Invalid stride %u for buffer slot %u.\n", buffer_strides[j], j);
//                     return E_INVALIDARG;
//                 }
//             }
//         }
//
//         if (!i && feature_level < D3D_FEATURE_LEVEL_11_0 && element_count[0] != entry_count)
//         {
//             for (j = 0; j < ARRAY_SIZE(element_count); ++j)
//             {
//                 if (element_count[j] > 1)
//                 {
//                     WARN("Only one element per output slot is allowed.\n");
//                     return E_INVALIDARG;
//                 }
//             }
//         }
//     }
//
//     return S_OK;
// }
//
// static HRESULT d3d_geometry_shader_init(struct d3d_geometry_shader *shader,
//         struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         const D3D11_SO_DECLARATION_ENTRY *so_entries, unsigned int so_entry_count,
//         const unsigned int *buffer_strides, unsigned int buffer_stride_count,
//         unsigned int rasterizer_stream)
// {
//     struct wined3d_stream_output_desc so_desc;
//     struct wined3d_shader_desc desc;
//     unsigned int i;
//     HRESULT hr;
//
//     if (so_entry_count > D3D11_SO_STREAM_COUNT * D3D11_SO_OUTPUT_COMPONENT_COUNT)
//     {
//         WARN("Entry count %u is greater than %u.\n",
//                 so_entry_count, D3D11_SO_STREAM_COUNT * D3D11_SO_OUTPUT_COMPONENT_COUNT);
//         return E_INVALIDARG;
//     }
//     if (so_entries && !so_entry_count)
//     {
//         WARN("Invalid SO entry count %u.\n", so_entry_count);
//         return E_INVALIDARG;
//     }
//     if (rasterizer_stream != D3D11_SO_NO_RASTERIZED_STREAM && rasterizer_stream >= D3D11_SO_STREAM_COUNT)
//     {
//         WARN("Invalid rasterizer stream %u.\n", rasterizer_stream);
//         return E_INVALIDARG;
//     }
//     if (device->state->feature_level < D3D_FEATURE_LEVEL_11_0)
//     {
//         if (rasterizer_stream)
//         {
//             WARN("Invalid rasterizer stream %u for feature level %#x.\n",
//                     rasterizer_stream, device->state->feature_level);
//             return E_INVALIDARG;
//         }
//         if (buffer_stride_count && buffer_stride_count != 1)
//         {
//             WARN("Invalid buffer stride count %u for feature level %#x.\n",
//                     buffer_stride_count, device->state->feature_level);
//             return E_INVALIDARG;
//         }
//     }
//
//     if (FAILED(hr = validate_stream_output_entries(so_entries, so_entry_count,
//             buffer_strides, buffer_stride_count, device->state->feature_level)))
//         return hr;
//
//     desc.byte_code = byte_code;
//     desc.byte_code_size = byte_code_length;
//
//     memset(&so_desc, 0, sizeof(so_desc));
//     if (so_entries)
//     {
//         so_desc.elements = (const struct wined3d_stream_output_element *)so_entries;
//         so_desc.element_count = so_entry_count;
//         for (i = 0; i < min(buffer_stride_count, ARRAY_SIZE(so_desc.buffer_strides)); ++i)
//             so_desc.buffer_strides[i] = buffer_strides[i];
//         so_desc.buffer_stride_count = buffer_stride_count;
//         so_desc.rasterizer_stream_idx = rasterizer_stream;
//     }
//
//     shader->ID3D11GeometryShader_iface.lpVtbl = &d3d11_geometry_shader_vtbl;
//     shader->ID3D10GeometryShader_iface.lpVtbl = &d3d10_geometry_shader_vtbl;
//     shader->refcount = 1;
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&shader->private_store);
//
//     if (FAILED(hr = wined3d_shader_create_gs(device->wined3d_device, &desc, so_entries ? &so_desc : NULL,
//             shader, &d3d_geometry_shader_wined3d_parent_ops, &shader->wined3d_shader)))
//     {
//         WARN("Failed to create wined3d geometry shader, hr %#lx.\n", hr);
//         wined3d_private_store_cleanup(&shader->private_store);
//         wined3d_mutex_unlock();
//         return E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(shader->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_geometry_shader_create(struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         const D3D11_SO_DECLARATION_ENTRY *so_entries, unsigned int so_entry_count,
//         const unsigned int *buffer_strides, unsigned int buffer_stride_count, unsigned int rasterizer_stream,
//         struct d3d_geometry_shader **shader)
// {
//     struct d3d_geometry_shader *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_geometry_shader_init(object, device, byte_code, byte_code_length,
//             so_entries, so_entry_count, buffer_strides, buffer_stride_count, rasterizer_stream)))
//     {
//         WARN("Failed to initialise geometry shader, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created geometry shader %p.\n", object);
//     *shader = object;
//
//     return S_OK;
// }
//
// struct d3d_geometry_shader *unsafe_impl_from_ID3D11GeometryShader(ID3D11GeometryShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_geometry_shader_vtbl);
//
//     return impl_from_ID3D11GeometryShader(iface);
// }
//
// struct d3d_geometry_shader *unsafe_impl_from_ID3D10GeometryShader(ID3D10GeometryShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d10_geometry_shader_vtbl);
//
//     return impl_from_ID3D10GeometryShader(iface);
// }
//
// /* ID3D11PixelShader methods */
//
// static inline struct d3d_pixel_shader *impl_from_ID3D11PixelShader(ID3D11PixelShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_pixel_shader, ID3D11PixelShader_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_pixel_shader_QueryInterface(ID3D11PixelShader *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11PixelShader)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11PixelShader_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10PixelShader)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         IUnknown_AddRef(&shader->ID3D10PixelShader_iface);
//         *object = &shader->ID3D10PixelShader_iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_pixel_shader_AddRef(ID3D11PixelShader *iface)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//     ULONG refcount = InterlockedIncrement(&shader->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", shader, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(shader->device);
//         wined3d_shader_incref(shader->wined3d_shader);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_pixel_shader_Release(ID3D11PixelShader *iface)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//     ULONG refcount = InterlockedDecrement(&shader->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", shader, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = shader->device;
//         wined3d_shader_decref(shader->wined3d_shader);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_pixel_shader_GetDevice(ID3D11PixelShader *iface,
//         ID3D11Device **device)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)shader->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_pixel_shader_GetPrivateData(ID3D11PixelShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_pixel_shader_SetPrivateData(ID3D11PixelShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_pixel_shader_SetPrivateDataInterface(ID3D11PixelShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D11PixelShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D11PixelShaderVtbl d3d11_pixel_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_pixel_shader_QueryInterface,
//     d3d11_pixel_shader_AddRef,
//     d3d11_pixel_shader_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_pixel_shader_GetDevice,
//     d3d11_pixel_shader_GetPrivateData,
//     d3d11_pixel_shader_SetPrivateData,
//     d3d11_pixel_shader_SetPrivateDataInterface,
// };
//
// /* ID3D10PixelShader methods */
//
// static inline struct d3d_pixel_shader *impl_from_ID3D10PixelShader(ID3D10PixelShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_pixel_shader, ID3D10PixelShader_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_pixel_shader_QueryInterface(ID3D10PixelShader *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     return d3d11_pixel_shader_QueryInterface(&shader->ID3D11PixelShader_iface, riid, object);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_pixel_shader_AddRef(ID3D10PixelShader *iface)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_pixel_shader_AddRef(&shader->ID3D11PixelShader_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_pixel_shader_Release(ID3D10PixelShader *iface)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_pixel_shader_Release(&shader->ID3D11PixelShader_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_pixel_shader_GetDevice(ID3D10PixelShader *iface, ID3D10Device **device)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(shader->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_pixel_shader_GetPrivateData(ID3D10PixelShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_pixel_shader_SetPrivateData(ID3D10PixelShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_pixel_shader_SetPrivateDataInterface(ID3D10PixelShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_pixel_shader *shader = impl_from_ID3D10PixelShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D10PixelShaderVtbl d3d10_pixel_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_pixel_shader_QueryInterface,
//     d3d10_pixel_shader_AddRef,
//     d3d10_pixel_shader_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_pixel_shader_GetDevice,
//     d3d10_pixel_shader_GetPrivateData,
//     d3d10_pixel_shader_SetPrivateData,
//     d3d10_pixel_shader_SetPrivateDataInterface,
// };
//
// static void STDMETHODCALLTYPE d3d_pixel_shader_wined3d_object_destroyed(void *parent)
// {
//     struct d3d_pixel_shader *shader = parent;
//
//     wined3d_private_store_cleanup(&shader->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_pixel_shader_wined3d_parent_ops =
// {
//     d3d_pixel_shader_wined3d_object_destroyed,
// };
//
// static HRESULT d3d_pixel_shader_init(struct d3d_pixel_shader *shader, struct d3d_device *device,
//         const void *byte_code, SIZE_T byte_code_length)
// {
//     struct wined3d_shader_desc desc;
//     HRESULT hr;
//
//     shader->ID3D11PixelShader_iface.lpVtbl = &d3d11_pixel_shader_vtbl;
//     shader->ID3D10PixelShader_iface.lpVtbl = &d3d10_pixel_shader_vtbl;
//     shader->refcount = 1;
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&shader->private_store);
//
//     desc.byte_code = byte_code;
//     desc.byte_code_size = byte_code_length;
//     if (FAILED(hr = wined3d_shader_create_ps(device->wined3d_device, &desc, shader,
//             &d3d_pixel_shader_wined3d_parent_ops, &shader->wined3d_shader)))
//     {
//         WARN("Failed to create wined3d pixel shader, hr %#lx.\n", hr);
//         wined3d_private_store_cleanup(&shader->private_store);
//         wined3d_mutex_unlock();
//         return E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(shader->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_pixel_shader_create(struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         struct d3d_pixel_shader **shader)
// {
//     struct d3d_pixel_shader *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_pixel_shader_init(object, device, byte_code, byte_code_length)))
//     {
//         WARN("Failed to initialise pixel shader, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created pixel shader %p.\n", object);
//     *shader = object;
//
//     return S_OK;
// }
//
// struct d3d_pixel_shader *unsafe_impl_from_ID3D11PixelShader(ID3D11PixelShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_pixel_shader_vtbl);
//
//     return impl_from_ID3D11PixelShader(iface);
// }
//
// struct d3d_pixel_shader *unsafe_impl_from_ID3D10PixelShader(ID3D10PixelShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d10_pixel_shader_vtbl);
//
//     return impl_from_ID3D10PixelShader(iface);
// }
//
// /* ID3D11ComputeShader methods */
//
// static inline struct d3d11_compute_shader *impl_from_ID3D11ComputeShader(ID3D11ComputeShader *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_compute_shader, ID3D11ComputeShader_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_compute_shader_QueryInterface(ID3D11ComputeShader *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11ComputeShader)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11ComputeShader_AddRef(*object = iface);
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_compute_shader_AddRef(ID3D11ComputeShader *iface)
// {
//     struct d3d11_compute_shader *shader = impl_from_ID3D11ComputeShader(iface);
//     ULONG refcount = InterlockedIncrement(&shader->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", shader, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(shader->device);
//         wined3d_shader_incref(shader->wined3d_shader);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_compute_shader_Release(ID3D11ComputeShader *iface)
// {
//     struct d3d11_compute_shader *shader = impl_from_ID3D11ComputeShader(iface);
//     ULONG refcount = InterlockedDecrement(&shader->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", shader, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = shader->device;
//         wined3d_shader_decref(shader->wined3d_shader);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_compute_shader_GetDevice(ID3D11ComputeShader *iface,
//         ID3D11Device **device)
// {
//     struct d3d11_compute_shader *shader = impl_from_ID3D11ComputeShader(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device_AddRef(*device = (ID3D11Device *)shader->device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_compute_shader_GetPrivateData(ID3D11ComputeShader *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d11_compute_shader *shader = impl_from_ID3D11ComputeShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_compute_shader_SetPrivateData(ID3D11ComputeShader *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d11_compute_shader *shader = impl_from_ID3D11ComputeShader(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&shader->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_compute_shader_SetPrivateDataInterface(ID3D11ComputeShader *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_compute_shader *shader = impl_from_ID3D11ComputeShader(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&shader->private_store, guid, data);
// }
//
// static const struct ID3D11ComputeShaderVtbl d3d11_compute_shader_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_compute_shader_QueryInterface,
//     d3d11_compute_shader_AddRef,
//     d3d11_compute_shader_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_compute_shader_GetDevice,
//     d3d11_compute_shader_GetPrivateData,
//     d3d11_compute_shader_SetPrivateData,
//     d3d11_compute_shader_SetPrivateDataInterface,
// };
//
// static void STDMETHODCALLTYPE d3d11_compute_shader_wined3d_object_destroyed(void *parent)
// {
//     struct d3d11_compute_shader *shader = parent;
//
//     wined3d_private_store_cleanup(&shader->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d11_compute_shader_wined3d_parent_ops =
// {
//     d3d11_compute_shader_wined3d_object_destroyed,
// };
//
// static HRESULT d3d11_compute_shader_init(struct d3d11_compute_shader *shader, struct d3d_device *device,
//         const void *byte_code, SIZE_T byte_code_length)
// {
//     struct wined3d_shader_desc desc;
//     HRESULT hr;
//
//     shader->ID3D11ComputeShader_iface.lpVtbl = &d3d11_compute_shader_vtbl;
//     shader->refcount = 1;
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&shader->private_store);
//
//     desc.byte_code = byte_code;
//     desc.byte_code_size = byte_code_length;
//     if (FAILED(hr = wined3d_shader_create_cs(device->wined3d_device, &desc, shader,
//             &d3d11_compute_shader_wined3d_parent_ops, &shader->wined3d_shader)))
//     {
//         WARN("Failed to create wined3d compute shader, hr %#lx.\n", hr);
//         wined3d_private_store_cleanup(&shader->private_store);
//         wined3d_mutex_unlock();
//         return E_INVALIDARG;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(shader->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d11_compute_shader_create(struct d3d_device *device, const void *byte_code, SIZE_T byte_code_length,
//         struct d3d11_compute_shader **shader)
// {
//     struct d3d11_compute_shader *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d11_compute_shader_init(object, device, byte_code, byte_code_length)))
//     {
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created compute shader %p.\n", object);
//     *shader = object;
//
//     return S_OK;
// }
//
// struct d3d11_compute_shader *unsafe_impl_from_ID3D11ComputeShader(ID3D11ComputeShader *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_compute_shader_vtbl);
//
//     return impl_from_ID3D11ComputeShader(iface);
// }
//
// /* ID3D11ClassLinkage methods */
//
// static inline struct d3d11_class_linkage *impl_from_ID3D11ClassLinkage(ID3D11ClassLinkage *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_class_linkage, ID3D11ClassLinkage_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_class_linkage_QueryInterface(ID3D11ClassLinkage *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11ClassLinkage)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11ClassLinkage_AddRef(*object = iface);
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_class_linkage_AddRef(ID3D11ClassLinkage *iface)
// {
//     struct d3d11_class_linkage *class_linkage = impl_from_ID3D11ClassLinkage(iface);
//     ULONG refcount = InterlockedIncrement(&class_linkage->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", class_linkage, refcount);
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_class_linkage_Release(ID3D11ClassLinkage *iface)
// {
//     struct d3d11_class_linkage *class_linkage = impl_from_ID3D11ClassLinkage(iface);
//     ULONG refcount = InterlockedDecrement(&class_linkage->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", class_linkage, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = class_linkage->device;
//
//         wined3d_private_store_cleanup(&class_linkage->private_store);
//         free(class_linkage);
//
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_class_linkage_GetDevice(ID3D11ClassLinkage *iface,
//         ID3D11Device **device)
// {
//     struct d3d11_class_linkage *class_linkage = impl_from_ID3D11ClassLinkage(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device_AddRef(*device = (ID3D11Device *)class_linkage->device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_class_linkage_GetPrivateData(ID3D11ClassLinkage *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d11_class_linkage *class_linkage = impl_from_ID3D11ClassLinkage(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&class_linkage->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_class_linkage_SetPrivateData(ID3D11ClassLinkage *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d11_class_linkage *class_linkage = impl_from_ID3D11ClassLinkage(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&class_linkage->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_class_linkage_SetPrivateDataInterface(ID3D11ClassLinkage *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_class_linkage *class_linkage = impl_from_ID3D11ClassLinkage(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&class_linkage->private_store, guid, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_class_linkage_GetClassInstance(ID3D11ClassLinkage *iface,
//         const char *instance_name, UINT instance_index, ID3D11ClassInstance **class_instance)
// {
//     FIXME("iface %p, instance_name %s, instance_index %u, class_instance %p stub!\n",
//             iface, debugstr_a(instance_name), instance_index, class_instance);
//
//     return E_NOTIMPL;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_class_linkage_CreateClassInstance(ID3D11ClassLinkage *iface,
//         const char *type_name, UINT cb_offset, UINT cb_vector_offset, UINT texture_offset,
//         UINT sampler_offset, ID3D11ClassInstance **class_instance)
// {
//     FIXME("iface %p, type_name %s, cb_offset %u, cb_vector_offset %u, texture_offset %u, "
//             "sampler_offset %u, class_instance %p stub!\n",
//             iface, debugstr_a(type_name), cb_offset, cb_vector_offset, texture_offset,
//             sampler_offset, class_instance);
//
//     return E_NOTIMPL;
// }
//
// static const struct ID3D11ClassLinkageVtbl d3d11_class_linkage_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_class_linkage_QueryInterface,
//     d3d11_class_linkage_AddRef,
//     d3d11_class_linkage_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_class_linkage_GetDevice,
//     d3d11_class_linkage_GetPrivateData,
//     d3d11_class_linkage_SetPrivateData,
//     d3d11_class_linkage_SetPrivateDataInterface,
//     /* ID3D11ClassLinkage methods */
//     d3d11_class_linkage_GetClassInstance,
//     d3d11_class_linkage_CreateClassInstance,
// };
//
// HRESULT d3d11_class_linkage_create(struct d3d_device *device, struct d3d11_class_linkage **class_linkage)
// {
//     struct d3d11_class_linkage *object;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     object->ID3D11ClassLinkage_iface.lpVtbl = &d3d11_class_linkage_vtbl;
//     object->refcount = 1;
//     wined3d_private_store_init(&object->private_store);
//
//     ID3D11Device2_AddRef(object->device = &device->ID3D11Device2_iface);
//
//     TRACE("Created class linkage %p.\n", object);
//     *class_linkage = object;
//
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
