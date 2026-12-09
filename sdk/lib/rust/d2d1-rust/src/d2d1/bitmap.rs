use crate::prelude::*;
use core::ffi::c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_50 {
    pub wic: *const WICPixelFormatGUID,
    pub d2d: D2D1_PIXEL_FORMAT,
}

const __WINE_DBCL_TRACE: __wine_debug_class = 3; // __WINE_DBCL_TRACE

unsafe extern "C" fn impl_from_ID2D1Bitmap1(iface: *mut ID2D1Bitmap1) -> *mut d2d_bitmap {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(d2d_bitmap, ID2D1Bitmap1_iface)) as *mut d2d_bitmap;
}

unsafe extern "C" fn d2d_bitmap_unmap(bitmap: *mut d2d_bitmap) -> HRESULT {
    let mut context: *mut ID3D11DeviceContext = core::ptr::null_mut();
    let mut device: *mut ID3D11Device = core::ptr::null_mut();

    if (*bitmap).mapped_resource.pData.is_null() {
        return D2DERR_WRONG_STATE;
    }

    ID3D11Resource_GetDevice((*bitmap).resource, core::ptr::addr_of_mut!(device));
    ID3D11Device_GetImmediateContext(device, core::ptr::addr_of_mut!(context));
    ID3D11DeviceContext_Unmap(context, (*bitmap).resource, 0);
    ID3D11DeviceContext_Release(context);
    ID3D11Device_Release(device);

    memset(
        core::ptr::addr_of_mut!((*bitmap).mapped_resource) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<D3D11_MAPPED_SUBRESOURCE>() as usize,
    );

    return S_OK;
}

unsafe extern "system" fn d2d_bitmap_QueryInterface(iface: *mut ID2D1Bitmap1, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Bitmap1))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Bitmap))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Image))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Resource))
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown))
    {
        ID2D1Bitmap1_AddRef(iface);
        *out = iface as *mut core::ffi::c_void;
        return S_OK;
    }

    WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));

    *out = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn d2d_bitmap_AddRef(mut iface: *mut ID2D1Bitmap1) -> ULONG {
    let mut bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    let mut refcount: ULONG = InterlockedIncrement(
        &raw mut (*bitmap).refcount as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p increasing refcount to %lu.\n", iface, refcount);
    return refcount;
}

unsafe extern "system" fn d2d_bitmap_Release(iface: *mut ID2D1Bitmap1) -> ULONG {
    let bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    let refcount: ULONG = InterlockedDecrement(
        &raw mut (*bitmap).refcount as *mut i32,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if !(refcount == 0) {
        return refcount;
    }
    if !(*bitmap).srv.is_null() {
        ID3D11ShaderResourceView_Release((*bitmap).srv);
    }
    if !(*bitmap).rtv.is_null() {
        ID3D11RenderTargetView_Release((*bitmap).rtv);
    }
    if !(*bitmap).surface.is_null() {
        IDXGISurface_Release((*bitmap).surface);
    }
    ID3D11Resource_Release((*bitmap).resource);
    ID2D1Factory_Release((*bitmap).factory);
    free(bitmap as *mut core::ffi::c_void);

    return refcount;
}
unsafe extern "system" fn d2d_bitmap_GetFactory(
    mut iface: *mut ID2D1Bitmap1,
    mut factory: *mut *mut ID2D1Factory,
) {
    let mut bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    WINE_TRACE!("iface %p, factory %p.\n", iface, factory);
    *factory = (*bitmap).factory;
    ID2D1Factory_AddRef(*factory);
}
unsafe extern "system" fn d2d_bitmap_GetSize(
    iface: *mut ID2D1Bitmap1,
    size: *mut D2D1_SIZE_F,
) -> *mut D2D1_SIZE_F {
    let bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);

    WINE_TRACE!("iface %p, size %p.\n", iface, size);
    (*size).width =
        (*bitmap).pixel_size.width as f32 / ((*bitmap).dpi_x / 96.0f32);
    (*size).height =
        (*bitmap).pixel_size.height as f32 / ((*bitmap).dpi_y / 96.0f32);
    return size;
}
unsafe extern "system" fn d2d_bitmap_GetPixelSize(iface: *mut ID2D1Bitmap1, pixel_size: *mut D2D1_SIZE_U) -> *mut D2D1_SIZE_U {
    let bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);

    *pixel_size = (*bitmap).pixel_size;
    return pixel_size;
}
unsafe extern "system" fn d2d_bitmap_GetPixelFormat(iface: *mut ID2D1Bitmap1, format: *mut D2D1_PIXEL_FORMAT) -> *mut D2D1_PIXEL_FORMAT {
    let bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);

    *format = (*bitmap).format;
    return format;
}

