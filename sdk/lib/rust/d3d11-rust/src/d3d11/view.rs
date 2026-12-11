// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3d11::utils::d3d_get_private_data;
use crate::d3d11::utils::d3d_set_private_data;
use crate::d3d11::utils::d3d_set_private_data_interface;
use crate::d3d11::texture::unsafe_impl_from_ID3D11Texture1D;
use crate::d3d11::texture::unsafe_impl_from_ID3D11Texture2D;
use crate::d3d11::texture::unsafe_impl_from_ID3D11Texture3D;
use crate::d3d11::utils::wined3d_resource_from_d3d11_resource;
use crate::d3d11::utils::wined3dformat_from_dxgi_format;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)

static mut d3d_depth_stencil_view_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_depth_stencil_view_wined3d_object_destroyed,
        ),
    }
};

static mut d3d_render_target_view_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_render_target_view_wined3d_object_destroyed,
        ),
    }
};

static mut d3d_shader_resource_view_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d_shader_resource_view_wined3d_object_destroyed,
        ),
    }
};

static mut d3d11_unordered_access_view_wined3d_parent_ops: wined3d_parent_ops = unsafe {
    wined3d_parent_ops {
        wined3d_object_destroyed: Some(
            d3d11_unordered_access_view_wined3d_object_destroyed,
        ),
    }
};
unsafe extern "C" fn get_resource_properties(
    resource: *mut ID3D11Resource,
    dimension: *mut D3D11_RESOURCE_DIMENSION,
    format: *mut DXGI_FORMAT,
    miplevel_count: *mut core::ffi::c_uint,
    layer_count: *mut core::ffi::c_uint,
) -> HRESULT {
    ID3D11Resource_GetType(resource, dimension);
    match *dimension {
        D3D11_RESOURCE_DIMENSION_BUFFER => return S_OK,
        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            let texture: *const d3d_texture1d = unsafe_impl_from_ID3D11Texture1D(resource as *mut ID3D11Texture1D);
            if texture.is_null() {
                ERR!(b"Cannot get implementation from ID3D11Texture1D.\n\0".as_ptr() as PCHAR);
                return E_FAIL;
            }
            *format = (*texture).desc.Format;
            if !miplevel_count.is_null() {
                *miplevel_count = (*texture).desc.MipLevels;
            }
            *layer_count = (*texture).desc.ArraySize;
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            let texture: *const d3d_texture2d = unsafe_impl_from_ID3D11Texture2D(resource as *mut ID3D11Texture2D);
            if texture.is_null() {
                ERR!(b"Cannot get implementation from ID3D11Texture2D.\n\0".as_ptr() as PCHAR);
                return E_FAIL;
            }
            *format = (*texture).desc.Format;
            if !miplevel_count.is_null() {
                *miplevel_count = (*texture).desc.MipLevels;
            }
            *layer_count = (*texture).desc.ArraySize;
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE3D => {
            let texture: *const d3d_texture3d = unsafe_impl_from_ID3D11Texture3D(resource as *mut ID3D11Texture3D);
            if texture.is_null() {
                ERR!(b"Cannot get implementation from ID3D11Texture3D.\n\0".as_ptr() as PCHAR);
                return E_FAIL;
            }
            *format = (*texture).desc.Format;
            if !miplevel_count.is_null() {
                *miplevel_count = (*texture).desc.MipLevels;
            }
            *layer_count = (*texture).desc.Depth;
        }
        _ => {
            WARN!(b"Invalid resource dimension %#x.\n\0".as_ptr() as PCHAR, *dimension);
            return E_INVALIDARG;
        }
    }
    return S_OK;
}
unsafe extern "C" fn set_dsv_desc_from_resource(desc: *mut D3D11_DEPTH_STENCIL_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = core::mem::zeroed();

    ID3D11Resource_GetType(resource, &mut dimension);

    (*desc).Flags = 0;

    match dimension {
        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            let mut texture_desc: D3D11_TEXTURE1D_DESC = core::mem::zeroed();
            let mut texture: *mut ID3D11Texture1D = core::ptr::null_mut();

            if (ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture1D, core::ptr::addr_of_mut!(texture) as *mut *mut core::ffi::c_void)) < 0 {
                ERR!(b"Resource of type TEXTURE1D doesn't implement ID3D11Texture1D.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture1D_GetDesc(texture, &mut texture_desc);
            ID3D11Texture1D_Release(texture);

            (*desc).Format = texture_desc.Format;
            if texture_desc.ArraySize == 1 {
                (*desc).ViewDimension = D3D11_DSV_DIMENSION_TEXTURE1D;
                (*desc).__bindgen_anon_1.Texture1D.MipSlice = 0;
            } else {
                (*desc).ViewDimension = D3D11_DSV_DIMENSION_TEXTURE1DARRAY;
                (*desc).__bindgen_anon_1.Texture1DArray.MipSlice = 0;
                (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice = 0;
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize = texture_desc.ArraySize;
            }

            return S_OK;
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            let mut texture_desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
            let mut texture: *mut ID3D11Texture2D = core::ptr::null_mut();

            if (ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture2D, core::ptr::addr_of_mut!(texture) as *mut *mut core::ffi::c_void)) < 0 {
                ERR!(b"Resource of type TEXTURE2D doesn't implement ID3D11Texture2D.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture2D_GetDesc(texture, &mut texture_desc);
            ID3D11Texture2D_Release(texture);

            (*desc).Format = texture_desc.Format;
            if texture_desc.ArraySize == 1 {
                if texture_desc.SampleDesc.Count == 1 {
                    (*desc).ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2D;
                    (*desc).__bindgen_anon_1.Texture2D.MipSlice = 0;
                } else {
                    (*desc).ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2DMS;
                }
            } else {
                if texture_desc.SampleDesc.Count == 1 {
                    (*desc).ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2DARRAY;
                    (*desc).__bindgen_anon_1.Texture2DArray.MipSlice = 0;
                    (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice = 0;
                    (*desc).__bindgen_anon_1.Texture2DArray.ArraySize = texture_desc.ArraySize;
                } else {
                    (*desc).ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY;
                    (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice = 0;
                    (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize = texture_desc.ArraySize;
                }
            }

            return S_OK;
        }

        D3D11_RESOURCE_DIMENSION_BUFFER | D3D11_RESOURCE_DIMENSION_TEXTURE3D | _ => {
            WARN!(b"Invalid resource dimension %#x.\n\0".as_ptr() as PCHAR, dimension as UINT);
            return E_INVALIDARG;
        }
    }
}
unsafe extern "C" fn normalize_dsv_desc(desc: *mut D3D11_DEPTH_STENCIL_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = 0 as _;
    let mut layer_count: u32 = 0;
    let mut format: DXGI_FORMAT = 0 as _;
    let mut hr: HRESULT;

    hr = get_resource_properties(resource, &mut dimension, &mut format, core::ptr::null_mut(), &mut layer_count);
    if hr < 0 {
        return hr;
    }
    match dimension as u32 {
        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            if (*desc).ViewDimension as u32 != D3D11_DSV_DIMENSION_TEXTURE1D
                && (*desc).ViewDimension as u32 != D3D11_DSV_DIMENSION_TEXTURE1DARRAY
            {
                WARN!("Incompatible dimensions %#x, %#x.\n", dimension, (*desc).ViewDimension);
                return E_INVALIDARG;
            }
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            if (*desc).ViewDimension as u32 != D3D11_DSV_DIMENSION_TEXTURE2D
                && (*desc).ViewDimension as u32 != D3D11_DSV_DIMENSION_TEXTURE2DARRAY
                && (*desc).ViewDimension as u32 != D3D11_DSV_DIMENSION_TEXTURE2DMS
                && (*desc).ViewDimension as u32 != D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY
            {
                WARN!("Incompatible dimensions %#x, %#x.\n", dimension, (*desc).ViewDimension);
                return E_INVALIDARG;
            }
        }
        D3D11_RESOURCE_DIMENSION_BUFFER | D3D11_RESOURCE_DIMENSION_TEXTURE3D | _ => {
            WARN!("Invalid resource dimension %#x.\n", dimension);
            return E_INVALIDARG;
        }
    }

    if (*desc).Format == DXGI_FORMAT_UNKNOWN {
        (*desc).Format = format;
    }

    match (*desc).ViewDimension as u32 {
        D3D11_DSV_DIMENSION_TEXTURE1DARRAY => {
            if (*desc).__bindgen_anon_1.Texture1DArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize =
                    layer_count - (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice;
            }
        }
        D3D11_DSV_DIMENSION_TEXTURE2DARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize =
                    layer_count - (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice;
            }
        }
        D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize =
                    layer_count - (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice;
            }
        }
        _ => {}
    }

    S_OK
}
unsafe extern "C" fn set_rtv_desc_from_resource(desc: *mut D3D11_RENDER_TARGET_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    ID3D11Resource_GetType(resource, &raw mut dimension);

    match dimension as ::core::ffi::c_uint {
        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            let mut texture: *mut ID3D11Texture1D = core::ptr::null_mut();
            let mut texture_desc: D3D11_TEXTURE1D_DESC = core::mem::zeroed();

            hr = ID3D11Resource_QueryInterface(resource, &raw const IID_ID3D11Texture1D, &raw mut texture as *mut *mut ::core::ffi::c_void);
            if hr < 0 {
                ERR!(b"Resource of type TEXTURE1D doesn't implement ID3D11Texture1D?\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture1D_GetDesc(texture, &raw mut texture_desc);
            ID3D11Texture1D_Release(texture);

            (*desc).Format = texture_desc.Format;
            if texture_desc.ArraySize == 1 {
                (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE1D;
                (*desc).__bindgen_anon_1.Texture1D.MipSlice = 0;
            } else {
                (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE1DARRAY;
                (*desc).__bindgen_anon_1.Texture1DArray.MipSlice = 0;
                (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice = 0;
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize = texture_desc.ArraySize;
            }

            return S_OK;
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            let mut texture: *mut ID3D11Texture2D = core::ptr::null_mut();
            let mut texture_desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();

            hr = ID3D11Resource_QueryInterface(resource, &raw const IID_ID3D11Texture2D, &raw mut texture as *mut *mut ::core::ffi::c_void);
            if hr < 0 {
                ERR!(b"Resource of type TEXTURE2D doesn't implement ID3D11Texture2D?\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture2D_GetDesc(texture, &raw mut texture_desc);
            ID3D11Texture2D_Release(texture);

            (*desc).Format = texture_desc.Format;
            if texture_desc.ArraySize == 1 {
                if texture_desc.SampleDesc.Count == 1 {
                    (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2D;
                    (*desc).__bindgen_anon_1.Texture2D.MipSlice = 0;
                } else {
                    (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2DMS;
                }
            } else {
                if texture_desc.SampleDesc.Count == 1 {
                    (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2DARRAY;
                    (*desc).__bindgen_anon_1.Texture2DArray.MipSlice = 0;
                    (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice = 0;
                    (*desc).__bindgen_anon_1.Texture2DArray.ArraySize = texture_desc.ArraySize;
                } else {
                    (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY;
                    (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice = 0;
                    (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize = texture_desc.ArraySize;
                }
            }

            return S_OK;
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE3D => {
            let mut texture: *mut ID3D11Texture3D = core::ptr::null_mut();
            let mut texture_desc: D3D11_TEXTURE3D_DESC = core::mem::zeroed();

            hr = ID3D11Resource_QueryInterface(resource, &raw const IID_ID3D11Texture3D, &raw mut texture as *mut *mut ::core::ffi::c_void);
            if hr < 0 {
                ERR!(b"Resource of type TEXTURE3D doesn't implement ID3D11Texture3D?\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture3D_GetDesc(texture, &raw mut texture_desc);
            ID3D11Texture3D_Release(texture);

            (*desc).Format = texture_desc.Format;
            (*desc).ViewDimension = D3D11_RTV_DIMENSION_TEXTURE3D;
            (*desc).__bindgen_anon_1.Texture3D.MipSlice = 0;
            (*desc).__bindgen_anon_1.Texture3D.FirstWSlice = 0;
            (*desc).__bindgen_anon_1.Texture3D.WSize = texture_desc.Depth;

            return S_OK;
        }

        _ => {
            FIXME!(b"Unhandled resource dimension %#x.\n\0".as_ptr() as PCHAR, dimension as ::core::ffi::c_uint);
            return E_INVALIDARG;
        }
    }
}
unsafe extern "C" fn normalize_rtv_desc(
    desc: *mut D3D11_RENDER_TARGET_VIEW_DESC,
    resource: *mut ID3D11Resource,
) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = 0;
    let mut layer_count: ::core::ffi::c_uint = 0;
    let mut format: DXGI_FORMAT = 0;
    let mut hr: HRESULT = 0;

    hr = get_resource_properties(
        resource,
        &mut dimension,
        &mut format,
        core::ptr::null_mut(),
        &mut layer_count,
    );
    if hr < 0 {
        return hr;
    }

    match dimension as ::core::ffi::c_uint {
        D3D11_RESOURCE_DIMENSION_BUFFER => {
            if (*desc).ViewDimension as ::core::ffi::c_uint
                != (D3D11_RTV_DIMENSION_BUFFER as ::core::ffi::c_uint)
            {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension as ::core::ffi::c_uint,
                    (*desc).ViewDimension as ::core::ffi::c_uint,
                );
                return E_INVALIDARG;
            }
            return S_OK;
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            if (*desc).ViewDimension as ::core::ffi::c_uint
                != (D3D11_RTV_DIMENSION_TEXTURE1D as ::core::ffi::c_uint)
                && (*desc).ViewDimension as ::core::ffi::c_uint
                    != (D3D11_RTV_DIMENSION_TEXTURE1DARRAY as ::core::ffi::c_uint)
            {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension as ::core::ffi::c_uint,
                    (*desc).ViewDimension as ::core::ffi::c_uint,
                );
                return E_INVALIDARG;
            }
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            if (*desc).ViewDimension as ::core::ffi::c_uint
                != (D3D11_RTV_DIMENSION_TEXTURE2D as ::core::ffi::c_uint)
                && (*desc).ViewDimension as ::core::ffi::c_uint
                    != (D3D11_RTV_DIMENSION_TEXTURE2DARRAY as ::core::ffi::c_uint)
                && (*desc).ViewDimension as ::core::ffi::c_uint
                    != (D3D11_RTV_DIMENSION_TEXTURE2DMS as ::core::ffi::c_uint)
                && (*desc).ViewDimension as ::core::ffi::c_uint
                    != (D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY as ::core::ffi::c_uint)
            {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension as ::core::ffi::c_uint,
                    (*desc).ViewDimension as ::core::ffi::c_uint,
                );
                return E_INVALIDARG;
            }
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE3D => {
            if (*desc).ViewDimension as ::core::ffi::c_uint
                != (D3D11_RTV_DIMENSION_TEXTURE3D as ::core::ffi::c_uint)
            {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension as ::core::ffi::c_uint,
                    (*desc).ViewDimension as ::core::ffi::c_uint,
                );
                return E_INVALIDARG;
            }
        }

        _ => {
            WARN!(
                b"Invalid resource dimension %#x.\n\0".as_ptr() as PCHAR,
                dimension as ::core::ffi::c_uint,
            );
            return E_INVALIDARG;
        }
    }

    if (*desc).Format as ::core::ffi::c_uint
        == (DXGI_FORMAT_UNKNOWN as ::core::ffi::c_uint)
    {
        (*desc).Format = format;
    }

    match (*desc).ViewDimension as ::core::ffi::c_uint {
        D3D11_RTV_DIMENSION_TEXTURE1DARRAY => {
            if (*desc).__bindgen_anon_1.Texture1DArray.ArraySize
                == !(0 as ::core::ffi::c_uint)
                && (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize = (layer_count as UINT)
                    .wrapping_sub((*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice);
            }
        }

        D3D11_RTV_DIMENSION_TEXTURE2DARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DArray.ArraySize
                == !(0 as ::core::ffi::c_uint)
                && (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize = (layer_count as UINT)
                    .wrapping_sub((*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice);
            }
        }

        D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize
                == !(0 as ::core::ffi::c_uint)
                && (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize = (layer_count as UINT)
                    .wrapping_sub((*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice);
            }
        }

        D3D11_RTV_DIMENSION_TEXTURE3D => {
            layer_count = max!(
                1 as ::core::ffi::c_uint,
                layer_count >> (*desc).__bindgen_anon_1.Texture3D.MipSlice,
            );
            if (*desc).__bindgen_anon_1.Texture3D.WSize
                == !(0 as ::core::ffi::c_uint)
                && (*desc).__bindgen_anon_1.Texture3D.FirstWSlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture3D.WSize = (layer_count as UINT)
                    .wrapping_sub((*desc).__bindgen_anon_1.Texture3D.FirstWSlice);
            }
        }

        _ => {
        }
    }

    return S_OK;
}
unsafe extern "C" fn set_srv_desc_from_resource(desc: *mut D3D11_SHADER_RESOURCE_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = core::mem::zeroed();

    ID3D11Resource_GetType(resource, &mut dimension);

    if dimension as ::core::ffi::c_uint == D3D11_RESOURCE_DIMENSION_BUFFER {
        let mut buffer_desc: D3D11_BUFFER_DESC = core::mem::zeroed();
        let mut buffer: *mut ID3D11Buffer = core::ptr::null_mut();

        if (ID3D11Resource_QueryInterface(resource, &IID_ID3D11Buffer, &mut buffer as *mut _ as *mut *mut core::ffi::c_void)) < 0 {
            ERR!(b"Resource of type BUFFER doesn't implement ID3D11Buffer.\n\0".as_ptr() as PCHAR);
            return E_INVALIDARG;
        }

        ID3D11Buffer_GetDesc(buffer, &mut buffer_desc);
        ID3D11Buffer_Release(buffer);

        if buffer_desc.MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED != 0 {
            (*desc).Format = DXGI_FORMAT_UNKNOWN;
            (*desc).ViewDimension = D3D11_SRV_DIMENSION_BUFFER;
            (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_1.FirstElement = 0;
            (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_2.NumElements = buffer_desc.ByteWidth / buffer_desc.StructureByteStride;
            return S_OK;
        }

        return E_INVALIDARG;
    } else if dimension as ::core::ffi::c_uint == D3D11_RESOURCE_DIMENSION_TEXTURE1D {
        let mut texture_desc: D3D11_TEXTURE1D_DESC = core::mem::zeroed();
        let mut texture: *mut ID3D11Texture1D = core::ptr::null_mut();

        if (ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture1D, &mut texture as *mut _ as *mut *mut core::ffi::c_void)) < 0 {
            ERR!(b"Resource of type TEXTURE1D doesn't implement ID3D11Texture1D.\n\0".as_ptr() as PCHAR);
            return E_INVALIDARG;
        }

        ID3D11Texture1D_GetDesc(texture, &mut texture_desc);
        ID3D11Texture1D_Release(texture);

        (*desc).Format = texture_desc.Format;
        if texture_desc.ArraySize == 1 {
            (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE1D;
            (*desc).__bindgen_anon_1.Texture1D.MostDetailedMip = 0;
            (*desc).__bindgen_anon_1.Texture1D.MipLevels = texture_desc.MipLevels;
        } else {
            (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE1DARRAY;
            (*desc).__bindgen_anon_1.Texture1DArray.MostDetailedMip = 0;
            (*desc).__bindgen_anon_1.Texture1DArray.MipLevels = texture_desc.MipLevels;
            (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice = 0;
            (*desc).__bindgen_anon_1.Texture1DArray.ArraySize = texture_desc.ArraySize;
        }

        return S_OK;
    } else if dimension as ::core::ffi::c_uint == D3D11_RESOURCE_DIMENSION_TEXTURE2D {
        let mut texture_desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
        let mut texture: *mut ID3D11Texture2D = core::ptr::null_mut();

        if (ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture2D, &mut texture as *mut _ as *mut *mut core::ffi::c_void)) < 0 {
            ERR!(b"Resource of type TEXTURE2D doesn't implement ID3D11Texture2D.\n\0".as_ptr() as PCHAR);
            return E_INVALIDARG;
        }

        ID3D11Texture2D_GetDesc(texture, &mut texture_desc);
        ID3D11Texture2D_Release(texture);

        (*desc).Format = texture_desc.Format;
        if texture_desc.MiscFlags & D3D11_RESOURCE_MISC_TEXTURECUBE != 0 {
            if texture_desc.ArraySize >= 12 {
                (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURECUBEARRAY;
                (*desc).__bindgen_anon_1.TextureCubeArray.MostDetailedMip = 0;
                (*desc).__bindgen_anon_1.TextureCubeArray.MipLevels = texture_desc.MipLevels;
                (*desc).__bindgen_anon_1.TextureCubeArray.First2DArrayFace = 0;
                (*desc).__bindgen_anon_1.TextureCubeArray.NumCubes = texture_desc.ArraySize / 6;
            } else {
                (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURECUBE;
                (*desc).__bindgen_anon_1.TextureCube.MostDetailedMip = 0;
                (*desc).__bindgen_anon_1.TextureCube.MipLevels = texture_desc.MipLevels;
            }
        } else if texture_desc.ArraySize == 1 {
            if texture_desc.SampleDesc.Count == 1 {
                (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2D;
                (*desc).__bindgen_anon_1.Texture2D.MostDetailedMip = 0;
                (*desc).__bindgen_anon_1.Texture2D.MipLevels = texture_desc.MipLevels;
            } else {
                (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2DMS;
            }
        } else {
            if texture_desc.SampleDesc.Count == 1 {
                (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2DARRAY;
                (*desc).__bindgen_anon_1.Texture2DArray.MostDetailedMip = 0;
                (*desc).__bindgen_anon_1.Texture2DArray.MipLevels = texture_desc.MipLevels;
                (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice = 0;
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize = texture_desc.ArraySize;
            } else {
                (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY;
                (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice = 0;
                (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize = texture_desc.ArraySize;
            }
        }

        return S_OK;
    } else if dimension as ::core::ffi::c_uint == D3D11_RESOURCE_DIMENSION_TEXTURE3D {
        let mut texture_desc: D3D11_TEXTURE3D_DESC = core::mem::zeroed();
        let mut texture: *mut ID3D11Texture3D = core::ptr::null_mut();

        if (ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture3D, &mut texture as *mut _ as *mut *mut core::ffi::c_void)) < 0 {
            ERR!(b"Resource of type TEXTURE3D doesn't implement ID3D11Texture3D.\n\0".as_ptr() as PCHAR);
            return E_INVALIDARG;
        }

        ID3D11Texture3D_GetDesc(texture, &mut texture_desc);
        ID3D11Texture3D_Release(texture);

        (*desc).Format = texture_desc.Format;
        (*desc).ViewDimension = D3D11_SRV_DIMENSION_TEXTURE3D;
        (*desc).__bindgen_anon_1.Texture3D.MostDetailedMip = 0;
        (*desc).__bindgen_anon_1.Texture3D.MipLevels = texture_desc.MipLevels;

        return S_OK;
    } else {
        WARN!(b"Invalid resource dimension %#x.\n\0".as_ptr() as PCHAR, dimension as ::core::ffi::c_uint);
        return E_INVALIDARG;
    }
}
unsafe extern "C" fn normalize_srv_desc(desc: *mut D3D11_SHADER_RESOURCE_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut miplevel_count: UINT = 0;
    let mut layer_count: UINT = 0;
    let mut dimension: D3D11_RESOURCE_DIMENSION = 0;
    let mut format: DXGI_FORMAT = 0;
    let mut hr: HRESULT;

    hr = get_resource_properties(resource, &mut dimension, &mut format, &mut miplevel_count, &mut layer_count);
    if hr < 0 {
        return hr;
    }
    match dimension {
        D3D11_RESOURCE_DIMENSION_BUFFER => {
            if (*desc).ViewDimension != D3D11_SRV_DIMENSION_BUFFER
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_BUFFEREX
            {
                WARN!(b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR, dimension as UINT, (*desc).ViewDimension as UINT);
                return E_INVALIDARG;
            }
            if (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_2.NumElements == 0 {
                WARN!(b"Zero sized buffer view.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }
            return S_OK;
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            if (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE1D
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE1DARRAY
            {
                WARN!(b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR, dimension as UINT, (*desc).ViewDimension as UINT);
                return E_INVALIDARG;
            }
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            if (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2D
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2DARRAY
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2DMS
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURECUBE
                && (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
            {
                WARN!(b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR, dimension as UINT, (*desc).ViewDimension as UINT);
                return E_INVALIDARG;
            }
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE3D => {
            if (*desc).ViewDimension != D3D11_SRV_DIMENSION_TEXTURE3D {
                WARN!(b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR, dimension as UINT, (*desc).ViewDimension as UINT);
                return E_INVALIDARG;
            }
        }
        _ => {
            WARN!(b"Invalid resource dimension %#x.\n\0".as_ptr() as PCHAR, dimension as UINT);
            return E_INVALIDARG;
        }
    }

    if (*desc).Format == DXGI_FORMAT_UNKNOWN {
        (*desc).Format = format;
    }

    match (*desc).ViewDimension {
        D3D11_SRV_DIMENSION_TEXTURE1D => {
            if (*desc).__bindgen_anon_1.Texture1D.MipLevels == !0
                && (*desc).__bindgen_anon_1.Texture1D.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.Texture1D.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.Texture1D.MostDetailedMip;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURE1DARRAY => {
            if (*desc).__bindgen_anon_1.Texture1DArray.MipLevels == !0
                && (*desc).__bindgen_anon_1.Texture1DArray.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.Texture1DArray.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.Texture1DArray.MostDetailedMip;
            }
            if (*desc).__bindgen_anon_1.Texture1DArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice < miplevel_count
            {
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize = layer_count - (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURE2D => {
            if (*desc).__bindgen_anon_1.Texture2D.MipLevels == !0
                && (*desc).__bindgen_anon_1.Texture2D.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.Texture2D.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.Texture2D.MostDetailedMip;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURE2DARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DArray.MipLevels == !0
                && (*desc).__bindgen_anon_1.Texture2DArray.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.Texture2DArray.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.Texture2DArray.MostDetailedMip;
            }
            if (*desc).__bindgen_anon_1.Texture2DArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize = layer_count - (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize = layer_count - (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURE3D => {
            if (*desc).__bindgen_anon_1.Texture3D.MipLevels == !0
                && (*desc).__bindgen_anon_1.Texture3D.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.Texture3D.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.Texture3D.MostDetailedMip;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURECUBE => {
            if (*desc).__bindgen_anon_1.TextureCube.MipLevels == !0
                && (*desc).__bindgen_anon_1.TextureCube.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.TextureCube.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.TextureCube.MostDetailedMip;
            }
        }
        D3D11_SRV_DIMENSION_TEXTURECUBEARRAY => {
            if (*desc).__bindgen_anon_1.TextureCubeArray.MipLevels == !0
                && (*desc).__bindgen_anon_1.TextureCubeArray.MostDetailedMip < miplevel_count
            {
                (*desc).__bindgen_anon_1.TextureCubeArray.MipLevels = miplevel_count - (*desc).__bindgen_anon_1.TextureCubeArray.MostDetailedMip;
            }
            if (*desc).__bindgen_anon_1.TextureCubeArray.NumCubes == !0
                && (*desc).__bindgen_anon_1.TextureCubeArray.First2DArrayFace < layer_count
            {
                (*desc).__bindgen_anon_1.TextureCubeArray.NumCubes =
                    (layer_count - (*desc).__bindgen_anon_1.TextureCubeArray.First2DArrayFace) / 6;
            }
        }
        _ => {}
    }

    return S_OK;
}
unsafe extern "C" fn set_uav_desc_from_resource(desc: *mut D3D11_UNORDERED_ACCESS_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = core::mem::zeroed();

    ID3D11Resource_GetType(resource, &mut dimension);

    match dimension as ::core::ffi::c_uint {
        D3D11_RESOURCE_DIMENSION_BUFFER => {
            let mut buffer_desc: D3D11_BUFFER_DESC = core::mem::zeroed();
            let mut buffer: *mut ID3D11Buffer = core::ptr::null_mut();

            if (ID3D11Resource_QueryInterface(resource, core::ptr::addr_of!(IID_ID3D11Buffer), &mut buffer as *mut *mut ID3D11Buffer as *mut *mut core::ffi::c_void)) < 0 {
                ERR!(b"Resource of type BUFFER doesn't implement ID3D11Buffer.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Buffer_GetDesc(buffer, &mut buffer_desc);
            ID3D11Buffer_Release(buffer);

            if (buffer_desc.MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED) != 0 {
                (*desc).Format = DXGI_FORMAT_UNKNOWN;
                (*desc).ViewDimension = D3D11_UAV_DIMENSION_BUFFER;
                (*desc).__bindgen_anon_1.Buffer.FirstElement = 0;
                (*desc).__bindgen_anon_1.Buffer.NumElements = buffer_desc.ByteWidth / buffer_desc.StructureByteStride;
                (*desc).__bindgen_anon_1.Buffer.Flags = 0;
                return S_OK;
            }

            return E_INVALIDARG;
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            let mut texture_desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
            let mut texture: *mut ID3D11Texture2D = core::ptr::null_mut();

            if (ID3D11Resource_QueryInterface(resource, core::ptr::addr_of!(IID_ID3D11Texture2D), &mut texture as *mut *mut ID3D11Texture2D as *mut *mut core::ffi::c_void)) < 0 {
                ERR!(b"Resource of type TEXTURE2D doesn't implement ID3D11Texture2D.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture2D_GetDesc(texture, &mut texture_desc);
            ID3D11Texture2D_Release(texture);

            if texture_desc.SampleDesc.Count != 1 {
                WARN!(b"Trying to create view for multisample texture.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            (*desc).Format = texture_desc.Format;
            if texture_desc.ArraySize == 1 {
                (*desc).ViewDimension = D3D11_UAV_DIMENSION_TEXTURE2D;
                (*desc).__bindgen_anon_1.Texture2D.MipSlice = 0;
            } else {
                (*desc).ViewDimension = D3D11_UAV_DIMENSION_TEXTURE2DARRAY;
                (*desc).__bindgen_anon_1.Texture2DArray.MipSlice = 0;
                (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice = 0;
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize = texture_desc.ArraySize;
            }

            return S_OK;
        }

        D3D11_RESOURCE_DIMENSION_TEXTURE3D => {
            let mut texture_desc: D3D11_TEXTURE3D_DESC = core::mem::zeroed();
            let mut texture: *mut ID3D11Texture3D = core::ptr::null_mut();

            if (ID3D11Resource_QueryInterface(resource, core::ptr::addr_of!(IID_ID3D11Texture3D), &mut texture as *mut *mut ID3D11Texture3D as *mut *mut core::ffi::c_void)) < 0 {
                ERR!(b"Resource of type TEXTURE3D doesn't implement ID3D11Texture3D.\n\0".as_ptr() as PCHAR);
                return E_INVALIDARG;
            }

            ID3D11Texture3D_GetDesc(texture, &mut texture_desc);
            ID3D11Texture3D_Release(texture);

            (*desc).Format = texture_desc.Format;
            (*desc).ViewDimension = D3D11_UAV_DIMENSION_TEXTURE3D;
            (*desc).__bindgen_anon_1.Texture3D.MipSlice = 0;
            (*desc).__bindgen_anon_1.Texture3D.FirstWSlice = 0;
            (*desc).__bindgen_anon_1.Texture3D.WSize = texture_desc.Depth;

            return S_OK;
        }

        _ => {
            FIXME!(b"Unhandled resource dimension %#x.\n\0".as_ptr() as PCHAR, dimension as ::core::ffi::c_uint);
            return E_INVALIDARG;
        }
    }
}
unsafe extern "C" fn normalize_uav_desc(desc: *mut D3D11_UNORDERED_ACCESS_VIEW_DESC, resource: *mut ID3D11Resource) -> HRESULT {
    let mut dimension: D3D11_RESOURCE_DIMENSION = core::mem::zeroed();
    let mut layer_count: u32 = 0;
    let mut format: DXGI_FORMAT = core::mem::zeroed();
    let mut hr: HRESULT;
    hr = get_resource_properties(
        resource,
        &mut dimension,
        &mut format,
        core::ptr::null_mut(),
        &mut layer_count,
    );
    if hr < 0 {
        return hr;
    }
    match dimension {
        D3D11_RESOURCE_DIMENSION_BUFFER => {
            if (*desc).ViewDimension != D3D11_UAV_DIMENSION_BUFFER {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension,
                    (*desc).ViewDimension,
                );
                return E_INVALIDARG;
            }
            return S_OK;
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE1D => {
            if (*desc).ViewDimension != D3D11_UAV_DIMENSION_TEXTURE1D
                && (*desc).ViewDimension != D3D11_UAV_DIMENSION_TEXTURE1DARRAY
            {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension,
                    (*desc).ViewDimension,
                );
                return E_INVALIDARG;
            }
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE2D => {
            if (*desc).ViewDimension != D3D11_UAV_DIMENSION_TEXTURE2D
                && (*desc).ViewDimension != D3D11_UAV_DIMENSION_TEXTURE2DARRAY
            {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension,
                    (*desc).ViewDimension,
                );
                return E_INVALIDARG;
            }
        }
        D3D11_RESOURCE_DIMENSION_TEXTURE3D => {
            if (*desc).ViewDimension != D3D11_UAV_DIMENSION_TEXTURE3D {
                WARN!(
                    b"Incompatible dimensions %#x, %#x.\n\0".as_ptr() as PCHAR,
                    dimension,
                    (*desc).ViewDimension,
                );
                return E_INVALIDARG;
            }
        }
        _ => {
            WARN!(
                b"Invalid resource dimension %#x.\n\0".as_ptr() as PCHAR,
                dimension,
            );
            return E_INVALIDARG;
        }
    }

    if (*desc).Format == DXGI_FORMAT_UNKNOWN {
        (*desc).Format = format;
    }

    match (*desc).ViewDimension {
        D3D11_UAV_DIMENSION_TEXTURE1DARRAY => {
            if (*desc).__bindgen_anon_1.Texture1DArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize =
                    layer_count - (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice;
            }
        }
        D3D11_UAV_DIMENSION_TEXTURE2DARRAY => {
            if (*desc).__bindgen_anon_1.Texture2DArray.ArraySize == !0
                && (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize =
                    layer_count - (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice;
            }
        }
        D3D11_UAV_DIMENSION_TEXTURE3D => {
            layer_count = max!(
                1,
                layer_count >> (*desc).__bindgen_anon_1.Texture3D.MipSlice,
            );
            if (*desc).__bindgen_anon_1.Texture3D.WSize == !0
                && (*desc).__bindgen_anon_1.Texture3D.FirstWSlice < layer_count
            {
                (*desc).__bindgen_anon_1.Texture3D.WSize =
                    layer_count - (*desc).__bindgen_anon_1.Texture3D.FirstWSlice;
            }
        }
        _ => {}
    }

    return S_OK;
}
unsafe extern "C" fn impl_from_ID3D11DepthStencilView(iface: *mut ID3D11DepthStencilView) -> *mut d3d_depthstencil_view {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d_depthstencil_view, ID3D11DepthStencilView_iface)) as *mut d3d_depthstencil_view
}

unsafe extern "system" fn d3d11_depthstencil_view_QueryInterface(iface: *mut ID3D11DepthStencilView, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);
    if IsEqualGUID!(riid, &IID_ID3D11DepthStencilView)
        || IsEqualGUID!(riid, &IID_ID3D11View)
        || IsEqualGUID!(riid, &IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        ID3D11DepthStencilView_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }
    if IsEqualGUID!(riid, &IID_ID3D10DepthStencilView)
        || IsEqualGUID!(riid, &IID_ID3D10View)
        || IsEqualGUID!(riid, &IID_ID3D10DeviceChild)
    {
        ID3D10DepthStencilView_AddRef(&raw mut (*view).ID3D10DepthStencilView_iface);
        *object = &raw mut (*view).ID3D10DepthStencilView_iface as *mut core::ffi::c_void;
        return S_OK;
    }
    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));
    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d3d11_depthstencil_view_AddRef(iface: *mut ID3D11DepthStencilView) -> ULONG {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*view).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 1 {
        ID3D11Device5_AddRef((*view).device);
        wined3d_rendertarget_view_incref((*view).wined3d_view);
    }

    return refcount;
}
unsafe extern "system" fn d3d11_depthstencil_view_Release(iface: *mut ID3D11DepthStencilView) -> ULONG {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*view).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device5 = (*view).device;
        wined3d_rendertarget_view_decref((*view).wined3d_view);
        ID3D11Device5_Release(device);
    }

    refcount
}

unsafe extern "system" fn d3d11_depthstencil_view_GetDevice(iface: *mut ID3D11DepthStencilView, device: *mut *mut ID3D11Device) {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);

    *device = (*view).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_depthstencil_view_GetPrivateData(iface: *mut ID3D11DepthStencilView, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_depthstencil_view_SetPrivateData(iface: *mut ID3D11DepthStencilView, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_depthstencil_view_SetPrivateDataInterface(iface: *mut ID3D11DepthStencilView, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);
    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}
unsafe extern "system" fn d3d11_depthstencil_view_GetResource(iface: *mut ID3D11DepthStencilView, resource: *mut *mut ID3D11Resource) {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);
    *resource = (*view).resource;
    ID3D11Resource_AddRef(*resource);
}

unsafe extern "system" fn d3d11_depthstencil_view_GetDesc(iface: *mut ID3D11DepthStencilView, desc: *mut D3D11_DEPTH_STENCIL_VIEW_DESC) {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D11DepthStencilView(iface);

    *desc = (*view).desc;
}
unsafe extern "C" fn impl_from_ID3D10DepthStencilView(iface: *mut ID3D10DepthStencilView) -> *mut d3d_depthstencil_view {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_depthstencil_view, ID3D10DepthStencilView_iface)) as *mut d3d_depthstencil_view
}

unsafe extern "system" fn d3d10_depthstencil_view_QueryInterface(iface: *mut ID3D10DepthStencilView, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);
    return d3d11_depthstencil_view_QueryInterface(core::ptr::addr_of_mut!((*view).ID3D11DepthStencilView_iface), riid, object);
}

unsafe extern "system" fn d3d10_depthstencil_view_AddRef(iface: *mut ID3D10DepthStencilView) -> ULONG {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);

    return d3d11_depthstencil_view_AddRef(core::ptr::addr_of_mut!((*view).ID3D11DepthStencilView_iface));
}

unsafe extern "system" fn d3d10_depthstencil_view_Release(iface: *mut ID3D10DepthStencilView) -> ULONG {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);

    d3d11_depthstencil_view_Release(core::ptr::addr_of_mut!((*view).ID3D11DepthStencilView_iface))
}

unsafe extern "system" fn d3d10_depthstencil_view_GetDevice(iface: *mut ID3D10DepthStencilView, device: *mut *mut ID3D10Device) {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);

    ID3D11Device5_QueryInterface((*view).device, &raw const IID_ID3D10Device, device as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_depthstencil_view_GetPrivateData(iface: *mut ID3D10DepthStencilView, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_depthstencil_view_SetPrivateData(iface: *mut ID3D10DepthStencilView, guid: *const GUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_depthstencil_view_SetPrivateDataInterface(iface: *mut ID3D10DepthStencilView, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}

unsafe extern "system" fn d3d10_depthstencil_view_GetResource(iface: *mut ID3D10DepthStencilView, resource: *mut *mut ID3D10Resource) {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);

    ID3D11Resource_QueryInterface((*view).resource, &IID_ID3D10Resource, resource as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_depthstencil_view_GetDesc(iface: *mut ID3D10DepthStencilView, desc: *mut D3D10_DEPTH_STENCIL_VIEW_DESC) {
    let view: *mut d3d_depthstencil_view = impl_from_ID3D10DepthStencilView(iface);
    let d3d11_desc: *const D3D11_DEPTH_STENCIL_VIEW_DESC = core::ptr::addr_of!((*view).desc);

    (*desc).Format = (*d3d11_desc).Format;
    (*desc).ViewDimension = (*d3d11_desc).ViewDimension as D3D10_DSV_DIMENSION;
    memcpy(
        core::ptr::addr_of_mut!((*desc).__bindgen_anon_1.Texture1DArray) as *mut core::ffi::c_void,
        core::ptr::addr_of!((*d3d11_desc).__bindgen_anon_1.Texture1DArray) as *const core::ffi::c_void,
        core::mem::size_of::<D3D10_DEPTH_STENCIL_VIEW_DESC>()
            .wrapping_sub(core::mem::offset_of!(D3D10_DEPTH_STENCIL_VIEW_DESC, __bindgen_anon_1)),
    );
}
unsafe extern "system" fn d3d_depth_stencil_view_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let view: *mut d3d_depthstencil_view = parent as *mut d3d_depthstencil_view;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*view).private_store));
    free(parent);
}
unsafe extern "C" fn wined3d_depth_stencil_view_desc_from_d3d11(
    wined3d_desc: *mut wined3d_view_desc,
    desc: *const D3D11_DEPTH_STENCIL_VIEW_DESC,
) {
    (*wined3d_desc).format_id = wined3dformat_from_dxgi_format((*desc).Format);

    (*wined3d_desc).flags = 0;
    if (*desc).Flags & D3D11_DSV_READ_ONLY_DEPTH != 0 {
        (*wined3d_desc).flags |= WINED3D_VIEW_READ_ONLY_DEPTH;
    }
    if (*desc).Flags & D3D11_DSV_READ_ONLY_STENCIL != 0 {
        (*wined3d_desc).flags |= WINED3D_VIEW_READ_ONLY_STENCIL;
    }

    (*wined3d_desc).u.texture.level_count = 1;
    match (*desc).ViewDimension as ::core::ffi::c_uint {
        D3D11_DSV_DIMENSION_TEXTURE1D => {
            (*wined3d_desc).u.texture.level_idx =
                (*desc).__bindgen_anon_1.Texture1D.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_DSV_DIMENSION_TEXTURE1DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx =
                (*desc).__bindgen_anon_1.Texture1DArray.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx =
                (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_count =
                (*desc).__bindgen_anon_1.Texture1DArray.ArraySize as ::core::ffi::c_uint;
        }
        D3D11_DSV_DIMENSION_TEXTURE2D => {
            (*wined3d_desc).u.texture.level_idx =
                (*desc).__bindgen_anon_1.Texture2D.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_DSV_DIMENSION_TEXTURE2DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx =
                (*desc).__bindgen_anon_1.Texture2DArray.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx =
                (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_count =
                (*desc).__bindgen_anon_1.Texture2DArray.ArraySize as ::core::ffi::c_uint;
        }
        D3D11_DSV_DIMENSION_TEXTURE2DMS => {
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.layer_idx =
                (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_count =
                (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize as ::core::ffi::c_uint;
        }
        _ => {
            WINE_FIXME!("Unhandled view dimension %#x.\n", (*desc).ViewDimension as ::core::ffi::c_uint);
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
    }
}
unsafe extern "C" fn d3d_depthstencil_view_init(view: *mut d3d_depthstencil_view, device: *mut d3d_device, resource: *mut ID3D11Resource, desc: *const D3D11_DEPTH_STENCIL_VIEW_DESC) -> HRESULT {
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_desc: wined3d_view_desc = core::mem::zeroed();
    let mut hr: HRESULT;

    (*view).ID3D11DepthStencilView_iface.lpVtbl = core::ptr::addr_of!(d3d11_depthstencil_view_vtbl) as *const ID3D11DepthStencilViewVtbl;
    (*view).ID3D10DepthStencilView_iface.lpVtbl = core::ptr::addr_of!(d3d10_depthstencil_view_vtbl) as *const ID3D10DepthStencilViewVtbl;
    (*view).refcount = 1 as LONG;

    if desc.is_null() {
        hr = set_dsv_desc_from_resource(&raw mut (*view).desc, resource);
    } else {
        (*view).desc = *desc;
        hr = normalize_dsv_desc(&raw mut (*view).desc, resource);
    }
    if hr < 0 {
        return hr;
    }

    wined3d_mutex_lock();
    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    if wined3d_resource.is_null() {
        wined3d_mutex_unlock();
        ERR!("Failed to get wined3d resource for d3d11 resource %p.\n", resource);
        return E_FAIL;
    }

    wined3d_depth_stencil_view_desc_from_d3d11(&raw mut wined3d_desc, &raw mut (*view).desc);
    hr = wined3d_rendertarget_view_create(
        &raw mut wined3d_desc,
        wined3d_resource,
        view as *mut core::ffi::c_void,
        core::ptr::addr_of!(d3d_depth_stencil_view_wined3d_parent_ops),
        &raw mut (*view).wined3d_view,
    );
    if hr < 0 {
        wined3d_mutex_unlock();
        WARN!("Failed to create a wined3d rendertarget view, hr %#lx.\n", hr);
        return hr;
    }

    wined3d_private_store_init(&raw mut (*view).private_store);
    wined3d_mutex_unlock();
    (*view).resource = resource;
    (*view).device = &raw mut (*device).ID3D11Device5_iface;
    ID3D11Device5_AddRef((*view).device);

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3d_depthstencil_view_create(
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_DEPTH_STENCIL_VIEW_DESC,
    view: *mut *mut d3d_depthstencil_view,
) -> HRESULT {
    let mut object: *mut d3d_depthstencil_view;
    let mut hr: HRESULT;

    object = calloc((1 as size_t) as _, (core::mem::size_of::<d3d_depthstencil_view>() as size_t) as _) as *mut d3d_depthstencil_view;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_depthstencil_view_init(object, device, resource, desc);
    if hr < 0 {
        WARN!(b"Failed to initialise depth/stencil view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *view = object;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11DepthStencilView(iface: *mut ID3D11DepthStencilView) -> *mut d3d_depthstencil_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_depthstencil_view_vtbl);

    return impl_from_ID3D11DepthStencilView(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10DepthStencilView(iface: *mut ID3D10DepthStencilView) -> *mut d3d_depthstencil_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl == &raw const d3d10_depthstencil_view_vtbl) as core::ffi::c_int);

    impl_from_ID3D10DepthStencilView(iface)
}
unsafe extern "C" fn impl_from_ID3D11RenderTargetView(iface: *mut ID3D11RenderTargetView) -> *mut d3d_rendertarget_view {
    CONTAINING_RECORD!(iface, d3d_rendertarget_view, ID3D11RenderTargetView_iface)
}

unsafe extern "system" fn d3d11_rendertarget_view_QueryInterface(iface: *mut ID3D11RenderTargetView, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);

    if IsEqualGUID!(riid, &IID_ID3D11RenderTargetView)
        || IsEqualGUID!(riid, &IID_ID3D11View)
        || IsEqualGUID!(riid, &IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        ID3D11RenderTargetView_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, &IID_ID3D10RenderTargetView)
        || IsEqualGUID!(riid, &IID_ID3D10View)
        || IsEqualGUID!(riid, &IID_ID3D10DeviceChild)
    {
        ID3D10RenderTargetView_AddRef(core::ptr::addr_of_mut!((*view).ID3D10RenderTargetView_iface));
        *object = core::ptr::addr_of_mut!((*view).ID3D10RenderTargetView_iface) as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_rendertarget_view_AddRef(iface: *mut ID3D11RenderTargetView) -> ULONG {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*view).refcount) as *mut _) as ULONG;

    if refcount == 1 {
        ID3D11Device5_AddRef((*view).device);
        wined3d_rendertarget_view_incref((*view).wined3d_view);
    }

    refcount
}

unsafe extern "system" fn d3d11_rendertarget_view_Release(
    iface: *mut ID3D11RenderTargetView,
) -> ULONG {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);
    let refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*view).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;
    if refcount == 0 {
        let device: *mut ID3D11Device5 = (*view).device;
        wined3d_rendertarget_view_decref((*view).wined3d_view);
        ID3D11Device5_Release(device);
    }
    refcount
}

unsafe extern "system" fn d3d11_rendertarget_view_GetDevice(iface: *mut ID3D11RenderTargetView, device: *mut *mut ID3D11Device) {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);
    *device = (*view).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}
unsafe extern "system" fn d3d11_rendertarget_view_GetPrivateData(iface: *mut ID3D11RenderTargetView, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_rendertarget_view_SetPrivateData(iface: *mut ID3D11RenderTargetView, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_rendertarget_view_SetPrivateDataInterface(iface: *mut ID3D11RenderTargetView, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}

unsafe extern "system" fn d3d11_rendertarget_view_GetResource(iface: *mut ID3D11RenderTargetView, resource: *mut *mut ID3D11Resource) {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);

    *resource = (*view).resource;
    ID3D11Resource_AddRef(*resource);
}
unsafe extern "system" fn d3d11_rendertarget_view_GetDesc(iface: *mut ID3D11RenderTargetView, desc: *mut D3D11_RENDER_TARGET_VIEW_DESC) {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D11RenderTargetView(iface);

    *desc = (*view).desc;
}
unsafe extern "C" fn impl_from_ID3D10RenderTargetView(iface: *mut ID3D10RenderTargetView) -> *mut d3d_rendertarget_view {
    (iface as usize).wrapping_sub(
        core::mem::offset_of!(d3d_rendertarget_view, ID3D10RenderTargetView_iface) as usize,
    ) as *mut d3d_rendertarget_view
}

unsafe extern "system" fn d3d10_rendertarget_view_QueryInterface(iface: *mut ID3D10RenderTargetView, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);

    return d3d11_rendertarget_view_QueryInterface(core::ptr::addr_of_mut!((*view).ID3D11RenderTargetView_iface), riid, object);
}

unsafe extern "system" fn d3d10_rendertarget_view_AddRef(iface: *mut ID3D10RenderTargetView) -> ULONG {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);

    return d3d11_rendertarget_view_AddRef(core::ptr::addr_of_mut!((*view).ID3D11RenderTargetView_iface));
}

unsafe extern "system" fn d3d10_rendertarget_view_Release(iface: *mut ID3D10RenderTargetView) -> ULONG {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);
    return d3d11_rendertarget_view_Release(core::ptr::addr_of_mut!((*view).ID3D11RenderTargetView_iface));
}

unsafe extern "system" fn d3d10_rendertarget_view_GetDevice(iface: *mut ID3D10RenderTargetView, device: *mut *mut ID3D10Device) {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);
    ID3D11Device5_QueryInterface((*view).device, &raw const IID_ID3D10Device, device as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_rendertarget_view_GetPrivateData(iface: *mut ID3D10RenderTargetView, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);
    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}
unsafe extern "system" fn d3d10_rendertarget_view_SetPrivateData(iface: *mut ID3D10RenderTargetView, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_rendertarget_view_SetPrivateDataInterface(iface: *mut ID3D10RenderTargetView, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}
unsafe extern "system" fn d3d10_rendertarget_view_GetResource(iface: *mut ID3D10RenderTargetView, resource: *mut *mut ID3D10Resource) {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);
    ID3D11Resource_QueryInterface((*view).resource, &IID_ID3D10Resource, resource as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_rendertarget_view_GetDesc(iface: *mut ID3D10RenderTargetView, desc: *mut D3D10_RENDER_TARGET_VIEW_DESC) {
    let view: *mut d3d_rendertarget_view = impl_from_ID3D10RenderTargetView(iface);

    memcpy(desc as *mut core::ffi::c_void, &raw mut (*view).desc as *const core::ffi::c_void, core::mem::size_of::<D3D10_RENDER_TARGET_VIEW_DESC>());
}

unsafe extern "system" fn d3d_render_target_view_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let view: *mut d3d_rendertarget_view = parent as *mut d3d_rendertarget_view;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*view).private_store));
    free(parent);
}
unsafe extern "C" fn wined3d_rendertarget_view_desc_from_d3d11(
    wined3d_desc: *mut wined3d_view_desc,
    desc: *const D3D11_RENDER_TARGET_VIEW_DESC,
) {
    (*wined3d_desc).format_id = wined3dformat_from_dxgi_format((*desc).Format);

    (*wined3d_desc).flags = 0;
    (*wined3d_desc).u.texture.level_count = 1;
    match (*desc).ViewDimension {
        D3D11_RTV_DIMENSION_BUFFER => {
            (*wined3d_desc).u.buffer.start_idx = (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_1.FirstElement;
            (*wined3d_desc).u.buffer.count = (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_2.NumElements;
        }

        D3D11_RTV_DIMENSION_TEXTURE1D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture1D.MipSlice;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }

        D3D11_RTV_DIMENSION_TEXTURE1DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture1DArray.MipSlice;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture1DArray.ArraySize;
        }

        D3D11_RTV_DIMENSION_TEXTURE2D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture2D.MipSlice;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }

        D3D11_RTV_DIMENSION_TEXTURE2DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture2DArray.MipSlice;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture2DArray.ArraySize;
        }

        D3D11_RTV_DIMENSION_TEXTURE2DMS => {
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }

        D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize;
        }

        D3D11_RTV_DIMENSION_TEXTURE3D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture3D.MipSlice;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture3D.FirstWSlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture3D.WSize;
        }

        _ => {
            WINE_FIXME!("Unhandled view dimension %#x.\n", (*desc).ViewDimension as ::core::ffi::c_uint);
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
    }
}
unsafe extern "C" fn d3d_rendertarget_view_init(
    view: *mut d3d_rendertarget_view,
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_RENDER_TARGET_VIEW_DESC,
) -> HRESULT {
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_desc: wined3d_view_desc = core::mem::zeroed();
    let mut hr: HRESULT;

    (*view).ID3D11RenderTargetView_iface.lpVtbl =
        &raw const d3d11_rendertarget_view_vtbl as *const ID3D11RenderTargetViewVtbl;
    (*view).ID3D10RenderTargetView_iface.lpVtbl =
        &raw const d3d10_rendertarget_view_vtbl as *const ID3D10RenderTargetViewVtbl;
    (*view).refcount = 1 as LONG;

    if desc.is_null() {
        hr = set_rtv_desc_from_resource(&raw mut (*view).desc, resource);
    } else {
        (*view).desc = *desc;
        hr = normalize_rtv_desc(&raw mut (*view).desc, resource);
    }
    if hr < 0 {
        return hr;
    }

    wined3d_mutex_lock();
    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    if wined3d_resource.is_null() {
        wined3d_mutex_unlock();
        ERR!(b"Failed to get wined3d resource for d3d11 resource %p.\n\0".as_ptr() as PCHAR, resource);
        return E_FAIL;
    }

    wined3d_rendertarget_view_desc_from_d3d11(&raw mut wined3d_desc, &raw mut (*view).desc);
    hr = wined3d_rendertarget_view_create(
        &raw mut wined3d_desc,
        wined3d_resource,
        view as *mut core::ffi::c_void,
        &raw const d3d_render_target_view_wined3d_parent_ops,
        &raw mut (*view).wined3d_view,
    );
    if hr < 0 {
        wined3d_mutex_unlock();
        WARN!(b"Failed to create a wined3d rendertarget view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }

    wined3d_private_store_init(&raw mut (*view).private_store);
    wined3d_mutex_unlock();
    (*view).resource = resource;
    (*view).device = &raw mut (*device).ID3D11Device5_iface;
    ID3D11Device5_AddRef((*view).device);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_rendertarget_view_create(
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_RENDER_TARGET_VIEW_DESC,
    view: *mut *mut d3d_rendertarget_view,
) -> HRESULT {
    let mut object: *mut d3d_rendertarget_view = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(
        (1 as size_t) as _,
        (core::mem::size_of::<d3d_rendertarget_view>() as size_t) as _,
    ) as *mut d3d_rendertarget_view;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_rendertarget_view_init(object, device, resource, desc);
    if hr < 0 {
        WARN!(
            b"Failed to initialise rendertarget view, hr %#lx.\n\0".as_ptr() as PCHAR,
            hr,
        );
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *view = object;

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11RenderTargetView(iface: *mut ID3D11RenderTargetView) -> *mut d3d_rendertarget_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl == core::ptr::addr_of!(d3d11_rendertarget_view_vtbl)) as i32);

    return impl_from_ID3D11RenderTargetView(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10RenderTargetView(iface: *mut ID3D10RenderTargetView) -> *mut d3d_rendertarget_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d10_rendertarget_view_vtbl);

    return impl_from_ID3D10RenderTargetView(iface);
}
unsafe extern "C" fn impl_from_ID3D11ShaderResourceView(iface: *mut ID3D11ShaderResourceView) -> *mut d3d_shader_resource_view {
    (iface as usize).wrapping_sub(core::mem::offset_of!(d3d_shader_resource_view, ID3D11ShaderResourceView_iface) as usize) as *mut d3d_shader_resource_view
}

unsafe extern "system" fn d3d11_shader_resource_view_QueryInterface(iface: *mut ID3D11ShaderResourceView, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let view = impl_from_ID3D11ShaderResourceView(iface);

    if IsEqualGUID!(riid, &raw const IID_ID3D11ShaderResourceView)
        || IsEqualGUID!(riid, &raw const IID_ID3D11View)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        ID3D11ShaderResourceView_AddRef(iface);
        *object = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    if IsEqualGUID!(riid, &raw const IID_ID3D10ShaderResourceView1)
        || IsEqualGUID!(riid, &raw const IID_ID3D10ShaderResourceView)
        || IsEqualGUID!(riid, &raw const IID_ID3D10View)
        || IsEqualGUID!(riid, &raw const IID_ID3D10DeviceChild)
    {
        ID3D10ShaderResourceView1_AddRef(&raw mut (*view).ID3D10ShaderResourceView1_iface);
        *object = &raw mut (*view).ID3D10ShaderResourceView1_iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_shader_resource_view_AddRef(iface: *mut ID3D11ShaderResourceView) -> ULONG {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*view).refcount) as *mut _) as ULONG;

    if refcount == 1 {
        ID3D11Device5_AddRef((*view).device);
        wined3d_shader_resource_view_incref((*view).wined3d_view);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_shader_resource_view_Release(iface: *mut ID3D11ShaderResourceView) -> ULONG {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*view).refcount) as *mut core::ffi::c_long) as ULONG;
    if refcount == 0 {
        let device: *mut ID3D11Device5 = (*view).device;
        wined3d_shader_resource_view_decref((*view).wined3d_view);
        ID3D11Device5_Release(device);
    }
    return refcount;
}
unsafe extern "system" fn d3d11_shader_resource_view_GetDevice(iface: *mut ID3D11ShaderResourceView, device: *mut *mut ID3D11Device) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);

    *device = (*view).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_shader_resource_view_GetPrivateData(iface: *mut ID3D11ShaderResourceView, guid: REFGUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_shader_resource_view_SetPrivateData(iface: *mut ID3D11ShaderResourceView, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_shader_resource_view_SetPrivateDataInterface(iface: *mut ID3D11ShaderResourceView, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}

unsafe extern "system" fn d3d11_shader_resource_view_GetResource(iface: *mut ID3D11ShaderResourceView, resource: *mut *mut ID3D11Resource) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);
    *resource = (*view).resource;
    ID3D11Resource_AddRef(*resource);
}
unsafe extern "system" fn d3d11_shader_resource_view_GetDesc(iface: *mut ID3D11ShaderResourceView, desc: *mut D3D11_SHADER_RESOURCE_VIEW_DESC) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D11ShaderResourceView(iface);

    *desc = (*view).desc;
}
unsafe extern "C" fn impl_from_ID3D10ShaderResourceView(iface: *mut ID3D10ShaderResourceView1) -> *mut d3d_shader_resource_view {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_shader_resource_view, ID3D10ShaderResourceView1_iface)) as *mut d3d_shader_resource_view
}
unsafe extern "system" fn d3d10_shader_resource_view_QueryInterface(iface: *mut ID3D10ShaderResourceView1, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);
    return d3d11_shader_resource_view_QueryInterface(core::ptr::addr_of_mut!((*view).ID3D11ShaderResourceView_iface), riid, object);
}

unsafe extern "system" fn d3d10_shader_resource_view_AddRef(iface: *mut ID3D10ShaderResourceView1) -> ULONG {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);

    d3d11_shader_resource_view_AddRef(core::ptr::addr_of_mut!((*view).ID3D11ShaderResourceView_iface))
}

unsafe extern "system" fn d3d10_shader_resource_view_Release(iface: *mut ID3D10ShaderResourceView1) -> ULONG {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);

    d3d11_shader_resource_view_Release(core::ptr::addr_of_mut!((*view).ID3D11ShaderResourceView_iface))
}

unsafe extern "system" fn d3d10_shader_resource_view_GetDevice(iface: *mut ID3D10ShaderResourceView1, device: *mut *mut ID3D10Device) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);
    ID3D11Device5_QueryInterface((*view).device, &raw const IID_ID3D10Device, device as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_shader_resource_view_GetPrivateData(iface: *mut ID3D10ShaderResourceView1, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_shader_resource_view_SetPrivateData(iface: *mut ID3D10ShaderResourceView1, guid: REFGUID, data_size: UINT, data: *const core::ffi::c_void) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);

    return d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d10_shader_resource_view_SetPrivateDataInterface(iface: *mut ID3D10ShaderResourceView1, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}

unsafe extern "system" fn d3d10_shader_resource_view_GetResource(iface: *mut ID3D10ShaderResourceView1, resource: *mut *mut ID3D10Resource) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);
    ID3D11Resource_QueryInterface((*view).resource, &raw const IID_ID3D10Resource, resource as *mut *mut core::ffi::c_void);
}

unsafe extern "system" fn d3d10_shader_resource_view_GetDesc(iface: *mut ID3D10ShaderResourceView1, desc: *mut D3D10_SHADER_RESOURCE_VIEW_DESC) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);

    memcpy(desc as *mut core::ffi::c_void, core::ptr::addr_of!((*view).desc) as *const core::ffi::c_void, core::mem::size_of::<D3D10_SHADER_RESOURCE_VIEW_DESC>() as usize);
}

unsafe extern "system" fn d3d10_shader_resource_view_GetDesc1(iface: *mut ID3D10ShaderResourceView1, desc: *mut D3D10_SHADER_RESOURCE_VIEW_DESC1) {
    let view: *mut d3d_shader_resource_view = impl_from_ID3D10ShaderResourceView(iface);
    memcpy(desc as *mut core::ffi::c_void, core::ptr::addr_of_mut!((*view).desc) as *const core::ffi::c_void, core::mem::size_of::<D3D10_SHADER_RESOURCE_VIEW_DESC1>() as size_t);
}
unsafe extern "system" fn d3d_shader_resource_view_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let view: *mut d3d_shader_resource_view = parent as *mut d3d_shader_resource_view;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*view).private_store));
    free(parent);
}
unsafe extern "C" fn wined3d_view_flags_from_d3d11_bufferex_flags(
    mut d3d11_flags: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut wined3d_flags: ::core::ffi::c_uint =
        d3d11_flags & WINED3D_VIEW_BUFFER_RAW as ::core::ffi::c_uint;
    if d3d11_flags != wined3d_flags {
        WINE_FIXME!("Unhandled flags %#x.\n", d3d11_flags & !wined3d_flags);
    }
    return wined3d_flags;
}
unsafe extern "C" fn wined3d_shader_resource_view_desc_from_d3d11(
    wined3d_desc: *mut wined3d_view_desc,
    desc: *const D3D11_SHADER_RESOURCE_VIEW_DESC,
) -> HRESULT {
    (*wined3d_desc).format_id = wined3dformat_from_dxgi_format((*desc).Format);
    (*wined3d_desc).flags = 0;

    match (*desc).ViewDimension {
        D3D11_SRV_DIMENSION_BUFFER => {
            (*wined3d_desc).u.buffer.start_idx = (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_1.FirstElement;
            (*wined3d_desc).u.buffer.count = (*desc).__bindgen_anon_1.Buffer.__bindgen_anon_2.NumElements;
        }
        D3D11_SRV_DIMENSION_TEXTURE1D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture1D.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.Texture1D.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_SRV_DIMENSION_TEXTURE1DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture1DArray.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.Texture1DArray.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture1DArray.ArraySize;
        }
        D3D11_SRV_DIMENSION_TEXTURE2D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture2D.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.Texture2D.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_SRV_DIMENSION_TEXTURE2DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture2DArray.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.Texture2DArray.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture2DArray.ArraySize;
        }
        D3D11_SRV_DIMENSION_TEXTURE2DMS => {
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.level_count = 1;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = 0;
            (*wined3d_desc).u.texture.level_count = 1;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture2DMSArray.FirstArraySlice;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture2DMSArray.ArraySize;
        }
        D3D11_SRV_DIMENSION_TEXTURE3D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture3D.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.Texture3D.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_SRV_DIMENSION_TEXTURECUBE => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_CUBE;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.TextureCube.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.TextureCube.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 6;
        }
        D3D11_SRV_DIMENSION_TEXTURECUBEARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_CUBE | WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.TextureCubeArray.MostDetailedMip;
            (*wined3d_desc).u.texture.level_count = (*desc).__bindgen_anon_1.TextureCubeArray.MipLevels;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.TextureCubeArray.First2DArrayFace;
            (*wined3d_desc).u.texture.layer_count = (6 as UINT)
                .wrapping_mul((*desc).__bindgen_anon_1.TextureCubeArray.NumCubes);
        }
        D3D11_SRV_DIMENSION_BUFFEREX => {
            (*wined3d_desc).flags = wined3d_view_flags_from_d3d11_bufferex_flags((*desc).__bindgen_anon_1.BufferEx.Flags);
            (*wined3d_desc).u.buffer.start_idx = (*desc).__bindgen_anon_1.BufferEx.FirstElement;
            (*wined3d_desc).u.buffer.count = (*desc).__bindgen_anon_1.BufferEx.NumElements;
        }
        _ => {
            WARN!(
                b"Unrecognized view dimension %#x.\n\0".as_ptr() as PCHAR,
                (*desc).ViewDimension,
            );
            return E_FAIL;
        }
    }

    return S_OK;
}
unsafe extern "C" fn d3d_shader_resource_view_init(view: *mut d3d_shader_resource_view, device: *mut d3d_device, resource: *mut ID3D11Resource, desc: *const D3D11_SHADER_RESOURCE_VIEW_DESC) -> HRESULT {
    let mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_desc: wined3d_view_desc = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    (*view).ID3D11ShaderResourceView_iface.lpVtbl = &raw const d3d11_shader_resource_view_vtbl as *const _;
    (*view).ID3D10ShaderResourceView1_iface.lpVtbl = &raw const d3d10_shader_resource_view_vtbl as *const _;
    (*view).refcount = 1;

    if desc.is_null() {
        hr = set_srv_desc_from_resource(&raw mut (*view).desc, resource);
    } else {
        (*view).desc = *desc;
        hr = normalize_srv_desc(&raw mut (*view).desc, resource);
    }
    if hr < 0 {
        return hr;
    }

    hr = wined3d_shader_resource_view_desc_from_d3d11(&raw mut wined3d_desc, &raw mut (*view).desc);
    if hr < 0 {
        return hr;
    }

    wined3d_mutex_lock();
    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    if wined3d_resource.is_null() {
        wined3d_mutex_unlock();
        ERR!(b"Failed to get wined3d resource for d3d11 resource %p.\n\0".as_ptr() as PCHAR, resource);
        return E_FAIL;
    }

    hr = wined3d_shader_resource_view_create(
        &raw mut wined3d_desc,
        wined3d_resource,
        view as *mut core::ffi::c_void,
        &raw const d3d_shader_resource_view_wined3d_parent_ops,
        &raw mut (*view).wined3d_view,
    );
    if hr < 0 {
        wined3d_mutex_unlock();
        WARN!(b"Failed to create wined3d shader resource view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        return hr;
    }

    wined3d_private_store_init(&raw mut (*view).private_store);
    wined3d_mutex_unlock();
    (*view).resource = resource;
    (*view).device = &raw mut (*device).ID3D11Device5_iface;
    ID3D11Device5_AddRef((*view).device);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_shader_resource_view_create(
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_SHADER_RESOURCE_VIEW_DESC,
    view: *mut *mut d3d_shader_resource_view,
) -> HRESULT {
    let mut object: *mut d3d_shader_resource_view = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc((1 as size_t) as _, (core::mem::size_of::<d3d_shader_resource_view>() as size_t) as _) as *mut d3d_shader_resource_view;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_shader_resource_view_init(object, device, resource, desc);
    if hr < 0 {
        WARN!(b"Failed to initialise shader resource view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *view = object;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11ShaderResourceView(iface: *mut ID3D11ShaderResourceView) -> *mut d3d_shader_resource_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(((*iface).lpVtbl as *const _) == (core::ptr::addr_of!(d3d11_shader_resource_view_vtbl) as *const _));
    return impl_from_ID3D11ShaderResourceView(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D10ShaderResourceView(iface: *mut ID3D10ShaderResourceView) -> *mut d3d_shader_resource_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(
        ((*iface).lpVtbl
            == (&d3d10_shader_resource_view_vtbl as *const ID3D10ShaderResourceView1Vtbl
                as *mut ID3D10ShaderResourceViewVtbl)) as core::ffi::c_int,
    );
    (iface as ULONG_PTR).wrapping_sub(
        core::mem::offset_of!(d3d_shader_resource_view, ID3D10ShaderResourceView1_iface)
            as ULONG_PTR,
    ) as *mut d3d_shader_resource_view
}
unsafe extern "C" fn impl_from_ID3D11UnorderedAccessView(iface: *mut ID3D11UnorderedAccessView) -> *mut d3d11_unordered_access_view {
    CONTAINING_RECORD!(iface, d3d11_unordered_access_view, ID3D11UnorderedAccessView_iface)
}

unsafe extern "system" fn d3d11_unordered_access_view_QueryInterface(
    iface: *mut ID3D11UnorderedAccessView,
    riid: REFIID,
    object: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualGUID!(riid, &IID_ID3D11UnorderedAccessView)
        || IsEqualGUID!(riid, &IID_ID3D11View)
        || IsEqualGUID!(riid, &IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *object = iface as *mut core::ffi::c_void;
        ID3D11UnorderedAccessView_AddRef(*object as *mut ID3D11UnorderedAccessView);
        return S_OK;
    }

    WARN!(
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR,
        debugstr_guid(riid),
    );

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_unordered_access_view_AddRef(iface: *mut ID3D11UnorderedAccessView) -> ULONG {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*view).refcount) as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 1 {
        ID3D11Device5_AddRef((*view).device);
        wined3d_unordered_access_view_incref((*view).wined3d_view);
    }

    return refcount;
}

unsafe extern "system" fn d3d11_unordered_access_view_Release(iface: *mut ID3D11UnorderedAccessView) -> ULONG {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*view).refcount) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        let device: *mut ID3D11Device5 = (*view).device;
        wined3d_unordered_access_view_decref((*view).wined3d_view);
        ID3D11Device5_Release(device);
    }

    refcount
}

unsafe extern "system" fn d3d11_unordered_access_view_GetDevice(iface: *mut ID3D11UnorderedAccessView, device: *mut *mut ID3D11Device) {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);
    *device = (*view).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_unordered_access_view_GetPrivateData(iface: *mut ID3D11UnorderedAccessView, guid: *const GUID, data_size: *mut UINT, data: *mut core::ffi::c_void) -> HRESULT {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_unordered_access_view_SetPrivateData(
    iface: *mut ID3D11UnorderedAccessView,
    guid: *const GUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);
    WINE_TRACE!("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid as *const _GUID), data_size, data);
    return d3d_set_private_data(
        core::ptr::addr_of_mut!((*view).private_store),
        guid,
        data_size,
        data,
    );
}

unsafe extern "system" fn d3d11_unordered_access_view_SetPrivateDataInterface(iface: *mut ID3D11UnorderedAccessView, guid: REFGUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);

    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}
unsafe extern "system" fn d3d11_unordered_access_view_GetResource(iface: *mut ID3D11UnorderedAccessView, resource: *mut *mut ID3D11Resource) {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);
    *resource = (*view).resource;
    ID3D11Resource_AddRef(*resource);
}
unsafe extern "system" fn d3d11_unordered_access_view_GetDesc(iface: *mut ID3D11UnorderedAccessView, desc: *mut D3D11_UNORDERED_ACCESS_VIEW_DESC) {
    let view: *mut d3d11_unordered_access_view = impl_from_ID3D11UnorderedAccessView(iface);

    *desc = (*view).desc;
}

unsafe extern "system" fn d3d11_unordered_access_view_wined3d_object_destroyed(parent: *mut core::ffi::c_void) {
    let view: *mut d3d11_unordered_access_view = parent as *mut d3d11_unordered_access_view;
    wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*view).private_store));
    free(parent);
}
unsafe extern "C" fn wined3d_view_flags_from_d3d11_buffer_uav_flags(mut d3d11_flags: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    let mut wined3d_flags: ::core::ffi::c_uint = d3d11_flags
        & (WINED3D_VIEW_BUFFER_RAW | WINED3D_VIEW_BUFFER_APPEND | WINED3D_VIEW_BUFFER_COUNTER) as ::core::ffi::c_uint;
    if d3d11_flags != wined3d_flags {
        WINE_FIXME!("Unhandled flags %#x.\n", d3d11_flags & !wined3d_flags);
    }
    return wined3d_flags;
}
unsafe extern "C" fn wined3d_unordered_access_view_desc_from_d3d11(
    wined3d_desc: *mut wined3d_view_desc,
    desc: *const D3D11_UNORDERED_ACCESS_VIEW_DESC,
) -> HRESULT {
    (*wined3d_desc).format_id = wined3dformat_from_dxgi_format((*desc).Format);

    (*wined3d_desc).flags = 0;
    (*wined3d_desc).u.texture.level_count = 1;
    match (*desc).ViewDimension as ::core::ffi::c_uint {
        D3D11_UAV_DIMENSION_BUFFER => {
            (*wined3d_desc).flags = wined3d_view_flags_from_d3d11_buffer_uav_flags((*desc).__bindgen_anon_1.Buffer.Flags as ::core::ffi::c_uint);
            (*wined3d_desc).u.buffer.start_idx = (*desc).__bindgen_anon_1.Buffer.FirstElement as ::core::ffi::c_uint;
            (*wined3d_desc).u.buffer.count = (*desc).__bindgen_anon_1.Buffer.NumElements as ::core::ffi::c_uint;
        }
        D3D11_UAV_DIMENSION_TEXTURE1D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture1D.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_UAV_DIMENSION_TEXTURE1DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture1DArray.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture1DArray.FirstArraySlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture1DArray.ArraySize as ::core::ffi::c_uint;
        }
        D3D11_UAV_DIMENSION_TEXTURE2D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture2D.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = 0;
            (*wined3d_desc).u.texture.layer_count = 1;
        }
        D3D11_UAV_DIMENSION_TEXTURE2DARRAY => {
            (*wined3d_desc).flags = WINED3D_VIEW_TEXTURE_ARRAY;
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture2DArray.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture2DArray.FirstArraySlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture2DArray.ArraySize as ::core::ffi::c_uint;
        }
        D3D11_UAV_DIMENSION_TEXTURE3D => {
            (*wined3d_desc).u.texture.level_idx = (*desc).__bindgen_anon_1.Texture3D.MipSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture3D.FirstWSlice as ::core::ffi::c_uint;
            (*wined3d_desc).u.texture.layer_count = (*desc).__bindgen_anon_1.Texture3D.WSize as ::core::ffi::c_uint;
        }
        _ => {
            WARN!(
                b"Unrecognized view dimension %#x.\n\0".as_ptr() as PCHAR,
                (*desc).ViewDimension as ::core::ffi::c_uint,
            );
            return E_FAIL;
        }
    }

    S_OK
}
unsafe extern "C" fn d3d11_unordered_access_view_init(
    view: *mut d3d11_unordered_access_view,
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_UNORDERED_ACCESS_VIEW_DESC,
) -> HRESULT {
    let mut wined3d_resource: *mut wined3d_resource = core::ptr::null_mut();
    let mut wined3d_desc: wined3d_view_desc = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    (*view).ID3D11UnorderedAccessView_iface.lpVtbl =
        core::ptr::addr_of!(d3d11_unordered_access_view_vtbl) as *const ID3D11UnorderedAccessViewVtbl;
    (*view).refcount = 1;

    if desc.is_null() {
        hr = set_uav_desc_from_resource(core::ptr::addr_of_mut!((*view).desc), resource);
    } else {
        (*view).desc = *desc;
        hr = normalize_uav_desc(core::ptr::addr_of_mut!((*view).desc), resource);
    }
    if hr < 0 {
        return hr;
    }

    hr = wined3d_unordered_access_view_desc_from_d3d11(
        core::ptr::addr_of_mut!(wined3d_desc),
        core::ptr::addr_of_mut!((*view).desc),
    );
    if hr < 0 {
        return hr;
    }

    wined3d_mutex_lock();
    wined3d_resource = wined3d_resource_from_d3d11_resource(resource);
    if wined3d_resource.is_null() {
        wined3d_mutex_unlock();
        ERR!(
            b"Failed to get wined3d resource for d3d11 resource %p.\n\0".as_ptr() as PCHAR,
            resource,
        );
        return E_FAIL;
    }

    hr = wined3d_unordered_access_view_create(
        core::ptr::addr_of_mut!(wined3d_desc),
        wined3d_resource,
        view as *mut core::ffi::c_void,
        core::ptr::addr_of!(d3d11_unordered_access_view_wined3d_parent_ops),
        core::ptr::addr_of_mut!((*view).wined3d_view),
    );
    if hr < 0 {
        wined3d_mutex_unlock();
        WARN!(
            b"Failed to create wined3d unordered access view, hr %#lx.\n\0".as_ptr() as PCHAR,
            hr,
        );
        return hr;
    }

    wined3d_private_store_init(core::ptr::addr_of_mut!((*view).private_store));
    wined3d_mutex_unlock();
    (*view).resource = resource;
    (*view).device = core::ptr::addr_of_mut!((*device).ID3D11Device5_iface);
    ID3D11Device5_AddRef((*view).device);

    S_OK
}
#[no_mangle]
pub unsafe extern "C" fn d3d11_unordered_access_view_create(device: *mut d3d_device, resource: *mut ID3D11Resource, desc: *const D3D11_UNORDERED_ACCESS_VIEW_DESC, view: *mut *mut d3d11_unordered_access_view) -> HRESULT {
    let mut object: *mut d3d11_unordered_access_view = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(1, (core::mem::size_of::<d3d11_unordered_access_view>()) as _) as *mut d3d11_unordered_access_view;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d11_unordered_access_view_init(object, device, resource, desc);
    if hr < 0 {
        WARN!(b"Failed to initialise unordered access view, hr %#lx.\n\0".as_ptr() as PCHAR, hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *view = object;

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11UnorderedAccessView(iface: *mut ID3D11UnorderedAccessView) -> *mut d3d11_unordered_access_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_unordered_access_view_vtbl);

    return impl_from_ID3D11UnorderedAccessView(iface);
}
unsafe extern "C" fn impl_from_ID3D11VideoDecoderOutputView(iface: *mut ID3D11VideoDecoderOutputView) -> *mut d3d_video_decoder_output_view {
    (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d3d_video_decoder_output_view, ID3D11VideoDecoderOutputView_iface)) as *mut d3d_video_decoder_output_view
}

unsafe extern "system" fn d3d11_video_decoder_output_view_QueryInterface(iface: *mut ID3D11VideoDecoderOutputView, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(riid, &raw const IID_ID3D11VideoDecoderOutputView)
        || IsEqualGUID!(riid, &raw const IID_ID3D11View)
        || IsEqualGUID!(riid, &raw const IID_ID3D11DeviceChild)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *object = iface as *mut core::ffi::c_void;
        ID3D11VideoDecoderOutputView_AddRef(*object as *mut ID3D11VideoDecoderOutputView);
        return S_OK;
    }

    WARN!(b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr() as PCHAR, debugstr_guid(riid));

    *object = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn d3d11_video_decoder_output_view_AddRef(iface: *mut ID3D11VideoDecoderOutputView) -> ULONG {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*view).refcount) as *mut core::ffi::c_long) as ULONG;

    refcount
}

unsafe extern "system" fn d3d11_video_decoder_output_view_Release(iface: *mut ID3D11VideoDecoderOutputView) -> ULONG {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*view).refcount) as *mut ::core::ffi::c_long) as ULONG;

    if refcount == 0 {
        wined3d_decoder_output_view_decref((*view).wined3d_view);
        ID3D11Device5_Release(core::ptr::addr_of_mut!((*(*view).device).ID3D11Device5_iface));
        wined3d_private_store_cleanup(core::ptr::addr_of_mut!((*view).private_store));
        free(view as *mut ::core::ffi::c_void);
    }

    refcount
}

