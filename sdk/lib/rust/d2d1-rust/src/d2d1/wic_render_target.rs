use crate::d2d1::factory::d2d_factory_create_device;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut GUID_WICPixelFormat32bppBGR: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat32bppPBGRA: GUID = _GUID {
    Data1: 0x6fddc324 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4e03 as ::core::ffi::c_ushort,
    Data3: 0x4bfe as ::core::ffi::c_ushort,
    Data4: [
        0xb1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat32bppRGB: GUID = _GUID {
    Data1: 0xd98c6b95 as ::core::ffi::c_uint,
    Data2: 0x3efe as ::core::ffi::c_ushort,
    Data3: 0x47d6 as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x17 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut GUID_WICPixelFormat32bppPRGBA: GUID = _GUID {
    Data1: 0x3cc4a650 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa527 as ::core::ffi::c_ushort,
    Data3: 0x4d37 as ::core::ffi::c_ushort,
    Data4: [
        0xa9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xed as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut d2d_wic_render_target_ops: d2d_device_context_ops = unsafe {
    d2d_device_context_ops {
        device_context_present: Some(
            d2d_wic_render_target_present as unsafe extern "C" fn(*mut IUnknown) -> HRESULT,
        ),
    }
};

#[allow(non_upper_case_globals)]
const WICBitmapLockWrite: DWORD = 2;

unsafe extern "C" fn impl_from_IUnknown(iface: *mut IUnknown) -> *mut d2d_wic_render_target {
    return (iface as *mut u8).sub(core::mem::offset_of!(d2d_wic_render_target, IUnknown_iface)) as *mut d2d_wic_render_target;
}

unsafe extern "C" fn d2d_wic_render_target_present(outer_unknown: *mut IUnknown) -> HRESULT {
    let render_target: *mut d2d_wic_render_target = impl_from_IUnknown(outer_unknown);
    let mut mapped_texture: D3D10_MAPPED_TEXTURE2D = core::mem::zeroed();
    let mut src_resource: *mut ID3D10Resource = core::ptr::null_mut();
    let mut bitmap_lock: *mut IWICBitmapLock = core::ptr::null_mut();
    let mut dst_size: UINT = 0;
    let mut dst_pitch: UINT = 0;
    let mut device: *mut ID3D10Device = core::ptr::null_mut();
    let mut dst_rect: WICRect = core::mem::zeroed();
    let mut src: *mut BYTE = core::ptr::null_mut();
    let mut dst: *mut BYTE = core::ptr::null_mut();
    let mut i: core::ffi::c_uint = 0;
    let mut hr: HRESULT = 0;

    'end: {
        hr = IDXGISurface_QueryInterface(
            (*render_target).dxgi_surface,
            core::ptr::addr_of!(IID_ID3D10Resource),
            core::ptr::addr_of_mut!(src_resource) as *mut *mut core::ffi::c_void,
        );
        if hr < 0 {
            ERR!("Failed to get source resource interface, hr %#lx.\n", hr);
            break 'end;
        }

        ID3D10Texture2D_GetDevice(
            (*render_target).readback_texture,
            core::ptr::addr_of_mut!(device),
        );
        ID3D10Device_CopyResource(
            device,
            (*render_target).readback_texture as *mut ID3D10Resource,
            src_resource,
        );
        ID3D10Device_Release(device);
        ID3D10Resource_Release(src_resource);

        dst_rect.X = 0;
        dst_rect.Y = 0;
        dst_rect.Width = (*render_target).width as INT;
        dst_rect.Height = (*render_target).height as INT;
        hr = IWICBitmap_Lock(
            (*render_target).bitmap,
            core::ptr::addr_of_mut!(dst_rect),
            WICBitmapLockWrite,
            core::ptr::addr_of_mut!(bitmap_lock),
        );
        if hr < 0 {
            ERR!("Failed to lock destination bitmap, hr %#lx.\n", hr);
            break 'end;
        }

        hr = IWICBitmapLock_GetDataPointer(
            bitmap_lock,
            core::ptr::addr_of_mut!(dst_size),
            core::ptr::addr_of_mut!(dst),
        );
        if hr < 0 {
            ERR!("Failed to get data pointer, hr %#lx.\n", hr);
            IWICBitmapLock_Release(bitmap_lock);
            break 'end;
        }

        hr = IWICBitmapLock_GetStride(bitmap_lock, core::ptr::addr_of_mut!(dst_pitch));
        if hr < 0 {
            ERR!("Failed to get stride, hr %#lx.\n", hr);
            IWICBitmapLock_Release(bitmap_lock);
            break 'end;
        }

        hr = ID3D10Texture2D_Map(
            (*render_target).readback_texture,
            0,
            D3D10_MAP_READ,
            0,
            core::ptr::addr_of_mut!(mapped_texture),
        );
        if hr < 0 {
            ERR!("Failed to map readback texture, hr %#lx.\n", hr);
            IWICBitmapLock_Release(bitmap_lock);
            break 'end;
        }

        src = mapped_texture.pData as *mut BYTE;

        i = 0;
        while i < (*render_target).height {
            memcpy(
                dst as *mut core::ffi::c_void,
                src as *const core::ffi::c_void,
                (*render_target).bpp.wrapping_mul((*render_target).width) as usize,
            );
            src = src.offset(mapped_texture.RowPitch as isize);
            dst = dst.offset(dst_pitch as isize);
            i = i.wrapping_add(1);
        }

        ID3D10Texture2D_Unmap((*render_target).readback_texture, 0);
        IWICBitmapLock_Release(bitmap_lock);
    }

    return S_OK;
}

unsafe extern "system" fn d2d_wic_render_target_QueryInterface(iface: *mut IUnknown, iid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut render_target: *mut d2d_wic_render_target = impl_from_IUnknown(iface);

    return IUnknown_QueryInterface((*render_target).dxgi_inner, iid, out);
}

unsafe extern "system" fn d2d_wic_render_target_AddRef(iface: *mut IUnknown) -> ULONG {
    let render_target: *mut d2d_wic_render_target = impl_from_IUnknown(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*render_target).refcount) as *mut i32) as ULONG;

    return refcount;
}
unsafe extern "system" fn d2d_wic_render_target_Release(iface: *mut IUnknown) -> ULONG {
    let render_target: *mut d2d_wic_render_target = impl_from_IUnknown(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        core::ptr::addr_of_mut!((*render_target).refcount) as *mut ::core::ffi::c_long,
    ) as ULONG;

    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);

    if refcount == 0 {
        IWICBitmap_Release((*render_target).bitmap);
        ID3D10Texture2D_Release((*render_target).readback_texture);
        IUnknown_Release((*render_target).dxgi_inner);
        IDXGISurface_Release((*render_target).dxgi_surface);
        free(render_target as *mut ::core::ffi::c_void);
    }

    return refcount;
}
#[no_mangle]
pub unsafe extern "C" fn d2d_wic_render_target_init(render_target: *mut d2d_wic_render_target, factory: *mut ID2D1Factory1, d3d_device: *mut ID3D10Device1, bitmap: *mut IWICBitmap, desc: *const D2D1_RENDER_TARGET_PROPERTIES) -> HRESULT {
    let mut texture_desc: D3D10_TEXTURE2D_DESC = core::mem::zeroed();
    let mut texture: *mut ID3D10Texture2D = core::ptr::null_mut();
    let mut dxgi_device: *mut IDXGIDevice = core::ptr::null_mut();
    let mut device: *mut ID2D1Device = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    (*render_target).IUnknown_iface.lpVtbl = core::ptr::addr_of!(d2d_wic_render_target_vtbl) as *const IUnknownVtbl;

    hr = IWICBitmap_GetSize(bitmap, core::ptr::addr_of_mut!((*render_target).width), core::ptr::addr_of_mut!((*render_target).height));
    if hr < 0 {
        WARN!("Failed to get bitmap dimensions, hr %#lx.\n", hr);
        return hr;
    }

    texture_desc.Width = (*render_target).width;
    texture_desc.Height = (*render_target).height;
    texture_desc.MipLevels = 1;
    texture_desc.ArraySize = 1;

    texture_desc.Format = (*desc).pixelFormat.format;
    if texture_desc.Format as u32 == DXGI_FORMAT_UNKNOWN {
        let mut bitmap_format: WICPixelFormatGUID = core::mem::zeroed();

        hr = IWICBitmap_GetPixelFormat(bitmap, core::ptr::addr_of_mut!(bitmap_format));
        if hr < 0 {
            WARN!("Failed to get bitmap format, hr %#lx.\n", hr);
            return hr;
        }

        if IsEqualGUID!(core::ptr::addr_of_mut!(bitmap_format), core::ptr::addr_of!(GUID_WICPixelFormat32bppPBGRA)) != false
            || IsEqualGUID!(core::ptr::addr_of_mut!(bitmap_format), core::ptr::addr_of!(GUID_WICPixelFormat32bppBGR)) != false
        {
            texture_desc.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
        } else if IsEqualGUID!(core::ptr::addr_of_mut!(bitmap_format), core::ptr::addr_of!(GUID_WICPixelFormat32bppPRGBA)) != false
            || IsEqualGUID!(core::ptr::addr_of_mut!(bitmap_format), core::ptr::addr_of!(GUID_WICPixelFormat32bppRGB)) != false
        {
            texture_desc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
        } else {
            WARN!("Unsupported WIC bitmap format %s.\n", debugstr_guid(core::ptr::addr_of_mut!(bitmap_format)));
            return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
        }
    }

    match texture_desc.Format as u32 {
        DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM => {
            (*render_target).bpp = 4;
        }
        _ => {
            FIXME!("Unhandled format %#x.\n", texture_desc.Format);
            return D2DERR_UNSUPPORTED_PIXEL_FORMAT;
        }
    }

    texture_desc.SampleDesc.Count = 1;
    texture_desc.SampleDesc.Quality = 0;
    texture_desc.Usage = D3D10_USAGE_DEFAULT;
    texture_desc.BindFlags = D3D10_BIND_RENDER_TARGET | D3D10_BIND_SHADER_RESOURCE;
    texture_desc.CPUAccessFlags = 0;
    texture_desc.MiscFlags = if ((*desc).usage & D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE) != 0 {
        D3D10_RESOURCE_MISC_GDI_COMPATIBLE
    } else {
        0
    };

    hr = ID3D10Device1_CreateTexture2D(d3d_device, core::ptr::addr_of_mut!(texture_desc), core::ptr::null(), core::ptr::addr_of_mut!(texture));
    if hr < 0 {
        WARN!("Failed to create texture, hr %#lx.\n", hr);
        return hr;
    }

    hr = ID3D10Texture2D_QueryInterface(texture, core::ptr::addr_of!(IID_IDXGISurface), core::ptr::addr_of_mut!((*render_target).dxgi_surface) as *mut *mut core::ffi::c_void);
    ID3D10Texture2D_Release(texture);
    if hr < 0 {
        WARN!("Failed to get DXGI surface interface, hr %#lx.\n", hr);
        return hr;
    }

    texture_desc.Usage = D3D10_USAGE_STAGING;
    texture_desc.BindFlags = 0;
    texture_desc.CPUAccessFlags = D3D10_CPU_ACCESS_READ;
    texture_desc.MiscFlags = 0;

    hr = ID3D10Device1_CreateTexture2D(d3d_device, core::ptr::addr_of_mut!(texture_desc), core::ptr::null(), core::ptr::addr_of_mut!((*render_target).readback_texture));
    if hr < 0 {
        WARN!("Failed to create readback texture, hr %#lx.\n", hr);
        IDXGISurface_Release((*render_target).dxgi_surface);
        return hr;
    }

    hr = ID3D10Device1_QueryInterface(d3d_device, core::ptr::addr_of!(IID_IDXGIDevice), core::ptr::addr_of_mut!(dxgi_device) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        WARN!("Failed to get DXGI device, hr %#lx.\n", hr);
        IDXGISurface_Release((*render_target).dxgi_surface);
        return hr;
    }

    hr = d2d_factory_create_device(factory, dxgi_device, false, core::ptr::addr_of!(IID_ID2D1Device), core::ptr::addr_of_mut!(device) as *mut *mut core::ffi::c_void);
    IDXGIDevice_Release(dxgi_device);
    if hr < 0 {
        WARN!("Failed to create D2D device, hr %#lx.\n", hr);
        IDXGISurface_Release((*render_target).dxgi_surface);
        return hr;
    }

    hr = d2d_d3d_create_render_target(
        unsafe_impl_from_ID2D1Device(device as *mut ID2D1Device1),
        (*render_target).dxgi_surface,
        core::ptr::addr_of_mut!((*render_target).IUnknown_iface),
        core::ptr::addr_of!(d2d_wic_render_target_ops),
        desc,
        core::ptr::addr_of_mut!((*render_target).dxgi_inner) as *mut *mut core::ffi::c_void,
    );
    ID2D1Device_Release(device);
    if hr < 0 {
        WARN!("Failed to create DXGI surface render target, hr %#lx.\n", hr);
        ID3D10Texture2D_Release((*render_target).readback_texture);
        IDXGISurface_Release((*render_target).dxgi_surface);
        return hr;
    }

    hr = IUnknown_QueryInterface(
        (*render_target).dxgi_inner,
        core::ptr::addr_of!(IID_ID2D1RenderTarget),
        core::ptr::addr_of_mut!((*render_target).dxgi_target) as *mut *mut core::ffi::c_void,
    );
    if hr < 0 {
        WARN!("Failed to retrieve ID2D1RenderTarget interface, hr %#lx.\n", hr);
        IUnknown_Release((*render_target).dxgi_inner);
        ID3D10Texture2D_Release((*render_target).readback_texture);
        IDXGISurface_Release((*render_target).dxgi_surface);
        return hr;
    }

    (*render_target).bitmap = bitmap;
    IWICBitmap_AddRef(bitmap);

    return S_OK;
}

// COM vtable tables — generated from wic_render_target.c by vtbl_gen.py
/// wic_render_target.c:140 `static const IUnknownVtbl d2d_wic_render_target_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static d2d_wic_render_target_vtbl: IUnknownVtbl = IUnknownVtbl {
    QueryInterface: Some(d2d_wic_render_target_QueryInterface),
    AddRef: Some(d2d_wic_render_target_AddRef),
    Release: Some(d2d_wic_render_target_Release),
};