unsafe extern "system" fn d2d_bitmap_GetDpi(iface: *mut ID2D1Bitmap1, dpi_x: *mut f32, dpi_y: *mut f32) {
    let bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    WINE_TRACE!("iface %p, dpi_x %p, dpi_y %p.\n", iface, dpi_x, dpi_y);
    *dpi_x = (*bitmap).dpi_x;
    *dpi_y = (*bitmap).dpi_y;
}
unsafe extern "system" fn d2d_bitmap_CopyFromBitmap(
    iface: *mut ID2D1Bitmap1,
    dst_point: *const D2D1_POINT_2U,
    bitmap: *mut ID2D1Bitmap,
    src_rect: *const D2D1_RECT_U,
) -> HRESULT {
    let src_bitmap: *mut d2d_bitmap = unsafe_impl_from_ID2D1Bitmap(bitmap);
    let dst_bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    let mut context: *mut ID3D11DeviceContext = core::ptr::null_mut::<ID3D11DeviceContext>();
    let mut device: *mut ID3D11Device = core::ptr::null_mut::<ID3D11Device>();
    let mut box_0: D3D11_BOX = D3D11_BOX {
        left: 0,
        top: 0,
        front: 0,
        right: 0,
        bottom: 0,
        back: 0,
    };
    WINE_TRACE!("iface %p, dst_point %p, bitmap %p, src_rect %p.\n", iface, dst_point, bitmap, src_rect);
    if !src_rect.is_null() {
        box_0.left = (*src_rect).left as UINT32;
        box_0.top = (*src_rect).top as UINT32;
        box_0.front = 0 as UINT32;
        box_0.right = (*src_rect).right as UINT32;
        box_0.bottom = (*src_rect).bottom as UINT32;
        box_0.back = 1 as UINT32;
    }

    ID3D11Resource_GetDevice((*dst_bitmap).resource, core::ptr::addr_of_mut!(device));
    ID3D11Device_GetImmediateContext(device, core::ptr::addr_of_mut!(context));
    ID3D11DeviceContext_CopySubresourceRegion(
        context,
        (*dst_bitmap).resource,
        0 as UINT32,
        if !dst_point.is_null() {
            (*dst_point).x as UINT32
        } else {
            0 as UINT32
        },
        if !dst_point.is_null() {
            (*dst_point).y as UINT32
        } else {
            0 as UINT32
        },
        0 as UINT32,
        (*src_bitmap).resource,
        0 as UINT32,
        if !src_rect.is_null() {
            core::ptr::addr_of_mut!(box_0)
        } else {
            core::ptr::null_mut::<D3D11_BOX>()
        },
    );
    ID3D11DeviceContext_Release(context);
    ID3D11Device_Release(device);

    return S_OK;
}
unsafe extern "system" fn d2d_bitmap_CopyFromRenderTarget(
    iface: *mut ID2D1Bitmap1,
    dst_point: *const D2D1_POINT_2U,
    render_target: *mut ID2D1RenderTarget,
    src_rect: *const D2D1_RECT_U,
) -> HRESULT {
    // FIXME("iface %p, dst_point %p, render_target %p, src_rect %p stub!\n", iface, dst_point, render_target, src_rect);
    E_NOTIMPL
}

unsafe extern "system" fn d2d_bitmap_CopyFromMemory(
    iface: *mut ID2D1Bitmap1,
    dst_rect: *const D2D1_RECT_U,
    src_data: *const core::ffi::c_void,
    pitch: UINT32,
) -> HRESULT {
    let bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    let mut context: *mut ID3D11DeviceContext = core::ptr::null_mut::<ID3D11DeviceContext>();
    let mut device: *mut ID3D11Device = core::ptr::null_mut::<ID3D11Device>();
    let mut box_0: D3D11_BOX = D3D11_BOX {
        left: 0,
        top: 0,
        front: 0,
        right: 0,
        bottom: 0,
        back: 0,
    };
    WINE_TRACE!("iface %p, dst_rect %p, src_data %p, pitch %u.\n", iface, dst_rect, src_data, pitch);
    if !dst_rect.is_null() {
        box_0.left = (*dst_rect).left as UINT;
        box_0.top = (*dst_rect).top as UINT;
        box_0.front = 0;
        box_0.right = (*dst_rect).right as UINT;
        box_0.bottom = (*dst_rect).bottom as UINT;
        box_0.back = 1;
    }
    ID3D11Resource_GetDevice((*bitmap).resource, &raw mut device);
    ID3D11Device_GetImmediateContext(device, &raw mut context);
    ID3D11DeviceContext_UpdateSubresource(
        context,
        (*bitmap).resource,
        0,
        if !dst_rect.is_null() {
            &raw mut box_0
        } else {
            core::ptr::null_mut::<D3D11_BOX>()
        },
        src_data,
        pitch,
        0,
    );
    ID3D11DeviceContext_Release(context);
    ID3D11Device_Release(device);

    S_OK
}
unsafe extern "system" fn d2d_bitmap_GetColorContext(
    iface: *mut ID2D1Bitmap1,
    context: *mut *mut ID2D1ColorContext,
) {
    // FIXME("iface %p, context %p stub!\n", iface, context);
}

