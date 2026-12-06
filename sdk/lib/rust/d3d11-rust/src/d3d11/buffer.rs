// rustconv-assembly: whole-tu
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d3d_buffer_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_buffer_wined3d_object_released,
        ),
    }
};

// No file-scope declarations to emit: the WINE_DEFAULT_DEBUG_CHANNEL macro, the two COM vtable tables, and d3d_buffer_wined3d_parent_ops are all skipped by the rules above.
unsafe extern "C" fn impl_from_ID3D11Buffer(iface: *mut ID3D11Buffer) -> *mut d3d_buffer {
    CONTAINING_RECORD!(iface, d3d_buffer, ID3D11Buffer_iface)
}

unsafe extern "system" fn d3d11_buffer_QueryInterface(iface: *mut ID3D11Buffer, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    let mut hr: HRESULT;

    if IsEqualGUID!(riid, &raw const IID_ID3D11Buffer)
        || IsEqualGUID!(riid, &raw const IID_ID3D11Resource)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        ID3D11Buffer_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_ID3D10Buffer)
        || IsEqualGUID!(riid, &raw const IID_ID3D10Resource)
        || IsEqualGUID!(riid, &raw const IID_ID3D10DeviceChild)
    {
        ID3D10Buffer_AddRef(core::ptr::addr_of_mut!((*buffer).ID3D10Buffer_iface));
        *out = core::ptr::addr_of_mut!((*buffer).ID3D10Buffer_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    hr = IUnknown_QueryInterface((*buffer).dxgi_resource, riid, out);
    if hr < 0 {
        WARN!("%s not implemented, returning %#lx.\n", debugstr_guid(riid), hr);
        *out = core::ptr::null_mut();
    }

    hr
}

unsafe extern "system" fn d3d11_buffer_AddRef(iface: *mut ID3D11Buffer) -> ULONG {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*buffer).refcount) as *mut _) as ULONG;

    if refcount == 1 {
        ID3D11Device2_AddRef((*buffer).device);
        wined3d_buffer_incref((*buffer).wined3d_buffer);
    }

    refcount
}

unsafe extern "system" fn d3d11_buffer_Release(iface: *mut ID3D11Buffer) -> ULONG {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*buffer).refcount).cast()) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device2 = (*buffer).device;

        wined3d_buffer_decref((*buffer).wined3d_buffer);
        ID3D11Device2_Release(device);
    }

    refcount
}

unsafe extern "system" fn d3d11_buffer_GetDevice(iface: *mut ID3D11Buffer, device: *mut *mut ID3D11Device) {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    *device = (*buffer).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_buffer_GetPrivateData(
    iface: *mut ID3D11Buffer,
    guid: REFGUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    let mut dxgi_resource: *mut IDXGIResource = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface(
        (*buffer).dxgi_resource,
        &raw const IID_IDXGIResource,
        &raw mut dxgi_resource as *mut *mut core::ffi::c_void,
    );
    if hr >= 0 {
        hr = IDXGIResource_GetPrivateData(dxgi_resource, guid, data_size, data);
        IDXGIResource_Release(dxgi_resource);
    }

    hr
}

unsafe extern "system" fn d3d11_buffer_SetPrivateData(iface: *mut ID3D11Buffer, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    let mut dxgi_resource: *mut IDXGIResource = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface((*buffer).dxgi_resource, core::ptr::addr_of!(IID_IDXGIResource), core::ptr::addr_of_mut!(dxgi_resource) as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IDXGIResource_SetPrivateData(dxgi_resource, guid, data_size, data);
        IDXGIResource_Release(dxgi_resource);
    }

    return hr;
}

unsafe extern "system" fn d3d11_buffer_SetPrivateDataInterface(iface: *mut ID3D11Buffer, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);
    let mut dxgi_resource: *mut IDXGIResource = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IUnknown_QueryInterface((*buffer).dxgi_resource, &raw const IID_IDXGIResource, &raw mut dxgi_resource as *mut *mut core::ffi::c_void);
    if hr >= 0 {
        hr = IDXGIResource_SetPrivateDataInterface(dxgi_resource, guid, data);
        IDXGIResource_Release(dxgi_resource);
    }

    hr
}

