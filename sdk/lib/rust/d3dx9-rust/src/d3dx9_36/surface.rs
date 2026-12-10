// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_cleanup;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_get_pixels;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_init;
use crate::d3dx9_36::d3dx_helpers::d3dx_load_pixels_from_pixels;
use crate::d3dx9_36::d3dx_helpers::d3dx_pixels_init;
use crate::d3dx9_36::d3dx_helpers::get_aligned_rect;
use crate::d3dx9_36::d3dx_helpers::get_d3dx_pixel_format_info;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "C" fn lock_surface(
    surface: *mut IDirect3DSurface9,
    surface_rect: *const RECT,
    lock: *mut D3DLOCKED_RECT,
    temp_surface: *mut *mut IDirect3DSurface9,
    write: BOOL,
) -> HRESULT {
    let mut width: ::core::ffi::c_uint = 0;
    let mut height: ::core::ffi::c_uint = 0;
    let mut device: *mut IDirect3DDevice9 = core::ptr::null_mut();
    let mut desc: D3DSURFACE_DESC = core::mem::zeroed();
    let lock_flag: DWORD = if write != 0 {
        0
    } else {
        D3DLOCK_READONLY
    };
    let mut hr: HRESULT = 0;
    *temp_surface = core::ptr::null_mut();
    hr = IDirect3DSurface9_LockRect(surface, lock, surface_rect, lock_flag);
    if hr < 0 {
        IDirect3DSurface9_GetDevice(surface, &mut device);
        IDirect3DSurface9_GetDesc(surface, &mut desc);

        if !surface_rect.is_null() {
            width = ((*surface_rect).right - (*surface_rect).left) as ::core::ffi::c_uint;
            height = ((*surface_rect).bottom - (*surface_rect).top) as ::core::ffi::c_uint;
        } else {
            width = desc.Width as ::core::ffi::c_uint;
            height = desc.Height as ::core::ffi::c_uint;
        }

        hr = if write != 0 {
            IDirect3DDevice9_CreateOffscreenPlainSurface(
                device,
                width as UINT,
                height as UINT,
                desc.Format,
                D3DPOOL_SYSTEMMEM,
                temp_surface,
                core::ptr::null_mut(),
            )
        } else {
            IDirect3DDevice9_CreateRenderTarget(
                device,
                width as UINT,
                height as UINT,
                desc.Format,
                D3DMULTISAMPLE_NONE,
                0,
                TRUE,
                temp_surface,
                core::ptr::null_mut(),
            )
        };
        if hr < 0 {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/surface.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"lock_surface\0" as *const u8 as *const ::core::ffi::c_char,
                    63 as ::core::ffi::c_int,
                    b"Failed to create temporary surface, surface %p, format %#x, usage %#lx, pool %#x, write %#x, width %u, height %u.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    surface,
                    desc.Format as ::core::ffi::c_uint,
                    desc.Usage,
                    desc.Pool as ::core::ffi::c_uint,
                    write,
                    width,
                    height,
                );
            }
            IDirect3DDevice9_Release(device);
            return hr;
        }

        if write != 0 || {
            hr = IDirect3DDevice9_StretchRect(
                device,
                surface,
                surface_rect,
                *temp_surface,
                core::ptr::null(),
                D3DTEXF_NONE,
            );
            hr >= 0
        } {
            hr = IDirect3DSurface9_LockRect(*temp_surface, lock, core::ptr::null(), lock_flag);
        }

        IDirect3DDevice9_Release(device);
        if hr < 0 {
            if (*__wine_dbch___default).flags as ::core::ffi::c_int
                & (1 as ::core::ffi::c_int) << __WINE_DBCL_WARN as ::core::ffi::c_int
                != 0
            {
                let __dbch_0: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl_0: __wine_debug_class = __WINE_DBCL_WARN;
                ros_dbg_log(
                    __dbcl_0,
                    __dbch_0,
                    b"dll/directx/wine/d3dx9_36/surface.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"lock_surface\0" as *const u8 as *const ::core::ffi::c_char,
                    76 as ::core::ffi::c_int,
                    b"Failed to lock surface %p, write %#x, usage %#lx, pool %#x.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    surface,
                    write,
                    desc.Usage,
                    desc.Pool as ::core::ffi::c_uint,
                );
            }
            IDirect3DSurface9_Release(*temp_surface);
            *temp_surface = core::ptr::null_mut();
            return hr;
        }
    }
    hr
}
#[no_mangle]
pub unsafe extern "C" fn unlock_surface(
    surface: *mut IDirect3DSurface9,
    surface_rect: *const RECT,
    temp_surface: *mut IDirect3DSurface9,
    update: BOOL,
) -> HRESULT {
    let mut device: *mut IDirect3DDevice9 = core::ptr::null_mut();
    let mut surface_point: POINT = POINT { x: 0, y: 0 };
    let mut hr: HRESULT;

    if temp_surface.is_null() {
        hr = IDirect3DSurface9_UnlockRect(surface);
        return hr;
    }

    hr = IDirect3DSurface9_UnlockRect(temp_surface);
    if update != 0 {
        if !surface_rect.is_null() {
            surface_point.x = (*surface_rect).left;
            surface_point.y = (*surface_rect).top;
        } else {
            surface_point.x = 0;
            surface_point.y = 0;
        }
        IDirect3DSurface9_GetDevice(surface, &mut device);
        hr = IDirect3DDevice9_UpdateSurface(
            device,
            temp_surface,
            core::ptr::null(),
            surface,
            &mut surface_point,
        );
        if hr < 0 {
            if (*__wine_dbch___default).flags as core::ffi::c_int
                & (1 as core::ffi::c_int) << __WINE_DBCL_WARN as core::ffi::c_int
                != 0
            {
                let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
                let __dbcl: __wine_debug_class = __WINE_DBCL_WARN;
                ros_dbg_log(
                    __dbcl,
                    __dbch,
                    b"dll/directx/wine/d3dx9_36/surface.c\0"
                        as *const u8 as *const core::ffi::c_char,
                    b"unlock_surface\0" as *const u8 as *const core::ffi::c_char,
                    115 as core::ffi::c_int,
                    b"Updating surface failed, hr %#lx, surface %p, temp_surface %p.\n\0"
                        as *const u8 as *const core::ffi::c_char,
                    hr,
                    surface,
                    temp_surface,
                );
            }
        }
        IDirect3DDevice9_Release(device);
    }
    IDirect3DSurface9_Release(temp_surface);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetImageInfoFromFileInMemory(
    data: *const core::ffi::c_void,
    datasize: UINT,
    info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut image: d3dx_image = core::mem::zeroed();
    let mut hr: HRESULT;

    if data.is_null() || datasize == 0 {
        return D3DERR_INVALIDCALL;
    }

    if info.is_null() {
        return D3D_OK;
    }

    hr = d3dx_image_init(
        data,
        datasize,
        core::ptr::addr_of_mut!(image),
        0,
        D3DX_IMAGE_INFO_ONLY,
    );
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    if d3dximage_info_from_d3dx_image(info, core::ptr::addr_of_mut!(image)) == 0 {
        return D3DXERR_INVALIDDATA;
    }
    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetImageInfoFromFileA(file: *const ::core::ffi::c_char, info: *mut D3DXIMAGE_INFO) -> HRESULT {
    let mut widename: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut strlength: ::core::ffi::c_int = 0;
    if file.is_null() {
        return D3DERR_INVALIDCALL;
    }
    strlength = MultiByteToWideChar(CP_ACP, 0, file as LPCSTR, -1, core::ptr::null_mut::<WCHAR>(), 0);
    widename = malloc((strlength as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t)) as *mut WCHAR;
    if widename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(CP_ACP, 0, file as LPCSTR, -1, widename as LPWSTR, strlength);
    hr = D3DXGetImageInfoFromFileW(widename, info);
    free(widename as *mut ::core::ffi::c_void);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetImageInfoFromFileW(file: *const WCHAR, info: *mut D3DXIMAGE_INFO) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    if file.is_null() {
        return D3DERR_INVALIDCALL;
    }
    if map_view_of_file(file, core::ptr::addr_of_mut!(buffer), core::ptr::addr_of_mut!(size)) < 0 {
        return D3DXERR_INVALIDDATA;
    }
    let hr: HRESULT = D3DXGetImageInfoFromFileInMemory(buffer, size as UINT, info);
    UnmapViewOfFile(buffer as LPCVOID);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetImageInfoFromResourceA(module: HMODULE, resource: *const core::ffi::c_char, info: *mut D3DXIMAGE_INFO) -> HRESULT {
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    resinfo = FindResourceA(module, resource as LPCSTR, RT_RCDATA as LPCSTR);
    if resinfo.is_null() {
        resinfo = FindResourceA(module, resource as LPCSTR, RT_BITMAP as LPCSTR);
        if resinfo.is_null() {
            return D3DXERR_INVALIDDATA;
        }
    }

    if load_resource_into_memory(module, resinfo, core::ptr::addr_of_mut!(buffer), core::ptr::addr_of_mut!(size)) < 0 {
        return D3DXERR_INVALIDDATA;
    }

    return D3DXGetImageInfoFromFileInMemory(buffer, size as UINT, info);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXGetImageInfoFromResourceW(
    module: HMODULE,
    resource: *const WCHAR,
    info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;
    if (*__wine_dbch___default).flags as core::ffi::c_int
        & (1 as core::ffi::c_int) << __WINE_DBCL_TRACE as core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/surface.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"D3DXGetImageInfoFromResourceW\0" as *const u8 as *const core::ffi::c_char,
            253 as core::ffi::c_int,
            b"module %p, resource %s, info %p.\n\0" as *const u8 as *const core::ffi::c_char,
            module,
            debugstr_w(resource),
            info,
        );
    }
    resinfo = FindResourceW(module, resource, RT_RCDATA as LPCWSTR);
    if resinfo.is_null() {
        resinfo = FindResourceW(module, resource, RT_BITMAP as LPCWSTR);
        if resinfo.is_null() {
            return D3DXERR_INVALIDDATA;
        }
    }
    if load_resource_into_memory(module, resinfo, &raw mut buffer, &raw mut size)
        < 0
    {
        return D3DXERR_INVALIDDATA;
    }
    D3DXGetImageInfoFromFileInMemory(buffer, size as UINT, info)
}
unsafe extern "C" fn d3dx_load_surface_from_memory(
    dst_surface: *mut IDirect3DSurface9,
    dst_palette: *const PALETTEENTRY,
    mut dst_rect: *const RECT,
    src_memory: *const ::core::ffi::c_void,
    src_format: d3dx_pixel_format_id,
    src_pitch: uint32_t,
    src_palette: *const PALETTEENTRY,
    src_rect: *const RECT,
    filter: DWORD,
    color_key: D3DCOLOR,
) -> HRESULT {
    let mut src_desc: *const pixel_format_desc = core::ptr::null();
    let mut dst_desc: *const pixel_format_desc = core::ptr::null();
    let mut src_pixels: d3dx_pixels = core::mem::zeroed();
    let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
    let mut dst_rect_tmp: RECT = core::mem::zeroed();
    let mut dst_rect_aligned: RECT = core::mem::zeroed();
    let mut surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut lock_rect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut hr: HRESULT;

    IDirect3DSurface9_GetDesc(dst_surface, core::ptr::addr_of_mut!(desc));
    if desc.MultiSampleType != D3DMULTISAMPLE_NONE
    {
        return D3D_OK;
    }

    dst_desc = get_format_info(desc.Format);
    if dst_rect.is_null()
    {
        SetRect(core::ptr::addr_of_mut!(dst_rect_tmp), 0, 0, desc.Width as _, desc.Height as _);
        dst_rect = core::ptr::addr_of!(dst_rect_tmp);
    }
    else
    {
        if (*dst_rect).left > (*dst_rect).right
            || (*dst_rect).right as UINT > desc.Width
            || (*dst_rect).top > (*dst_rect).bottom
            || (*dst_rect).bottom as UINT > desc.Height
            || (*dst_rect).left < 0
            || (*dst_rect).top < 0
        {
            WARN!(b"Invalid dst_rect specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
            return D3DERR_INVALIDCALL;
        }
        if (*dst_rect).left == (*dst_rect).right || (*dst_rect).top == (*dst_rect).bottom
        {
            WARN!(b"Empty dst_rect specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
            return D3D_OK;
        }
    }

    src_desc = get_d3dx_pixel_format_info(src_format);
    hr = d3dx_pixels_init(
        src_memory,
        src_pitch,
        0,
        src_palette,
        (*src_desc).format,
        (*src_rect).left as uint32_t,
        (*src_rect).top as uint32_t,
        (*src_rect).right as uint32_t,
        (*src_rect).bottom as uint32_t,
        0,
        1,
        core::ptr::addr_of_mut!(src_pixels),
    );
    if hr < 0
    {
        return hr;
    }

    get_aligned_rect(
        (*dst_rect).left as uint32_t,
        (*dst_rect).top as uint32_t,
        (*dst_rect).right as uint32_t,
        (*dst_rect).bottom as uint32_t,
        desc.Width as uint32_t,
        desc.Height as uint32_t,
        dst_desc,
        core::ptr::addr_of_mut!(dst_rect_aligned),
    );
    hr = lock_surface(
        dst_surface,
        core::ptr::addr_of_mut!(dst_rect_aligned),
        core::ptr::addr_of_mut!(lock_rect),
        core::ptr::addr_of_mut!(surface),
        (TRUE) as BOOL,
    );
    if hr < 0
    {
        return hr;
    }

    set_d3dx_pixels(
        core::ptr::addr_of_mut!(dst_pixels),
        lock_rect.pBits,
        lock_rect.Pitch as uint32_t,
        0,
        dst_palette,
        (dst_rect_aligned.right - dst_rect_aligned.left) as uint32_t,
        (dst_rect_aligned.bottom - dst_rect_aligned.top) as uint32_t,
        1,
        dst_rect,
    );
    OffsetRect(
        core::ptr::addr_of_mut!(dst_pixels.unaligned_rect),
        -(dst_rect_aligned.left as ::core::ffi::c_int),
        -(dst_rect_aligned.top as ::core::ffi::c_int),
    );

    hr = d3dx_load_pixels_from_pixels(
        core::ptr::addr_of_mut!(dst_pixels),
        dst_desc,
        core::ptr::addr_of_mut!(src_pixels),
        src_desc,
        filter as uint32_t,
        color_key as uint32_t,
    );
    if hr < 0
    {
        unlock_surface(
            dst_surface,
            core::ptr::addr_of_mut!(dst_rect_aligned),
            surface,
            (FALSE) as BOOL,
        );
        return hr;
    }

    return unlock_surface(
        dst_surface,
        core::ptr::addr_of_mut!(dst_rect_aligned),
        surface,
        (TRUE) as BOOL,
    );
}
#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromFileInMemory(
    mut pDestSurface: *mut IDirect3DSurface9,
    mut pDestPalette: *const PALETTEENTRY,
    mut pDestRect: *const RECT,
    mut pSrcData: *const ::core::ffi::c_void,
    mut SrcDataSize: UINT,
    mut pSrcRect: *const RECT,
    mut dwFilter: DWORD,
    mut Colorkey: D3DCOLOR,
    mut pSrcInfo: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut pixels: d3dx_pixels = d3dx_pixels {
        data: ::core::ptr::null::<::core::ffi::c_void>(),
        row_pitch: 0,
        slice_pitch: 0,
        palette: ::core::ptr::null::<PALETTEENTRY>(),
        size: volume {
            width: 0,
            height: 0,
            depth: 0,
        },
        unaligned_rect: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
    };
    let mut image: d3dx_image = d3dx_image {
        resource_type: D3DX_RESOURCE_TYPE_UNKNOWN,
        format: D3DX_PIXEL_FORMAT_B8G8R8_UNORM,
        size: volume {
            width: 0,
            height: 0,
            depth: 0,
        },
        mip_levels: 0,
        layer_count: 0,
        pixels: ::core::ptr::null_mut::<BYTE>(),
        palette: ::core::ptr::null_mut::<PALETTEENTRY>(),
        layer_pitch: 0,
        image_buf: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        image_palette: ::core::ptr::null_mut::<PALETTEENTRY>(),
        image_file_format: D3DX_IMAGE_FILE_FORMAT_BMP,
    };
    let mut img_info: D3DXIMAGE_INFO = _D3DXIMAGE_INFO {
        Width: 0,
        Height: 0,
        Depth: 0,
        MipLevels: 0,
        Format: D3DFMT_UNKNOWN,
        ResourceType: 0 as D3DRESOURCETYPE,
        ImageFileFormat: D3DXIFF_BMP,
    };
    let mut src_rect: RECT = tagRECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hr: HRESULT = 0;

    if (*__wine_dbch___default).flags as ::core::ffi::c_int
        & (1 as ::core::ffi::c_int) << __WINE_DBCL_TRACE as ::core::ffi::c_int
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/directx/wine/d3dx9_36/surface.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"D3DXLoadSurfaceFromFileInMemory\0" as *const u8
                as *const ::core::ffi::c_char,
            369 as ::core::ffi::c_int,
            b"dst_surface %p, dst_palette %p, dst_rect %s, src_data %p, src_data_size %u, src_rect %s, filter %#lx, color_key 0x%08lx, src_info %p.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
            pDestSurface,
            pDestPalette,
            wine_dbgstr_rect(pDestRect),
            pSrcData,
            SrcDataSize,
            wine_dbgstr_rect(pSrcRect),
            dwFilter,
            Colorkey,
            pSrcInfo,
        );
    }

    if pDestSurface.is_null() || pSrcData.is_null() || SrcDataSize == 0 {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(&raw mut dwFilter);
    if hr < 0 {
        return hr;
    }

    hr = d3dx_image_init(
        pSrcData,
        SrcDataSize as uint32_t,
        &raw mut image,
        0,
        0,
    );
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    'exit: {
        if d3dximage_info_from_d3dx_image(&raw mut img_info, &raw mut image) == 0 {
            hr = D3DXERR_INVALIDDATA;
            break 'exit;
        }

        if !pSrcRect.is_null() {
            src_rect = *pSrcRect;
        } else {
            SetRect(
                &raw mut src_rect,
                0,
                0,
                img_info.Width as ::core::ffi::c_int,
                img_info.Height as ::core::ffi::c_int,
            );
        }

        hr = d3dx_image_get_pixels(
            &raw mut image,
            0,
            0,
            &raw mut pixels,
        );
        if hr < 0 {
            break 'exit;
        }

        hr = d3dx_load_surface_from_memory(
            pDestSurface,
            pDestPalette,
            pDestRect,
            pixels.data,
            image.format,
            pixels.row_pitch,
            pixels.palette,
            &raw mut src_rect,
            dwFilter,
            Colorkey,
        );
        if hr >= 0 && !pSrcInfo.is_null() {
            *pSrcInfo = img_info;
        }
    }

    d3dx_image_cleanup(&raw mut image);
    return if hr < 0 {
        D3DXERR_INVALIDDATA
    } else {
        D3D_OK
    };
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromFileA(
    dst_surface: *mut IDirect3DSurface9,
    dst_palette: *const PALETTEENTRY,
    dst_rect: *const RECT,
    src_file: *const ::core::ffi::c_char,
    src_rect: *const RECT,
    filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut src_file_w: *mut WCHAR = core::ptr::null_mut::<WCHAR>();
    let mut hr: HRESULT;
    let mut strlength: ::core::ffi::c_int;

    if src_file.is_null() || dst_surface.is_null() {
        return D3DERR_INVALIDCALL;
    }

    strlength = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        src_file as LPCSTR,
        -(1 as ::core::ffi::c_int),
        core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    src_file_w = malloc(
        (strlength as usize).wrapping_mul(core::mem::size_of::<WCHAR>() as usize),
    ) as *mut WCHAR;
    if src_file_w.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        src_file as LPCSTR,
        -(1 as ::core::ffi::c_int),
        src_file_w as LPWSTR,
        strlength,
    );

    hr = D3DXLoadSurfaceFromFileW(
        dst_surface,
        dst_palette,
        dst_rect,
        src_file_w,
        src_rect,
        filter,
        color_key,
        src_info,
    );
    free(src_file_w as *mut ::core::ffi::c_void);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromFileW(
    dst_surface: *mut IDirect3DSurface9,
    dst_palette: *const PALETTEENTRY,
    dst_rect: *const RECT,
    src_file: *const WCHAR,
    src_rect: *const RECT,
    filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut data_size: DWORD = 0;
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut hr: HRESULT;

    if src_file.is_null() || dst_surface.is_null() {
        return D3DERR_INVALIDCALL as HRESULT;
    }

    if map_view_of_file(src_file, &raw mut data, &raw mut data_size) < 0 {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    hr = D3DXLoadSurfaceFromFileInMemory(
        dst_surface,
        dst_palette,
        dst_rect,
        data,
        data_size as UINT,
        src_rect,
        filter,
        color_key,
        src_info,
    );
    UnmapViewOfFile(data as LPCVOID);

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromResourceA(
    dst_surface: *mut IDirect3DSurface9,
    dst_palette: *const PALETTEENTRY,
    dst_rect: *const RECT,
    src_module: HMODULE,
    resource: *const core::ffi::c_char,
    src_rect: *const RECT,
    filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut data_size: DWORD = 0;
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();

    if dst_surface.is_null() {
        return D3DERR_INVALIDCALL;
    }

    resinfo = FindResourceA(
        src_module,
        resource as LPCSTR,
        RT_RCDATA as LPCSTR,
    );
    if resinfo.is_null() {
        resinfo = FindResourceA(
            src_module,
            resource as LPCSTR,
            RT_BITMAP as LPCSTR,
        );
        if resinfo.is_null() {
            return D3DXERR_INVALIDDATA;
        }
    }

    if load_resource_into_memory(src_module, resinfo, &raw mut data, &raw mut data_size)
        < 0
    {
        return D3DXERR_INVALIDDATA;
    }

    return D3DXLoadSurfaceFromFileInMemory(
        dst_surface,
        dst_palette,
        dst_rect,
        data,
        data_size as UINT,
        src_rect,
        filter,
        color_key,
        src_info,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromResourceW(
    mut dst_surface: *mut IDirect3DSurface9,
    mut dst_palette: *const PALETTEENTRY,
    mut dst_rect: *const RECT,
    mut src_module: HMODULE,
    mut resource: *const WCHAR,
    mut src_rect: *const RECT,
    mut filter: DWORD,
    mut color_key: D3DCOLOR,
    mut src_info: *mut D3DXIMAGE_INFO,
) -> HRESULT {
    let mut data_size: DWORD = 0;
    let mut resinfo: HRSRC = ::core::ptr::null_mut::<HRSRC__>();
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

    if dst_surface.is_null() {
        return D3DERR_INVALIDCALL;
    }

    resinfo = FindResourceW(src_module, resource, RT_RCDATA as LPCWSTR);
    if resinfo.is_null() {
        resinfo = FindResourceW(src_module, resource, RT_BITMAP as LPCWSTR);
        if resinfo.is_null() {
            return D3DXERR_INVALIDDATA;
        }
    }

    if load_resource_into_memory(src_module, resinfo, &raw mut data, &raw mut data_size)
        < 0
    {
        return D3DXERR_INVALIDDATA;
    }

    return D3DXLoadSurfaceFromFileInMemory(
        dst_surface,
        dst_palette,
        dst_rect,
        data,
        data_size as UINT,
        src_rect,
        filter,
        color_key,
        src_info,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromMemory(
    dst_surface: *mut IDirect3DSurface9,
    dst_palette: *const PALETTEENTRY,
    dst_rect: *const RECT,
    src_memory: *const ::core::ffi::c_void,
    src_format: D3DFORMAT,
    src_pitch: UINT,
    src_palette: *const PALETTEENTRY,
    src_rect: *const RECT,
    mut filter: DWORD,
    color_key: D3DCOLOR,
) -> HRESULT {
    let mut src_desc: *const pixel_format_desc = core::ptr::null();
    let mut hr: HRESULT;

    if dst_surface.is_null() || src_memory.is_null() || src_rect.is_null() {
        WARN!(b"Invalid argument specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(core::ptr::addr_of_mut!(filter));
    if hr < 0 {
        return hr;
    }

    if src_format == D3DFMT_UNKNOWN
        || (*src_rect).left >= (*src_rect).right
        || (*src_rect).top >= (*src_rect).bottom
    {
        WARN!(b"Invalid src_format or src_rect.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return E_FAIL;
    }

    src_desc = get_format_info(src_format);
    if is_unknown_format(src_desc) != 0 {
        return E_NOTIMPL;
    }

    d3dx_load_surface_from_memory(
        dst_surface,
        dst_palette,
        dst_rect,
        src_memory,
        (*src_desc).format,
        src_pitch,
        src_palette,
        src_rect,
        filter,
        color_key,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXLoadSurfaceFromSurface(
    dst_surface: *mut IDirect3DSurface9,
    dst_palette: *const PALETTEENTRY,
    mut dst_rect: *const RECT,
    src_surface: *mut IDirect3DSurface9,
    src_palette: *const PALETTEENTRY,
    mut src_rect: *const RECT,
    mut filter: DWORD,
    color_key: D3DCOLOR,
) -> HRESULT {
    let mut src_format_desc: *const pixel_format_desc = core::ptr::null();
    let mut dst_format_desc: *const pixel_format_desc = core::ptr::null();
    let mut src_desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut dst_desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut src_size: volume = core::mem::zeroed();
    let mut dst_size: volume = core::mem::zeroed();
    let mut temp_surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut d3d_filter: D3DTEXTUREFILTERTYPE = core::mem::zeroed();
    let mut device: *mut IDirect3DDevice9 = core::ptr::null_mut();
    let mut lock: D3DLOCKED_RECT = core::mem::zeroed();
    let mut dst_rect_temp: RECT = core::mem::zeroed();
    let mut hr: HRESULT;
    let mut s: RECT = core::mem::zeroed();

    if dst_surface.is_null() || src_surface.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(&raw mut filter);
    if hr < 0 {
        return hr;
    }

    IDirect3DSurface9_GetDesc(src_surface, &raw mut src_desc);
    src_format_desc = get_format_info(src_desc.Format);
    if src_rect.is_null() {
        SetRect(
            &raw mut s,
            0,
            0,
            src_desc.Width as ::core::ffi::c_int,
            src_desc.Height as ::core::ffi::c_int,
        );
        src_rect = &raw mut s;
    } else if (*src_rect).left == (*src_rect).right || (*src_rect).top == (*src_rect).bottom {
        WARN!(b"Empty src_rect specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return if filter == D3DX_FILTER_NONE {
            D3D_OK
        } else {
            E_FAIL
        };
    } else if (*src_rect).left > (*src_rect).right
        || ((*src_rect).right as UINT) > src_desc.Width
        || (*src_rect).left < 0
        || ((*src_rect).left as UINT) > src_desc.Width
        || (*src_rect).top > (*src_rect).bottom
        || ((*src_rect).bottom as UINT) > src_desc.Height
        || (*src_rect).top < 0
        || ((*src_rect).top as UINT) > src_desc.Height
    {
        WARN!(b"Invalid src_rect specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    src_size.width = ((*src_rect).right - (*src_rect).left) as UINT;
    src_size.height = ((*src_rect).bottom - (*src_rect).top) as UINT;
    src_size.depth = 1 as UINT;

    IDirect3DSurface9_GetDesc(dst_surface, &raw mut dst_desc);
    dst_format_desc = get_format_info(dst_desc.Format);
    if dst_rect.is_null() {
        SetRect(
            &raw mut dst_rect_temp,
            0,
            0,
            dst_desc.Width as ::core::ffi::c_int,
            dst_desc.Height as ::core::ffi::c_int,
        );
        dst_rect = &raw mut dst_rect_temp;
    } else if (*dst_rect).left == (*dst_rect).right || (*dst_rect).top == (*dst_rect).bottom {
        WARN!(b"Empty dst_rect specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return if filter == D3DX_FILTER_NONE {
            D3D_OK
        } else {
            E_FAIL
        };
    } else if (*dst_rect).left > (*dst_rect).right
        || ((*dst_rect).right as UINT) > dst_desc.Width
        || (*dst_rect).left < 0
        || ((*dst_rect).left as UINT) > dst_desc.Width
        || (*dst_rect).top > (*dst_rect).bottom
        || ((*dst_rect).bottom as UINT) > dst_desc.Height
        || (*dst_rect).top < 0
        || ((*dst_rect).top as UINT) > dst_desc.Height
    {
        WARN!(b"Invalid dst_rect specified.\n\0".as_ptr() as *const ::core::ffi::c_char);
        return D3DERR_INVALIDCALL;
    }

    dst_size.width = ((*dst_rect).right - (*dst_rect).left) as UINT;
    dst_size.height = ((*dst_rect).bottom - (*dst_rect).top) as UINT;
    dst_size.depth = 1 as UINT;

    if dst_palette.is_null() && src_palette.is_null() && color_key == 0 {
        if src_desc.Format == dst_desc.Format
            && dst_size.width == src_size.width
            && dst_size.height == src_size.height
            && color_key == 0
            && ((*src_rect).left as UINT
                & (*src_format_desc).block_width.wrapping_sub(1 as UINT))
                == 0
            && ((*src_rect).top as UINT
                & (*src_format_desc).block_height.wrapping_sub(1 as UINT))
                == 0
            && ((*dst_rect).left as UINT
                & (*dst_format_desc).block_width.wrapping_sub(1 as UINT))
                == 0
            && ((*dst_rect).top as UINT
                & (*dst_format_desc).block_height.wrapping_sub(1 as UINT))
                == 0
        {
            d3d_filter = D3DTEXF_NONE;
        } else {
            match filter {
                D3DX_FILTER_NONE => {
                    d3d_filter = D3DTEXF_NONE;
                }
                D3DX_FILTER_POINT => {
                    d3d_filter = D3DTEXF_POINT;
                }
                D3DX_FILTER_LINEAR => {
                    d3d_filter = D3DTEXF_LINEAR;
                }
                _ => {
                    d3d_filter = D3DTEXF_FORCE_DWORD;
                }
            }
        }

        if d3d_filter as ::core::ffi::c_uint != D3DTEXF_FORCE_DWORD as ::core::ffi::c_uint {
            IDirect3DSurface9_GetDevice(src_surface, &raw mut device);
            hr = IDirect3DDevice9_StretchRect(
                device,
                src_surface,
                src_rect,
                dst_surface,
                dst_rect,
                d3d_filter,
            );
            IDirect3DDevice9_Release(device);
            if hr >= 0 {
                return D3D_OK;
            }
        }
    }

    if lock_surface(
        src_surface,
        core::ptr::null(),
        &raw mut lock,
        &raw mut temp_surface,
        (FALSE) as BOOL,
    ) < 0
    {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXLoadSurfaceFromMemory(
        dst_surface,
        dst_palette,
        dst_rect,
        lock.pBits,
        src_desc.Format,
        lock.Pitch as UINT,
        src_palette,
        src_rect,
        filter,
        color_key,
    );

    if unlock_surface(
        src_surface,
        core::ptr::null(),
        temp_surface,
        (FALSE) as BOOL,
    ) < 0
    {
        return D3DXERR_INVALIDDATA;
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveSurfaceToFileA(
    dst_filename: *const ::core::ffi::c_char,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_surface: *mut IDirect3DSurface9,
    src_palette: *const PALETTEENTRY,
    src_rect: *const RECT,
) -> HRESULT {
    let mut len: ::core::ffi::c_int = 0;
    let mut filename: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();

    if dst_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        dst_filename as LPCSTR,
        -1,
        core::ptr::null_mut(),
        0,
    );
    filename = malloc((len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t))
        as *mut WCHAR;
    if filename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        dst_filename as LPCSTR,
        -1,
        filename as LPWSTR,
        len,
    );

    hr = D3DXSaveSurfaceToFileInMemory(&mut buffer, file_format, src_surface, src_palette, src_rect);
    if hr >= 0 {
        hr = write_buffer_to_file(filename, buffer);
        ID3DXBuffer_Release(buffer);
    }

    free(filename as *mut ::core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveSurfaceToFileW(
    dst_filename: *const WCHAR,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_surface: *mut IDirect3DSurface9,
    src_palette: *const PALETTEENTRY,
    src_rect: *const RECT,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();

    if dst_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXSaveSurfaceToFileInMemory(
        &mut buffer,
        file_format,
        src_surface,
        src_palette,
        src_rect,
    );
    if hr >= 0 {
        hr = write_buffer_to_file(dst_filename, buffer);
        ID3DXBuffer_Release(buffer);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveSurfaceToFileInMemory(
    dst_buffer: *mut *mut ID3DXBuffer,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_surface: *mut IDirect3DSurface9,
    src_palette: *const PALETTEENTRY,
    mut src_rect: *const RECT,
) -> HRESULT {
    let mut src_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut src_surface_desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut temp_surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut src_pixels: d3dx_pixels = core::mem::zeroed();
    let mut locked_rect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut src_rect_temp: RECT = core::mem::zeroed();
    let mut hr: HRESULT;

    if dst_buffer.is_null()
        || src_surface.is_null()
        || file_format as ::core::ffi::c_uint > D3DXIFF_PFM
    {
        return D3DERR_INVALIDCALL;
    }

    match file_format as ::core::ffi::c_uint {
        D3DXIFF_HDR | D3DXIFF_PFM | D3DXIFF_PPM => {
            FIXME!("File format %#x is not supported yet.\n", file_format as ::core::ffi::c_uint);
            return E_NOTIMPL;
        }
        _ => {}
    }

    IDirect3DSurface9_GetDesc(src_surface, &mut src_surface_desc);
    src_fmt_desc = get_format_info(src_surface_desc.Format);
    if is_unknown_format(src_fmt_desc) != 0 {
        return E_NOTIMPL;
    }

    if src_palette.is_null() && is_index_format(src_fmt_desc) != 0 {
        return E_NOTIMPL;
    }

    if !src_rect.is_null() {
        if (*src_rect).left > (*src_rect).right
            || (*src_rect).right as UINT > src_surface_desc.Width
            || (*src_rect).top > (*src_rect).bottom
            || (*src_rect).bottom as UINT > src_surface_desc.Height
            || (*src_rect).left < 0
            || (*src_rect).top < 0
        {
            WARN!("Invalid src_rect specified.\n");
            return D3DERR_INVALIDCALL;
        }
    } else {
        SetRect(
            &mut src_rect_temp,
            0,
            0,
            src_surface_desc.Width as ::core::ffi::c_int,
            src_surface_desc.Height as ::core::ffi::c_int,
        );
        src_rect = &src_rect_temp;
    }

    hr = lock_surface(
        src_surface,
        core::ptr::null(),
        &mut locked_rect,
        &mut temp_surface,
        (FALSE) as BOOL,
    );
    if hr < 0 {
        return hr;
    }

    hr = d3dx_pixels_init(
        locked_rect.pBits,
        locked_rect.Pitch as uint32_t,
        0,
        src_palette,
        (*src_fmt_desc).format,
        (*src_rect).left as uint32_t,
        (*src_rect).top as uint32_t,
        (*src_rect).right as uint32_t,
        (*src_rect).bottom as uint32_t,
        0,
        1,
        &mut src_pixels,
    );
    if hr < 0 {
        unlock_surface(
            src_surface,
            core::ptr::null(),
            temp_surface,
            (FALSE) as BOOL,
        );
        return hr;
    }

    hr = d3dx9_save_pixels_to_memory(&mut src_pixels, src_fmt_desc, file_format, &mut buffer);
    if hr < 0 {
        unlock_surface(
            src_surface,
            core::ptr::null(),
            temp_surface,
            (FALSE) as BOOL,
        );
        return hr;
    }

    hr = unlock_surface(
        src_surface,
        core::ptr::null(),
        temp_surface,
        (FALSE) as BOOL,
    );
    if hr < 0 {
        ID3DXBuffer_Release(buffer);
        return hr;
    }

    *dst_buffer = buffer;
    return D3D_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright (C) 2009-2010 Tony Wasserka
//  * Copyright (C) 2012 Józef Kucia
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
//
// #include "d3dx9_private.h"
//
// #include <assert.h>
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// HRESULT lock_surface(IDirect3DSurface9 *surface, const RECT *surface_rect, D3DLOCKED_RECT *lock,
//         IDirect3DSurface9 **temp_surface, BOOL write)
// {
//     unsigned int width, height;
//     IDirect3DDevice9 *device;
//     D3DSURFACE_DESC desc;
//     DWORD lock_flag;
//     HRESULT hr;
//
//     lock_flag = write ? 0 : D3DLOCK_READONLY;
//     *temp_surface = NULL;
//     if (FAILED(hr = IDirect3DSurface9_LockRect(surface, lock, surface_rect, lock_flag)))
//     {
//         IDirect3DSurface9_GetDevice(surface, &device);
//         IDirect3DSurface9_GetDesc(surface, &desc);
//
//         if (surface_rect)
//         {
//             width = surface_rect->right - surface_rect->left;
//             height = surface_rect->bottom - surface_rect->top;
//         }
//         else
//         {
//             width = desc.Width;
//             height = desc.Height;
//         }
//
//         hr = write ? IDirect3DDevice9_CreateOffscreenPlainSurface(device, width, height,
//                 desc.Format, D3DPOOL_SYSTEMMEM, temp_surface, NULL)
//                 : IDirect3DDevice9_CreateRenderTarget(device, width, height,
//                 desc.Format, D3DMULTISAMPLE_NONE, 0, TRUE, temp_surface, NULL);
//         if (FAILED(hr))
//         {
//             WARN("Failed to create temporary surface, surface %p, format %#x, "
//                     "usage %#lx, pool %#x, write %#x, width %u, height %u.\n",
//                     surface, desc.Format, desc.Usage, desc.Pool, write, width, height);
//             IDirect3DDevice9_Release(device);
//             return hr;
//         }
//
//         if (write || SUCCEEDED(hr = IDirect3DDevice9_StretchRect(device, surface, surface_rect,
//                 *temp_surface, NULL, D3DTEXF_NONE)))
//             hr = IDirect3DSurface9_LockRect(*temp_surface, lock, NULL, lock_flag);
//
//         IDirect3DDevice9_Release(device);
//         if (FAILED(hr))
//         {
//             WARN("Failed to lock surface %p, write %#x, usage %#lx, pool %#x.\n",
//                     surface, write, desc.Usage, desc.Pool);
//             IDirect3DSurface9_Release(*temp_surface);
//             *temp_surface = NULL;
//             return hr;
//         }
//         TRACE("Created temporary surface %p.\n", surface);
//     }
//     return hr;
// }
//
// HRESULT unlock_surface(IDirect3DSurface9 *surface, const RECT *surface_rect,
//         IDirect3DSurface9 *temp_surface, BOOL update)
// {
//     IDirect3DDevice9 *device;
//     POINT surface_point;
//     HRESULT hr;
//
//     if (!temp_surface)
//     {
//         hr = IDirect3DSurface9_UnlockRect(surface);
//         return hr;
//     }
//
//     hr = IDirect3DSurface9_UnlockRect(temp_surface);
//     if (update)
//     {
//         if (surface_rect)
//         {
//             surface_point.x = surface_rect->left;
//             surface_point.y = surface_rect->top;
//         }
//         else
//         {
//             surface_point.x = 0;
//             surface_point.y = 0;
//         }
//         IDirect3DSurface9_GetDevice(surface, &device);
//         if (FAILED(hr = IDirect3DDevice9_UpdateSurface(device, temp_surface, NULL, surface, &surface_point)))
//             WARN("Updating surface failed, hr %#lx, surface %p, temp_surface %p.\n",
//                     hr, surface, temp_surface);
//         IDirect3DDevice9_Release(device);
//     }
//     IDirect3DSurface9_Release(temp_surface);
//     return hr;
// }
//
// /************************************************************
//  * D3DXGetImageInfoFromFileInMemory
//  *
//  * Fills a D3DXIMAGE_INFO structure with info about an image
//  *
//  * PARAMS
//  *   data     [I] pointer to the image file data
//  *   datasize [I] size of the passed data
//  *   info     [O] pointer to the destination structure
//  *
//  * RETURNS
//  *   Success: D3D_OK, if info is not NULL and data and datasize make up a valid image file or
//  *                    if info is NULL and data and datasize are not NULL
//  *   Failure: D3DXERR_INVALIDDATA, if data is no valid image file and datasize and info are not NULL
//  *            D3DERR_INVALIDCALL, if data is NULL or
//  *                                if datasize is 0
//  *
//  * NOTES
//  *   datasize may be bigger than the actual file size
//  *
//  */
// HRESULT WINAPI D3DXGetImageInfoFromFileInMemory(const void *data, UINT datasize, D3DXIMAGE_INFO *info)
// {
//     struct d3dx_image image;
//     HRESULT hr;
//
//     TRACE("(%p, %d, %p)\n", data, datasize, info);
//
//     if (!data || !datasize)
//         return D3DERR_INVALIDCALL;
//
//     if (!info)
//         return D3D_OK;
//
//     hr = d3dx_image_init(data, datasize, &image, 0, D3DX_IMAGE_INFO_ONLY);
//     if (FAILED(hr)) {
//         TRACE("Invalid or unsupported image file\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     if (!d3dximage_info_from_d3dx_image(info, &image))
//         return D3DXERR_INVALIDDATA;
//     return D3D_OK;
// }
//
// /************************************************************
//  * D3DXGetImageInfoFromFile
//  *
//  * RETURNS
//  *   Success: D3D_OK, if we successfully load a valid image file or
//  *                    if we successfully load a file which is no valid image and info is NULL
//  *   Failure: D3DXERR_INVALIDDATA, if we fail to load file or
//  *                                 if file is not a valid image file and info is not NULL
//  *            D3DERR_INVALIDCALL, if file is NULL
//  *
//  */
// HRESULT WINAPI D3DXGetImageInfoFromFileA(const char *file, D3DXIMAGE_INFO *info)
// {
//     WCHAR *widename;
//     HRESULT hr;
//     int strlength;
//
//     TRACE("file %s, info %p.\n", debugstr_a(file), info);
//
//     if( !file ) return D3DERR_INVALIDCALL;
//
//     strlength = MultiByteToWideChar(CP_ACP, 0, file, -1, NULL, 0);
//     widename = malloc(strlength * sizeof(*widename));
//     if (!widename) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, file, -1, widename, strlength);
//
//     hr = D3DXGetImageInfoFromFileW(widename, info);
//     free(widename);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXGetImageInfoFromFileW(const WCHAR *file, D3DXIMAGE_INFO *info)
// {
//     void *buffer;
//     HRESULT hr;
//     DWORD size;
//
//     TRACE("file %s, info %p.\n", debugstr_w(file), info);
//
//     if (!file)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(map_view_of_file(file, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     hr = D3DXGetImageInfoFromFileInMemory(buffer, size, info);
//     UnmapViewOfFile(buffer);
//
//     return hr;
// }
//
// /************************************************************
//  * D3DXGetImageInfoFromResource
//  *
//  * RETURNS
//  *   Success: D3D_OK, if resource is a valid image file
//  *   Failure: D3DXERR_INVALIDDATA, if resource is no valid image file or NULL or
//  *                                 if we fail to load resource
//  *
//  */
// HRESULT WINAPI D3DXGetImageInfoFromResourceA(HMODULE module, const char *resource, D3DXIMAGE_INFO *info)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("module %p, resource %s, info %p.\n", module, debugstr_a(resource), info);
//
//     if (!(resinfo = FindResourceA(module, resource, (const char *)RT_RCDATA))
//             /* Try loading the resource as bitmap data (which is in DIB format D3DXIFF_DIB) */
//             && !(resinfo = FindResourceA(module, resource, (const char *)RT_BITMAP)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(module, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXGetImageInfoFromFileInMemory(buffer, size, info);
// }
//
// HRESULT WINAPI D3DXGetImageInfoFromResourceW(HMODULE module, const WCHAR *resource, D3DXIMAGE_INFO *info)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("module %p, resource %s, info %p.\n", module, debugstr_w(resource), info);
//
//     if (!(resinfo = FindResourceW(module, resource, (const WCHAR *)RT_RCDATA))
//             /* Try loading the resource as bitmap data (which is in DIB format D3DXIFF_DIB) */
//             && !(resinfo = FindResourceW(module, resource, (const WCHAR *)RT_BITMAP)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(module, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXGetImageInfoFromFileInMemory(buffer, size, info);
// }
//
// static HRESULT d3dx_load_surface_from_memory(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, const void *src_memory,
//         enum d3dx_pixel_format_id src_format, uint32_t src_pitch, const PALETTEENTRY *src_palette, const RECT *src_rect,
//         DWORD filter, D3DCOLOR color_key)
// {
//     const struct pixel_format_desc *src_desc, *dst_desc;
//     struct d3dx_pixels src_pixels, dst_pixels;
//     RECT dst_rect_tmp, dst_rect_aligned;
//     IDirect3DSurface9 *surface;
//     D3DLOCKED_RECT lock_rect;
//     D3DSURFACE_DESC desc;
//     HRESULT hr;
//
//     IDirect3DSurface9_GetDesc(dst_surface, &desc);
//     if (desc.MultiSampleType != D3DMULTISAMPLE_NONE)
//     {
//         TRACE("Multisampled destination surface, doing nothing.\n");
//         return D3D_OK;
//     }
//
//     dst_desc = get_format_info(desc.Format);
//     if (!dst_rect)
//     {
//         SetRect(&dst_rect_tmp, 0, 0, desc.Width, desc.Height);
//         dst_rect = &dst_rect_tmp;
//     }
//     else
//     {
//         if (dst_rect->left > dst_rect->right || dst_rect->right > desc.Width
//                 || dst_rect->top > dst_rect->bottom || dst_rect->bottom > desc.Height
//                 || dst_rect->left < 0 || dst_rect->top < 0)
//         {
//             WARN("Invalid dst_rect specified.\n");
//             return D3DERR_INVALIDCALL;
//         }
//         if (dst_rect->left == dst_rect->right || dst_rect->top == dst_rect->bottom)
//         {
//             WARN("Empty dst_rect specified.\n");
//             return D3D_OK;
//         }
//     }
//
//     src_desc = get_d3dx_pixel_format_info(src_format);
//     hr = d3dx_pixels_init(src_memory, src_pitch, 0, src_palette, src_desc->format,
//             src_rect->left, src_rect->top, src_rect->right, src_rect->bottom, 0, 1, &src_pixels);
//     if (FAILED(hr))
//         return hr;
//
//     get_aligned_rect(dst_rect->left, dst_rect->top, dst_rect->right, dst_rect->bottom, desc.Width, desc.Height,
//         dst_desc, &dst_rect_aligned);
//     if (FAILED(hr = lock_surface(dst_surface, &dst_rect_aligned, &lock_rect, &surface, TRUE)))
//         return hr;
//
//     set_d3dx_pixels(&dst_pixels, lock_rect.pBits, lock_rect.Pitch, 0, dst_palette,
//             (dst_rect_aligned.right - dst_rect_aligned.left), (dst_rect_aligned.bottom - dst_rect_aligned.top), 1,
//             dst_rect);
//     OffsetRect(&dst_pixels.unaligned_rect, -dst_rect_aligned.left, -dst_rect_aligned.top);
//
//     if (FAILED(hr = d3dx_load_pixels_from_pixels(&dst_pixels, dst_desc, &src_pixels, src_desc, filter, color_key)))
//     {
//         unlock_surface(dst_surface, &dst_rect_aligned, surface, FALSE);
//         return hr;
//     }
//
//     return unlock_surface(dst_surface, &dst_rect_aligned, surface, TRUE);
// }
//
// /************************************************************
//  * D3DXLoadSurfaceFromFileInMemory
//  *
//  * Loads data from a given buffer into a surface and fills a given
//  * D3DXIMAGE_INFO structure with info about the source data.
//  *
//  * PARAMS
//  *   pDestSurface [I] pointer to the surface
//  *   pDestPalette [I] palette to use
//  *   pDestRect    [I] to be filled area of the surface
//  *   pSrcData     [I] pointer to the source data
//  *   SrcDataSize  [I] size of the source data in bytes
//  *   pSrcRect     [I] area of the source data to load
//  *   dwFilter     [I] filter to apply on stretching
//  *   Colorkey     [I] colorkey
//  *   pSrcInfo     [O] pointer to a D3DXIMAGE_INFO structure
//  *
//  * RETURNS
//  *   Success: D3D_OK
//  *   Failure: D3DERR_INVALIDCALL, if pDestSurface, pSrcData or SrcDataSize is NULL
//  *            D3DXERR_INVALIDDATA, if pSrcData is no valid image file
//  *
//  */
// HRESULT WINAPI D3DXLoadSurfaceFromFileInMemory(IDirect3DSurface9 *pDestSurface,
//         const PALETTEENTRY *pDestPalette, const RECT *pDestRect, const void *pSrcData, UINT SrcDataSize,
//         const RECT *pSrcRect, DWORD dwFilter, D3DCOLOR Colorkey, D3DXIMAGE_INFO *pSrcInfo)
// {
//     struct d3dx_pixels pixels = { 0 };
//     struct d3dx_image image;
//     D3DXIMAGE_INFO img_info;
//     RECT src_rect;
//     HRESULT hr;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_data %p, src_data_size %u, "
//             "src_rect %s, filter %#lx, color_key 0x%08lx, src_info %p.\n",
//             pDestSurface, pDestPalette, wine_dbgstr_rect(pDestRect), pSrcData, SrcDataSize,
//             wine_dbgstr_rect(pSrcRect), dwFilter, Colorkey, pSrcInfo);
//
//     if (!pDestSurface || !pSrcData || !SrcDataSize)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&dwFilter)))
//         return hr;
//
//     hr = d3dx_image_init(pSrcData, SrcDataSize, &image, 0, 0);
//     if (FAILED(hr))
//         return D3DXERR_INVALIDDATA;
//
//     if (!d3dximage_info_from_d3dx_image(&img_info, &image))
//     {
//         hr = D3DXERR_INVALIDDATA;
//         goto exit;
//     }
//
//     if (pSrcRect)
//         src_rect = *pSrcRect;
//     else
//         SetRect(&src_rect, 0, 0, img_info.Width, img_info.Height);
//
//     hr = d3dx_image_get_pixels(&image, 0, 0, &pixels);
//     if (FAILED(hr))
//         goto exit;
//
//     hr = d3dx_load_surface_from_memory(pDestSurface, pDestPalette, pDestRect, pixels.data, image.format, pixels.row_pitch,
//             pixels.palette, &src_rect, dwFilter, Colorkey);
//     if (SUCCEEDED(hr) && pSrcInfo)
//         *pSrcInfo = img_info;
//
// exit:
//     d3dx_image_cleanup(&image);
//     return FAILED(hr) ? D3DXERR_INVALIDDATA : D3D_OK;
// }
//
// HRESULT WINAPI D3DXLoadSurfaceFromFileA(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, const char *src_file,
//         const RECT *src_rect, DWORD filter, D3DCOLOR color_key, D3DXIMAGE_INFO *src_info)
// {
//     WCHAR *src_file_w;
//     HRESULT hr;
//     int strlength;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_file %s, "
//             "src_rect %s, filter %#lx, color_key 0x%08lx, src_info %p.\n",
//             dst_surface, dst_palette, wine_dbgstr_rect(dst_rect), debugstr_a(src_file),
//             wine_dbgstr_rect(src_rect), filter, color_key, src_info);
//
//     if (!src_file || !dst_surface)
//         return D3DERR_INVALIDCALL;
//
//     strlength = MultiByteToWideChar(CP_ACP, 0, src_file, -1, NULL, 0);
//     src_file_w = malloc(strlength * sizeof(*src_file_w));
//     if (!src_file_w) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, src_file, -1, src_file_w, strlength);
//
//     hr = D3DXLoadSurfaceFromFileW(dst_surface, dst_palette, dst_rect,
//             src_file_w, src_rect, filter, color_key, src_info);
//     free(src_file_w);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadSurfaceFromFileW(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, const WCHAR *src_file,
//         const RECT *src_rect, DWORD filter, D3DCOLOR color_key, D3DXIMAGE_INFO *src_info)
// {
//     DWORD data_size;
//     void *data;
//     HRESULT hr;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_file %s, "
//             "src_rect %s, filter %#lx, color_key 0x%08lx, src_info %p.\n",
//             dst_surface, dst_palette, wine_dbgstr_rect(dst_rect), debugstr_w(src_file),
//             wine_dbgstr_rect(src_rect), filter, color_key, src_info);
//
//     if (!src_file || !dst_surface)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(map_view_of_file(src_file, &data, &data_size)))
//         return D3DXERR_INVALIDDATA;
//
//     hr = D3DXLoadSurfaceFromFileInMemory(dst_surface, dst_palette, dst_rect,
//             data, data_size, src_rect, filter, color_key, src_info);
//     UnmapViewOfFile(data);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXLoadSurfaceFromResourceA(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, HMODULE src_module, const char *resource,
//         const RECT *src_rect, DWORD filter, D3DCOLOR color_key, D3DXIMAGE_INFO *src_info)
// {
//     DWORD data_size;
//     HRSRC resinfo;
//     void *data;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_module %p, resource %s, "
//             "src_rect %s, filter %#lx, color_key 0x%08lx, src_info %p.\n",
//             dst_surface, dst_palette, wine_dbgstr_rect(dst_rect), src_module, debugstr_a(resource),
//             wine_dbgstr_rect(src_rect), filter, color_key, src_info);
//
//     if (!dst_surface)
//         return D3DERR_INVALIDCALL;
//
//     if (!(resinfo = FindResourceA(src_module, resource, (const char *)RT_RCDATA))
//             /* Try loading the resource as bitmap data (which is in DIB format D3DXIFF_DIB) */
//             && !(resinfo = FindResourceA(src_module, resource, (const char *)RT_BITMAP)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(src_module, resinfo, &data, &data_size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXLoadSurfaceFromFileInMemory(dst_surface, dst_palette, dst_rect,
//             data, data_size, src_rect, filter, color_key, src_info);
// }
//
// HRESULT WINAPI D3DXLoadSurfaceFromResourceW(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, HMODULE src_module, const WCHAR *resource,
//         const RECT *src_rect, DWORD filter, D3DCOLOR color_key, D3DXIMAGE_INFO *src_info)
// {
//     DWORD data_size;
//     HRSRC resinfo;
//     void *data;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_module %p, resource %s, "
//             "src_rect %s, filter %#lx, color_key 0x%08lx, src_info %p.\n",
//             dst_surface, dst_palette, wine_dbgstr_rect(dst_rect), src_module, debugstr_w(resource),
//             wine_dbgstr_rect(src_rect), filter, color_key, src_info);
//
//     if (!dst_surface)
//         return D3DERR_INVALIDCALL;
//
//     if (!(resinfo = FindResourceW(src_module, resource, (const WCHAR *)RT_RCDATA))
//             /* Try loading the resource as bitmap data (which is in DIB format D3DXIFF_DIB) */
//             && !(resinfo = FindResourceW(src_module, resource, (const WCHAR *)RT_BITMAP)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(src_module, resinfo, &data, &data_size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXLoadSurfaceFromFileInMemory(dst_surface, dst_palette, dst_rect,
//             data, data_size, src_rect, filter, color_key, src_info);
// }
//
// /************************************************************
//  * D3DXLoadSurfaceFromMemory
//  *
//  * Loads data from a given memory chunk into a surface,
//  * applying any of the specified filters.
//  *
//  * PARAMS
//  *   pDestSurface [I] pointer to the surface
//  *   pDestPalette [I] palette to use
//  *   pDestRect    [I] to be filled area of the surface
//  *   pSrcMemory   [I] pointer to the source data
//  *   SrcFormat    [I] format of the source pixel data
//  *   SrcPitch     [I] number of bytes in a row
//  *   pSrcPalette  [I] palette used in the source image
//  *   pSrcRect     [I] area of the source data to load
//  *   dwFilter     [I] filter to apply on stretching
//  *   Colorkey     [I] colorkey
//  *
//  * RETURNS
//  *   Success: D3D_OK, if we successfully load the pixel data into our surface or
//  *                    if pSrcMemory is NULL but the other parameters are valid
//  *   Failure: D3DERR_INVALIDCALL, if pDestSurface, SrcPitch or pSrcRect is NULL or
//  *                                if SrcFormat is an invalid format (other than D3DFMT_UNKNOWN) or
//  *                                if DestRect is invalid
//  *            D3DXERR_INVALIDDATA, if we fail to lock pDestSurface
//  *            E_FAIL, if SrcFormat is D3DFMT_UNKNOWN or the dimensions of pSrcRect are invalid
//  *
//  * NOTES
//  *   pSrcRect specifies the dimensions of the source data;
//  *   negative values for pSrcRect are allowed as we're only looking at the width and height anyway.
//  *
//  */
// HRESULT WINAPI D3DXLoadSurfaceFromMemory(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, const void *src_memory,
//         D3DFORMAT src_format, UINT src_pitch, const PALETTEENTRY *src_palette, const RECT *src_rect,
//         DWORD filter, D3DCOLOR color_key)
// {
//     const struct pixel_format_desc *src_desc;
//     HRESULT hr;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_memory %p, src_format %#x, "
//             "src_pitch %u, src_palette %p, src_rect %s, filter %#lx, color_key 0x%08lx.\n",
//             dst_surface, dst_palette, wine_dbgstr_rect(dst_rect), src_memory, src_format,
//             src_pitch, src_palette, wine_dbgstr_rect(src_rect), filter, color_key);
//
//     if (!dst_surface || !src_memory || !src_rect)
//     {
//         WARN("Invalid argument specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     if (src_format == D3DFMT_UNKNOWN
//             || src_rect->left >= src_rect->right
//             || src_rect->top >= src_rect->bottom)
//     {
//         WARN("Invalid src_format or src_rect.\n");
//         return E_FAIL;
//     }
//
//     src_desc = get_format_info(src_format);
//     if (is_unknown_format(src_desc))
//     {
//         FIXME("Unsupported format %#x.\n", src_format);
//         return E_NOTIMPL;
//     }
//
//     return d3dx_load_surface_from_memory(dst_surface, dst_palette, dst_rect, src_memory, src_desc->format, src_pitch,
//             src_palette, src_rect, filter, color_key);
// }
//
// /************************************************************
//  * D3DXLoadSurfaceFromSurface
//  *
//  * Copies the contents from one surface to another, performing any required
//  * format conversion, resizing or filtering.
//  *
//  * PARAMS
//  *   pDestSurface [I] pointer to the destination surface
//  *   pDestPalette [I] palette to use
//  *   pDestRect    [I] to be filled area of the surface
//  *   pSrcSurface  [I] pointer to the source surface
//  *   pSrcPalette  [I] palette used for the source surface
//  *   pSrcRect     [I] area of the source data to load
//  *   dwFilter     [I] filter to apply on resizing
//  *   Colorkey     [I] any ARGB value or 0 to disable color-keying
//  *
//  * RETURNS
//  *   Success: D3D_OK
//  *   Failure: D3DERR_INVALIDCALL, if pDestSurface or pSrcSurface is NULL
//  *            D3DXERR_INVALIDDATA, if one of the surfaces is not lockable
//  *
//  */
// HRESULT WINAPI D3DXLoadSurfaceFromSurface(IDirect3DSurface9 *dst_surface,
//         const PALETTEENTRY *dst_palette, const RECT *dst_rect, IDirect3DSurface9 *src_surface,
//         const PALETTEENTRY *src_palette, const RECT *src_rect, DWORD filter, D3DCOLOR color_key)
// {
//     const struct pixel_format_desc *src_format_desc, *dst_format_desc;
//     D3DSURFACE_DESC src_desc, dst_desc;
//     struct volume src_size, dst_size;
//     IDirect3DSurface9 *temp_surface;
//     D3DTEXTUREFILTERTYPE d3d_filter;
//     IDirect3DDevice9 *device;
//     D3DLOCKED_RECT lock;
//     RECT dst_rect_temp;
//     HRESULT hr;
//     RECT s;
//
//     TRACE("dst_surface %p, dst_palette %p, dst_rect %s, src_surface %p, "
//             "src_palette %p, src_rect %s, filter %#lx, color_key 0x%08lx.\n",
//             dst_surface, dst_palette, wine_dbgstr_rect(dst_rect), src_surface,
//             src_palette, wine_dbgstr_rect(src_rect), filter, color_key);
//
//     if (!dst_surface || !src_surface)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     IDirect3DSurface9_GetDesc(src_surface, &src_desc);
//     src_format_desc = get_format_info(src_desc.Format);
//     if (!src_rect)
//     {
//         SetRect(&s, 0, 0, src_desc.Width, src_desc.Height);
//         src_rect = &s;
//     }
//     else if (src_rect->left == src_rect->right || src_rect->top == src_rect->bottom)
//     {
//         WARN("Empty src_rect specified.\n");
//         return filter == D3DX_FILTER_NONE ? D3D_OK : E_FAIL;
//     }
//     else if (src_rect->left > src_rect->right || src_rect->right > src_desc.Width
//             || src_rect->left < 0 || src_rect->left > src_desc.Width
//             || src_rect->top > src_rect->bottom || src_rect->bottom > src_desc.Height
//             || src_rect->top < 0 || src_rect->top > src_desc.Height)
//     {
//         WARN("Invalid src_rect specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     src_size.width = src_rect->right - src_rect->left;
//     src_size.height = src_rect->bottom - src_rect->top;
//     src_size.depth = 1;
//
//     IDirect3DSurface9_GetDesc(dst_surface, &dst_desc);
//     dst_format_desc = get_format_info(dst_desc.Format);
//     if (!dst_rect)
//     {
//         SetRect(&dst_rect_temp, 0, 0, dst_desc.Width, dst_desc.Height);
//         dst_rect = &dst_rect_temp;
//     }
//     else if (dst_rect->left == dst_rect->right || dst_rect->top == dst_rect->bottom)
//     {
//         WARN("Empty dst_rect specified.\n");
//         return filter == D3DX_FILTER_NONE ? D3D_OK : E_FAIL;
//     }
//     else if (dst_rect->left > dst_rect->right || dst_rect->right > dst_desc.Width
//             || dst_rect->left < 0 || dst_rect->left > dst_desc.Width
//             || dst_rect->top > dst_rect->bottom || dst_rect->bottom > dst_desc.Height
//             || dst_rect->top < 0 || dst_rect->top > dst_desc.Height)
//     {
//         WARN("Invalid dst_rect specified.\n");
//         return D3DERR_INVALIDCALL;
//     }
//
//     dst_size.width = dst_rect->right - dst_rect->left;
//     dst_size.height = dst_rect->bottom - dst_rect->top;
//     dst_size.depth = 1;
//
//     if (!dst_palette && !src_palette && !color_key)
//     {
//         if (src_desc.Format == dst_desc.Format
//                 && dst_size.width == src_size.width
//                 && dst_size.height == src_size.height
//                 && color_key == 0
//                 && !(src_rect->left & (src_format_desc->block_width - 1))
//                 && !(src_rect->top & (src_format_desc->block_height - 1))
//                 && !(dst_rect->left & (dst_format_desc->block_width - 1))
//                 && !(dst_rect->top & (dst_format_desc->block_height - 1)))
//         {
//             d3d_filter = D3DTEXF_NONE;
//         }
//         else
//         {
//             switch (filter)
//             {
//                 case D3DX_FILTER_NONE:
//                     d3d_filter = D3DTEXF_NONE;
//                     break;
//
//                 case D3DX_FILTER_POINT:
//                     d3d_filter = D3DTEXF_POINT;
//                     break;
//
//                 case D3DX_FILTER_LINEAR:
//                     d3d_filter = D3DTEXF_LINEAR;
//                     break;
//
//                 default:
//                     d3d_filter = D3DTEXF_FORCE_DWORD;
//                     break;
//             }
//         }
//
//         if (d3d_filter != D3DTEXF_FORCE_DWORD)
//         {
//             IDirect3DSurface9_GetDevice(src_surface, &device);
//             hr = IDirect3DDevice9_StretchRect(device, src_surface, src_rect, dst_surface, dst_rect, d3d_filter);
//             IDirect3DDevice9_Release(device);
//             if (SUCCEEDED(hr))
//                 return D3D_OK;
//         }
//     }
//
//     if (FAILED(lock_surface(src_surface, NULL, &lock, &temp_surface, FALSE)))
//         return D3DXERR_INVALIDDATA;
//
//     hr = D3DXLoadSurfaceFromMemory(dst_surface, dst_palette, dst_rect, lock.pBits,
//             src_desc.Format, lock.Pitch, src_palette, src_rect, filter, color_key);
//
//     if (FAILED(unlock_surface(src_surface, NULL, temp_surface, FALSE)))
//         return D3DXERR_INVALIDDATA;
//
//     return hr;
// }
//
//
// HRESULT WINAPI D3DXSaveSurfaceToFileA(const char *dst_filename, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DSurface9 *src_surface, const PALETTEENTRY *src_palette, const RECT *src_rect)
// {
//     int len;
//     WCHAR *filename;
//     HRESULT hr;
//     ID3DXBuffer *buffer;
//
//     TRACE("(%s, %#x, %p, %p, %s): relay\n",
//             wine_dbgstr_a(dst_filename), file_format, src_surface, src_palette, wine_dbgstr_rect(src_rect));
//
//     if (!dst_filename) return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, dst_filename, -1, NULL, 0);
//     filename = malloc(len * sizeof(WCHAR));
//     if (!filename) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, dst_filename, -1, filename, len);
//
//     hr = D3DXSaveSurfaceToFileInMemory(&buffer, file_format, src_surface, src_palette, src_rect);
//     if (SUCCEEDED(hr))
//     {
//         hr = write_buffer_to_file(filename, buffer);
//         ID3DXBuffer_Release(buffer);
//     }
//
//     free(filename);
//     return hr;
// }
//
// HRESULT WINAPI D3DXSaveSurfaceToFileW(const WCHAR *dst_filename, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DSurface9 *src_surface, const PALETTEENTRY *src_palette, const RECT *src_rect)
// {
//     HRESULT hr;
//     ID3DXBuffer *buffer;
//
//     TRACE("(%s, %#x, %p, %p, %s): relay\n",
//         wine_dbgstr_w(dst_filename), file_format, src_surface, src_palette, wine_dbgstr_rect(src_rect));
//
//     if (!dst_filename) return D3DERR_INVALIDCALL;
//
//     hr = D3DXSaveSurfaceToFileInMemory(&buffer, file_format, src_surface, src_palette, src_rect);
//     if (SUCCEEDED(hr))
//     {
//         hr = write_buffer_to_file(dst_filename, buffer);
//         ID3DXBuffer_Release(buffer);
//     }
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXSaveSurfaceToFileInMemory(ID3DXBuffer **dst_buffer, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DSurface9 *src_surface, const PALETTEENTRY *src_palette, const RECT *src_rect)
// {
//     const struct pixel_format_desc *src_fmt_desc;
//     D3DSURFACE_DESC src_surface_desc;
//     IDirect3DSurface9 *temp_surface;
//     struct d3dx_pixels src_pixels;
//     D3DLOCKED_RECT locked_rect;
//     ID3DXBuffer *buffer;
//     RECT src_rect_temp;
//     HRESULT hr;
//
//     TRACE("dst_buffer %p, file_format %#x, src_surface %p, src_palette %p, src_rect %s.\n",
//         dst_buffer, file_format, src_surface, src_palette, wine_dbgstr_rect(src_rect));
//
//     if (!dst_buffer || !src_surface || file_format > D3DXIFF_PFM)
//         return D3DERR_INVALIDCALL;
//
//     switch (file_format)
//     {
//         case D3DXIFF_HDR:
//         case D3DXIFF_PFM:
//         case D3DXIFF_PPM:
//             FIXME("File format %#x is not supported yet.\n", file_format);
//             return E_NOTIMPL;
//
//         default:
//             break;
//     }
//
//     IDirect3DSurface9_GetDesc(src_surface, &src_surface_desc);
//     src_fmt_desc = get_format_info(src_surface_desc.Format);
//     if (is_unknown_format(src_fmt_desc))
//         return E_NOTIMPL;
//
//     if (!src_palette && is_index_format(src_fmt_desc))
//     {
//         FIXME("Default palette unimplemented.\n");
//         return E_NOTIMPL;
//     }
//
//     if (src_rect)
//     {
//         if (src_rect->left > src_rect->right || src_rect->right > src_surface_desc.Width
//                 || src_rect->top > src_rect->bottom || src_rect->bottom > src_surface_desc.Height
//                 || src_rect->left < 0 || src_rect->top < 0)
//         {
//             WARN("Invalid src_rect specified.\n");
//             return D3DERR_INVALIDCALL;
//         }
//     }
//     else
//     {
//         SetRect(&src_rect_temp, 0, 0, src_surface_desc.Width, src_surface_desc.Height);
//         src_rect = &src_rect_temp;
//     }
//
//     hr = lock_surface(src_surface, NULL, &locked_rect, &temp_surface, FALSE);
//     if (FAILED(hr))
//         return hr;
//
//     hr = d3dx_pixels_init(locked_rect.pBits, locked_rect.Pitch, 0, src_palette, src_fmt_desc->format,
//             src_rect->left, src_rect->top, src_rect->right, src_rect->bottom, 0, 1, &src_pixels);
//     if (FAILED(hr))
//     {
//         unlock_surface(src_surface, NULL, temp_surface, FALSE);
//         return hr;
//     }
//
//     hr = d3dx9_save_pixels_to_memory(&src_pixels, src_fmt_desc, file_format, &buffer);
//     if (FAILED(hr))
//     {
//         unlock_surface(src_surface, NULL, temp_surface, FALSE);
//         return hr;
//     }
//
//     hr = unlock_surface(src_surface, NULL, temp_surface, FALSE);
//     if (FAILED(hr))
//     {
//         ID3DXBuffer_Release(buffer);
//         return hr;
//     }
//
//     *dst_buffer = buffer;
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