unsafe extern "system" fn d2d_bitmap_GetOptions(mut iface: *mut ID2D1Bitmap1) -> D2D1_BITMAP_OPTIONS {
    let mut bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return (*bitmap).options;
}

unsafe extern "system" fn d2d_bitmap_GetSurface(iface: *mut ID2D1Bitmap1, surface: *mut *mut IDXGISurface) -> HRESULT {
    let mut bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);

    *surface = (*bitmap).surface;
    if !(*surface).is_null() {
        IDXGISurface_AddRef(*surface);
    }

    return if !(*surface).is_null() { S_OK } else { D2DERR_INVALID_CALL };
}

unsafe extern "system" fn d2d_bitmap_Map(
    mut iface: *mut ID2D1Bitmap1,
    mut options: D2D1_MAP_OPTIONS,
    mut mapped_rect: *mut D2D1_MAPPED_RECT,
) -> HRESULT {
    let mut bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    let mut mapped_resource: D3D11_MAPPED_SUBRESOURCE = D3D11_MAPPED_SUBRESOURCE {
        pData: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        RowPitch: 0,
        DepthPitch: 0,
    };
    let mut context: *mut ID3D11DeviceContext = ::core::ptr::null_mut::<ID3D11DeviceContext>();
    let mut device: *mut ID3D11Device = ::core::ptr::null_mut::<ID3D11Device>();
    let mut map_type: D3D11_MAP = 0;
    let mut hr: HRESULT = 0;

    TRACE!(
        "iface %p, options %#x, mapped_rect %p.\n",
        iface,
        options,
        mapped_rect
    );

    if ((*bitmap).options & D2D1_BITMAP_OPTIONS_CPU_READ) == 0 {
        return E_INVALIDARG;
    }

    if !(*bitmap).mapped_resource.pData.is_null() {
        return D2DERR_WRONG_STATE;
    }

    if options == D2D1_MAP_OPTIONS_READ {
        map_type = D3D11_MAP_READ;
    } else if options == D2D1_MAP_OPTIONS_WRITE {
        map_type = D3D11_MAP_WRITE;
    } else if options == (D2D1_MAP_OPTIONS_READ | D2D1_MAP_OPTIONS_WRITE) {
        map_type = D3D11_MAP_READ_WRITE;
    } else if options == (D2D1_MAP_OPTIONS_WRITE | D2D1_MAP_OPTIONS_DISCARD) {
        map_type = D3D11_MAP_WRITE_DISCARD;
    } else {
        WARN!("Invalid mapping options %#x.\n", options);
        return E_INVALIDARG;
    }

    ID3D11Resource_GetDevice((*bitmap).resource, &raw mut device);
    ID3D11Device_GetImmediateContext(device, &raw mut context);
    hr = ID3D11DeviceContext_Map(
        context,
        (*bitmap).resource,
        0,
        map_type,
        0,
        &raw mut mapped_resource,
    );
    if hr >= 0 {
        (*bitmap).mapped_resource = mapped_resource;
    }
    ID3D11DeviceContext_Release(context);
    ID3D11Device_Release(device);

    if hr < 0 {
        WARN!("Failed to map resource, hr %#lx.\n", hr);
        return E_INVALIDARG;
    }

    (*mapped_rect).pitch = (*bitmap).mapped_resource.RowPitch as UINT32;
    (*mapped_rect).bits = (*bitmap).mapped_resource.pData as *mut BYTE;

    return S_OK;
}
unsafe extern "system" fn d2d_bitmap_Unmap(mut iface: *mut ID2D1Bitmap1) -> HRESULT {
    let mut bitmap: *mut d2d_bitmap = impl_from_ID2D1Bitmap1(iface);
    WINE_TRACE!("iface %p.\n", iface);
    return d2d_bitmap_unmap(bitmap);
}