unsafe extern "system" fn d3d11_video_decoder_output_view_GetDevice(iface: *mut ID3D11VideoDecoderOutputView, device: *mut *mut ID3D11Device) {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);
    *device = (*view).device as *mut ID3D11Device;
    ID3D11Device_AddRef(*device);
}

unsafe extern "system" fn d3d11_video_decoder_output_view_GetPrivateData(
    iface: *mut ID3D11VideoDecoderOutputView,
    guid: *const GUID,
    data_size: *mut UINT,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);

    return d3d_get_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data);
}

unsafe extern "system" fn d3d11_video_decoder_output_view_SetPrivateData(
    iface: *mut ID3D11VideoDecoderOutputView,
    guid: *const GUID,
    data_size: UINT,
    data: *const core::ffi::c_void,
) -> HRESULT {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);

    d3d_set_private_data(core::ptr::addr_of_mut!((*view).private_store), guid, data_size, data)
}

unsafe extern "system" fn d3d11_video_decoder_output_view_SetPrivateDataInterface(iface: *mut ID3D11VideoDecoderOutputView, guid: *const GUID, data: *const IUnknown) -> HRESULT {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);
    return d3d_set_private_data_interface(core::ptr::addr_of_mut!((*view).private_store), guid, data);
}
unsafe extern "system" fn d3d11_video_decoder_output_view_GetResource(iface: *mut ID3D11VideoDecoderOutputView, resource: *mut *mut ID3D11Resource) {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);
    ID3D11Resource_AddRef({ *resource = (*view).resource; *resource });
}
unsafe extern "system" fn d3d11_video_decoder_output_view_GetDesc(
    iface: *mut ID3D11VideoDecoderOutputView,
    desc: *mut D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC,
) {
    let view: *mut d3d_video_decoder_output_view = impl_from_ID3D11VideoDecoderOutputView(iface);

    *desc = (*view).desc;
}
unsafe extern "C" fn d3d_video_decoder_output_view_init(
    view: *mut d3d_video_decoder_output_view,
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC,
) -> HRESULT {
    let mut wined3d_desc: wined3d_view_desc = core::mem::zeroed();
    let mut dimension: D3D11_RESOURCE_DIMENSION = core::mem::zeroed();
    let mut texture: *mut d3d_texture2d = core::ptr::null_mut();
    let mut hr: HRESULT;

    (*view).ID3D11VideoDecoderOutputView_iface.lpVtbl = &d3d11_video_decoder_output_view_vtbl;
    (*view).refcount = 1;
    (*view).desc = *desc;

    if (*desc).ViewDimension != D3D11_VDOV_DIMENSION_TEXTURE2D {
        WARN!("Invalid view dimension %#x.\n", (*desc).ViewDimension);
        return E_INVALIDARG;
    }

    ID3D11Resource_GetType(resource, &mut dimension);
    if dimension != D3D11_RESOURCE_DIMENSION_TEXTURE2D {
        WARN!("Invalid resource dimension %#x.\n", dimension);
        return E_INVALIDARG;
    }

    texture = unsafe_impl_from_ID3D11Texture2D(resource as *mut ID3D11Texture2D);
    if texture.is_null() {
        ERR!("Cannot get implementation from ID3D11Texture2D.\n");
        return E_FAIL;
    }

    wined3d_vdov_desc_from_d3d11(&mut wined3d_desc, core::ptr::addr_of_mut!((*view).desc), (*texture).desc.Format);

    wined3d_mutex_lock();
    hr = wined3d_decoder_output_view_create(
        &mut wined3d_desc,
        (*texture).wined3d_texture,
        core::ptr::null_mut(),
        &d3d_null_wined3d_parent_ops,
        core::ptr::addr_of_mut!((*view).wined3d_view),
    );
    if hr < 0 {
        wined3d_mutex_unlock();
        WARN!("Failed to create a wined3d video decoder output view, hr %#lx.\n", hr);
        return hr;
    }

    wined3d_private_store_init(core::ptr::addr_of_mut!((*view).private_store));
    wined3d_mutex_unlock();
    (*view).resource = resource;
    (*view).device = device;
    ID3D11Device5_AddRef(core::ptr::addr_of_mut!((*device).ID3D11Device5_iface));

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn d3d_video_decoder_output_view_create(
    device: *mut d3d_device,
    resource: *mut ID3D11Resource,
    desc: *const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC,
    view: *mut *mut d3d_video_decoder_output_view,
) -> HRESULT {
    let mut object: *mut d3d_video_decoder_output_view = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc(
        1,
        (core::mem::size_of::<d3d_video_decoder_output_view>()) as _,
    ) as *mut d3d_video_decoder_output_view;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    hr = d3d_video_decoder_output_view_init(object, device, resource, desc);
    if hr < 0 {
        WARN!(
            b"Failed to initialise video decoder output view, hr %#lx.\n\0".as_ptr() as *const i8,
            hr,
        );
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    *view = object;

    S_OK
}

// COM vtable tables — generated from view.c by vtbl_gen.py
/// view.c:1051 `static const ID3D11DepthStencilViewVtbl d3d11_depthstencil_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_depthstencil_view_vtbl: ID3D11DepthStencilViewVtbl = ID3D11DepthStencilViewVtbl {
    QueryInterface: Some(d3d11_depthstencil_view_QueryInterface),
    AddRef: Some(d3d11_depthstencil_view_AddRef),
    Release: Some(d3d11_depthstencil_view_Release),
    GetDevice: Some(d3d11_depthstencil_view_GetDevice),
    GetPrivateData: Some(d3d11_depthstencil_view_GetPrivateData),
    SetPrivateData: Some(d3d11_depthstencil_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_depthstencil_view_SetPrivateDataInterface),
    GetResource: Some(d3d11_depthstencil_view_GetResource),
    GetDesc: Some(d3d11_depthstencil_view_GetDesc),
};

/// view.c:1175 `static const ID3D10DepthStencilViewVtbl d3d10_depthstencil_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_depthstencil_view_vtbl: ID3D10DepthStencilViewVtbl = ID3D10DepthStencilViewVtbl {
    QueryInterface: Some(d3d10_depthstencil_view_QueryInterface),
    AddRef: Some(d3d10_depthstencil_view_AddRef),
    Release: Some(d3d10_depthstencil_view_Release),
    GetDevice: Some(d3d10_depthstencil_view_GetDevice),
    GetPrivateData: Some(d3d10_depthstencil_view_GetPrivateData),
    SetPrivateData: Some(d3d10_depthstencil_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_depthstencil_view_SetPrivateDataInterface),
    GetResource: Some(d3d10_depthstencil_view_GetResource),
    GetDesc: Some(d3d10_depthstencil_view_GetDesc),
};