unsafe extern "system" fn d3d11_buffer_GetType(iface: *mut ID3D11Buffer, resource_dimension: *mut D3D11_RESOURCE_DIMENSION) {
    *resource_dimension = D3D11_RESOURCE_DIMENSION_BUFFER;
}
unsafe extern "system" fn d3d11_buffer_SetEvictionPriority(
    iface: *mut ID3D11Buffer,
    eviction_priority: UINT,
) {
    FIXME!("iface %p, eviction_priority %#x stub!\n", iface, eviction_priority);
}
unsafe extern "system" fn d3d11_buffer_GetEvictionPriority(iface: *mut ID3D11Buffer) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}
unsafe extern "system" fn d3d11_buffer_GetDesc(iface: *mut ID3D11Buffer, desc: *mut D3D11_BUFFER_DESC) {
    let buffer: *mut d3d_buffer = impl_from_ID3D11Buffer(iface);

    *desc = (*buffer).desc;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11Buffer(iface: *mut ID3D11Buffer) -> *mut d3d_buffer {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl == &raw const d3d11_buffer_vtbl) as core::ffi::c_int);
    (iface as *mut u8).sub(core::mem::offset_of!(d3d_buffer, ID3D11Buffer_iface)) as *mut d3d_buffer
}
unsafe extern "C" fn impl_from_ID3D10Buffer(iface: *mut ID3D10Buffer) -> *mut d3d_buffer {
    CONTAINING_RECORD!(iface, d3d_buffer, ID3D10Buffer_iface)
}

unsafe extern "system" fn d3d10_buffer_QueryInterface(iface: *mut ID3D10Buffer, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    return d3d11_buffer_QueryInterface(&raw mut (*buffer).ID3D11Buffer_iface, riid, out);
}

unsafe extern "system" fn d3d10_buffer_AddRef(iface: *mut ID3D10Buffer) -> ULONG {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    d3d11_buffer_AddRef(core::ptr::addr_of_mut!((*buffer).ID3D11Buffer_iface))
}

unsafe extern "system" fn d3d10_buffer_Release(iface: *mut ID3D10Buffer) -> ULONG {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);

    return d3d11_buffer_Release(core::ptr::addr_of_mut!((*buffer).ID3D11Buffer_iface));
}

unsafe extern "system" fn d3d10_buffer_GetDevice(iface: *mut ID3D10Buffer, device: *mut *mut ID3D10Device) {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);

    ID3D11Device2_QueryInterface(
        (*buffer).device,
        &raw const IID_ID3D10Device,
        device as *mut *mut core::ffi::c_void,
    );
}

unsafe extern "system" fn d3d10_buffer_GetPrivateData(
    iface: *mut ID3D10Buffer,
    guid: REFGUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return d3d11_buffer_GetPrivateData(
        &raw mut (*buffer).ID3D11Buffer_iface,
        guid,
        data_size,
        data,
    );
}

unsafe extern "system" fn d3d10_buffer_SetPrivateData(iface: *mut ID3D10Buffer, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    return d3d11_buffer_SetPrivateData(core::ptr::addr_of_mut!((*buffer).ID3D11Buffer_iface), guid, data_size, data);
}