unsafe extern "C" fn format_supported(format: *const D2D1_PIXEL_FORMAT) -> BOOL {
    let mut i: ::core::ffi::c_uint;

    static supported_formats: [D2D1_PIXEL_FORMAT; 17] = [
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R32G32B32A32_FLOAT, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R32G32B32A32_FLOAT, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R16G16B16A16_FLOAT, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R16G16B16A16_FLOAT, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R16G16B16A16_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R16G16B16A16_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R8G8B8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R8G8B8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_A8_UNORM, alphaMode: D2D1_ALPHA_MODE_STRAIGHT },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8X8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
        D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, alphaMode: D2D1_ALPHA_MODE_IGNORE },
    ];

    i = 0;
    while (i as usize) < (ARRAY_SIZE!(supported_formats) as usize) {
        if supported_formats[i as usize].format == (*format).format
            && supported_formats[i as usize].alphaMode == (*format).alphaMode
        {
            return (TRUE) as BOOL;
        }
        i = i.wrapping_add(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "C" fn d2d_bitmap_init(bitmap: *mut d2d_bitmap, context: *mut d2d_device_context, resource: *mut ID3D11Resource, size: D2D1_SIZE_U, desc: *const D2D1_BITMAP_PROPERTIES1) {
    let mut d3d_device: *mut ID3D11Device = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    (*bitmap).ID2D1Bitmap1_iface.lpVtbl = core::ptr::addr_of!(d2d_bitmap_vtbl) as *const ID2D1Bitmap1Vtbl;
    (*bitmap).refcount = 1;
    (*bitmap).factory = (*context).factory;
    ID2D1Factory_AddRef((*bitmap).factory);
    (*bitmap).resource = resource;
    ID3D11Resource_AddRef((*bitmap).resource);
    (*bitmap).pixel_size = size;
    (*bitmap).format = (*desc).pixelFormat;
    (*bitmap).dpi_x = (*desc).dpiX;
    (*bitmap).dpi_y = (*desc).dpiY;
    (*bitmap).options = (*desc).bitmapOptions;

    if d2d_device_context_is_dxgi_target(context) != 0 {
        ID3D11Resource_QueryInterface(
            resource,
            core::ptr::addr_of!(IID_IDXGISurface),
            core::ptr::addr_of_mut!((*bitmap).surface) as *mut *mut core::ffi::c_void,
        );
    }

    ID3D11Resource_GetDevice(resource, core::ptr::addr_of_mut!(d3d_device));
    if (*bitmap).options & D2D1_BITMAP_OPTIONS_TARGET != 0 {
        hr = ID3D11Device_CreateRenderTargetView(
            d3d_device,
            resource,
            core::ptr::null(),
            core::ptr::addr_of_mut!((*bitmap).rtv),
        );
        if hr < 0 {
            WARN!("Failed to create RTV, hr %#lx.\n", hr);
        }
    }

    if !((*bitmap).options & D2D1_BITMAP_OPTIONS_CANNOT_DRAW != 0) {
        hr = ID3D11Device_CreateShaderResourceView(
            d3d_device,
            resource,
            core::ptr::null(),
            core::ptr::addr_of_mut!((*bitmap).srv),
        );
        if hr < 0 {
            WARN!("Failed to create SRV, hr %#lx.\n", hr);
        }
    }
    ID3D11Device_Release(d3d_device);

    if (*bitmap).dpi_x == 0.0f32 && (*bitmap).dpi_y == 0.0f32 {
        (*bitmap).dpi_x = 96.0f32;
        (*bitmap).dpi_y = 96.0f32;
    }
}

unsafe extern "C" fn check_bitmap_options(options: ::core::ffi::c_uint) -> BOOL {
    if options == D2D1_BITMAP_OPTIONS_NONE
        || options == D2D1_BITMAP_OPTIONS_TARGET
        || options == (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW)
        || options == (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW | D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE)
        || options == (D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE)
        || options == (D2D1_BITMAP_OPTIONS_CANNOT_DRAW | D2D1_BITMAP_OPTIONS_CPU_READ)
    {
        return (TRUE) as BOOL;
    } else {
        WARN!("Invalid bitmap options %#x.\n", options);
        return (FALSE) as BOOL;
    }
}
#[no_mangle]
pub unsafe extern "C" fn d2d_bitmap_create(mut context: *mut d2d_device_context, mut size: D2D1_SIZE_U, mut src_data: *const ::core::ffi::c_void, mut pitch: UINT32, mut desc: *const D2D1_BITMAP_PROPERTIES1, mut bitmap: *mut *mut d2d_bitmap) -> HRESULT {
    let mut resource_data: D3D11_SUBRESOURCE_DATA = core::mem::zeroed();
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed();
    let mut texture_desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
    let mut texture: *mut ID3D11Texture2D = core::ptr::null_mut();
    let mut hr: HRESULT;

    if format_supported(core::ptr::addr_of!((*desc).pixelFormat)) == 0 {
        WARN!(
            "Tried to create bitmap with unsupported format {%#x / %#x}.\n",
            (*desc).pixelFormat.format,
            (*desc).pixelFormat.alphaMode
        );
        return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
    }

    if (*desc).dpiX == 0.0f32 && (*desc).dpiY == 0.0f32 {
        bitmap_desc = *desc;
        bitmap_desc.dpiX = (*context).desc.dpiX;
        bitmap_desc.dpiY = (*context).desc.dpiY;
        desc = core::ptr::addr_of_mut!(bitmap_desc);
    } else if (*desc).dpiX <= 0.0f32 || (*desc).dpiY <= 0.0f32 {
        return E_INVALIDARG;
    }

    if check_bitmap_options((*desc).bitmapOptions) == 0 {
        return E_INVALIDARG;
    }

    texture_desc.Width = size.width;
    texture_desc.Height = size.height;
    if texture_desc.Width == 0 || texture_desc.Height == 0 {
        texture_desc.Height = 1;
        texture_desc.Width = texture_desc.Height;
    }
    texture_desc.MipLevels = 1;
    texture_desc.ArraySize = 1;
    texture_desc.Format = (*desc).pixelFormat.format;
    texture_desc.SampleDesc.Count = 1;
    texture_desc.SampleDesc.Quality = 0;
    texture_desc.Usage = D3D11_USAGE_DEFAULT;
    if ((*desc).bitmapOptions & D2D1_BITMAP_OPTIONS_CPU_READ) != 0 {
        texture_desc.Usage = D3D11_USAGE_STAGING;
    }
    texture_desc.BindFlags = 0;
    if ((*desc).bitmapOptions & D2D1_BITMAP_OPTIONS_TARGET) != 0 {
        texture_desc.BindFlags |= D3D11_BIND_RENDER_TARGET;
    }
    if ((*desc).bitmapOptions & D2D1_BITMAP_OPTIONS_CANNOT_DRAW) == 0 {
        texture_desc.BindFlags |= D3D11_BIND_SHADER_RESOURCE;
    }
    texture_desc.CPUAccessFlags = 0;
    if ((*desc).bitmapOptions & D2D1_BITMAP_OPTIONS_CPU_READ) != 0 {
        texture_desc.CPUAccessFlags |= D3D11_CPU_ACCESS_READ;
    }
    texture_desc.MiscFlags = 0;
    if ((*desc).bitmapOptions & D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE) != 0 {
        texture_desc.MiscFlags |= D3D11_RESOURCE_MISC_GDI_COMPATIBLE;
    }

    resource_data.pSysMem = src_data;
    resource_data.SysMemPitch = pitch;

    hr = ID3D11Device1_CreateTexture2D(
        (*context).d3d_device,
        core::ptr::addr_of_mut!(texture_desc),
        if !src_data.is_null() {
            core::ptr::addr_of_mut!(resource_data)
        } else {
            core::ptr::null_mut()
        },
        core::ptr::addr_of_mut!(texture),
    );
    if hr < 0 {
        ERR!("Failed to create texture, hr %#lx.\n", hr);
        return hr;
    }

    *bitmap = calloc(
        1,
        core::mem::size_of::<d2d_bitmap>(),
    ) as *mut d2d_bitmap;
    if !(*bitmap).is_null() {
        d2d_bitmap_init(*bitmap, context, texture as *mut ID3D11Resource, size, desc);
        TRACE!("Created bitmap %p.\n", *bitmap);
    }
    ID3D11Texture2D_Release(texture);

    if !(*bitmap).is_null() {
        S_OK
    } else {
        E_OUTOFMEMORY
    }
}
#[no_mangle]
pub unsafe extern "C" fn d2d_get_bitmap_options_for_surface(surface: *mut IDXGISurface) -> ::core::ffi::c_uint {
    let mut desc: D3D11_TEXTURE2D_DESC = core::mem::zeroed();
    let mut options: ::core::ffi::c_uint = 0;
    let mut texture: *mut ID3D11Texture2D = core::ptr::null_mut();

    if (IDXGISurface_QueryInterface(
        surface,
        core::ptr::addr_of!(IID_ID3D11Texture2D),
        core::ptr::addr_of_mut!(texture) as *mut *mut ::core::ffi::c_void,
    )) < 0
    {
        return 0;
    }

    ID3D11Texture2D_GetDesc(texture, core::ptr::addr_of_mut!(desc));
    ID3D11Texture2D_Release(texture);

    if desc.BindFlags & D3D11_BIND_RENDER_TARGET != 0 {
        options |= D2D1_BITMAP_OPTIONS_TARGET;
    }
    if !(desc.BindFlags & D3D11_BIND_SHADER_RESOURCE != 0) {
        options |= D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
    }
    if desc.MiscFlags & D3D11_RESOURCE_MISC_GDI_COMPATIBLE != 0 {
        options |= D2D1_BITMAP_OPTIONS_GDI_COMPATIBLE;
    }
    if desc.Usage == D3D11_USAGE_STAGING && desc.CPUAccessFlags & D3D11_CPU_ACCESS_READ != 0 {
        options |= D2D1_BITMAP_OPTIONS_CPU_READ;
    }

    return options;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_bitmap_create_shared(context: *mut d2d_device_context, iid: *const IID, data: *mut ::core::ffi::c_void, mut desc: *const D2D1_BITMAP_PROPERTIES1, bitmap: *mut *mut d2d_bitmap) -> HRESULT {
    let mut d: D2D1_BITMAP_PROPERTIES1 = core::mem::zeroed();

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_ID2D1Bitmap)) != false {
        let mut src_impl: *mut d2d_bitmap =
            unsafe_impl_from_ID2D1Bitmap(data as *mut ID2D1Bitmap);
        let mut device: *mut ID3D11Device = core::ptr::null_mut();
        let mut hr: HRESULT = S_OK;

        'failed: {
            if (*src_impl).factory != (*context).factory {
                hr = D2DERR_WRONG_FACTORY;
                break 'failed;
            }

            ID3D11Resource_GetDevice((*src_impl).resource, core::ptr::addr_of_mut!(device));
            ID3D11Device_Release(device);
            if device != (*context).d3d_device as *mut ID3D11Device {
                hr = D2DERR_UNSUPPORTED_OPERATION;
                break 'failed;
            }

            if !desc.is_null() {
                d = *desc;
                if d.pixelFormat.format == DXGI_FORMAT_UNKNOWN {
                    d.pixelFormat.format = (*src_impl).format.format;
                }
                if d.pixelFormat.alphaMode == D2D1_ALPHA_MODE_UNKNOWN {
                    d.pixelFormat.alphaMode = (*src_impl).format.alphaMode;
                }
            } else {
                d.pixelFormat = (*src_impl).format;
                d.dpiX = (*src_impl).dpi_x;
                d.dpiY = (*src_impl).dpi_y;
                d.bitmapOptions = (*src_impl).options;
                d.colorContext = core::ptr::null_mut();
            }
            desc = core::ptr::addr_of!(d);

            if format_supported(core::ptr::addr_of!((*desc).pixelFormat)) == 0 {
                WARN!(
                    "Tried to create bitmap with unsupported format {%#x / %#x}.\n",
                    (*desc).pixelFormat.format,
                    (*desc).pixelFormat.alphaMode
                );
                hr = D2DERR_UNSUPPORTED_PIXEL_FORMAT;
                break 'failed;
            }

            *bitmap = calloc(
                1,
                core::mem::size_of::<d2d_bitmap>(),
            ) as *mut d2d_bitmap;
            if (*bitmap).is_null() {
                hr = E_OUTOFMEMORY;
                break 'failed;
            }

            d2d_bitmap_init(
                *bitmap,
                context,
                (*src_impl).resource,
                (*src_impl).pixel_size,
                desc,
            );
        }
        return hr;
    }

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISurface)) != false
        || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IDXGISurface1)) != false
    {
        let mut surface_desc: DXGI_SURFACE_DESC = core::mem::zeroed();
        let surface: *mut IDXGISurface = data as *mut IDXGISurface;
        let mut resource: *mut ID3D11Resource = core::ptr::null_mut();
        let mut pixel_size: D2D1_SIZE_U = core::mem::zeroed();
        let mut device: *mut ID3D11Device = core::ptr::null_mut();
        let mut hr: HRESULT;

        if IDXGISurface_QueryInterface(
            surface,
            core::ptr::addr_of!(IID_ID3D11Resource),
            core::ptr::addr_of_mut!(resource) as *mut *mut core::ffi::c_void,
        ) < 0
        {
            WARN!("Failed to get d3d resource from dxgi surface.\n");
            return E_FAIL;
        }

        ID3D11Resource_GetDevice(resource, core::ptr::addr_of_mut!(device));
        ID3D11Device_Release(device);
        if device != (*context).d3d_device as *mut ID3D11Device {
            ID3D11Resource_Release(resource);
            return D2DERR_UNSUPPORTED_OPERATION;
        }

        *bitmap = calloc(
            1,
            core::mem::size_of::<d2d_bitmap>(),
        ) as *mut d2d_bitmap;
        if (*bitmap).is_null() {
            ID3D11Resource_Release(resource);
            return E_OUTOFMEMORY;
        }

        hr = IDXGISurface_GetDesc(surface, core::ptr::addr_of_mut!(surface_desc));
        if hr < 0 {
            WARN!("Failed to get surface desc, hr %#lx.\n", hr);
            ID3D11Resource_Release(resource);
            return hr;
        }

        if desc.is_null() {
            memset(
                core::ptr::addr_of_mut!(d) as *mut core::ffi::c_void,
                0,
                core::mem::size_of::<D2D1_BITMAP_PROPERTIES1>(),
            );
            d.pixelFormat.format = surface_desc.Format;
            d.bitmapOptions = d2d_get_bitmap_options_for_surface(surface) as D2D1_BITMAP_OPTIONS;
        } else {
            d = *desc;
            if d.pixelFormat.format == DXGI_FORMAT_UNKNOWN {
                d.pixelFormat.format = surface_desc.Format;
            }
        }

        if d.dpiX == 0.0f32 || d.dpiY == 0.0f32 {
            if d.dpiX == 0.0f32 {
                d.dpiX = (*context).desc.dpiX;
            }
            if d.dpiY == 0.0f32 {
                d.dpiY = (*context).desc.dpiY;
            }
        }

        pixel_size.width = surface_desc.Width;
        pixel_size.height = surface_desc.Height;

        d2d_bitmap_init(
            *bitmap,
            context,
            resource,
            pixel_size,
            core::ptr::addr_of_mut!(d),
        );
        ID3D11Resource_Release(resource);

        return S_OK;
    }

    WARN!("Unhandled interface %s.\n", debugstr_guid(iid));

    return E_INVALIDARG;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_bitmap_create_from_wic_bitmap(mut context: *mut d2d_device_context, mut bitmap_source: *mut IWICBitmapSource, mut desc: *const D2D1_BITMAP_PROPERTIES1, mut bitmap: *mut *mut d2d_bitmap) -> HRESULT {
    let mut d2d_format: *const D2D1_PIXEL_FORMAT = ::core::ptr::null::<D2D1_PIXEL_FORMAT>();
    let mut bitmap_desc: D2D1_BITMAP_PROPERTIES1 = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_UNKNOWN,
            alphaMode: D2D1_ALPHA_MODE_UNKNOWN,
        },
        dpiX: 0.0f32,
        dpiY: 0.0f32,
        bitmapOptions: 0,
        colorContext: ::core::ptr::null_mut::<ID2D1ColorContext>(),
    };
    let mut wic_format: WICPixelFormatGUID = _GUID {
        Data1: 0,
        Data2: 0,
        Data3: 0,
        Data4: [0; 8],
    };
    let mut bpp: ::core::ffi::c_uint = 0;
    let mut data_size: ::core::ffi::c_uint = 0;
    let mut size: D2D1_SIZE_U = D2D_SIZE_U {
        width: 0,
        height: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut rect: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let mut pitch: UINT32 = 0;
    let mut hr: HRESULT = 0;
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    static mut format_lookup: [C2RustUnnamed_50; 4] = unsafe {
        [
            C2RustUnnamed_50 {
                wic: &raw const GUID_WICPixelFormat32bppPBGRA,
                d2d: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
            },
            C2RustUnnamed_50 {
                wic: &raw const GUID_WICPixelFormat32bppPRGBA,
                d2d: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
            },
            C2RustUnnamed_50 {
                wic: &raw const GUID_WICPixelFormat32bppBGR,
                d2d: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
            },
            C2RustUnnamed_50 {
                wic: &raw const GUID_WICPixelFormat32bppRGB,
                d2d: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
            },
        ]
    };
    hr = IWICBitmapSource_GetSize(bitmap_source, &raw mut size.width, &raw mut size.height);
    if hr < 0 {
        WARN!("Failed to get bitmap size, hr %#lx.\n", hr);
        return hr;
    }
    if desc.is_null() {
        bitmap_desc.pixelFormat.format = DXGI_FORMAT_UNKNOWN;
        bitmap_desc.pixelFormat.alphaMode = D2D1_ALPHA_MODE_UNKNOWN;
        bitmap_desc.dpiX = 0.0f32;
        bitmap_desc.dpiY = 0.0f32;
        bitmap_desc.bitmapOptions = 0;
        bitmap_desc.colorContext = ::core::ptr::null_mut::<ID2D1ColorContext>();
    } else {
        bitmap_desc = *desc;
    }
    hr = IWICBitmapSource_GetPixelFormat(bitmap_source, &raw mut wic_format);
    if hr < 0 {
        WARN!("Failed to get bitmap format, hr %#lx.\n", hr);
        return hr;
    }
    i = 0;
    d2d_format = ::core::ptr::null::<D2D1_PIXEL_FORMAT>();
    while (i as usize) < ARRAY_SIZE!(format_lookup) as usize {
        if IsEqualGUID!(&raw const wic_format, format_lookup[i as usize].wic) {
            d2d_format = &raw const format_lookup[i as usize].d2d;
            break;
        }
        i = i.wrapping_add(1);
    }
    if d2d_format.is_null() {
        WARN!(
            "Unsupported WIC bitmap format %s.\n",
            debugstr_guid(&raw mut wic_format)
        );
        return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
    }
    if bitmap_desc.pixelFormat.format == DXGI_FORMAT_UNKNOWN {
        bitmap_desc.pixelFormat.format = (*d2d_format).format;
    }
    if bitmap_desc.pixelFormat.alphaMode == D2D1_ALPHA_MODE_UNKNOWN {
        bitmap_desc.pixelFormat.alphaMode = (*d2d_format).alphaMode;
    }
    match bitmap_desc.pixelFormat.format as ::core::ffi::c_uint {
        DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM => {
            bpp = 4;
        }
        _ => {
            FIXME!(
                "Unhandled format %#x.\n",
                bitmap_desc.pixelFormat.format as ::core::ffi::c_uint
            );
            return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
        }
    }
    pitch = ((bpp.wrapping_mul(size.width as ::core::ffi::c_uint))
        .wrapping_add(15)
        & !(15 as ::core::ffi::c_uint)) as UINT32;
    if (pitch as ::core::ffi::c_uint).wrapping_div(bpp) < size.width {
        return E_OUTOFMEMORY;
    }
    data = calloc(size.height as size_t, pitch as size_t);
    if data.is_null() {
        return E_OUTOFMEMORY;
    }
    data_size = size.height.wrapping_mul(pitch) as ::core::ffi::c_uint;
    rect.X = 0 as INT;
    rect.Y = 0 as INT;
    rect.Width = size.width as INT;
    rect.Height = size.height as INT;
    hr = IWICBitmapSource_CopyPixels(
        bitmap_source,
        &raw mut rect,
        pitch as UINT,
        data_size as UINT,
        data as *mut BYTE,
    );
    if hr < 0 {
        WARN!("Failed to copy bitmap pixels, hr %#lx.\n", hr);
        free(data);
        return hr;
    }
    hr = d2d_bitmap_create(
        context,
        size,
        data,
        pitch,
        &raw mut bitmap_desc,
        bitmap,
    );
    free(data);
    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_ID2D1Bitmap(iface: *mut ID2D1Bitmap) -> *mut d2d_bitmap {
    if iface.is_null() {
        return core::ptr::null_mut();
    }
    assert!(
        ((*iface).lpVtbl as *const ID2D1BitmapVtbl)
            == (&raw const d2d_bitmap_vtbl as *const ID2D1BitmapVtbl)
    );
    return ((iface as usize).wrapping_sub(
        core::mem::offset_of!(d2d_bitmap, ID2D1Bitmap1_iface),
    )) as *mut d2d_bitmap;
}

// COM vtable tables — generated from bitmap.c by vtbl_gen.py
/// bitmap.c:311 `static const ID2D1Bitmap1Vtbl d2d_bitmap_vtbl`  (slot order: rust:types_amd64.rs)
pub static d2d_bitmap_vtbl: ID2D1Bitmap1Vtbl = ID2D1Bitmap1Vtbl {
    QueryInterface: Some(d2d_bitmap_QueryInterface),
    AddRef: Some(d2d_bitmap_AddRef),
    Release: Some(d2d_bitmap_Release),
    GetFactory: Some(d2d_bitmap_GetFactory),
    GetSize: Some(d2d_bitmap_GetSize),
    GetPixelSize: Some(d2d_bitmap_GetPixelSize),
    GetPixelFormat: Some(d2d_bitmap_GetPixelFormat),
    GetDpi: Some(d2d_bitmap_GetDpi),
    CopyFromBitmap: Some(d2d_bitmap_CopyFromBitmap),
    CopyFromRenderTarget: Some(d2d_bitmap_CopyFromRenderTarget),
    CopyFromMemory: Some(d2d_bitmap_CopyFromMemory),
    GetColorContext: Some(d2d_bitmap_GetColorContext),
    GetOptions: Some(d2d_bitmap_GetOptions),
    GetSurface: Some(d2d_bitmap_GetSurface),
    Map: Some(d2d_bitmap_Map),
    Unmap: Some(d2d_bitmap_Unmap),
};