/// view.c:1489 `static const ID3D11RenderTargetViewVtbl d3d11_rendertarget_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_rendertarget_view_vtbl: ID3D11RenderTargetViewVtbl = ID3D11RenderTargetViewVtbl {
    QueryInterface: Some(d3d11_rendertarget_view_QueryInterface),
    AddRef: Some(d3d11_rendertarget_view_AddRef),
    Release: Some(d3d11_rendertarget_view_Release),
    GetDevice: Some(d3d11_rendertarget_view_GetDevice),
    GetPrivateData: Some(d3d11_rendertarget_view_GetPrivateData),
    SetPrivateData: Some(d3d11_rendertarget_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_rendertarget_view_SetPrivateDataInterface),
    GetResource: Some(d3d11_rendertarget_view_GetResource),
    GetDesc: Some(d3d11_rendertarget_view_GetDesc),
};

/// view.c:1610 `static const ID3D10RenderTargetViewVtbl d3d10_rendertarget_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_rendertarget_view_vtbl: ID3D10RenderTargetViewVtbl = ID3D10RenderTargetViewVtbl {
    QueryInterface: Some(d3d10_rendertarget_view_QueryInterface),
    AddRef: Some(d3d10_rendertarget_view_AddRef),
    Release: Some(d3d10_rendertarget_view_Release),
    GetDevice: Some(d3d10_rendertarget_view_GetDevice),
    GetPrivateData: Some(d3d10_rendertarget_view_GetPrivateData),
    SetPrivateData: Some(d3d10_rendertarget_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_rendertarget_view_SetPrivateDataInterface),
    GetResource: Some(d3d10_rendertarget_view_GetResource),
    GetDesc: Some(d3d10_rendertarget_view_GetDesc),
};