unsafe extern "system" fn d3d10_buffer_SetPrivateDataInterface(iface: *mut ID3D10Buffer, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    WINE_TRACE!("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data);
    d3d11_buffer_SetPrivateDataInterface(core::ptr::addr_of_mut!((*buffer).ID3D11Buffer_iface), guid, data)
}

unsafe extern "system" fn d3d10_buffer_GetType(iface: *mut ID3D10Buffer, resource_dimension: *mut D3D10_RESOURCE_DIMENSION) {
    *resource_dimension = D3D10_RESOURCE_DIMENSION_BUFFER;
}
unsafe extern "system" fn d3d10_buffer_SetEvictionPriority(
    iface: *mut ID3D10Buffer,
    eviction_priority: UINT,
) {
    FIXME!("iface %p, eviction_priority %u stub!\n", iface, eviction_priority);
}
unsafe extern "system" fn d3d10_buffer_GetEvictionPriority(iface: *mut ID3D10Buffer) -> UINT {
    FIXME!("iface %p stub!\n", iface);
    0
}

unsafe extern "system" fn d3d10_buffer_Map(
    iface: *mut ID3D10Buffer,
    map_type: D3D10_MAP,
    map_flags: UINT,
    data: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    let mut wined3d_map_desc: wined3d_map_desc = wined3d_map_desc {
        row_pitch: 0,
        slice_pitch: 0,
        data: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut hr: HRESULT = 0;
    WINE_TRACE!("iface %p, map_type %u, map_flags %#x, data %p.\n", iface, map_type as core::ffi::c_uint, map_flags, data);
    if map_flags != 0 {
        WINE_FIXME!("Ignoring map_flags %#x.\n", map_flags);
    }
    hr = wined3d_resource_map(
        wined3d_buffer_get_resource((*buffer).wined3d_buffer),
        0,
        &raw mut wined3d_map_desc,
        core::ptr::null::<wined3d_box>(),
        wined3d_map_flags_from_d3d10_map_type(map_type) as uint32_t,
    );
    *data = wined3d_map_desc.data;
    return hr;
}

unsafe extern "system" fn d3d10_buffer_Unmap(iface: *mut ID3D10Buffer) {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    wined3d_resource_unmap(wined3d_buffer_get_resource((*buffer).wined3d_buffer), 0);
}

unsafe extern "system" fn d3d10_buffer_GetDesc(iface: *mut ID3D10Buffer, desc: *mut D3D10_BUFFER_DESC) {
    let buffer: *mut d3d_buffer = impl_from_ID3D10Buffer(iface);
    let d3d11_desc: *const D3D11_BUFFER_DESC = core::ptr::addr_of!((*buffer).desc);

    (*desc).ByteWidth = (*d3d11_desc).ByteWidth;
    (*desc).Usage = d3d10_usage_from_d3d11_usage((*d3d11_desc).Usage as D3D11_USAGE) as D3D10_USAGE;
    (*desc).BindFlags = d3d10_bind_flags_from_d3d11_bind_flags((*d3d11_desc).BindFlags);
    (*desc).CPUAccessFlags = d3d10_cpu_access_flags_from_d3d11_cpu_access_flags((*d3d11_desc).CPUAccessFlags);
    (*desc).MiscFlags = d3d10_resource_misc_flags_from_d3d11_resource_misc_flags((*d3d11_desc).MiscFlags);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10Buffer(iface: *mut ID3D10Buffer) -> *mut d3d_buffer {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == core::ptr::addr_of!(d3d10_buffer_vtbl) as *const _);
    (iface as *mut u8).sub(core::mem::offset_of!(d3d_buffer, ID3D10Buffer_iface)) as *mut d3d_buffer
}

unsafe extern "system" fn d3d_buffer_wined3d_object_released(parent: *mut core::ffi::c_void) {
    let buffer: *mut d3d_buffer = parent as *mut d3d_buffer;
    if !(*buffer).dxgi_resource.is_null() {
        IUnknown_Release((*buffer).dxgi_resource);
    }
    free(parent);
}
unsafe extern "C" fn validate_buffer_desc(
    desc: *mut D3D11_BUFFER_DESC,
    feature_level: D3D_FEATURE_LEVEL,
) -> BOOL {
    if validate_d3d11_resource_access_flags(
        D3D11_RESOURCE_DIMENSION_BUFFER,
        (*desc).Usage,
        (*desc).BindFlags,
        (*desc).CPUAccessFlags,
        feature_level,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    if ((*desc).MiscFlags & D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS) != 0 {
        if ((*desc).MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED) != 0 {
            WARN!(b"Raw and structure buffers are mutually exclusive.\n\0".as_ptr() as PCHAR);
            return (FALSE) as BOOL;
        }
        if ((*desc).BindFlags & (D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_UNORDERED_ACCESS)) == 0 {
            WARN!(
                b"Invalid bind flags %#x for raw buffer.\n\0".as_ptr() as PCHAR,
                (*desc).BindFlags,
            );
            return (FALSE) as BOOL;
        }
    }

    if ((*desc).MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED) != 0 {
        if (*desc).StructureByteStride == 0
            || ((*desc).StructureByteStride % 4) != 0
        {
            WARN!(
                b"Invalid structure byte stride %u.\n\0".as_ptr() as PCHAR,
                (*desc).StructureByteStride,
            );
            return (FALSE) as BOOL;
        }
        if ((*desc).ByteWidth % (*desc).StructureByteStride) != 0 {
            WARN!(
                b"Byte width %u is not divisible by structure byte stride %u.\n\0".as_ptr()
                    as PCHAR,
                (*desc).ByteWidth,
                (*desc).StructureByteStride,
            );
            return (FALSE) as BOOL;
        }
    } else {
        (*desc).StructureByteStride = 0;
    }

    if ((*desc).MiscFlags & D3D11_RESOURCE_MISC_GENERATE_MIPS) != 0 {
        WARN!(b"Buffer with the D3D11_RESOURCE_MISC_GENERATE_MIPS flag.\n\0".as_ptr() as PCHAR);
        return (FALSE) as BOOL;
    }

    (TRUE as i32)
}
unsafe extern "C" fn d3d_buffer_init(
    buffer: *mut d3d_buffer,
    device: *mut d3d_device,
    desc: *const D3D11_BUFFER_DESC,
    data: *const D3D11_SUBRESOURCE_DATA,
) -> HRESULT {
    let mut wined3d_desc: wined3d_buffer_desc = wined3d_buffer_desc {
        byte_width: 0,
        usage: 0,
        bind_flags: 0,
        access: 0,
        misc_flags: 0,
        structure_byte_stride: 0,
    };
    let mut hr: HRESULT = 0;

    (*buffer).ID3D11Buffer_iface.lpVtbl = &raw const d3d11_buffer_vtbl as *const ID3D11BufferVtbl;
    (*buffer).ID3D10Buffer_iface.lpVtbl = &raw const d3d10_buffer_vtbl as *const ID3D10BufferVtbl;
    (*buffer).refcount = 1 as LONG;
    (*buffer).desc = *desc;

    if validate_buffer_desc(&raw mut (*buffer).desc, (*(*device).state).feature_level) == 0 {
        return E_INVALIDARG;
    }

    wined3d_desc.byte_width = (*buffer).desc.ByteWidth as ::core::ffi::c_uint;
    wined3d_desc.usage =
        wined3d_usage_from_d3d11((*buffer).desc.Usage as D3D11_USAGE) as ::core::ffi::c_uint;
    wined3d_desc.bind_flags =
        wined3d_bind_flags_from_d3d11((*buffer).desc.BindFlags, (*buffer).desc.MiscFlags);
    wined3d_desc.access =
        wined3d_access_from_d3d11((*buffer).desc.Usage, (*buffer).desc.CPUAccessFlags);
    wined3d_desc.misc_flags = (*buffer).desc.MiscFlags as ::core::ffi::c_uint;
    wined3d_desc.structure_byte_stride = (*buffer).desc.StructureByteStride as ::core::ffi::c_uint;

    wined3d_mutex_lock();

    hr = wined3d_buffer_create(
        (*device).wined3d_device,
        &raw mut wined3d_desc,
        data as *const wined3d_sub_resource_data,
        buffer as *mut ::core::ffi::c_void,
        &raw const d3d_buffer_wined3d_parent_ops,
        &raw mut (*buffer).wined3d_buffer,
    );
    if hr < 0 {
        WARN!(
            b"Failed to create wined3d buffer, hr %#lx.\n\0".as_ptr() as *const ::core::ffi::c_char,
            hr,
        );
        wined3d_mutex_unlock();
        return hr;
    }

    hr = d3d_device_create_dxgi_resource(
        &raw mut (*device).ID3D10Device1_iface as *mut IUnknown,
        wined3d_buffer_get_resource((*buffer).wined3d_buffer),
        &raw mut (*buffer).ID3D10Buffer_iface as *mut IUnknown,
        (FALSE) as BOOL,
        &raw mut (*buffer).dxgi_resource,
    );
    if hr < 0 {
        ERR!(
            b"Failed to create DXGI resource, returning %#.lx\n\0".as_ptr() as *const ::core::ffi::c_char,
            hr,
        );
        wined3d_buffer_decref((*buffer).wined3d_buffer);
        wined3d_mutex_unlock();
        return hr;
    }

    wined3d_mutex_unlock();

    (*buffer).device = &raw mut (*device).ID3D11Device2_iface;
    ID3D11Device2_AddRef((*buffer).device);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_buffer_create(device: *mut d3d_device, desc: *const D3D11_BUFFER_DESC, data: *const D3D11_SUBRESOURCE_DATA, buffer: *mut *mut d3d_buffer) -> HRESULT {
    let mut object: *mut d3d_buffer = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d_buffer>() as size_t) as _) as *mut d3d_buffer;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_buffer_init(object, device, desc, data);
    if hr < 0 {
        WARN!(b"Failed to initialise buffer, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char, hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *buffer = object;

    S_OK
}

// COM vtable tables — generated from buffer.c by vtbl_gen.py
/// buffer.c:195 `static const ID3D11BufferVtbl d3d11_buffer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_buffer_vtbl: ID3D11BufferVtbl = ID3D11BufferVtbl {
    QueryInterface: Some(d3d11_buffer_QueryInterface),
    AddRef: Some(d3d11_buffer_AddRef),
    Release: Some(d3d11_buffer_Release),
    GetDevice: Some(d3d11_buffer_GetDevice),
    GetPrivateData: Some(d3d11_buffer_GetPrivateData),
    SetPrivateData: Some(d3d11_buffer_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_buffer_SetPrivateDataInterface),
    GetType: Some(d3d11_buffer_GetType),
    SetEvictionPriority: Some(d3d11_buffer_SetEvictionPriority),
    GetEvictionPriority: Some(d3d11_buffer_GetEvictionPriority),
    GetDesc: Some(d3d11_buffer_GetDesc),
};

/// buffer.c:365 `static const ID3D10BufferVtbl d3d10_buffer_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_buffer_vtbl: ID3D10BufferVtbl = ID3D10BufferVtbl {
    QueryInterface: Some(d3d10_buffer_QueryInterface),
    AddRef: Some(d3d10_buffer_AddRef),
    Release: Some(d3d10_buffer_Release),
    GetDevice: Some(d3d10_buffer_GetDevice),
    GetPrivateData: Some(d3d10_buffer_GetPrivateData),
    SetPrivateData: Some(d3d10_buffer_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_buffer_SetPrivateDataInterface),
    GetType: Some(d3d10_buffer_GetType),
    SetEvictionPriority: Some(d3d10_buffer_SetEvictionPriority),
    GetEvictionPriority: Some(d3d10_buffer_GetEvictionPriority),
    Map: Some(d3d10_buffer_Map),
    Unmap: Some(d3d10_buffer_Unmap),
    GetDesc: Some(d3d10_buffer_GetDesc),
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
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3d11);
//
// /* ID3D11Buffer methods */
//
// static inline struct d3d_buffer *impl_from_ID3D11Buffer(ID3D11Buffer *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_buffer, ID3D11Buffer_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_buffer_QueryInterface(ID3D11Buffer *iface, REFIID riid, void **out)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//     HRESULT hr;
//
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     if (IsEqualGUID(riid, &IID_ID3D11Buffer)
//             || IsEqualGUID(riid, &IID_ID3D11Resource)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11Buffer_AddRef(iface);
//         *out = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10Buffer)
//             || IsEqualGUID(riid, &IID_ID3D10Resource)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         ID3D10Buffer_AddRef(&buffer->ID3D10Buffer_iface);
//         *out = &buffer->ID3D10Buffer_iface;
//         return S_OK;
//     }
//
//     if (FAILED(hr = IUnknown_QueryInterface(buffer->dxgi_resource, riid, out)))
//     {
//         WARN("%s not implemented, returning %#lx.\n", debugstr_guid(riid), hr);
//         *out = NULL;
//     }
//
//     return hr;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_buffer_AddRef(ID3D11Buffer *iface)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//     ULONG refcount = InterlockedIncrement(&buffer->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", buffer, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(buffer->device);
//         wined3d_buffer_incref(buffer->wined3d_buffer);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_buffer_Release(ID3D11Buffer *iface)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//     ULONG refcount = InterlockedDecrement(&buffer->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", buffer, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = buffer->device;
//
//         wined3d_buffer_decref(buffer->wined3d_buffer);
//         /* Release the device last, it may cause the wined3d device to be
//          * destroyed. */
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_buffer_GetDevice(ID3D11Buffer *iface, ID3D11Device **device)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)buffer->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_buffer_GetPrivateData(ID3D11Buffer *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//     IDXGIResource *dxgi_resource;
//     HRESULT hr;
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     if (SUCCEEDED(hr = IUnknown_QueryInterface(buffer->dxgi_resource, &IID_IDXGIResource, (void **)&dxgi_resource)))
//     {
//         hr = IDXGIResource_GetPrivateData(dxgi_resource, guid, data_size, data);
//         IDXGIResource_Release(dxgi_resource);
//     }
//
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_buffer_SetPrivateData(ID3D11Buffer *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//     IDXGIResource *dxgi_resource;
//     HRESULT hr;
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     if (SUCCEEDED(hr = IUnknown_QueryInterface(buffer->dxgi_resource, &IID_IDXGIResource, (void **)&dxgi_resource)))
//     {
//         hr = IDXGIResource_SetPrivateData(dxgi_resource, guid, data_size, data);
//         IDXGIResource_Release(dxgi_resource);
//     }
//
//     return hr;
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_buffer_SetPrivateDataInterface(ID3D11Buffer *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//     IDXGIResource *dxgi_resource;
//     HRESULT hr;
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     if (SUCCEEDED(hr = IUnknown_QueryInterface(buffer->dxgi_resource, &IID_IDXGIResource, (void **)&dxgi_resource)))
//     {
//         hr = IDXGIResource_SetPrivateDataInterface(dxgi_resource, guid, data);
//         IDXGIResource_Release(dxgi_resource);
//     }
//
//     return hr;
// }
//
// static void STDMETHODCALLTYPE d3d11_buffer_GetType(ID3D11Buffer *iface,
//         D3D11_RESOURCE_DIMENSION *resource_dimension)
// {
//     TRACE("iface %p, resource_dimension %p.\n", iface, resource_dimension);
//
//     *resource_dimension = D3D11_RESOURCE_DIMENSION_BUFFER;
// }
//
// static void STDMETHODCALLTYPE d3d11_buffer_SetEvictionPriority(ID3D11Buffer *iface, UINT eviction_priority)
// {
//     FIXME("iface %p, eviction_priority %#x stub!\n", iface, eviction_priority);
// }
//
// static UINT STDMETHODCALLTYPE d3d11_buffer_GetEvictionPriority(ID3D11Buffer *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0;
// }
//
// static void STDMETHODCALLTYPE d3d11_buffer_GetDesc(ID3D11Buffer *iface, D3D11_BUFFER_DESC *desc)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D11Buffer(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     *desc = buffer->desc;
// }
//
// static const struct ID3D11BufferVtbl d3d11_buffer_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_buffer_QueryInterface,
//     d3d11_buffer_AddRef,
//     d3d11_buffer_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_buffer_GetDevice,
//     d3d11_buffer_GetPrivateData,
//     d3d11_buffer_SetPrivateData,
//     d3d11_buffer_SetPrivateDataInterface,
//     /* ID3D11Resource methods */
//     d3d11_buffer_GetType,
//     d3d11_buffer_SetEvictionPriority,
//     d3d11_buffer_GetEvictionPriority,
//     /* ID3D11Buffer methods */
//     d3d11_buffer_GetDesc,
// };
//
// struct d3d_buffer *unsafe_impl_from_ID3D11Buffer(ID3D11Buffer *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_buffer_vtbl);
//     return CONTAINING_RECORD(iface, struct d3d_buffer, ID3D11Buffer_iface);
// }
//
// /* ID3D10Buffer methods */
//
// static inline struct d3d_buffer *impl_from_ID3D10Buffer(ID3D10Buffer *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_buffer, ID3D10Buffer_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_buffer_QueryInterface(ID3D10Buffer *iface, REFIID riid, void **out)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p, riid %s, out %p.\n", iface, debugstr_guid(riid), out);
//
//     return d3d11_buffer_QueryInterface(&buffer->ID3D11Buffer_iface, riid, out);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_buffer_AddRef(ID3D10Buffer *iface)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_buffer_AddRef(&buffer->ID3D11Buffer_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_buffer_Release(ID3D10Buffer *iface)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_buffer_Release(&buffer->ID3D11Buffer_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_buffer_GetDevice(ID3D10Buffer *iface, ID3D10Device **device)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(buffer->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_buffer_GetPrivateData(ID3D10Buffer *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d11_buffer_GetPrivateData(&buffer->ID3D11Buffer_iface, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_buffer_SetPrivateData(ID3D10Buffer *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d11_buffer_SetPrivateData(&buffer->ID3D11Buffer_iface, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_buffer_SetPrivateDataInterface(ID3D10Buffer *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d11_buffer_SetPrivateDataInterface(&buffer->ID3D11Buffer_iface, guid, data);
// }
//
// /* ID3D10Resource methods */
//
// static void STDMETHODCALLTYPE d3d10_buffer_GetType(ID3D10Buffer *iface, D3D10_RESOURCE_DIMENSION *resource_dimension)
// {
//     TRACE("iface %p, resource_dimension %p\n", iface, resource_dimension);
//
//     *resource_dimension = D3D10_RESOURCE_DIMENSION_BUFFER;
// }
//
// static void STDMETHODCALLTYPE d3d10_buffer_SetEvictionPriority(ID3D10Buffer *iface, UINT eviction_priority)
// {
//     FIXME("iface %p, eviction_priority %u stub!\n", iface, eviction_priority);
// }
//
// static UINT STDMETHODCALLTYPE d3d10_buffer_GetEvictionPriority(ID3D10Buffer *iface)
// {
//     FIXME("iface %p stub!\n", iface);
//
//     return 0;
// }
//
// /* ID3D10Buffer methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_buffer_Map(ID3D10Buffer *iface, D3D10_MAP map_type, UINT map_flags, void **data)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//     struct wined3d_map_desc wined3d_map_desc;
//     HRESULT hr;
//
//     TRACE("iface %p, map_type %u, map_flags %#x, data %p.\n", iface, map_type, map_flags, data);
//
//     if (map_flags)
//         FIXME("Ignoring map_flags %#x.\n", map_flags);
//
//     hr = wined3d_resource_map(wined3d_buffer_get_resource(buffer->wined3d_buffer), 0,
//             &wined3d_map_desc, NULL, wined3d_map_flags_from_d3d10_map_type(map_type));
//     *data = wined3d_map_desc.data;
//
//     return hr;
// }
//
// static void STDMETHODCALLTYPE d3d10_buffer_Unmap(ID3D10Buffer *iface)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     wined3d_resource_unmap(wined3d_buffer_get_resource(buffer->wined3d_buffer), 0);
// }
//
// static void STDMETHODCALLTYPE d3d10_buffer_GetDesc(ID3D10Buffer *iface, D3D10_BUFFER_DESC *desc)
// {
//     struct d3d_buffer *buffer = impl_from_ID3D10Buffer(iface);
//     const D3D11_BUFFER_DESC *d3d11_desc = &buffer->desc;
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     desc->ByteWidth = d3d11_desc->ByteWidth;
//     desc->Usage = d3d10_usage_from_d3d11_usage(d3d11_desc->Usage);
//     desc->BindFlags = d3d10_bind_flags_from_d3d11_bind_flags(d3d11_desc->BindFlags);
//     desc->CPUAccessFlags = d3d10_cpu_access_flags_from_d3d11_cpu_access_flags(d3d11_desc->CPUAccessFlags);
//     desc->MiscFlags = d3d10_resource_misc_flags_from_d3d11_resource_misc_flags(d3d11_desc->MiscFlags);
// }
//
// static const struct ID3D10BufferVtbl d3d10_buffer_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_buffer_QueryInterface,
//     d3d10_buffer_AddRef,
//     d3d10_buffer_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_buffer_GetDevice,
//     d3d10_buffer_GetPrivateData,
//     d3d10_buffer_SetPrivateData,
//     d3d10_buffer_SetPrivateDataInterface,
//     /* ID3D10Resource methods */
//     d3d10_buffer_GetType,
//     d3d10_buffer_SetEvictionPriority,
//     d3d10_buffer_GetEvictionPriority,
//     /* ID3D10Buffer methods */
//     d3d10_buffer_Map,
//     d3d10_buffer_Unmap,
//     d3d10_buffer_GetDesc,
// };
//
// struct d3d_buffer *unsafe_impl_from_ID3D10Buffer(ID3D10Buffer *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d10_buffer_vtbl);
//     return CONTAINING_RECORD(iface, struct d3d_buffer, ID3D10Buffer_iface);
// }
//
// static void STDMETHODCALLTYPE d3d_buffer_wined3d_object_released(void *parent)
// {
//     struct d3d_buffer *buffer = parent;
//
//     if (buffer->dxgi_resource) IUnknown_Release(buffer->dxgi_resource);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_buffer_wined3d_parent_ops =
// {
//     d3d_buffer_wined3d_object_released,
// };
//
// static BOOL validate_buffer_desc(D3D11_BUFFER_DESC *desc, D3D_FEATURE_LEVEL feature_level)
// {
//     if (!validate_d3d11_resource_access_flags(D3D11_RESOURCE_DIMENSION_BUFFER,
//             desc->Usage, desc->BindFlags, desc->CPUAccessFlags, feature_level))
//         return FALSE;
//
//     if (desc->MiscFlags & D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS)
//     {
//         if (desc->MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED)
//         {
//             WARN("Raw and structure buffers are mutually exclusive.\n");
//             return FALSE;
//         }
//         if (!(desc->BindFlags & (D3D11_BIND_SHADER_RESOURCE | D3D11_BIND_UNORDERED_ACCESS)))
//         {
//             WARN("Invalid bind flags %#x for raw buffer.\n", desc->BindFlags);
//             return FALSE;
//         }
//     }
//
//     if (desc->MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED)
//     {
//         if (!desc->StructureByteStride || desc->StructureByteStride % 4)
//         {
//             WARN("Invalid structure byte stride %u.\n", desc->StructureByteStride);
//             return FALSE;
//         }
//         if (desc->ByteWidth % desc->StructureByteStride)
//         {
//             WARN("Byte width %u is not divisible by structure byte stride %u.\n",
//                     desc->ByteWidth, desc->StructureByteStride);
//             return FALSE;
//         }
//     }
//     else
//     {
//         desc->StructureByteStride = 0;
//     }
//
//     if (desc->MiscFlags & D3D11_RESOURCE_MISC_GENERATE_MIPS)
//     {
//         WARN("Buffer with the D3D11_RESOURCE_MISC_GENERATE_MIPS flag.\n");
//         return FALSE;
//     }
//
//     return TRUE;
// }
//
// static HRESULT d3d_buffer_init(struct d3d_buffer *buffer, struct d3d_device *device,
//         const D3D11_BUFFER_DESC *desc, const D3D11_SUBRESOURCE_DATA *data)
// {
//     struct wined3d_buffer_desc wined3d_desc;
//     HRESULT hr;
//
//     buffer->ID3D11Buffer_iface.lpVtbl = &d3d11_buffer_vtbl;
//     buffer->ID3D10Buffer_iface.lpVtbl = &d3d10_buffer_vtbl;
//     buffer->refcount = 1;
//     buffer->desc = *desc;
//
//     if (!validate_buffer_desc(&buffer->desc, device->state->feature_level))
//         return E_INVALIDARG;
//
//     wined3d_desc.byte_width = buffer->desc.ByteWidth;
//     wined3d_desc.usage = wined3d_usage_from_d3d11(buffer->desc.Usage);
//     wined3d_desc.bind_flags = wined3d_bind_flags_from_d3d11(buffer->desc.BindFlags, buffer->desc.MiscFlags);
//     wined3d_desc.access = wined3d_access_from_d3d11(buffer->desc.Usage, buffer->desc.CPUAccessFlags);
//     wined3d_desc.misc_flags = buffer->desc.MiscFlags;
//     wined3d_desc.structure_byte_stride = buffer->desc.StructureByteStride;
//
//     wined3d_mutex_lock();
//
//     if (FAILED(hr = wined3d_buffer_create(device->wined3d_device, &wined3d_desc,
//             (const struct wined3d_sub_resource_data *)data, buffer,
//             &d3d_buffer_wined3d_parent_ops, &buffer->wined3d_buffer)))
//     {
//         WARN("Failed to create wined3d buffer, hr %#lx.\n", hr);
//         wined3d_mutex_unlock();
//         return hr;
//     }
//
//     hr = d3d_device_create_dxgi_resource((IUnknown *)&device->ID3D10Device1_iface,
//             wined3d_buffer_get_resource(buffer->wined3d_buffer), (IUnknown *)&buffer->ID3D10Buffer_iface,
//             FALSE, &buffer->dxgi_resource);
//     if (FAILED(hr))
//     {
//         ERR("Failed to create DXGI resource, returning %#.lx\n", hr);
//         wined3d_buffer_decref(buffer->wined3d_buffer);
//         wined3d_mutex_unlock();
//         return hr;
//     }
//     wined3d_mutex_unlock();
//
//     ID3D11Device2_AddRef(buffer->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_buffer_create(struct d3d_device *device, const D3D11_BUFFER_DESC *desc,
//         const D3D11_SUBRESOURCE_DATA *data, struct d3d_buffer **buffer)
// {
//     struct d3d_buffer *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_buffer_init(object, device, desc, data)))
//     {
//         WARN("Failed to initialise buffer, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created buffer %p.\n", object);
//     *buffer = object;
//
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