/// view.c:1931 `static const ID3D11ShaderResourceViewVtbl d3d11_shader_resource_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_shader_resource_view_vtbl: ID3D11ShaderResourceViewVtbl = ID3D11ShaderResourceViewVtbl {
    QueryInterface: Some(d3d11_shader_resource_view_QueryInterface),
    AddRef: Some(d3d11_shader_resource_view_AddRef),
    Release: Some(d3d11_shader_resource_view_Release),
    GetDevice: Some(d3d11_shader_resource_view_GetDevice),
    GetPrivateData: Some(d3d11_shader_resource_view_GetPrivateData),
    SetPrivateData: Some(d3d11_shader_resource_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_shader_resource_view_SetPrivateDataInterface),
    GetResource: Some(d3d11_shader_resource_view_GetResource),
    GetDesc: Some(d3d11_shader_resource_view_GetDesc),
};

/// view.c:2063 `static const ID3D10ShaderResourceView1Vtbl d3d10_shader_resource_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d10_shader_resource_view_vtbl: ID3D10ShaderResourceView1Vtbl = ID3D10ShaderResourceView1Vtbl {
    QueryInterface: Some(d3d10_shader_resource_view_QueryInterface),
    AddRef: Some(d3d10_shader_resource_view_AddRef),
    Release: Some(d3d10_shader_resource_view_Release),
    GetDevice: Some(d3d10_shader_resource_view_GetDevice),
    GetPrivateData: Some(d3d10_shader_resource_view_GetPrivateData),
    SetPrivateData: Some(d3d10_shader_resource_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d10_shader_resource_view_SetPrivateDataInterface),
    GetResource: Some(d3d10_shader_resource_view_GetResource),
    GetDesc: Some(d3d10_shader_resource_view_GetDesc),
    GetDesc1: Some(d3d10_shader_resource_view_GetDesc1),
};

/// view.c:2408 `static const ID3D11UnorderedAccessViewVtbl d3d11_unordered_access_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_unordered_access_view_vtbl: ID3D11UnorderedAccessViewVtbl = ID3D11UnorderedAccessViewVtbl {
    QueryInterface: Some(d3d11_unordered_access_view_QueryInterface),
    AddRef: Some(d3d11_unordered_access_view_AddRef),
    Release: Some(d3d11_unordered_access_view_Release),
    GetDevice: Some(d3d11_unordered_access_view_GetDevice),
    GetPrivateData: Some(d3d11_unordered_access_view_GetPrivateData),
    SetPrivateData: Some(d3d11_unordered_access_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_unordered_access_view_SetPrivateDataInterface),
    GetResource: Some(d3d11_unordered_access_view_GetResource),
    GetDesc: Some(d3d11_unordered_access_view_GetDesc),
};

/// view.c:2696 `static const ID3D11VideoDecoderOutputViewVtbl d3d11_video_decoder_output_view_vtbl`  (slot order: rust:types_amd64.rs)
pub static d3d11_video_decoder_output_view_vtbl: ID3D11VideoDecoderOutputViewVtbl = ID3D11VideoDecoderOutputViewVtbl {
    QueryInterface: Some(d3d11_video_decoder_output_view_QueryInterface),
    AddRef: Some(d3d11_video_decoder_output_view_AddRef),
    Release: Some(d3d11_video_decoder_output_view_Release),
    GetDevice: Some(d3d11_video_decoder_output_view_GetDevice),
    GetPrivateData: Some(d3d11_video_decoder_output_view_GetPrivateData),
    SetPrivateData: Some(d3d11_video_decoder_output_view_SetPrivateData),
    SetPrivateDataInterface: Some(d3d11_video_decoder_output_view_SetPrivateDataInterface),
    GetResource: Some(d3d11_video_decoder_output_view_GetResource),
    GetDesc: Some(d3d11_video_decoder_output_view_GetDesc),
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
// #define NONAMELESSUNION
// #define WINE_NO_NAMELESS_EXTENSION
// #include "d3d11_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3d11);
//
// static HRESULT get_resource_properties(ID3D11Resource *resource, D3D11_RESOURCE_DIMENSION *dimension,
//         DXGI_FORMAT *format, unsigned int *miplevel_count, unsigned int *layer_count)
// {
//     ID3D11Resource_GetType(resource, dimension);
//     switch (*dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//             return S_OK;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//         {
//             const struct d3d_texture1d *texture;
//
//             if (!(texture = unsafe_impl_from_ID3D11Texture1D((ID3D11Texture1D *)resource)))
//             {
//                 ERR("Cannot get implementation from ID3D11Texture1D.\n");
//                 return E_FAIL;
//             }
//
//             *format = texture->desc.Format;
//             if (miplevel_count)
//                 *miplevel_count = texture->desc.MipLevels;
//             *layer_count = texture->desc.ArraySize;
//             break;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//         {
//             const struct d3d_texture2d *texture;
//
//             if (!(texture = unsafe_impl_from_ID3D11Texture2D((ID3D11Texture2D *)resource)))
//             {
//                 ERR("Cannot get implementation from ID3D11Texture2D.\n");
//                 return E_FAIL;
//             }
//
//             *format = texture->desc.Format;
//             if (miplevel_count)
//                 *miplevel_count = texture->desc.MipLevels;
//             *layer_count = texture->desc.ArraySize;
//             break;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//         {
//             const struct d3d_texture3d *texture;
//
//             if (!(texture = unsafe_impl_from_ID3D11Texture3D((ID3D11Texture3D *)resource)))
//             {
//                 ERR("Cannot get implementation from ID3D11Texture3D.\n");
//                 return E_FAIL;
//             }
//
//             *format = texture->desc.Format;
//             if (miplevel_count)
//                 *miplevel_count = texture->desc.MipLevels;
//             *layer_count = texture->desc.Depth;
//             break;
//         }
//
//         default:
//             WARN("Invalid resource dimension %#x.\n", *dimension);
//             return E_INVALIDARG;
//     }
//
//     return S_OK;
// }
//
// static HRESULT set_dsv_desc_from_resource(D3D11_DEPTH_STENCIL_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//
//     ID3D11Resource_GetType(resource, &dimension);
//
//     desc->Flags = 0;
//
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//         {
//             D3D11_TEXTURE1D_DESC texture_desc;
//             ID3D11Texture1D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture1D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE1D doesn't implement ID3D11Texture1D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture1D_GetDesc(texture, &texture_desc);
//             ID3D11Texture1D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.ArraySize == 1)
//             {
//                 desc->ViewDimension = D3D11_DSV_DIMENSION_TEXTURE1D;
//                 desc->u.Texture1D.MipSlice = 0;
//             }
//             else
//             {
//                 desc->ViewDimension = D3D11_DSV_DIMENSION_TEXTURE1DARRAY;
//                 desc->u.Texture1DArray.MipSlice = 0;
//                 desc->u.Texture1DArray.FirstArraySlice = 0;
//                 desc->u.Texture1DArray.ArraySize = texture_desc.ArraySize;
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//         {
//             D3D11_TEXTURE2D_DESC texture_desc;
//             ID3D11Texture2D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture2D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE2D doesn't implement ID3D11Texture2D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture2D_GetDesc(texture, &texture_desc);
//             ID3D11Texture2D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.ArraySize == 1)
//             {
//                 if (texture_desc.SampleDesc.Count == 1)
//                 {
//                     desc->ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2D;
//                     desc->u.Texture2D.MipSlice = 0;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2DMS;
//                 }
//             }
//             else
//             {
//                 if (texture_desc.SampleDesc.Count == 1)
//                 {
//                     desc->ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2DARRAY;
//                     desc->u.Texture2DArray.MipSlice = 0;
//                     desc->u.Texture2DArray.FirstArraySlice = 0;
//                     desc->u.Texture2DArray.ArraySize = texture_desc.ArraySize;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY;
//                     desc->u.Texture2DMSArray.FirstArraySlice = 0;
//                     desc->u.Texture2DMSArray.ArraySize = texture_desc.ArraySize;
//                 }
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//         default:
//             WARN("Invalid resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
// }
//
// static HRESULT normalize_dsv_desc(D3D11_DEPTH_STENCIL_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//     unsigned int layer_count;
//     DXGI_FORMAT format;
//     HRESULT hr;
//
//     if (FAILED(hr = get_resource_properties(resource, &dimension, &format, NULL, &layer_count)))
//         return hr;
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//             if (desc->ViewDimension != D3D11_DSV_DIMENSION_TEXTURE1D
//                     && desc->ViewDimension != D3D11_DSV_DIMENSION_TEXTURE1DARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//             if (desc->ViewDimension != D3D11_DSV_DIMENSION_TEXTURE2D
//                     && desc->ViewDimension != D3D11_DSV_DIMENSION_TEXTURE2DARRAY
//                     && desc->ViewDimension != D3D11_DSV_DIMENSION_TEXTURE2DMS
//                     && desc->ViewDimension != D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//         default:
//             WARN("Invalid resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
//
//     if (desc->Format == DXGI_FORMAT_UNKNOWN)
//         desc->Format = format;
//
//     switch (desc->ViewDimension)
//     {
//         case D3D11_DSV_DIMENSION_TEXTURE1DARRAY:
//             if (desc->u.Texture1DArray.ArraySize == ~0u && desc->u.Texture1DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture1DArray.ArraySize = layer_count - desc->u.Texture1DArray.FirstArraySlice;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE2DARRAY:
//             if (desc->u.Texture2DArray.ArraySize == ~0u && desc->u.Texture2DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DArray.ArraySize = layer_count - desc->u.Texture2DArray.FirstArraySlice;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY:
//             if (desc->u.Texture2DMSArray.ArraySize == ~0u && desc->u.Texture2DMSArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DMSArray.ArraySize = layer_count - desc->u.Texture2DMSArray.FirstArraySlice;
//             break;
//
//         default:
//             break;
//     }
//
//     return S_OK;
// }
//
// static HRESULT set_rtv_desc_from_resource(D3D11_RENDER_TARGET_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//     HRESULT hr;
//
//     ID3D11Resource_GetType(resource, &dimension);
//
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//         {
//             ID3D11Texture1D *texture;
//             D3D11_TEXTURE1D_DESC texture_desc;
//
//             hr = ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture1D, (void **)&texture);
//             if (FAILED(hr))
//             {
//                 ERR("Resource of type TEXTURE1D doesn't implement ID3D11Texture1D?\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture1D_GetDesc(texture, &texture_desc);
//             ID3D11Texture1D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.ArraySize == 1)
//             {
//                 desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE1D;
//                 desc->u.Texture1D.MipSlice = 0;
//             }
//             else
//             {
//                 desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE1DARRAY;
//                 desc->u.Texture1DArray.MipSlice = 0;
//                 desc->u.Texture1DArray.FirstArraySlice = 0;
//                 desc->u.Texture1DArray.ArraySize = texture_desc.ArraySize;
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//         {
//             ID3D11Texture2D *texture;
//             D3D11_TEXTURE2D_DESC texture_desc;
//
//             hr = ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture2D, (void **)&texture);
//             if (FAILED(hr))
//             {
//                 ERR("Resource of type TEXTURE2D doesn't implement ID3D11Texture2D?\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture2D_GetDesc(texture, &texture_desc);
//             ID3D11Texture2D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.ArraySize == 1)
//             {
//                 if (texture_desc.SampleDesc.Count == 1)
//                 {
//                     desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2D;
//                     desc->u.Texture2D.MipSlice = 0;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2DMS;
//                 }
//             }
//             else
//             {
//                 if (texture_desc.SampleDesc.Count == 1)
//                 {
//                     desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2DARRAY;
//                     desc->u.Texture2DArray.MipSlice = 0;
//                     desc->u.Texture2DArray.FirstArraySlice = 0;
//                     desc->u.Texture2DArray.ArraySize = texture_desc.ArraySize;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY;
//                     desc->u.Texture2DMSArray.FirstArraySlice = 0;
//                     desc->u.Texture2DMSArray.ArraySize = texture_desc.ArraySize;
//                 }
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//         {
//             ID3D11Texture3D *texture;
//             D3D11_TEXTURE3D_DESC texture_desc;
//
//             hr = ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture3D, (void **)&texture);
//             if (FAILED(hr))
//             {
//                 ERR("Resource of type TEXTURE3D doesn't implement ID3D11Texture3D?\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture3D_GetDesc(texture, &texture_desc);
//             ID3D11Texture3D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             desc->ViewDimension = D3D11_RTV_DIMENSION_TEXTURE3D;
//             desc->u.Texture3D.MipSlice = 0;
//             desc->u.Texture3D.FirstWSlice = 0;
//             desc->u.Texture3D.WSize = texture_desc.Depth;
//
//             return S_OK;
//         }
//
//         default:
//             FIXME("Unhandled resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
// }
//
// static HRESULT normalize_rtv_desc(D3D11_RENDER_TARGET_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//     unsigned int layer_count;
//     DXGI_FORMAT format;
//     HRESULT hr;
//
//     if (FAILED(hr = get_resource_properties(resource, &dimension, &format, NULL, &layer_count)))
//         return hr;
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//             if (desc->ViewDimension != D3D11_RTV_DIMENSION_BUFFER)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             return S_OK;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//             if (desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE1D
//                     && desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE1DARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//             if (desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE2D
//                     && desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE2DARRAY
//                     && desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE2DMS
//                     && desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//             if (desc->ViewDimension != D3D11_RTV_DIMENSION_TEXTURE3D)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         default:
//             WARN("Invalid resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
//
//     if (desc->Format == DXGI_FORMAT_UNKNOWN)
//         desc->Format = format;
//
//     switch (desc->ViewDimension)
//     {
//         case D3D11_RTV_DIMENSION_TEXTURE1DARRAY:
//             if (desc->u.Texture1DArray.ArraySize == ~0u && desc->u.Texture1DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture1DArray.ArraySize = layer_count - desc->u.Texture1DArray.FirstArraySlice;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE2DARRAY:
//             if (desc->u.Texture2DArray.ArraySize == ~0u && desc->u.Texture2DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DArray.ArraySize = layer_count - desc->u.Texture2DArray.FirstArraySlice;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY:
//             if (desc->u.Texture2DMSArray.ArraySize == ~0u && desc->u.Texture2DMSArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DMSArray.ArraySize = layer_count - desc->u.Texture2DMSArray.FirstArraySlice;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE3D:
//             layer_count = max(1, layer_count >> desc->u.Texture3D.MipSlice);
//             if (desc->u.Texture3D.WSize == ~0u && desc->u.Texture3D.FirstWSlice < layer_count)
//                 desc->u.Texture3D.WSize = layer_count - desc->u.Texture3D.FirstWSlice;
//             break;
//
//         default:
//             break;
//     }
//
//     return S_OK;
// }
//
// static HRESULT set_srv_desc_from_resource(D3D11_SHADER_RESOURCE_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//
//     ID3D11Resource_GetType(resource, &dimension);
//
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//         {
//             D3D11_BUFFER_DESC buffer_desc;
//             ID3D11Buffer *buffer;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Buffer, (void **)&buffer)))
//             {
//                 ERR("Resource of type BUFFER doesn't implement ID3D11Buffer.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Buffer_GetDesc(buffer, &buffer_desc);
//             ID3D11Buffer_Release(buffer);
//
//             if (buffer_desc.MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED)
//             {
//                 desc->Format = DXGI_FORMAT_UNKNOWN;
//                 desc->ViewDimension = D3D11_SRV_DIMENSION_BUFFER;
//                 desc->u.Buffer.u1.FirstElement = 0;
//                 desc->u.Buffer.u2.NumElements = buffer_desc.ByteWidth / buffer_desc.StructureByteStride;
//                 return S_OK;
//             }
//
//             return E_INVALIDARG;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//         {
//             D3D11_TEXTURE1D_DESC texture_desc;
//             ID3D11Texture1D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture1D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE1D doesn't implement ID3D11Texture1D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture1D_GetDesc(texture, &texture_desc);
//             ID3D11Texture1D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.ArraySize == 1)
//             {
//                 desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE1D;
//                 desc->u.Texture1D.MostDetailedMip = 0;
//                 desc->u.Texture1D.MipLevels = texture_desc.MipLevels;
//             }
//             else
//             {
//                 desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE1DARRAY;
//                 desc->u.Texture1DArray.MostDetailedMip = 0;
//                 desc->u.Texture1DArray.MipLevels = texture_desc.MipLevels;
//                 desc->u.Texture1DArray.FirstArraySlice = 0;
//                 desc->u.Texture1DArray.ArraySize = texture_desc.ArraySize;
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//         {
//             D3D11_TEXTURE2D_DESC texture_desc;
//             ID3D11Texture2D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture2D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE2D doesn't implement ID3D11Texture2D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture2D_GetDesc(texture, &texture_desc);
//             ID3D11Texture2D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.MiscFlags & D3D11_RESOURCE_MISC_TEXTURECUBE)
//             {
//                 if (texture_desc.ArraySize >= 12)
//                 {
//                     desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURECUBEARRAY;
//                     desc->u.TextureCubeArray.MostDetailedMip = 0;
//                     desc->u.TextureCubeArray.MipLevels = texture_desc.MipLevels;
//                     desc->u.TextureCubeArray.First2DArrayFace = 0;
//                     desc->u.TextureCubeArray.NumCubes = texture_desc.ArraySize / 6;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURECUBE;
//                     desc->u.TextureCube.MostDetailedMip = 0;
//                     desc->u.TextureCube.MipLevels = texture_desc.MipLevels;
//                 }
//             }
//             else if (texture_desc.ArraySize == 1)
//             {
//                 if (texture_desc.SampleDesc.Count == 1)
//                 {
//                     desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2D;
//                     desc->u.Texture2D.MostDetailedMip = 0;
//                     desc->u.Texture2D.MipLevels = texture_desc.MipLevels;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2DMS;
//                 }
//             }
//             else
//             {
//                 if (texture_desc.SampleDesc.Count == 1)
//                 {
//                     desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2DARRAY;
//                     desc->u.Texture2DArray.MostDetailedMip = 0;
//                     desc->u.Texture2DArray.MipLevels = texture_desc.MipLevels;
//                     desc->u.Texture2DArray.FirstArraySlice = 0;
//                     desc->u.Texture2DArray.ArraySize = texture_desc.ArraySize;
//                 }
//                 else
//                 {
//                     desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY;
//                     desc->u.Texture2DMSArray.FirstArraySlice = 0;
//                     desc->u.Texture2DMSArray.ArraySize = texture_desc.ArraySize;
//                 }
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//         {
//             D3D11_TEXTURE3D_DESC texture_desc;
//             ID3D11Texture3D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture3D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE3D doesn't implement ID3D11Texture3D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture3D_GetDesc(texture, &texture_desc);
//             ID3D11Texture3D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             desc->ViewDimension = D3D11_SRV_DIMENSION_TEXTURE3D;
//             desc->u.Texture3D.MostDetailedMip = 0;
//             desc->u.Texture3D.MipLevels = texture_desc.MipLevels;
//
//             return S_OK;
//         }
//
//         default:
//             WARN("Invalid resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
// }
//
// static HRESULT normalize_srv_desc(D3D11_SHADER_RESOURCE_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     unsigned int miplevel_count, layer_count;
//     D3D11_RESOURCE_DIMENSION dimension;
//     DXGI_FORMAT format;
//     HRESULT hr;
//
//     if (FAILED(hr = get_resource_properties(resource, &dimension, &format, &miplevel_count, &layer_count)))
//         return hr;
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//             if (desc->ViewDimension != D3D11_SRV_DIMENSION_BUFFER
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_BUFFEREX)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             if (!desc->u.Buffer.u2.NumElements)
//             {
//                 WARN("Zero sized buffer view.\n");
//                 return E_INVALIDARG;
//             }
//             return S_OK;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//             if (desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE1D
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE1DARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//             if (desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2D
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2DARRAY
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2DMS
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURECUBE
//                     && desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURECUBEARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//             if (desc->ViewDimension != D3D11_SRV_DIMENSION_TEXTURE3D)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         default:
//             WARN("Invalid resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
//
//     if (desc->Format == DXGI_FORMAT_UNKNOWN)
//         desc->Format = format;
//
//     switch (desc->ViewDimension)
//     {
//         case D3D11_SRV_DIMENSION_TEXTURE1D:
//             if (desc->u.Texture1D.MipLevels == ~0u && desc->u.Texture1D.MostDetailedMip < miplevel_count)
//                 desc->u.Texture1D.MipLevels = miplevel_count - desc->u.Texture1D.MostDetailedMip;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE1DARRAY:
//             if (desc->u.Texture1DArray.MipLevels == ~0u && desc->u.Texture1DArray.MostDetailedMip < miplevel_count)
//                 desc->u.Texture1DArray.MipLevels = miplevel_count - desc->u.Texture1DArray.MostDetailedMip;
//             if (desc->u.Texture1DArray.ArraySize == ~0u && desc->u.Texture1DArray.FirstArraySlice < miplevel_count)
//                 desc->u.Texture1DArray.ArraySize = layer_count - desc->u.Texture1DArray.FirstArraySlice;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2D:
//             if (desc->u.Texture2D.MipLevels == ~0u && desc->u.Texture2D.MostDetailedMip < miplevel_count)
//                 desc->u.Texture2D.MipLevels = miplevel_count - desc->u.Texture2D.MostDetailedMip;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2DARRAY:
//             if (desc->u.Texture2DArray.MipLevels == ~0u && desc->u.Texture2DArray.MostDetailedMip < miplevel_count)
//                 desc->u.Texture2DArray.MipLevels = miplevel_count - desc->u.Texture2DArray.MostDetailedMip;
//             if (desc->u.Texture2DArray.ArraySize == ~0u && desc->u.Texture2DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DArray.ArraySize = layer_count - desc->u.Texture2DArray.FirstArraySlice;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY:
//             if (desc->u.Texture2DMSArray.ArraySize == ~0u && desc->u.Texture2DMSArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DMSArray.ArraySize = layer_count - desc->u.Texture2DMSArray.FirstArraySlice;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE3D:
//             if (desc->u.Texture3D.MipLevels == ~0u && desc->u.Texture3D.MostDetailedMip < miplevel_count)
//                 desc->u.Texture3D.MipLevels = miplevel_count - desc->u.Texture3D.MostDetailedMip;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURECUBE:
//             if (desc->u.TextureCube.MipLevels == ~0u && desc->u.TextureCube.MostDetailedMip < miplevel_count)
//                 desc->u.TextureCube.MipLevels = miplevel_count - desc->u.TextureCube.MostDetailedMip;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURECUBEARRAY:
//             if (desc->u.TextureCubeArray.MipLevels == ~0u && desc->u.TextureCubeArray.MostDetailedMip < miplevel_count)
//                 desc->u.TextureCubeArray.MipLevels = miplevel_count - desc->u.TextureCubeArray.MostDetailedMip;
//             if (desc->u.TextureCubeArray.NumCubes == ~0u && desc->u.TextureCubeArray.First2DArrayFace < layer_count)
//                 desc->u.TextureCubeArray.NumCubes = (layer_count - desc->u.TextureCubeArray.First2DArrayFace) / 6;
//             break;
//
//         default:
//             break;
//     }
//
//     return S_OK;
// }
//
// static HRESULT set_uav_desc_from_resource(D3D11_UNORDERED_ACCESS_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//
//     ID3D11Resource_GetType(resource, &dimension);
//
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//         {
//             D3D11_BUFFER_DESC buffer_desc;
//             ID3D11Buffer *buffer;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Buffer, (void **)&buffer)))
//             {
//                 ERR("Resource of type BUFFER doesn't implement ID3D11Buffer.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Buffer_GetDesc(buffer, &buffer_desc);
//             ID3D11Buffer_Release(buffer);
//
//             if (buffer_desc.MiscFlags & D3D11_RESOURCE_MISC_BUFFER_STRUCTURED)
//             {
//                 desc->Format = DXGI_FORMAT_UNKNOWN;
//                 desc->ViewDimension = D3D11_UAV_DIMENSION_BUFFER;
//                 desc->u.Buffer.FirstElement = 0;
//                 desc->u.Buffer.NumElements = buffer_desc.ByteWidth / buffer_desc.StructureByteStride;
//                 desc->u.Buffer.Flags = 0;
//                 return S_OK;
//             }
//
//             return E_INVALIDARG;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//         {
//             D3D11_TEXTURE2D_DESC texture_desc;
//             ID3D11Texture2D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture2D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE2D doesn't implement ID3D11Texture2D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture2D_GetDesc(texture, &texture_desc);
//             ID3D11Texture2D_Release(texture);
//
//             if (texture_desc.SampleDesc.Count != 1)
//             {
//                 WARN("Trying to create view for multisample texture.\n");
//                 return E_INVALIDARG;
//             }
//
//             desc->Format = texture_desc.Format;
//             if (texture_desc.ArraySize == 1)
//             {
//                 desc->ViewDimension = D3D11_UAV_DIMENSION_TEXTURE2D;
//                 desc->u.Texture2D.MipSlice = 0;
//             }
//             else
//             {
//                 desc->ViewDimension = D3D11_UAV_DIMENSION_TEXTURE2DARRAY;
//                 desc->u.Texture2DArray.MipSlice = 0;
//                 desc->u.Texture2DArray.FirstArraySlice = 0;
//                 desc->u.Texture2DArray.ArraySize = texture_desc.ArraySize;
//             }
//
//             return S_OK;
//         }
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//         {
//             D3D11_TEXTURE3D_DESC texture_desc;
//             ID3D11Texture3D *texture;
//
//             if (FAILED(ID3D11Resource_QueryInterface(resource, &IID_ID3D11Texture3D, (void **)&texture)))
//             {
//                 ERR("Resource of type TEXTURE3D doesn't implement ID3D11Texture3D.\n");
//                 return E_INVALIDARG;
//             }
//
//             ID3D11Texture3D_GetDesc(texture, &texture_desc);
//             ID3D11Texture3D_Release(texture);
//
//             desc->Format = texture_desc.Format;
//             desc->ViewDimension = D3D11_UAV_DIMENSION_TEXTURE3D;
//             desc->u.Texture3D.MipSlice = 0;
//             desc->u.Texture3D.FirstWSlice = 0;
//             desc->u.Texture3D.WSize = texture_desc.Depth;
//
//             return S_OK;
//         }
//
//         default:
//             FIXME("Unhandled resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
// }
//
// static HRESULT normalize_uav_desc(D3D11_UNORDERED_ACCESS_VIEW_DESC *desc, ID3D11Resource *resource)
// {
//     D3D11_RESOURCE_DIMENSION dimension;
//     unsigned int layer_count;
//     DXGI_FORMAT format;
//     HRESULT hr;
//
//     if (FAILED(hr = get_resource_properties(resource, &dimension, &format, NULL, &layer_count)))
//         return hr;
//     switch (dimension)
//     {
//         case D3D11_RESOURCE_DIMENSION_BUFFER:
//             if (desc->ViewDimension != D3D11_UAV_DIMENSION_BUFFER)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             return S_OK;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE1D:
//             if (desc->ViewDimension != D3D11_UAV_DIMENSION_TEXTURE1D
//                     && desc->ViewDimension != D3D11_UAV_DIMENSION_TEXTURE1DARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE2D:
//             if (desc->ViewDimension != D3D11_UAV_DIMENSION_TEXTURE2D
//                     && desc->ViewDimension != D3D11_UAV_DIMENSION_TEXTURE2DARRAY)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         case D3D11_RESOURCE_DIMENSION_TEXTURE3D:
//             if (desc->ViewDimension != D3D11_UAV_DIMENSION_TEXTURE3D)
//             {
//                 WARN("Incompatible dimensions %#x, %#x.\n", dimension, desc->ViewDimension);
//                 return E_INVALIDARG;
//             }
//             break;
//
//         default:
//             WARN("Invalid resource dimension %#x.\n", dimension);
//             return E_INVALIDARG;
//     }
//
//     if (desc->Format == DXGI_FORMAT_UNKNOWN)
//         desc->Format = format;
//
//     switch (desc->ViewDimension)
//     {
//         case D3D11_UAV_DIMENSION_TEXTURE1DARRAY:
//             if (desc->u.Texture1DArray.ArraySize == ~0u && desc->u.Texture1DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture1DArray.ArraySize = layer_count - desc->u.Texture1DArray.FirstArraySlice;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE2DARRAY:
//             if (desc->u.Texture2DArray.ArraySize == ~0u && desc->u.Texture2DArray.FirstArraySlice < layer_count)
//                 desc->u.Texture2DArray.ArraySize = layer_count - desc->u.Texture2DArray.FirstArraySlice;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE3D:
//             layer_count = max(1, layer_count >> desc->u.Texture3D.MipSlice);
//             if (desc->u.Texture3D.WSize == ~0u && desc->u.Texture3D.FirstWSlice < layer_count)
//                 desc->u.Texture3D.WSize = layer_count - desc->u.Texture3D.FirstWSlice;
//             break;
//
//         default:
//             break;
//     }
//
//     return S_OK;
// }
//
// /* ID3D11DepthStencilView methods */
//
// static inline struct d3d_depthstencil_view *impl_from_ID3D11DepthStencilView(ID3D11DepthStencilView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_depthstencil_view, ID3D11DepthStencilView_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_depthstencil_view_QueryInterface(ID3D11DepthStencilView *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11DepthStencilView)
//             || IsEqualGUID(riid, &IID_ID3D11View)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11DepthStencilView_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10DepthStencilView)
//             || IsEqualGUID(riid, &IID_ID3D10View)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         ID3D10DepthStencilView_AddRef(&view->ID3D10DepthStencilView_iface);
//         *object = &view->ID3D10DepthStencilView_iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_depthstencil_view_AddRef(ID3D11DepthStencilView *iface)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//     ULONG refcount = InterlockedIncrement(&view->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", view, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(view->device);
//         wined3d_rendertarget_view_incref(view->wined3d_view);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_depthstencil_view_Release(ID3D11DepthStencilView *iface)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//     ULONG refcount = InterlockedDecrement(&view->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", view, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = view->device;
//         wined3d_rendertarget_view_decref(view->wined3d_view);
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_depthstencil_view_GetDevice(ID3D11DepthStencilView *iface,
//         ID3D11Device **device)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)view->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_depthstencil_view_GetPrivateData(ID3D11DepthStencilView *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_depthstencil_view_SetPrivateData(ID3D11DepthStencilView *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_depthstencil_view_SetPrivateDataInterface(ID3D11DepthStencilView *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d11_depthstencil_view_GetResource(ID3D11DepthStencilView *iface,
//         ID3D11Resource **resource)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     *resource = view->resource;
//     ID3D11Resource_AddRef(*resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_depthstencil_view_GetDesc(ID3D11DepthStencilView *iface,
//         D3D11_DEPTH_STENCIL_VIEW_DESC *desc)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D11DepthStencilView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     *desc = view->desc;
// }
//
// static const struct ID3D11DepthStencilViewVtbl d3d11_depthstencil_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_depthstencil_view_QueryInterface,
//     d3d11_depthstencil_view_AddRef,
//     d3d11_depthstencil_view_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_depthstencil_view_GetDevice,
//     d3d11_depthstencil_view_GetPrivateData,
//     d3d11_depthstencil_view_SetPrivateData,
//     d3d11_depthstencil_view_SetPrivateDataInterface,
//     /* ID3D11View methods */
//     d3d11_depthstencil_view_GetResource,
//     /* ID3D11DepthStencilView methods */
//     d3d11_depthstencil_view_GetDesc,
// };
//
// /* ID3D10DepthStencilView methods */
//
// static inline struct d3d_depthstencil_view *impl_from_ID3D10DepthStencilView(ID3D10DepthStencilView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_depthstencil_view, ID3D10DepthStencilView_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_depthstencil_view_QueryInterface(ID3D10DepthStencilView *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     return d3d11_depthstencil_view_QueryInterface(&view->ID3D11DepthStencilView_iface, riid, object);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_depthstencil_view_AddRef(ID3D10DepthStencilView *iface)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_depthstencil_view_AddRef(&view->ID3D11DepthStencilView_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_depthstencil_view_Release(ID3D10DepthStencilView *iface)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_depthstencil_view_Release(&view->ID3D11DepthStencilView_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_depthstencil_view_GetDevice(ID3D10DepthStencilView *iface, ID3D10Device **device)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(view->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_depthstencil_view_GetPrivateData(ID3D10DepthStencilView *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_depthstencil_view_SetPrivateData(ID3D10DepthStencilView *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_depthstencil_view_SetPrivateDataInterface(ID3D10DepthStencilView *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// /* ID3D10View methods */
//
// static void STDMETHODCALLTYPE d3d10_depthstencil_view_GetResource(ID3D10DepthStencilView *iface,
//         ID3D10Resource **resource)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     ID3D11Resource_QueryInterface(view->resource, &IID_ID3D10Resource, (void **)resource);
// }
//
// /* ID3D10DepthStencilView methods */
//
// static void STDMETHODCALLTYPE d3d10_depthstencil_view_GetDesc(ID3D10DepthStencilView *iface,
//         D3D10_DEPTH_STENCIL_VIEW_DESC *desc)
// {
//     struct d3d_depthstencil_view *view = impl_from_ID3D10DepthStencilView(iface);
//     const D3D11_DEPTH_STENCIL_VIEW_DESC *d3d11_desc = &view->desc;
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     desc->Format = d3d11_desc->Format;
//     desc->ViewDimension = (D3D10_DSV_DIMENSION)d3d11_desc->ViewDimension;
//     memcpy(&desc->u, &d3d11_desc->u, sizeof(desc->u));
// }
//
// static const struct ID3D10DepthStencilViewVtbl d3d10_depthstencil_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_depthstencil_view_QueryInterface,
//     d3d10_depthstencil_view_AddRef,
//     d3d10_depthstencil_view_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_depthstencil_view_GetDevice,
//     d3d10_depthstencil_view_GetPrivateData,
//     d3d10_depthstencil_view_SetPrivateData,
//     d3d10_depthstencil_view_SetPrivateDataInterface,
//     /* ID3D10View methods */
//     d3d10_depthstencil_view_GetResource,
//     /* ID3D10DepthStencilView methods */
//     d3d10_depthstencil_view_GetDesc,
// };
//
// static void STDMETHODCALLTYPE d3d_depth_stencil_view_wined3d_object_destroyed(void *parent)
// {
//     struct d3d_depthstencil_view *view = parent;
//
//     wined3d_private_store_cleanup(&view->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_depth_stencil_view_wined3d_parent_ops =
// {
//     d3d_depth_stencil_view_wined3d_object_destroyed,
// };
//
// static void wined3d_depth_stencil_view_desc_from_d3d11(struct wined3d_view_desc *wined3d_desc,
//         const D3D11_DEPTH_STENCIL_VIEW_DESC *desc)
// {
//     wined3d_desc->format_id = wined3dformat_from_dxgi_format(desc->Format);
//
//     wined3d_desc->flags = 0;
//     if (desc->Flags & D3D11_DSV_READ_ONLY_DEPTH)
//         wined3d_desc->flags |= WINED3D_VIEW_READ_ONLY_DEPTH;
//     if (desc->Flags & D3D11_DSV_READ_ONLY_STENCIL)
//         wined3d_desc->flags |= WINED3D_VIEW_READ_ONLY_STENCIL;
//
//     wined3d_desc->u.texture.level_count = 1;
//     switch (desc->ViewDimension)
//     {
//         case D3D11_DSV_DIMENSION_TEXTURE1D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE1DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1DArray.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture1DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture1DArray.ArraySize;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE2D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE2DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2DArray.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DArray.ArraySize;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE2DMS:
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DMSArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DMSArray.ArraySize;
//             break;
//
//         default:
//             FIXME("Unhandled view dimension %#x.\n", desc->ViewDimension);
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//     }
// }
//
// static HRESULT d3d_depthstencil_view_init(struct d3d_depthstencil_view *view, struct d3d_device *device,
//         ID3D11Resource *resource, const D3D11_DEPTH_STENCIL_VIEW_DESC *desc)
// {
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_view_desc wined3d_desc;
//     HRESULT hr;
//
//     view->ID3D11DepthStencilView_iface.lpVtbl = &d3d11_depthstencil_view_vtbl;
//     view->ID3D10DepthStencilView_iface.lpVtbl = &d3d10_depthstencil_view_vtbl;
//     view->refcount = 1;
//
//     if (!desc)
//     {
//         hr = set_dsv_desc_from_resource(&view->desc, resource);
//     }
//     else
//     {
//         view->desc = *desc;
//         hr = normalize_dsv_desc(&view->desc, resource);
//     }
//     if (FAILED(hr))
//         return hr;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_resource = wined3d_resource_from_d3d11_resource(resource)))
//     {
//         wined3d_mutex_unlock();
//         ERR("Failed to get wined3d resource for d3d11 resource %p.\n", resource);
//         return E_FAIL;
//     }
//
//     wined3d_depth_stencil_view_desc_from_d3d11(&wined3d_desc, &view->desc);
//     if (FAILED(hr = wined3d_rendertarget_view_create(&wined3d_desc, wined3d_resource,
//             view, &d3d_depth_stencil_view_wined3d_parent_ops, &view->wined3d_view)))
//     {
//         wined3d_mutex_unlock();
//         WARN("Failed to create a wined3d rendertarget view, hr %#lx.\n", hr);
//         return hr;
//     }
//
//     wined3d_private_store_init(&view->private_store);
//     wined3d_mutex_unlock();
//     view->resource = resource;
//     ID3D11Device2_AddRef(view->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_depthstencil_view_create(struct d3d_device *device, ID3D11Resource *resource,
//         const D3D11_DEPTH_STENCIL_VIEW_DESC *desc, struct d3d_depthstencil_view **view)
// {
//     struct d3d_depthstencil_view *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_depthstencil_view_init(object, device, resource, desc)))
//     {
//         WARN("Failed to initialise depth/stencil view, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created depthstencil view %p.\n", object);
//     *view = object;
//
//     return S_OK;
// }
//
// struct d3d_depthstencil_view *unsafe_impl_from_ID3D11DepthStencilView(ID3D11DepthStencilView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_depthstencil_view_vtbl);
//
//     return impl_from_ID3D11DepthStencilView(iface);
// }
//
// struct d3d_depthstencil_view *unsafe_impl_from_ID3D10DepthStencilView(ID3D10DepthStencilView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d10_depthstencil_view_vtbl);
//
//     return impl_from_ID3D10DepthStencilView(iface);
// }
//
// /* ID3D11RenderTargetView methods */
//
// static inline struct d3d_rendertarget_view *impl_from_ID3D11RenderTargetView(ID3D11RenderTargetView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_rendertarget_view, ID3D11RenderTargetView_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_rendertarget_view_QueryInterface(ID3D11RenderTargetView *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11RenderTargetView)
//             || IsEqualGUID(riid, &IID_ID3D11View)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11RenderTargetView_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10RenderTargetView)
//             || IsEqualGUID(riid, &IID_ID3D10View)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         ID3D10RenderTargetView_AddRef(&view->ID3D10RenderTargetView_iface);
//         *object = &view->ID3D10RenderTargetView_iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_rendertarget_view_AddRef(ID3D11RenderTargetView *iface)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//     ULONG refcount = InterlockedIncrement(&view->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", view, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(view->device);
//         wined3d_rendertarget_view_incref(view->wined3d_view);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_rendertarget_view_Release(ID3D11RenderTargetView *iface)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//     ULONG refcount = InterlockedDecrement(&view->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", view, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = view->device;
//         wined3d_rendertarget_view_decref(view->wined3d_view);
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_rendertarget_view_GetDevice(ID3D11RenderTargetView *iface,
//         ID3D11Device **device)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)view->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_rendertarget_view_GetPrivateData(ID3D11RenderTargetView *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_rendertarget_view_SetPrivateData(ID3D11RenderTargetView *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_rendertarget_view_SetPrivateDataInterface(ID3D11RenderTargetView *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d11_rendertarget_view_GetResource(ID3D11RenderTargetView *iface,
//         ID3D11Resource **resource)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     *resource = view->resource;
//     ID3D11Resource_AddRef(*resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_rendertarget_view_GetDesc(ID3D11RenderTargetView *iface,
//         D3D11_RENDER_TARGET_VIEW_DESC *desc)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D11RenderTargetView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     *desc = view->desc;
// }
//
// static const struct ID3D11RenderTargetViewVtbl d3d11_rendertarget_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_rendertarget_view_QueryInterface,
//     d3d11_rendertarget_view_AddRef,
//     d3d11_rendertarget_view_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_rendertarget_view_GetDevice,
//     d3d11_rendertarget_view_GetPrivateData,
//     d3d11_rendertarget_view_SetPrivateData,
//     d3d11_rendertarget_view_SetPrivateDataInterface,
//     /* ID3D11View methods */
//     d3d11_rendertarget_view_GetResource,
//     /* ID3D11RenderTargetView methods */
//     d3d11_rendertarget_view_GetDesc,
// };
//
// /* ID3D10RenderTargetView methods */
//
// static inline struct d3d_rendertarget_view *impl_from_ID3D10RenderTargetView(ID3D10RenderTargetView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_rendertarget_view, ID3D10RenderTargetView_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_rendertarget_view_QueryInterface(ID3D10RenderTargetView *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     return d3d11_rendertarget_view_QueryInterface(&view->ID3D11RenderTargetView_iface, riid, object);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_rendertarget_view_AddRef(ID3D10RenderTargetView *iface)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_rendertarget_view_AddRef(&view->ID3D11RenderTargetView_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_rendertarget_view_Release(ID3D10RenderTargetView *iface)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_rendertarget_view_Release(&view->ID3D11RenderTargetView_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_rendertarget_view_GetDevice(ID3D10RenderTargetView *iface, ID3D10Device **device)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(view->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_rendertarget_view_GetPrivateData(ID3D10RenderTargetView *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_rendertarget_view_SetPrivateData(ID3D10RenderTargetView *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_rendertarget_view_SetPrivateDataInterface(ID3D10RenderTargetView *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// /* ID3D10View methods */
//
// static void STDMETHODCALLTYPE d3d10_rendertarget_view_GetResource(ID3D10RenderTargetView *iface,
//         ID3D10Resource **resource)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, resource %p\n", iface, resource);
//
//     ID3D11Resource_QueryInterface(view->resource, &IID_ID3D10Resource, (void **)resource);
// }
//
// /* ID3D10RenderTargetView methods */
//
// static void STDMETHODCALLTYPE d3d10_rendertarget_view_GetDesc(ID3D10RenderTargetView *iface,
//         D3D10_RENDER_TARGET_VIEW_DESC *desc)
// {
//     struct d3d_rendertarget_view *view = impl_from_ID3D10RenderTargetView(iface);
//
//     TRACE("iface %p, desc %p\n", iface, desc);
//
//     memcpy(desc, &view->desc, sizeof(*desc));
// }
//
// static const struct ID3D10RenderTargetViewVtbl d3d10_rendertarget_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_rendertarget_view_QueryInterface,
//     d3d10_rendertarget_view_AddRef,
//     d3d10_rendertarget_view_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_rendertarget_view_GetDevice,
//     d3d10_rendertarget_view_GetPrivateData,
//     d3d10_rendertarget_view_SetPrivateData,
//     d3d10_rendertarget_view_SetPrivateDataInterface,
//     /* ID3D10View methods */
//     d3d10_rendertarget_view_GetResource,
//     /* ID3D10RenderTargetView methods */
//     d3d10_rendertarget_view_GetDesc,
// };
//
// static void STDMETHODCALLTYPE d3d_render_target_view_wined3d_object_destroyed(void *parent)
// {
//     struct d3d_rendertarget_view *view = parent;
//
//     wined3d_private_store_cleanup(&view->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_render_target_view_wined3d_parent_ops =
// {
//     d3d_render_target_view_wined3d_object_destroyed,
// };
//
// static void wined3d_rendertarget_view_desc_from_d3d11(struct wined3d_view_desc *wined3d_desc,
//         const D3D11_RENDER_TARGET_VIEW_DESC *desc)
// {
//     wined3d_desc->format_id = wined3dformat_from_dxgi_format(desc->Format);
//
//     wined3d_desc->flags = 0;
//     wined3d_desc->u.texture.level_count = 1;
//     switch (desc->ViewDimension)
//     {
//         case D3D11_RTV_DIMENSION_BUFFER:
//             wined3d_desc->u.buffer.start_idx = desc->u.Buffer.u1.FirstElement;
//             wined3d_desc->u.buffer.count = desc->u.Buffer.u2.NumElements;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE1D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE1DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1DArray.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture1DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture1DArray.ArraySize;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE2D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE2DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2DArray.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DArray.ArraySize;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE2DMS:
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DMSArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DMSArray.ArraySize;
//             break;
//
//         case D3D11_RTV_DIMENSION_TEXTURE3D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture3D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture3D.FirstWSlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture3D.WSize;
//             break;
//
//         default:
//             FIXME("Unhandled view dimension %#x.\n", desc->ViewDimension);
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//     }
// }
//
// static HRESULT d3d_rendertarget_view_init(struct d3d_rendertarget_view *view, struct d3d_device *device,
//         ID3D11Resource *resource, const D3D11_RENDER_TARGET_VIEW_DESC *desc)
// {
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_view_desc wined3d_desc;
//     HRESULT hr;
//
//     view->ID3D11RenderTargetView_iface.lpVtbl = &d3d11_rendertarget_view_vtbl;
//     view->ID3D10RenderTargetView_iface.lpVtbl = &d3d10_rendertarget_view_vtbl;
//     view->refcount = 1;
//
//     if (!desc)
//     {
//         hr = set_rtv_desc_from_resource(&view->desc, resource);
//     }
//     else
//     {
//         view->desc = *desc;
//         hr = normalize_rtv_desc(&view->desc, resource);
//     }
//     if (FAILED(hr))
//         return hr;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_resource = wined3d_resource_from_d3d11_resource(resource)))
//     {
//         wined3d_mutex_unlock();
//         ERR("Failed to get wined3d resource for d3d11 resource %p.\n", resource);
//         return E_FAIL;
//     }
//
//     wined3d_rendertarget_view_desc_from_d3d11(&wined3d_desc, &view->desc);
//     if (FAILED(hr = wined3d_rendertarget_view_create(&wined3d_desc, wined3d_resource,
//             view, &d3d_render_target_view_wined3d_parent_ops, &view->wined3d_view)))
//     {
//         wined3d_mutex_unlock();
//         WARN("Failed to create a wined3d rendertarget view, hr %#lx.\n", hr);
//         return hr;
//     }
//
//     wined3d_private_store_init(&view->private_store);
//     wined3d_mutex_unlock();
//     view->resource = resource;
//     ID3D11Device2_AddRef(view->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_rendertarget_view_create(struct d3d_device *device, ID3D11Resource *resource,
//         const D3D11_RENDER_TARGET_VIEW_DESC *desc, struct d3d_rendertarget_view **view)
// {
//     struct d3d_rendertarget_view *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_rendertarget_view_init(object, device, resource, desc)))
//     {
//         WARN("Failed to initialise rendertarget view, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created rendertarget view %p.\n", object);
//     *view = object;
//
//     return S_OK;
// }
//
// struct d3d_rendertarget_view *unsafe_impl_from_ID3D11RenderTargetView(ID3D11RenderTargetView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_rendertarget_view_vtbl);
//
//     return impl_from_ID3D11RenderTargetView(iface);
// }
//
// struct d3d_rendertarget_view *unsafe_impl_from_ID3D10RenderTargetView(ID3D10RenderTargetView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d10_rendertarget_view_vtbl);
//
//     return impl_from_ID3D10RenderTargetView(iface);
// }
//
// /* ID3D11ShaderResourceView methods */
//
// static inline struct d3d_shader_resource_view *impl_from_ID3D11ShaderResourceView(ID3D11ShaderResourceView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_shader_resource_view, ID3D11ShaderResourceView_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_shader_resource_view_QueryInterface(ID3D11ShaderResourceView *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11ShaderResourceView)
//             || IsEqualGUID(riid, &IID_ID3D11View)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11ShaderResourceView_AddRef(iface);
//         *object = iface;
//         return S_OK;
//     }
//
//     if (IsEqualGUID(riid, &IID_ID3D10ShaderResourceView1)
//             || IsEqualGUID(riid, &IID_ID3D10ShaderResourceView)
//             || IsEqualGUID(riid, &IID_ID3D10View)
//             || IsEqualGUID(riid, &IID_ID3D10DeviceChild))
//     {
//         ID3D10ShaderResourceView1_AddRef(&view->ID3D10ShaderResourceView1_iface);
//         *object = &view->ID3D10ShaderResourceView1_iface;
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_shader_resource_view_AddRef(ID3D11ShaderResourceView *iface)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//     ULONG refcount = InterlockedIncrement(&view->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", view, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(view->device);
//         wined3d_shader_resource_view_incref(view->wined3d_view);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_shader_resource_view_Release(ID3D11ShaderResourceView *iface)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//     ULONG refcount = InterlockedDecrement(&view->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", view, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = view->device;
//         wined3d_shader_resource_view_decref(view->wined3d_view);
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_shader_resource_view_GetDevice(ID3D11ShaderResourceView *iface,
//         ID3D11Device **device)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     *device = (ID3D11Device *)view->device;
//     ID3D11Device_AddRef(*device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_shader_resource_view_GetPrivateData(ID3D11ShaderResourceView *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_shader_resource_view_SetPrivateData(ID3D11ShaderResourceView *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_shader_resource_view_SetPrivateDataInterface(ID3D11ShaderResourceView *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d11_shader_resource_view_GetResource(ID3D11ShaderResourceView *iface,
//         ID3D11Resource **resource)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     *resource = view->resource;
//     ID3D11Resource_AddRef(*resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_shader_resource_view_GetDesc(ID3D11ShaderResourceView *iface,
//         D3D11_SHADER_RESOURCE_VIEW_DESC *desc)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D11ShaderResourceView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     *desc = view->desc;
// }
//
// static const struct ID3D11ShaderResourceViewVtbl d3d11_shader_resource_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_shader_resource_view_QueryInterface,
//     d3d11_shader_resource_view_AddRef,
//     d3d11_shader_resource_view_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_shader_resource_view_GetDevice,
//     d3d11_shader_resource_view_GetPrivateData,
//     d3d11_shader_resource_view_SetPrivateData,
//     d3d11_shader_resource_view_SetPrivateDataInterface,
//     /* ID3D11View methods */
//     d3d11_shader_resource_view_GetResource,
//     /* ID3D11ShaderResourceView methods */
//     d3d11_shader_resource_view_GetDesc,
// };
//
// /* ID3D10ShaderResourceView methods */
//
// static inline struct d3d_shader_resource_view *impl_from_ID3D10ShaderResourceView(ID3D10ShaderResourceView1 *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_shader_resource_view, ID3D10ShaderResourceView1_iface);
// }
//
// /* IUnknown methods */
//
// static HRESULT STDMETHODCALLTYPE d3d10_shader_resource_view_QueryInterface(ID3D10ShaderResourceView1 *iface,
//         REFIID riid, void **object)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     return d3d11_shader_resource_view_QueryInterface(&view->ID3D11ShaderResourceView_iface, riid, object);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_shader_resource_view_AddRef(ID3D10ShaderResourceView1 *iface)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_shader_resource_view_AddRef(&view->ID3D11ShaderResourceView_iface);
// }
//
// static ULONG STDMETHODCALLTYPE d3d10_shader_resource_view_Release(ID3D10ShaderResourceView1 *iface)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p.\n", iface);
//
//     return d3d11_shader_resource_view_Release(&view->ID3D11ShaderResourceView_iface);
// }
//
// /* ID3D10DeviceChild methods */
//
// static void STDMETHODCALLTYPE d3d10_shader_resource_view_GetDevice(ID3D10ShaderResourceView1 *iface,
//         ID3D10Device **device)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device2_QueryInterface(view->device, &IID_ID3D10Device, (void **)device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_shader_resource_view_GetPrivateData(ID3D10ShaderResourceView1 *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_shader_resource_view_SetPrivateData(ID3D10ShaderResourceView1 *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n",
//             iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d10_shader_resource_view_SetPrivateDataInterface(ID3D10ShaderResourceView1 *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// /* ID3D10View methods */
//
// static void STDMETHODCALLTYPE d3d10_shader_resource_view_GetResource(ID3D10ShaderResourceView1 *iface,
//         ID3D10Resource **resource)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     ID3D11Resource_QueryInterface(view->resource, &IID_ID3D10Resource, (void **)resource);
// }
//
// /* ID3D10ShaderResourceView methods */
//
// static void STDMETHODCALLTYPE d3d10_shader_resource_view_GetDesc(ID3D10ShaderResourceView1 *iface,
//         D3D10_SHADER_RESOURCE_VIEW_DESC *desc)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     memcpy(desc, &view->desc, sizeof(*desc));
// }
//
// static void STDMETHODCALLTYPE d3d10_shader_resource_view_GetDesc1(ID3D10ShaderResourceView1 *iface,
//         D3D10_SHADER_RESOURCE_VIEW_DESC1 *desc)
// {
//     struct d3d_shader_resource_view *view = impl_from_ID3D10ShaderResourceView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     memcpy(desc, &view->desc, sizeof(*desc));
// }
//
// static const struct ID3D10ShaderResourceView1Vtbl d3d10_shader_resource_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d10_shader_resource_view_QueryInterface,
//     d3d10_shader_resource_view_AddRef,
//     d3d10_shader_resource_view_Release,
//     /* ID3D10DeviceChild methods */
//     d3d10_shader_resource_view_GetDevice,
//     d3d10_shader_resource_view_GetPrivateData,
//     d3d10_shader_resource_view_SetPrivateData,
//     d3d10_shader_resource_view_SetPrivateDataInterface,
//     /* ID3D10View methods */
//     d3d10_shader_resource_view_GetResource,
//     /* ID3D10ShaderResourceView methods */
//     d3d10_shader_resource_view_GetDesc,
//     /* ID3D10ShaderResourceView1 methods */
//     d3d10_shader_resource_view_GetDesc1,
// };
//
// static void STDMETHODCALLTYPE d3d_shader_resource_view_wined3d_object_destroyed(void *parent)
// {
//     struct d3d_shader_resource_view *view = parent;
//
//     wined3d_private_store_cleanup(&view->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d_shader_resource_view_wined3d_parent_ops =
// {
//     d3d_shader_resource_view_wined3d_object_destroyed,
// };
//
// static unsigned int wined3d_view_flags_from_d3d11_bufferex_flags(unsigned int d3d11_flags)
// {
//     unsigned int wined3d_flags = d3d11_flags & WINED3D_VIEW_BUFFER_RAW;
//
//     if (d3d11_flags != wined3d_flags)
//         FIXME("Unhandled flags %#x.\n", d3d11_flags & ~wined3d_flags);
//
//     return wined3d_flags;
// }
//
// static HRESULT wined3d_shader_resource_view_desc_from_d3d11(struct wined3d_view_desc *wined3d_desc,
//         const D3D11_SHADER_RESOURCE_VIEW_DESC *desc)
// {
//     wined3d_desc->format_id = wined3dformat_from_dxgi_format(desc->Format);
//     wined3d_desc->flags = 0;
//
//     switch (desc->ViewDimension)
//     {
//         case D3D11_SRV_DIMENSION_BUFFER:
//             wined3d_desc->u.buffer.start_idx = desc->u.Buffer.u1.FirstElement;
//             wined3d_desc->u.buffer.count = desc->u.Buffer.u2.NumElements;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE1D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1D.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.Texture1D.MipLevels;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE1DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1DArray.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.Texture1DArray.MipLevels;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture1DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture1DArray.ArraySize;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2D.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.Texture2D.MipLevels;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2DArray.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.Texture2DArray.MipLevels;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DArray.ArraySize;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2DMS:
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.level_count = 1;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = 0;
//             wined3d_desc->u.texture.level_count = 1;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DMSArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DMSArray.ArraySize;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURE3D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture3D.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.Texture3D.MipLevels;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURECUBE:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_CUBE;
//             wined3d_desc->u.texture.level_idx = desc->u.TextureCube.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.TextureCube.MipLevels;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 6;
//             break;
//
//         case D3D11_SRV_DIMENSION_TEXTURECUBEARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_CUBE | WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.TextureCubeArray.MostDetailedMip;
//             wined3d_desc->u.texture.level_count = desc->u.TextureCubeArray.MipLevels;
//             wined3d_desc->u.texture.layer_idx = desc->u.TextureCubeArray.First2DArrayFace;
//             wined3d_desc->u.texture.layer_count = 6 * desc->u.TextureCubeArray.NumCubes;
//             break;
//
//         case D3D11_SRV_DIMENSION_BUFFEREX:
//             wined3d_desc->flags = wined3d_view_flags_from_d3d11_bufferex_flags(desc->u.BufferEx.Flags);
//             wined3d_desc->u.buffer.start_idx = desc->u.BufferEx.FirstElement;
//             wined3d_desc->u.buffer.count = desc->u.BufferEx.NumElements;
//             break;
//
//         default:
//             WARN("Unrecognized view dimension %#x.\n", desc->ViewDimension);
//             return E_FAIL;
//     }
//
//     return S_OK;
// }
//
// static HRESULT d3d_shader_resource_view_init(struct d3d_shader_resource_view *view, struct d3d_device *device,
//         ID3D11Resource *resource, const D3D11_SHADER_RESOURCE_VIEW_DESC *desc)
// {
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_view_desc wined3d_desc;
//     HRESULT hr;
//
//     view->ID3D11ShaderResourceView_iface.lpVtbl = &d3d11_shader_resource_view_vtbl;
//     view->ID3D10ShaderResourceView1_iface.lpVtbl = &d3d10_shader_resource_view_vtbl;
//     view->refcount = 1;
//
//     if (!desc)
//     {
//         hr = set_srv_desc_from_resource(&view->desc, resource);
//     }
//     else
//     {
//         view->desc = *desc;
//         hr = normalize_srv_desc(&view->desc, resource);
//     }
//     if (FAILED(hr))
//         return hr;
//
//     if (FAILED(hr = wined3d_shader_resource_view_desc_from_d3d11(&wined3d_desc, &view->desc)))
//         return hr;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_resource = wined3d_resource_from_d3d11_resource(resource)))
//     {
//         wined3d_mutex_unlock();
//         ERR("Failed to get wined3d resource for d3d11 resource %p.\n", resource);
//         return E_FAIL;
//     }
//
//     if (FAILED(hr = wined3d_shader_resource_view_create(&wined3d_desc, wined3d_resource,
//             view, &d3d_shader_resource_view_wined3d_parent_ops, &view->wined3d_view)))
//     {
//         wined3d_mutex_unlock();
//         WARN("Failed to create wined3d shader resource view, hr %#lx.\n", hr);
//         return hr;
//     }
//
//     wined3d_private_store_init(&view->private_store);
//     wined3d_mutex_unlock();
//     view->resource = resource;
//     ID3D11Device2_AddRef(view->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_shader_resource_view_create(struct d3d_device *device, ID3D11Resource *resource,
//         const D3D11_SHADER_RESOURCE_VIEW_DESC *desc, struct d3d_shader_resource_view **view)
// {
//     struct d3d_shader_resource_view *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_shader_resource_view_init(object, device, resource, desc)))
//     {
//         WARN("Failed to initialise shader resource view, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created shader resource view %p.\n", object);
//     *view = object;
//
//     return S_OK;
// }
//
// struct d3d_shader_resource_view *unsafe_impl_from_ID3D11ShaderResourceView(ID3D11ShaderResourceView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_shader_resource_view_vtbl);
//     return impl_from_ID3D11ShaderResourceView(iface);
// }
//
// struct d3d_shader_resource_view *unsafe_impl_from_ID3D10ShaderResourceView(ID3D10ShaderResourceView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == (ID3D10ShaderResourceViewVtbl *)&d3d10_shader_resource_view_vtbl);
//     return CONTAINING_RECORD(iface, struct d3d_shader_resource_view, ID3D10ShaderResourceView1_iface);
// }
//
// /* ID3D11UnorderedAccessView methods */
//
// static inline struct d3d11_unordered_access_view *impl_from_ID3D11UnorderedAccessView(ID3D11UnorderedAccessView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d11_unordered_access_view, ID3D11UnorderedAccessView_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_unordered_access_view_QueryInterface(ID3D11UnorderedAccessView *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11UnorderedAccessView)
//             || IsEqualGUID(riid, &IID_ID3D11View)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11UnorderedAccessView_AddRef(*object = iface);
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_unordered_access_view_AddRef(ID3D11UnorderedAccessView *iface)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//     ULONG refcount = InterlockedIncrement(&view->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", view, refcount);
//
//     if (refcount == 1)
//     {
//         ID3D11Device2_AddRef(view->device);
//         wined3d_unordered_access_view_incref(view->wined3d_view);
//     }
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_unordered_access_view_Release(ID3D11UnorderedAccessView *iface)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//     ULONG refcount = InterlockedDecrement(&view->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", view, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2 *device = view->device;
//         wined3d_unordered_access_view_decref(view->wined3d_view);
//         ID3D11Device2_Release(device);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_unordered_access_view_GetDevice(ID3D11UnorderedAccessView *iface,
//         ID3D11Device **device)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device_AddRef(*device = (ID3D11Device *)view->device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_unordered_access_view_GetPrivateData(ID3D11UnorderedAccessView *iface,
//         REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_unordered_access_view_SetPrivateData(ID3D11UnorderedAccessView *iface,
//         REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_unordered_access_view_SetPrivateDataInterface(ID3D11UnorderedAccessView *iface,
//         REFGUID guid, const IUnknown *data)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d11_unordered_access_view_GetResource(ID3D11UnorderedAccessView *iface,
//         ID3D11Resource **resource)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     ID3D11Resource_AddRef(*resource = view->resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_unordered_access_view_GetDesc(ID3D11UnorderedAccessView *iface,
//         D3D11_UNORDERED_ACCESS_VIEW_DESC *desc)
// {
//     struct d3d11_unordered_access_view *view = impl_from_ID3D11UnorderedAccessView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     *desc = view->desc;
// }
//
// static const struct ID3D11UnorderedAccessViewVtbl d3d11_unordered_access_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_unordered_access_view_QueryInterface,
//     d3d11_unordered_access_view_AddRef,
//     d3d11_unordered_access_view_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_unordered_access_view_GetDevice,
//     d3d11_unordered_access_view_GetPrivateData,
//     d3d11_unordered_access_view_SetPrivateData,
//     d3d11_unordered_access_view_SetPrivateDataInterface,
//     /* ID3D11View methods */
//     d3d11_unordered_access_view_GetResource,
//     /* ID3D11UnorderedAccessView methods */
//     d3d11_unordered_access_view_GetDesc,
// };
//
// static void STDMETHODCALLTYPE d3d11_unordered_access_view_wined3d_object_destroyed(void *parent)
// {
//     struct d3d11_unordered_access_view *view = parent;
//
//     wined3d_private_store_cleanup(&view->private_store);
//     free(parent);
// }
//
// static const struct wined3d_parent_ops d3d11_unordered_access_view_wined3d_parent_ops =
// {
//     d3d11_unordered_access_view_wined3d_object_destroyed,
// };
//
// static unsigned int wined3d_view_flags_from_d3d11_buffer_uav_flags(unsigned int d3d11_flags)
// {
//     unsigned int wined3d_flags = d3d11_flags & (WINED3D_VIEW_BUFFER_RAW
//             | WINED3D_VIEW_BUFFER_APPEND | WINED3D_VIEW_BUFFER_COUNTER);
//
//     if (d3d11_flags != wined3d_flags)
//         FIXME("Unhandled flags %#x.\n", d3d11_flags & ~wined3d_flags);
//
//     return wined3d_flags;
// }
//
// static HRESULT wined3d_unordered_access_view_desc_from_d3d11(struct wined3d_view_desc *wined3d_desc,
//         const D3D11_UNORDERED_ACCESS_VIEW_DESC *desc)
// {
//     wined3d_desc->format_id = wined3dformat_from_dxgi_format(desc->Format);
//
//     wined3d_desc->flags = 0;
//     wined3d_desc->u.texture.level_count = 1;
//     switch (desc->ViewDimension)
//     {
//         case D3D11_UAV_DIMENSION_BUFFER:
//             wined3d_desc->flags = wined3d_view_flags_from_d3d11_buffer_uav_flags(desc->u.Buffer.Flags);
//             wined3d_desc->u.buffer.start_idx = desc->u.Buffer.FirstElement;
//             wined3d_desc->u.buffer.count = desc->u.Buffer.NumElements;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE1D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE1DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture1DArray.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture1DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture1DArray.ArraySize;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE2D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = 0;
//             wined3d_desc->u.texture.layer_count = 1;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE2DARRAY:
//             wined3d_desc->flags = WINED3D_VIEW_TEXTURE_ARRAY;
//             wined3d_desc->u.texture.level_idx = desc->u.Texture2DArray.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture2DArray.FirstArraySlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture2DArray.ArraySize;
//             break;
//
//         case D3D11_UAV_DIMENSION_TEXTURE3D:
//             wined3d_desc->u.texture.level_idx = desc->u.Texture3D.MipSlice;
//             wined3d_desc->u.texture.layer_idx = desc->u.Texture3D.FirstWSlice;
//             wined3d_desc->u.texture.layer_count = desc->u.Texture3D.WSize;
//             break;
//
//         default:
//             WARN("Unrecognized view dimension %#x.\n", desc->ViewDimension);
//             return E_FAIL;
//     }
//
//     return S_OK;
// }
//
// static HRESULT d3d11_unordered_access_view_init(struct d3d11_unordered_access_view *view,
//         struct d3d_device *device, ID3D11Resource *resource, const D3D11_UNORDERED_ACCESS_VIEW_DESC *desc)
// {
//     struct wined3d_resource *wined3d_resource;
//     struct wined3d_view_desc wined3d_desc;
//     HRESULT hr;
//
//     view->ID3D11UnorderedAccessView_iface.lpVtbl = &d3d11_unordered_access_view_vtbl;
//     view->refcount = 1;
//
//     if (!desc)
//     {
//         hr = set_uav_desc_from_resource(&view->desc, resource);
//     }
//     else
//     {
//         view->desc = *desc;
//         hr = normalize_uav_desc(&view->desc, resource);
//     }
//     if (FAILED(hr))
//         return hr;
//
//     if (FAILED(hr = wined3d_unordered_access_view_desc_from_d3d11(&wined3d_desc, &view->desc)))
//         return hr;
//
//     wined3d_mutex_lock();
//     if (!(wined3d_resource = wined3d_resource_from_d3d11_resource(resource)))
//     {
//         wined3d_mutex_unlock();
//         ERR("Failed to get wined3d resource for d3d11 resource %p.\n", resource);
//         return E_FAIL;
//     }
//
//     if (FAILED(hr = wined3d_unordered_access_view_create(&wined3d_desc, wined3d_resource,
//             view, &d3d11_unordered_access_view_wined3d_parent_ops, &view->wined3d_view)))
//     {
//         wined3d_mutex_unlock();
//         WARN("Failed to create wined3d unordered access view, hr %#lx.\n", hr);
//         return hr;
//     }
//
//     wined3d_private_store_init(&view->private_store);
//     wined3d_mutex_unlock();
//     view->resource = resource;
//     ID3D11Device2_AddRef(view->device = &device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d11_unordered_access_view_create(struct d3d_device *device, ID3D11Resource *resource,
//         const D3D11_UNORDERED_ACCESS_VIEW_DESC *desc, struct d3d11_unordered_access_view **view)
// {
//     struct d3d11_unordered_access_view *object;
//     HRESULT hr;
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d11_unordered_access_view_init(object, device, resource, desc)))
//     {
//         WARN("Failed to initialise unordered access view, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created unordered access view %p.\n", object);
//     *view = object;
//
//     return S_OK;
// }
//
// struct d3d11_unordered_access_view *unsafe_impl_from_ID3D11UnorderedAccessView(ID3D11UnorderedAccessView *iface)
// {
//     if (!iface)
//         return NULL;
//     assert(iface->lpVtbl == &d3d11_unordered_access_view_vtbl);
//
//     return impl_from_ID3D11UnorderedAccessView(iface);
// }
//
// static struct d3d_video_decoder_output_view *impl_from_ID3D11VideoDecoderOutputView(ID3D11VideoDecoderOutputView *iface)
// {
//     return CONTAINING_RECORD(iface, struct d3d_video_decoder_output_view, ID3D11VideoDecoderOutputView_iface);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_output_view_QueryInterface(ID3D11VideoDecoderOutputView *iface,
//         REFIID riid, void **object)
// {
//     TRACE("iface %p, riid %s, object %p.\n", iface, debugstr_guid(riid), object);
//
//     if (IsEqualGUID(riid, &IID_ID3D11VideoDecoderOutputView)
//             || IsEqualGUID(riid, &IID_ID3D11View)
//             || IsEqualGUID(riid, &IID_ID3D11DeviceChild)
//             || IsEqualGUID(riid, &IID_IUnknown))
//     {
//         ID3D11VideoDecoderOutputView_AddRef(*object = iface);
//         return S_OK;
//     }
//
//     WARN("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
//
//     *object = NULL;
//     return E_NOINTERFACE;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_decoder_output_view_AddRef(ID3D11VideoDecoderOutputView *iface)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//     ULONG refcount = InterlockedIncrement(&view->refcount);
//
//     TRACE("%p increasing refcount to %lu.\n", view, refcount);
//
//     return refcount;
// }
//
// static ULONG STDMETHODCALLTYPE d3d11_video_decoder_output_view_Release(ID3D11VideoDecoderOutputView *iface)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//     ULONG refcount = InterlockedDecrement(&view->refcount);
//
//     TRACE("%p decreasing refcount to %lu.\n", view, refcount);
//
//     if (!refcount)
//     {
//         ID3D11Device2_Release(&view->device->ID3D11Device2_iface);
//         wined3d_private_store_cleanup(&view->private_store);
//         free(view);
//     }
//
//     return refcount;
// }
//
// static void STDMETHODCALLTYPE d3d11_video_decoder_output_view_GetDevice(ID3D11VideoDecoderOutputView *iface,
//         ID3D11Device **device)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//
//     TRACE("iface %p, device %p.\n", iface, device);
//
//     ID3D11Device_AddRef(*device = (ID3D11Device *)view->device);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_output_view_GetPrivateData(
//         ID3D11VideoDecoderOutputView *iface, REFGUID guid, UINT *data_size, void *data)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//
//     TRACE("iface %p, guid %s, data_size %p, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_get_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_output_view_SetPrivateData(
//         ID3D11VideoDecoderOutputView *iface, REFGUID guid, UINT data_size, const void *data)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//
//     TRACE("iface %p, guid %s, data_size %u, data %p.\n", iface, debugstr_guid(guid), data_size, data);
//
//     return d3d_set_private_data(&view->private_store, guid, data_size, data);
// }
//
// static HRESULT STDMETHODCALLTYPE d3d11_video_decoder_output_view_SetPrivateDataInterface(
//         ID3D11VideoDecoderOutputView *iface, REFGUID guid, const IUnknown *data)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//
//     TRACE("iface %p, guid %s, data %p.\n", iface, debugstr_guid(guid), data);
//
//     return d3d_set_private_data_interface(&view->private_store, guid, data);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_decoder_output_view_GetResource(
//         ID3D11VideoDecoderOutputView *iface, ID3D11Resource **resource)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//
//     TRACE("iface %p, resource %p.\n", iface, resource);
//
//     ID3D11Resource_AddRef(*resource = view->resource);
// }
//
// static void STDMETHODCALLTYPE d3d11_video_decoder_output_view_GetDesc(
//         ID3D11VideoDecoderOutputView *iface, D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *desc)
// {
//     struct d3d_video_decoder_output_view *view = impl_from_ID3D11VideoDecoderOutputView(iface);
//
//     TRACE("iface %p, desc %p.\n", iface, desc);
//
//     *desc = view->desc;
// }
//
// static const struct ID3D11VideoDecoderOutputViewVtbl d3d11_video_decoder_output_view_vtbl =
// {
//     /* IUnknown methods */
//     d3d11_video_decoder_output_view_QueryInterface,
//     d3d11_video_decoder_output_view_AddRef,
//     d3d11_video_decoder_output_view_Release,
//     /* ID3D11DeviceChild methods */
//     d3d11_video_decoder_output_view_GetDevice,
//     d3d11_video_decoder_output_view_GetPrivateData,
//     d3d11_video_decoder_output_view_SetPrivateData,
//     d3d11_video_decoder_output_view_SetPrivateDataInterface,
//     /* ID3D11View methods */
//     d3d11_video_decoder_output_view_GetResource,
//     /* ID3D11VideoDecoderOutputView methods */
//     d3d11_video_decoder_output_view_GetDesc,
// };
//
// static HRESULT d3d_video_decoder_output_view_init(struct d3d_video_decoder_output_view *view,
//         struct d3d_device *device, ID3D11Resource *resource, const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *desc)
// {
//     view->ID3D11VideoDecoderOutputView_iface.lpVtbl = &d3d11_video_decoder_output_view_vtbl;
//     view->refcount = 1;
//
//     wined3d_mutex_lock();
//     wined3d_private_store_init(&view->private_store);
//     wined3d_mutex_unlock();
//     view->resource = resource;
//     view->device = device;
//     ID3D11Device2_AddRef(&device->ID3D11Device2_iface);
//
//     return S_OK;
// }
//
// HRESULT d3d_video_decoder_output_view_create(struct d3d_device *device, ID3D11Resource *resource,
//         const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *desc, struct d3d_video_decoder_output_view **view)
// {
//     struct d3d_video_decoder_output_view *object;
//     HRESULT hr;
//
//     TRACE("profile %s, slice %u.\n", debugstr_guid(&desc->DecodeProfile), desc->u.Texture2D.ArraySlice);
//
//     if (!(object = calloc(1, sizeof(*object))))
//         return E_OUTOFMEMORY;
//
//     if (FAILED(hr = d3d_video_decoder_output_view_init(object, device, resource, desc)))
//     {
//         WARN("Failed to initialise video decoder output view, hr %#lx.\n", hr);
//         free(object);
//         return hr;
//     }
//
//     TRACE("Created video decoder output view %p.\n", object);
//     *view = object;
//
//     return S_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================

unsafe extern "C" fn wined3d_vdov_desc_from_d3d11(
    wined3d_desc: *mut wined3d_view_desc,
    desc: *const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC,
    format: DXGI_FORMAT,
) {
    (*wined3d_desc).format_id = wined3dformat_from_dxgi_format(format);

    (*wined3d_desc).flags = 0;
    (*wined3d_desc).u.texture.level_idx = 0;
    (*wined3d_desc).u.texture.level_count = 1;
    (*wined3d_desc).u.texture.layer_idx = (*desc).__bindgen_anon_1.Texture2D.ArraySlice;
    (*wined3d_desc).u.texture.layer_count = 1;
}

#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID3D11VideoDecoderOutputView(iface: *mut ID3D11VideoDecoderOutputView) -> *mut d3d_video_decoder_output_view {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!((*iface).lpVtbl == &raw const d3d11_video_decoder_output_view_vtbl);

    impl_from_ID3D11VideoDecoderOutputView(iface)
}

#[no_mangle]
pub unsafe extern "C" fn wined3d_view_desc_from_d3d11_view(iface: *mut ID3D11View, desc: *mut wined3d_view_desc) {
    if (*iface).lpVtbl
        == &raw const d3d11_depthstencil_view_vtbl as *mut ID3D11ViewVtbl as *const ID3D11ViewVtbl
    {
        let view: *mut d3d_depthstencil_view =
            impl_from_ID3D11DepthStencilView(iface as *mut ID3D11DepthStencilView);

        wined3d_depth_stencil_view_desc_from_d3d11(desc, &raw mut (*view).desc);
    } else if (*iface).lpVtbl
        == &raw const d3d11_rendertarget_view_vtbl as *mut ID3D11ViewVtbl as *const ID3D11ViewVtbl
    {
        let view: *mut d3d_rendertarget_view =
            impl_from_ID3D11RenderTargetView(iface as *mut ID3D11RenderTargetView);

        wined3d_rendertarget_view_desc_from_d3d11(desc, &raw mut (*view).desc);
    } else if (*iface).lpVtbl
        == &raw const d3d11_shader_resource_view_vtbl as *mut ID3D11ViewVtbl
            as *const ID3D11ViewVtbl
    {
        let view: *mut d3d_shader_resource_view =
            impl_from_ID3D11ShaderResourceView(iface as *mut ID3D11ShaderResourceView);

        wined3d_shader_resource_view_desc_from_d3d11(desc, &raw mut (*view).desc);
    } else if (*iface).lpVtbl
        == &raw const d3d11_video_decoder_output_view_vtbl as *mut ID3D11ViewVtbl
            as *const ID3D11ViewVtbl
    {
        let view: *mut d3d_video_decoder_output_view =
            impl_from_ID3D11VideoDecoderOutputView(iface as *mut ID3D11VideoDecoderOutputView);
        let texture: *mut d3d_texture2d =
            unsafe_impl_from_ID3D11Texture2D((*view).resource as *mut ID3D11Texture2D);

        wined3d_vdov_desc_from_d3d11(desc, &raw mut (*view).desc, (*texture).desc.Format);
    }
}
