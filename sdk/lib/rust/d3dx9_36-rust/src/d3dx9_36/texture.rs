// rustconv-assembly: whole-tu
use crate::prelude::*;
use crate::d3dx9_36::core::D3DXCreateBuffer;
use crate::d3dx9_36::math::D3DXSHEvalDirection;
use crate::d3dx9_36::math::D3DXSHScale;
use crate::d3dx9_36::surface::D3DXSaveSurfaceToFileInMemory;
use crate::d3dx9_36::math::D3DXVec3Normalize;
use crate::d3dx9_36::d3dx_helpers::d3dx_calculate_layer_pixels_size;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_cleanup;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_get_pixels;
use crate::d3dx9_36::d3dx_helpers::d3dx_image_init;
use crate::d3dx9_36::d3dx_helpers::d3dx_init_dds_header;
use crate::d3dx9_36::d3dx_helpers::d3dx_load_pixels_from_pixels;
use crate::d3dx9_36::mesh::face;
use crate::d3dx9_36::d3dx_helpers::format_from_d3dx_color;
use crate::d3dx9_36::d3dx_helpers::format_to_d3dx_color;
use crate::d3dx9_36::d3dx_helpers::get_d3dx_pixel_format_info;
use crate::d3dx9_36::surface::lock_surface;
use crate::d3dx9_36::surface::unlock_surface;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const XCOORD: i32 = 0;
pub const XCOORDINV: i32 = 1;
pub const YCOORD: i32 = 2;
pub const YCOORDINV: i32 = 3;
pub const ZERO: i32 = 4;
pub const ONE: i32 = 5;
unsafe extern "C" fn get_surface(
    type_0: D3DRESOURCETYPE,
    tex: *mut IDirect3DBaseTexture9,
    face: ::core::ffi::c_int,
    level: UINT,
    surf: *mut *mut IDirect3DSurface9,
) -> HRESULT {
    match type_0 {
        D3DRTYPE_TEXTURE => {
            return IDirect3DTexture9_GetSurfaceLevel(tex as *mut IDirect3DTexture9, level, surf);
        }
        D3DRTYPE_CUBETEXTURE => {
            return IDirect3DCubeTexture9_GetCubeMapSurface(
                tex as *mut IDirect3DCubeTexture9,
                face as D3DCUBEMAP_FACES,
                level,
                surf,
            );
        }
        _ => {
            WINE_ERR!("Unexpected texture type\n");
            return E_NOTIMPL;
        }
    }
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFilterTexture(
    mut texture: *mut IDirect3DBaseTexture9,
    mut palette: *const PALETTEENTRY,
    mut srclevel: UINT,
    mut filter: DWORD,
) -> HRESULT {
    TRACE!("texture %p, palette %p, srclevel %u, filter %#lx.\n", texture, palette, srclevel, filter);
    let mut level: UINT = 0;
    let mut hr: HRESULT = 0;
    let mut type_0: D3DRESOURCETYPE = 0 as D3DRESOURCETYPE;

    if texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if filter != D3DX_DEFAULT && {
        hr = d3dx_validate_filter(filter);
        hr < 0
    } {
        return hr;
    }

    if srclevel == D3DX_DEFAULT {
        srclevel = 0;
    } else if srclevel >= IDirect3DBaseTexture9_GetLevelCount(texture) {
        return D3DERR_INVALIDCALL;
    }

    type_0 = IDirect3DBaseTexture9_GetType(texture);
    match type_0 as ::core::ffi::c_uint {
        D3DRTYPE_TEXTURE | D3DRTYPE_CUBETEXTURE => {
            let mut topsurf: *mut IDirect3DSurface9 = core::ptr::null_mut::<IDirect3DSurface9>();
            let mut mipsurf: *mut IDirect3DSurface9 = core::ptr::null_mut::<IDirect3DSurface9>();
            let mut desc: D3DSURFACE_DESC = _D3DSURFACE_DESC {
                Format: D3DFMT_UNKNOWN,
                Type: 0 as D3DRESOURCETYPE,
                Usage: 0,
                Pool: D3DPOOL_DEFAULT,
                MultiSampleType: D3DMULTISAMPLE_NONE,
                MultiSampleQuality: 0,
                Width: 0,
                Height: 0,
            };
            let mut i: ::core::ffi::c_int = 0;
            let mut numfaces: ::core::ffi::c_int = 0;

            if type_0 == D3DRTYPE_TEXTURE {
                numfaces = 1;
                IDirect3DTexture9_GetLevelDesc(
                    texture as *mut IDirect3DTexture9,
                    srclevel,
                    core::ptr::addr_of_mut!(desc),
                );
            } else {
                numfaces = 6;
                IDirect3DCubeTexture9_GetLevelDesc(
                    texture as *mut IDirect3DCubeTexture9,
                    srclevel,
                    core::ptr::addr_of_mut!(desc),
                );
            }

            if filter == D3DX_DEFAULT {
                if is_pow2(desc.Width) != 0 && is_pow2(desc.Height) != 0 {
                    filter = D3DX_FILTER_BOX as DWORD;
                } else {
                    filter = (D3DX_FILTER_BOX | D3DX_FILTER_DITHER) as DWORD;
                }
            }

            i = 0;
            while i < numfaces {
                level = srclevel.wrapping_add(1);
                hr = get_surface(
                    type_0,
                    texture as *mut IDirect3DBaseTexture9,
                    i,
                    srclevel,
                    core::ptr::addr_of_mut!(topsurf),
                );

                if hr < 0 {
                    return D3DERR_INVALIDCALL;
                }

                while get_surface(
                    type_0,
                    texture as *mut IDirect3DBaseTexture9,
                    i,
                    level,
                    core::ptr::addr_of_mut!(mipsurf),
                ) == D3D_OK
                {
                    hr = D3DXLoadSurfaceFromSurface(
                        mipsurf,
                        palette,
                        core::ptr::null::<RECT>(),
                        topsurf,
                        palette,
                        core::ptr::null::<RECT>(),
                        filter,
                        0,
                    );
                    IDirect3DSurface9_Release(topsurf);
                    topsurf = mipsurf;

                    if hr < 0 {
                        break;
                    }

                    level = level.wrapping_add(1);
                }

                IDirect3DSurface9_Release(topsurf);
                if hr < 0 {
                    return hr;
                }
                i += 1;
            }

            return D3D_OK;
        }

        D3DRTYPE_VOLUMETEXTURE => {
            let mut desc_0: D3DVOLUME_DESC = _D3DVOLUME_DESC {
                Format: D3DFMT_UNKNOWN,
                Type: 0 as D3DRESOURCETYPE,
                Usage: 0,
                Pool: D3DPOOL_DEFAULT,
                Width: 0,
                Height: 0,
                Depth: 0,
            };
            let mut level_0: ::core::ffi::c_int = 0;
            let mut level_count: ::core::ffi::c_int = 0;
            let mut top_volume: *mut IDirect3DVolume9 = core::ptr::null_mut::<IDirect3DVolume9>();
            let mut mip_volume: *mut IDirect3DVolume9 = core::ptr::null_mut::<IDirect3DVolume9>();
            let volume_texture: *mut IDirect3DVolumeTexture9 =
                texture as *mut IDirect3DVolumeTexture9;

            IDirect3DVolumeTexture9_GetLevelDesc(
                volume_texture,
                srclevel,
                core::ptr::addr_of_mut!(desc_0),
            );

            if filter == D3DX_DEFAULT {
                if is_pow2(desc_0.Width) != 0
                    && is_pow2(desc_0.Height) != 0
                    && is_pow2(desc_0.Depth) != 0
                {
                    filter = D3DX_FILTER_BOX as DWORD;
                } else {
                    filter = (D3DX_FILTER_BOX | D3DX_FILTER_DITHER) as DWORD;
                }
            }

            hr = IDirect3DVolumeTexture9_GetVolumeLevel(
                volume_texture,
                srclevel,
                core::ptr::addr_of_mut!(top_volume),
            );
            if hr < 0 {
                return hr;
            }

            level_count = IDirect3DVolumeTexture9_GetLevelCount(volume_texture) as ::core::ffi::c_int;
            level_0 = srclevel.wrapping_add(1) as ::core::ffi::c_int;
            while level_0 < level_count {
                IDirect3DVolumeTexture9_GetVolumeLevel(
                    volume_texture,
                    level_0 as UINT,
                    core::ptr::addr_of_mut!(mip_volume),
                );
                hr = D3DXLoadVolumeFromVolume(
                    mip_volume,
                    palette,
                    core::ptr::null::<D3DBOX>(),
                    top_volume,
                    palette,
                    core::ptr::null::<D3DBOX>(),
                    filter,
                    0,
                );
                IDirect3DVolume9_Release(top_volume);
                top_volume = mip_volume;

                if hr < 0 {
                    break;
                }
                level_0 += 1;
            }

            IDirect3DVolume9_Release(top_volume);
            if hr < 0 {
                return hr;
            }

            return D3D_OK;
        }

        _ => return D3DERR_INVALIDCALL,
    }
}
unsafe extern "C" fn get_replacement_format(format: D3DFORMAT) -> D3DFORMAT {
    struct Replacement {
        format: D3DFORMAT,
        replacement_format: D3DFORMAT,
    }
    static REPLACEMENTS: [Replacement; 10] = [
        Replacement { format: D3DFMT_L8, replacement_format: D3DFMT_X8R8G8B8 },
        Replacement { format: D3DFMT_A8L8, replacement_format: D3DFMT_A8R8G8B8 },
        Replacement { format: D3DFMT_A4L4, replacement_format: D3DFMT_A4R4G4B4 },
        Replacement { format: D3DFMT_L16, replacement_format: D3DFMT_A16B16G16R16 },
        Replacement { format: D3DFMT_DXT1, replacement_format: D3DFMT_A8R8G8B8 },
        Replacement { format: D3DFMT_DXT2, replacement_format: D3DFMT_A8R8G8B8 },
        Replacement { format: D3DFMT_DXT3, replacement_format: D3DFMT_A8R8G8B8 },
        Replacement { format: D3DFMT_DXT4, replacement_format: D3DFMT_A8R8G8B8 },
        Replacement { format: D3DFMT_DXT5, replacement_format: D3DFMT_A8R8G8B8 },
        Replacement { format: D3DFMT_CxV8U8, replacement_format: D3DFMT_X8L8V8U8 },
    ];
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize) < (ARRAY_SIZE!(REPLACEMENTS) as usize) {
        if format == REPLACEMENTS[i as usize].format {
            return REPLACEMENTS[i as usize].replacement_format;
        }
        i = i.wrapping_add(1);
    }
    return format;
}
unsafe extern "C" fn check_texture_requirements(
    device: *mut IDirect3DDevice9,
    width: *mut UINT,
    height: *mut UINT,
    miplevels: *mut UINT,
    mut usage: DWORD,
    format: *mut D3DFORMAT,
    pool: D3DPOOL,
    resource_type: D3DRESOURCETYPE,
) -> HRESULT {
    let mut w: UINT = if !width.is_null() && *width != 0 {
        *width
    } else {
        1
    };
    let mut h: UINT = if !height.is_null() && *height != 0 {
        *height
    } else {
        1
    };
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut params: D3DDEVICE_CREATION_PARAMETERS = core::mem::zeroed();
    let mut d3d: *mut IDirect3D9 = core::ptr::null_mut();
    let mut mode: D3DDISPLAYMODE = core::mem::zeroed();
    let mut hr: HRESULT = 0;
    let mut usedformat: D3DFORMAT = D3DFMT_UNKNOWN;
    let mut fmt: *const pixel_format_desc = core::ptr::null();

    if device.is_null() {
        return D3DERR_INVALIDCALL;
    }

    if usage == D3DX_DEFAULT {
        usage = 0;
    }
    if (usage & (D3DUSAGE_WRITEONLY | D3DUSAGE_DONOTCLIP | D3DUSAGE_POINTS | D3DUSAGE_RTPATCHES | D3DUSAGE_NPATCHES)) != 0 {
        return D3DERR_INVALIDCALL;
    }

    if (pool != D3DPOOL_DEFAULT) && (pool != D3DPOOL_MANAGED) && (pool != D3DPOOL_SYSTEMMEM) && (pool != D3DPOOL_SCRATCH) {
        return D3DERR_INVALIDCALL;
    }

    if !format.is_null() {
        usedformat = *format;
    }

    'cleanup: {
        hr = IDirect3DDevice9_GetDirect3D(device, &mut d3d);
        if hr < 0 {
            break 'cleanup;
        }

        hr = IDirect3DDevice9_GetCreationParameters(device, &mut params);
        if hr < 0 {
            break 'cleanup;
        }

        hr = IDirect3DDevice9_GetDisplayMode(device, 0, &mut mode);
        if hr < 0 {
            break 'cleanup;
        }

        if (usedformat == D3DFMT_UNKNOWN) || (usedformat == D3DX_DEFAULT) {
            usedformat = D3DFMT_A8R8G8B8;
        }

        fmt = get_format_info(usedformat);

        hr = IDirect3D9_CheckDeviceFormat(d3d, params.AdapterOrdinal, params.DeviceType, mode.Format,
            usage, resource_type, usedformat);
        if hr < 0 {
            let mut allow_24bits: BOOL;
            let mut bestscore: core::ffi::c_int = INT_MIN;
            let mut i: core::ffi::c_int = 0;
            let mut j: core::ffi::c_int;
            let mut channels: UINT;
            let mut curfmt: *const pixel_format_desc;
            let mut bestfmt: *const pixel_format_desc = core::ptr::null();

            if fmt.is_null() {
                break 'cleanup;
            }
            fmt = get_format_info(get_replacement_format(usedformat));

            allow_24bits = ((*fmt).bytes_per_pixel == 3) as BOOL;
            channels = ((*fmt).bits[0 as usize] != 0) as UINT
                + ((*fmt).bits[1 as usize] != 0) as UINT
                + ((*fmt).bits[2 as usize] != 0) as UINT
                + ((*fmt).bits[3 as usize] != 0) as UINT;
            usedformat = D3DFMT_UNKNOWN;

            loop {
                curfmt = get_format_info_idx(i);
                if curfmt.is_null() {
                    break;
                }
                let curchannels: UINT = ((*curfmt).bits[0 as usize] != 0) as UINT
                    + ((*curfmt).bits[1 as usize] != 0) as UINT
                    + ((*curfmt).bits[2 as usize] != 0) as UINT
                    + ((*curfmt).bits[3 as usize] != 0) as UINT;
                let mut cur_d3dfmt: D3DFORMAT;
                let mut score: core::ffi::c_int;

                i += 1;

                cur_d3dfmt = d3dformat_from_d3dx_pixel_format_id((*curfmt).format);
                if cur_d3dfmt == D3DFMT_UNKNOWN {
                    continue;
                }
                if curchannels < channels {
                    continue;
                }
                if (*curfmt).bytes_per_pixel == 3 && allow_24bits == 0 {
                    continue;
                }

                hr = IDirect3D9_CheckDeviceFormat(d3d, params.AdapterOrdinal, params.DeviceType,
                    mode.Format, usage, resource_type, cur_d3dfmt);
                if hr < 0 {
                    continue;
                }

                score = (512 as BOOL * format_types_match(curfmt, fmt)) as core::ffi::c_int;
                score -= (32 as core::ffi::c_int) * ((curchannels - channels) as core::ffi::c_int);

                j = 0;
                while j < 4 {
                    let diff: core::ffi::c_int = (*curfmt).bits[j as usize] as core::ffi::c_int
                        - (*fmt).bits[j as usize] as core::ffi::c_int;
                    score -= (if diff < 0 {
                        -diff * 8
                    } else {
                        diff
                    }) * (if j == 0 {
                        1
                    } else {
                        2
                    });
                    j += 1;
                }

                if score > bestscore {
                    bestscore = score;
                    usedformat = cur_d3dfmt;
                    bestfmt = curfmt;
                }
            }
            if bestfmt.is_null() {
                hr = D3DERR_NOTAVAILABLE;
                break 'cleanup;
            }
            fmt = bestfmt;
            hr = D3D_OK;
        }

        if IDirect3DDevice9_GetDeviceCaps(device, &mut caps) < 0 {
            return D3DERR_INVALIDCALL;
        }

        if (w == D3DX_DEFAULT) && (h == D3DX_DEFAULT) {
            h = 256;
            w = h;
        } else if w == D3DX_DEFAULT {
            w = if !height.is_null() { h } else { 256 };
        } else if h == D3DX_DEFAULT {
            h = if !width.is_null() { w } else { 256 };
        }

        assert!((*fmt).block_width & ((*fmt).block_width - 1) == 0);
        assert!((*fmt).block_height & ((*fmt).block_height - 1) == 0);
        if (w & ((*fmt).block_width - 1)) != 0 {
            w = (w + (*fmt).block_width) & !((*fmt).block_width - 1);
        }
        if (h & ((*fmt).block_height - 1)) != 0 {
            h = (h + (*fmt).block_height) & !((*fmt).block_height - 1);
        }

        if (caps.TextureCaps & D3DPTEXTURECAPS_POW2) != 0 && (is_pow2(w) == 0) {
            w = make_pow2(w);
        }

        if w > caps.MaxTextureWidth {
            w = caps.MaxTextureWidth;
        }

        if (caps.TextureCaps & D3DPTEXTURECAPS_POW2) != 0 && (is_pow2(h) == 0) {
            h = make_pow2(h);
        }

        if h > caps.MaxTextureHeight {
            h = caps.MaxTextureHeight;
        }

        if (caps.TextureCaps & D3DPTEXTURECAPS_SQUAREONLY) != 0 {
            if w > h {
                h = w;
            } else {
                w = h;
            }
        }

        if !width.is_null() {
            *width = w;
        }

        if !height.is_null() {
            *height = h;
        }

        if !miplevels.is_null() && (usage & (D3DUSAGE_AUTOGENMIPMAP as DWORD)) != 0 {
            if *miplevels > 1 {
                *miplevels = 0;
            }
        } else if !miplevels.is_null() {
            let mut max_mipmaps: UINT = 1;

            if width.is_null() && height.is_null() {
                max_mipmaps = 9;
            } else {
                let mut max_dimen: UINT = max!(w, h);

                while max_dimen > 1 {
                    max_dimen >>= 1;
                    max_mipmaps += 1;
                }
            }

            if *miplevels == 0 || *miplevels > max_mipmaps {
                *miplevels = max_mipmaps;
            }
        }
    }

    if !d3d.is_null() {
        IDirect3D9_Release(d3d);
    }

    if hr < 0 {
        return hr;
    }

    if usedformat == D3DFMT_UNKNOWN {
        WARN!(b"Couldn't find a suitable pixel format\n\0".as_ptr() as PCHAR);
        return D3DERR_NOTAVAILABLE;
    }

    if !format.is_null() {
        *format = usedformat;
    }

    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCheckTextureRequirements(
    device: *mut IDirect3DDevice9,
    width: *mut UINT,
    height: *mut UINT,
    miplevels: *mut UINT,
    usage: DWORD,
    format: *mut D3DFORMAT,
    pool: D3DPOOL,
) -> HRESULT {
    TRACE!("device %p, width %p, height %p, miplevels %p, usage %#lx, format %p, pool %#x.\n",
            device, width, height, miplevels, usage, format, pool);
    check_texture_requirements(device, width, height, miplevels, usage, format, pool, D3DRTYPE_TEXTURE)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCheckCubeTextureRequirements(
    device: *mut IDirect3DDevice9,
    size: *mut UINT,
    miplevels: *mut UINT,
    usage: DWORD,
    format: *mut D3DFORMAT,
    pool: D3DPOOL,
) -> HRESULT {
    TRACE!("device %p, size %p, miplevels %p, usage %#lx, format %p, pool %#x.\n",
            device, size, miplevels, usage, format, pool);
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut s: UINT = if !size.is_null() && *size != 0 {
        *size
    } else {
        256 as UINT
    };
    let mut hr: HRESULT;

    if s == D3DX_DEFAULT as UINT {
        s = 256 as UINT;
    }

    if device.is_null()
        || IDirect3DDevice9_GetDeviceCaps(device, &mut caps) < 0
    {
        return D3DERR_INVALIDCALL;
    }

    if (caps.TextureCaps & D3DPTEXTURECAPS_CUBEMAP) == 0 {
        return D3DERR_NOTAVAILABLE;
    }

    if (caps.TextureCaps & D3DPTEXTURECAPS_CUBEMAP_POW2) != 0 && is_pow2(s) == 0 {
        s = make_pow2(s as uint32_t) as UINT;
    }

    hr = check_texture_requirements(
        device,
        &mut s,
        &mut s,
        miplevels,
        usage,
        format,
        pool,
        D3DRTYPE_CUBETEXTURE as D3DRESOURCETYPE,
    );

    if (caps.TextureCaps & D3DPTEXTURECAPS_MIPCUBEMAP) == 0 {
        if !miplevels.is_null() {
            *miplevels = 1 as UINT;
        }
    }

    if !size.is_null() {
        *size = s;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCheckVolumeTextureRequirements(
    device: *mut IDirect3DDevice9,
    width: *mut UINT,
    height: *mut UINT,
    depth: *mut UINT,
    miplevels: *mut UINT,
    usage: DWORD,
    format: *mut D3DFORMAT,
    pool: D3DPOOL,
) -> HRESULT {
    TRACE!("device %p, width %p, height %p, depth %p, miplevels %p, usage %#lx, format %p, pool %#x.\n",
            device, width, height, depth, miplevels, usage, format, pool);
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut w: UINT = if !width.is_null() { *width } else { D3DX_DEFAULT };
    let mut h: UINT = if !height.is_null() { *height } else { D3DX_DEFAULT };
    let mut d: UINT = if !depth.is_null() && *depth != 0 { *depth } else { 1 };
    let mut hr: HRESULT = 0;

    if device.is_null() || (IDirect3DDevice9_GetDeviceCaps(device, &mut caps) < 0) {
        return D3DERR_INVALIDCALL;
    }

    if (caps.TextureCaps & D3DPTEXTURECAPS_VOLUMEMAP) == 0 {
        return D3DERR_NOTAVAILABLE;
    }

    hr = check_texture_requirements(
        device,
        &mut w,
        &mut h,
        core::ptr::null_mut(),
        usage,
        format,
        pool,
        D3DRTYPE_VOLUMETEXTURE,
    );
    if d == D3DX_DEFAULT {
        d = 1;
    }

    if (caps.TextureCaps & D3DPTEXTURECAPS_VOLUMEMAP_POW2) != 0
        && (is_pow2(w) == 0 || is_pow2(h) == 0 || is_pow2(d) == 0)
    {
        w = make_pow2(w) as UINT;
        h = make_pow2(h) as UINT;
        d = make_pow2(d) as UINT;
    }

    if w > caps.MaxVolumeExtent {
        w = caps.MaxVolumeExtent as UINT;
    }
    if h > caps.MaxVolumeExtent {
        h = caps.MaxVolumeExtent as UINT;
    }
    if d > caps.MaxVolumeExtent {
        d = caps.MaxVolumeExtent as UINT;
    }

    if !miplevels.is_null() {
        if (caps.TextureCaps & D3DPTEXTURECAPS_MIPVOLUMEMAP) == 0 {
            *miplevels = 1;
        } else if (usage & (D3DUSAGE_AUTOGENMIPMAP as DWORD)) != 0 {
            if *miplevels > 1 {
                *miplevels = 0;
            }
        } else {
            let mut max_mipmaps: UINT = 1;
            let mut max_dimen: UINT = max!(max!(w, h), d);

            while max_dimen > 1 {
                max_dimen >>= 1;
                max_mipmaps += 1;
            }

            if *miplevels == 0 || *miplevels > max_mipmaps {
                *miplevels = max_mipmaps;
            }
        }
    }

    if !width.is_null() {
        *width = w;
    }
    if !height.is_null() {
        *height = h;
    }
    if !depth.is_null() {
        *depth = d;
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTexture(
    device: *mut IDirect3DDevice9,
    width: UINT,
    height: UINT,
    miplevels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, width %u, height %u, miplevels %u, usage %#lx, format %#x, pool %#x, texture %p.\n",
            device, width, height, miplevels, usage, format, pool, texture);
    let mut hr: HRESULT;
    let mut width = width;
    let mut height = height;
    let mut miplevels = miplevels;
    let mut format = format;

    if device.is_null() || texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXCheckTextureRequirements(
        device,
        core::ptr::addr_of_mut!(width),
        core::ptr::addr_of_mut!(height),
        core::ptr::addr_of_mut!(miplevels),
        usage,
        core::ptr::addr_of_mut!(format),
        pool,
    );
    if hr < 0 {
        return hr;
    }

    IDirect3DDevice9_CreateTexture(
        device,
        width,
        height,
        miplevels,
        usage,
        format,
        pool,
        texture,
        core::ptr::null_mut(),
    )
}
unsafe extern "C" fn get_alpha_replacement_format(format: D3DFORMAT) -> D3DFORMAT {
    static replacement_formats: [(D3DFORMAT, D3DFORMAT); 5] = [
        (D3DFMT_X8R8G8B8, D3DFMT_A8R8G8B8),
        (D3DFMT_X1R5G5B5, D3DFMT_A1R5G5B5),
        (D3DFMT_X4R4G4B4, D3DFMT_A4R4G4B4),
        (D3DFMT_X8B8G8R8, D3DFMT_A8B8G8R8),
        (D3DFMT_L8, D3DFMT_A8L8),
    ];
    let mut i: u32 = 0;

    while (i as usize) < (ARRAY_SIZE!(replacement_formats) as usize) {
        if replacement_formats[i as usize].0 == format {
            return replacement_formats[i as usize].1;
        }
        i = i.wrapping_add(1);
    }
    format
}
unsafe extern "C" fn d3dx9_get_mip_filter_value(mip_filter: uint32_t, skip_levels: *mut uint32_t) -> uint32_t {
    let mut filter: uint32_t = if mip_filter == D3DX_DEFAULT as uint32_t {
        D3DX_FILTER_BOX as uint32_t
    } else {
        mip_filter & !(D3DX9_FILTER_INVALID_BITS as uint32_t)
    };
    *skip_levels = if mip_filter != D3DX_DEFAULT as uint32_t {
        mip_filter >> D3DX_SKIP_DDS_MIP_LEVELS_SHIFT
    } else {
        0 as uint32_t
    };
    *skip_levels &= D3DX_SKIP_DDS_MIP_LEVELS_MASK as uint32_t;
    if filter & (0x7 as uint32_t) == 0
        || (filter & (0x7 as uint32_t)) > D3DX_FILTER_BOX as uint32_t
    {
        filter = (filter & (0x007f0000 as uint32_t)) | D3DX_FILTER_BOX as uint32_t;
    }
    return filter;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromFileInMemoryEx(
    device: *mut IDirect3DDevice9,
    srcdata: *const core::ffi::c_void,
    srcdatasize: UINT,
    mut width: UINT,
    mut height: UINT,
    mut miplevels: UINT,
    usage: DWORD,
    mut format: D3DFORMAT,
    pool: D3DPOOL,
    mut filter: DWORD,
    mut mipfilter: DWORD,
    colorkey: D3DCOLOR,
    srcinfo: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcdata %p, srcdatasize %u, width %u, height %u, miplevels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mipfilter %#lx, colorkey %#lx, srcinfo %p, palette %p, texture %p.\n",
            device, srcdata, srcdatasize, width, height, miplevels, usage, format, pool,
            filter, mipfilter, colorkey, srcinfo, palette, texture);
    let mut src_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut dst_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut dynamic_texture: BOOL = 0;
    let mut format_specified: BOOL = (FALSE) as BOOL;
    let mut loaded_miplevels: uint32_t = 0;
    let mut skip_levels: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut staging_tex: *mut IDirect3DTexture9 = core::ptr::null_mut();
    let mut tex: *mut IDirect3DTexture9 = core::ptr::null_mut();
    let mut image: d3dx_image = core::mem::zeroed();
    let mut imginfo: D3DXIMAGE_INFO = core::mem::zeroed();
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if device.is_null() || texture.is_null() || srcdata.is_null() || srcdatasize == 0 {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(&mut filter);
    if hr < 0 {
        return hr;
    }

    'err: {
        staging_tex = core::ptr::null_mut();
        tex = core::ptr::null_mut();
        *texture = core::ptr::null_mut();
        mipfilter = d3dx9_get_mip_filter_value(mipfilter as uint32_t, &mut skip_levels) as DWORD;
        hr = d3dx_image_init(
            srcdata,
            srcdatasize as uint32_t,
            &mut image,
            skip_levels,
            0,
        );
        if hr < 0 {
            FIXME!("Unrecognized file format, returning failure.\n");
            return hr;
        }

        if d3dximage_info_from_d3dx_image(&mut imginfo, &mut image) == 0 {
            hr = D3DXERR_INVALIDDATA;
            break 'err;
        }

        if width == 0
            || width == D3DX_DEFAULT_NONPOW2
            || width == D3DX_FROM_FILE
            || width == D3DX_DEFAULT
        {
            width = if width == D3DX_DEFAULT {
                make_pow2(imginfo.Width as uint32_t) as UINT
            } else {
                imginfo.Width as UINT
            };
        }
        if height == 0
            || height == D3DX_DEFAULT_NONPOW2
            || height == D3DX_FROM_FILE
            || height == D3DX_DEFAULT
        {
            height = if height == D3DX_DEFAULT {
                make_pow2(imginfo.Height as uint32_t) as UINT
            } else {
                imginfo.Height as UINT
            };
        }

        format_specified = (format != D3DFMT_UNKNOWN && format != D3DX_DEFAULT)
            as core::ffi::c_int as BOOL;
        if format == D3DFMT_FROM_FILE
            || format == D3DFMT_UNKNOWN
            || format == D3DX_DEFAULT
        {
            format = imginfo.Format;
        }
        miplevels = if miplevels == D3DX_FROM_FILE {
            imginfo.MipLevels
        } else {
            miplevels
        };

        hr = D3DXCheckTextureRequirements(
            device,
            &mut width,
            &mut height,
            &mut miplevels,
            usage,
            &mut format,
            pool,
        );
        if hr < 0 {
            FIXME!("Couldn't find suitable texture parameters.\n");
            break 'err;
        }

        if colorkey != 0 && format_specified == 0 {
            format = get_alpha_replacement_format(format);
        }

        if IDirect3DDevice9_GetDeviceCaps(device, &mut caps) < 0 {
            hr = D3DERR_INVALIDCALL;
            break 'err;
        }

        dynamic_texture = ((caps.Caps2 & D3DCAPS2_DYNAMICTEXTURES) != 0
            && (usage & D3DUSAGE_DYNAMIC) != 0)
            as core::ffi::c_int as BOOL;
        if pool == D3DPOOL_DEFAULT && dynamic_texture == 0 {
            TRACE!("Creating staging texture.\n");
            hr = D3DXCreateTexture(
                device,
                width,
                height,
                miplevels,
                0,
                format,
                D3DPOOL_SYSTEMMEM,
                &mut staging_tex,
            );
            tex = staging_tex;
        } else {
            hr = D3DXCreateTexture(
                device,
                width,
                height,
                miplevels,
                usage,
                format,
                pool,
                &mut tex,
            );
        }

        if hr < 0 {
            FIXME!("Texture creation failed.\n");
            break 'err;
        }

        TRACE!("Texture created correctly. Now loading the texture data into it.\n");
        dst_fmt_desc = get_format_info(format);
        src_fmt_desc = get_d3dx_pixel_format_info(image.format);
        loaded_miplevels = min!(
            imginfo.MipLevels as uint32_t,
            IDirect3DTexture9_GetLevelCount(tex) as uint32_t,
        );
        i = 0;
        while i < loaded_miplevels {
            let mut src_pixels: d3dx_pixels = core::mem::zeroed();
            let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
            let mut dst_surface_desc: D3DSURFACE_DESC = core::mem::zeroed();
            let mut dst_locked_rect: D3DLOCKED_RECT = core::mem::zeroed();
            let mut dst_rect: RECT = core::mem::zeroed();

            hr = d3dx_image_get_pixels(&mut image, 0, i, &mut src_pixels);
            if hr < 0 {
                break;
            }

            hr = IDirect3DTexture9_LockRect(
                tex,
                i as UINT,
                &mut dst_locked_rect,
                core::ptr::null(),
                0,
            );
            if hr < 0 {
                break;
            }

            IDirect3DTexture9_GetLevelDesc(tex, i as UINT, &mut dst_surface_desc);
            SetRect(
                &mut dst_rect,
                0,
                0,
                dst_surface_desc.Width as core::ffi::c_int,
                dst_surface_desc.Height as core::ffi::c_int,
            );
            set_d3dx_pixels(
                &mut dst_pixels,
                dst_locked_rect.pBits,
                dst_locked_rect.Pitch as uint32_t,
                0,
                palette,
                dst_surface_desc.Width as uint32_t,
                dst_surface_desc.Height as uint32_t,
                1,
                &mut dst_rect,
            );

            hr = d3dx_load_pixels_from_pixels(
                &mut dst_pixels,
                dst_fmt_desc,
                &mut src_pixels,
                src_fmt_desc,
                filter as uint32_t,
                colorkey as uint32_t,
            );
            IDirect3DTexture9_UnlockRect(tex, i as UINT);
            if hr < 0 {
                break;
            }
            i = i.wrapping_add(1);
        }

        if hr < 0 {
            FIXME!("Texture loading failed.\n");
            break 'err;
        }

        hr = D3DXFilterTexture(
            tex as *mut IDirect3DBaseTexture9,
            palette,
            loaded_miplevels - 1,
            mipfilter,
        );
        if hr < 0 {
            FIXME!("Texture filtering failed.\n");
            break 'err;
        }

        if !staging_tex.is_null() {
            hr = D3DXCreateTexture(
                device, width, height, miplevels, usage, format, pool, texture,
            );
            if hr < 0 {
                break 'err;
            }

            IDirect3DDevice9_UpdateTexture(
                device,
                staging_tex as *mut IDirect3DBaseTexture9,
                *texture as *mut IDirect3DBaseTexture9,
            );
            IDirect3DTexture9_Release(staging_tex);
        } else {
            *texture = tex;
        }

        d3dx_image_cleanup(&mut image);
        if !srcinfo.is_null() {
            *srcinfo = imginfo;
        }

        return hr;
    }

    d3dx_image_cleanup(&mut image);
    if !tex.is_null() {
        IDirect3DTexture9_Release(tex);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromFileInMemory(
    device: *mut IDirect3DDevice9,
    srcdata: *const core::ffi::c_void,
    srcdatasize: UINT,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcdata %p, srcdatasize %u, texture %p.\n", device, srcdata, srcdatasize, texture);
    D3DXCreateTextureFromFileInMemoryEx(
        device,
        srcdata,
        srcdatasize,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        D3DFMT_UNKNOWN,
        D3DPOOL_MANAGED,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        texture,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromFileExW(
    device: *mut IDirect3DDevice9,
    srcfile: *const WCHAR,
    width: UINT,
    height: UINT,
    miplevels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mipfilter: DWORD,
    colorkey: D3DCOLOR,
    srcinfo: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut size: DWORD = 0;

    if srcfile.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = map_view_of_file(srcfile, &raw mut buffer, &raw mut size);
    if hr < 0 {
        WARN!(b"Failed to open file.\n\0".as_ptr() as PCHAR);
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateTextureFromFileInMemoryEx(
        device,
        buffer,
        size,
        width,
        height,
        miplevels,
        usage,
        format,
        pool,
        filter,
        mipfilter,
        colorkey,
        srcinfo,
        palette,
        texture,
    );

    UnmapViewOfFile(buffer);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromFileExA(
    device: *mut IDirect3DDevice9,
    srcfile: *const CHAR,
    width: UINT,
    height: UINT,
    miplevels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mipfilter: DWORD,
    colorkey: D3DCOLOR,
    srcinfo: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcfile %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n",
            device, debugstr_a(srcfile), width, height, miplevels, usage, format,
            pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
    let mut widename: *mut WCHAR = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut len: DWORD;

    if device.is_null() || srcfile.is_null() || texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        srcfile as LPCSTR,
        -(1 as core::ffi::c_int),
        core::ptr::null_mut(),
        0 as core::ffi::c_int,
    ) as DWORD;
    widename = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if widename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP,
        0,
        srcfile as LPCSTR,
        -(1 as core::ffi::c_int),
        widename as LPWSTR,
        len as core::ffi::c_int,
    );

    hr = D3DXCreateTextureFromFileExW(
        device, widename, width, height, miplevels, usage, format, pool, filter, mipfilter,
        colorkey, srcinfo, palette, texture,
    );

    free(widename as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromFileA(
    device: *mut IDirect3DDevice9,
    srcfile: *const CHAR,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcfile %s, texture %p.\n", device, debugstr_a(srcfile), texture);
    D3DXCreateTextureFromFileExA(device, srcfile, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, core::ptr::null_mut(), core::ptr::null_mut(), texture)
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromFileW(
    device: *mut IDirect3DDevice9,
    srcfile: *const WCHAR,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcfile %s, texture %p.\n", device, debugstr_w(srcfile), texture);
    return D3DXCreateTextureFromFileExW(device, srcfile, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, core::ptr::null_mut(), core::ptr::null_mut(), texture);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromResourceA(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    resource: *const core::ffi::c_char,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcmodule %p, resource %s, texture %p.\n",
            device, srcmodule, debugstr_a(resource), texture);
    D3DXCreateTextureFromResourceExA(
        device,
        srcmodule,
        resource,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        D3DFMT_UNKNOWN,
        D3DPOOL_MANAGED,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        texture,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromResourceW(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    resource: *const WCHAR,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcmodule %p, resource %s, texture %p.\n",
            device, srcmodule, debugstr_w(resource), texture);
    return D3DXCreateTextureFromResourceExW(device, srcmodule, resource, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, core::ptr::null_mut(), core::ptr::null_mut(), texture);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromResourceExA(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    resource: *const core::ffi::c_char,
    width: UINT,
    height: UINT,
    miplevels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mipfilter: DWORD,
    colorkey: D3DCOLOR,
    srcinfo: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    WINE_TRACE!("device %p, srcmodule %p, resource %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n", device, srcmodule, debugstr_a(resource), width, height, miplevels, usage, format as core::ffi::c_uint, pool as core::ffi::c_uint, filter, mipfilter, colorkey, srcinfo, palette, texture);

    if device.is_null() || texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    resinfo = FindResourceA(srcmodule, resource as LPCSTR, RT_RCDATA as LPCSTR);
    if resinfo.is_null() {
        resinfo = FindResourceA(srcmodule, resource as LPCSTR, RT_BITMAP as LPCSTR);
        if resinfo.is_null() {
            return D3DXERR_INVALIDDATA;
        }
    }

    if load_resource_into_memory(srcmodule, resinfo, &mut buffer, &mut size) < 0 {
        return D3DXERR_INVALIDDATA;
    }

    D3DXCreateTextureFromFileInMemoryEx(
        device,
        buffer,
        size as UINT,
        width,
        height,
        miplevels,
        usage,
        format,
        pool,
        filter,
        mipfilter,
        colorkey,
        srcinfo,
        palette,
        texture,
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateTextureFromResourceExW(
    device: *mut IDirect3DDevice9,
    srcmodule: HMODULE,
    resource: *const WCHAR,
    width: UINT,
    height: UINT,
    miplevels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mipfilter: DWORD,
    colorkey: D3DCOLOR,
    srcinfo: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    texture: *mut *mut IDirect3DTexture9,
) -> HRESULT {
    TRACE!("device %p, srcmodule %p, resource %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n",
            device, srcmodule, debugstr_w(resource), width, height, miplevels, usage, format,
            pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
    let mut resinfo: HRSRC = core::ptr::null_mut();
    let mut buffer: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut size: DWORD = 0;

    if device.is_null() || texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    resinfo = FindResourceW(srcmodule, resource, RT_RCDATA as *const WCHAR);
    if resinfo.is_null() {
        resinfo = FindResourceW(srcmodule, resource, RT_BITMAP as *const WCHAR);
        if resinfo.is_null() {
            return D3DXERR_INVALIDDATA;
        }
    }

    if load_resource_into_memory(
        srcmodule,
        resinfo,
        core::ptr::addr_of_mut!(buffer),
        core::ptr::addr_of_mut!(size),
    ) < 0
    {
        return D3DXERR_INVALIDDATA;
    }

    return D3DXCreateTextureFromFileInMemoryEx(
        device,
        buffer,
        size,
        width,
        height,
        miplevels,
        usage,
        format,
        pool,
        filter,
        mipfilter,
        colorkey,
        srcinfo,
        palette,
        texture,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTexture(
    device: *mut IDirect3DDevice9,
    mut size: UINT,
    mut miplevels: UINT,
    usage: DWORD,
    mut format: D3DFORMAT,
    pool: D3DPOOL,
    texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, size %u, miplevels %u, usage %#lx, format %#x, pool %#x, texture %p.\n",
            device, size, miplevels, usage, format, pool, texture);
    let mut hr: HRESULT;

    if device.is_null() || texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXCheckCubeTextureRequirements(
        device,
        core::ptr::addr_of_mut!(size),
        core::ptr::addr_of_mut!(miplevels),
        usage,
        core::ptr::addr_of_mut!(format),
        pool,
    );

    if hr < 0 {
        TRACE!("D3DXCheckCubeTextureRequirements failed\n");
        return hr;
    }

    return IDirect3DDevice9_CreateCubeTexture(
        device,
        size,
        miplevels,
        usage,
        format,
        pool,
        texture,
        core::ptr::null_mut(),
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTextureFromFileInMemory(
    device: *mut IDirect3DDevice9,
    data: *const core::ffi::c_void,
    datasize: UINT,
    texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, data %p, datasize %u, texture %p.\n", device, data, datasize, texture);
    return D3DXCreateCubeTextureFromFileInMemoryEx(device, data, datasize, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, core::ptr::null_mut(), core::ptr::null_mut(), texture);
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTexture(
    device: *mut IDirect3DDevice9,
    mut width: UINT,
    mut height: UINT,
    mut depth: UINT,
    mut miplevels: UINT,
    usage: DWORD,
    mut format: D3DFORMAT,
    pool: D3DPOOL,
    texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    TRACE!("device %p, width %u, height %u, depth %u, miplevels %u, usage %#lx, format %#x, pool %#x, texture %p.\n",
            device, width, height, depth, miplevels, usage, format, pool, texture);
    let mut hr: HRESULT;

    if device.is_null() || texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXCheckVolumeTextureRequirements(
        device,
        core::ptr::addr_of_mut!(width),
        core::ptr::addr_of_mut!(height),
        core::ptr::addr_of_mut!(depth),
        core::ptr::addr_of_mut!(miplevels),
        usage,
        core::ptr::addr_of_mut!(format),
        pool,
    );

    if hr < 0 {
        TRACE!("D3DXCheckVolumeTextureRequirements failed\n");
        return hr;
    }

    IDirect3DDevice9_CreateVolumeTexture(
        device,
        width,
        height,
        depth,
        miplevels,
        usage,
        format,
        pool,
        texture,
        core::ptr::null_mut(),
    )
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTextureFromFileA(
    device: *mut IDirect3DDevice9,
    filename: *const ::core::ffi::c_char,
    volume_texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    TRACE!("device %p, filename %s, volume_texture %p.\n", device, debugstr_a(filename), volume_texture);
    let mut len: ::core::ffi::c_int;
    let mut hr: HRESULT;
    let mut data: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut data_size: DWORD = 0;
    let mut filenameW: *mut WCHAR;

    if filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(CP_ACP, 0, filename as LPCSTR, -1, core::ptr::null_mut(), 0);
    filenameW = malloc((len as usize).wrapping_mul(core::mem::size_of::<WCHAR>())) as *mut WCHAR;
    if filenameW.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(CP_ACP, 0, filename as LPCSTR, -1, filenameW as LPWSTR, len);

    hr = map_view_of_file(filenameW, &raw mut data, &raw mut data_size);
    free(filenameW as *mut ::core::ffi::c_void);
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateVolumeTextureFromFileInMemoryEx(device, data, data_size as UINT, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT,
            D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, core::ptr::null_mut(), core::ptr::null_mut(), volume_texture);

    UnmapViewOfFile(data as LPCVOID);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTextureFromFileW(
    device: *mut IDirect3DDevice9,
    filename: *const WCHAR,
    volume_texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    TRACE!("device %p, filename %s, volume_texture %p.\n", device, debugstr_w(filename), volume_texture);
    let mut hr: HRESULT;
    let mut data: *mut ::core::ffi::c_void = core::ptr::null_mut();
    let mut data_size: DWORD = 0;

    if filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = map_view_of_file(filename, &raw mut data, &raw mut data_size);
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateVolumeTextureFromFileInMemoryEx(
        device,
        data,
        data_size,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        D3DFMT_UNKNOWN,
        D3DPOOL_MANAGED,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        volume_texture,
    );

    UnmapViewOfFile(data as LPCVOID);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTextureFromFileExA(
    device: *mut IDirect3DDevice9,
    filename: *const ::core::ffi::c_char,
    width: UINT,
    height: UINT,
    depth: UINT,
    mip_levels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mip_filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    volume_texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    TRACE!("device %p, filename %s, width %u, height %u, depth %u, mip_levels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, src_info %p, palette %p, volume_texture %p.\n",
            device, debugstr_a(filename), width, height, depth, mip_levels, usage,
            format, pool, filter, mip_filter, color_key, src_info, palette, volume_texture);
    let mut len: ::core::ffi::c_int = 0;
    let mut hr: HRESULT = 0;
    let mut filenameW: *mut WCHAR = ::core::ptr::null_mut::<WCHAR>();
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut data_size: DWORD = 0;

    if filename.is_null() {
        return D3DERR_INVALIDCALL as HRESULT;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as ::core::ffi::c_int),
        ::core::ptr::null_mut::<WCHAR>(),
        0 as ::core::ffi::c_int,
    );
    filenameW = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filenameW.is_null() {
        return E_OUTOFMEMORY as HRESULT;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        filename as LPCSTR,
        -(1 as ::core::ffi::c_int),
        filenameW as LPWSTR,
        len,
    );

    hr = map_view_of_file(filenameW, &raw mut data, &raw mut data_size);
    free(filenameW as *mut ::core::ffi::c_void);
    if hr < 0 as HRESULT {
        return D3DXERR_INVALIDDATA as HRESULT;
    }

    hr = D3DXCreateVolumeTextureFromFileInMemoryEx(
        device,
        data,
        data_size as UINT,
        width,
        height,
        depth,
        mip_levels,
        usage,
        format,
        pool,
        filter,
        mip_filter,
        color_key,
        src_info,
        palette,
        volume_texture,
    );

    UnmapViewOfFile(data as LPCVOID);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTextureFromFileExW(
    device: *mut IDirect3DDevice9,
    filename: *const WCHAR,
    width: UINT,
    height: UINT,
    depth: UINT,
    mip_levels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mip_filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    volume_texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    let mut hr: HRESULT;
    let mut data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut data_size: DWORD = 0;
    WINE_TRACE!("device %p, filename %s, width %u, height %u, depth %u, mip_levels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, src_info %p, palette %p, volume_texture %p.\n", device, debugstr_w(filename), width, height, depth, mip_levels, usage, format as ::core::ffi::c_uint, pool as ::core::ffi::c_uint, filter, mip_filter, color_key, src_info, palette, volume_texture);
    if filename.is_null() {
        return D3DERR_INVALIDCALL;
    }
    hr = map_view_of_file(filename, &raw mut data, &raw mut data_size);
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }
    hr = D3DXCreateVolumeTextureFromFileInMemoryEx(
        device,
        data,
        data_size as UINT,
        width,
        height,
        depth,
        mip_levels,
        usage,
        format,
        pool,
        filter,
        mip_filter,
        color_key,
        src_info,
        palette,
        volume_texture,
    );
    UnmapViewOfFile(data as LPCVOID);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTextureFromFileInMemory(
    device: *mut IDirect3DDevice9,
    data: *const ::core::ffi::c_void,
    data_size: UINT,
    volume_texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    TRACE!("device %p, data %p, data_size %u, volume_texture %p.\n", device, data, data_size, volume_texture);
    return D3DXCreateVolumeTextureFromFileInMemoryEx(
        device,
        data,
        data_size,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        D3DFMT_UNKNOWN,
        D3DPOOL_MANAGED,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        volume_texture,
    );
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateVolumeTextureFromFileInMemoryEx(
    device: *mut IDirect3DDevice9,
    data: *const ::core::ffi::c_void,
    data_size: UINT,
    mut width: UINT,
    mut height: UINT,
    mut depth: UINT,
    mut mip_levels: UINT,
    usage: DWORD,
    mut format: D3DFORMAT,
    pool: D3DPOOL,
    mut filter: DWORD,
    mut mip_filter: DWORD,
    color_key: D3DCOLOR,
    info: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    volume_texture: *mut *mut IDirect3DVolumeTexture9,
) -> HRESULT {
    TRACE!("device %p, data %p, data_size %u, width %u, height %u, depth %u, mip_levels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, info %p, palette %p, volume_texture %p.\n",
            device, data, data_size, width, height, depth, mip_levels, usage, format, pool,
            filter, mip_filter, color_key, info, palette, volume_texture);
    let mut hr: HRESULT = 0;
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut image: d3dx_image = core::mem::zeroed();
    let mut image_info: D3DXIMAGE_INFO = core::mem::zeroed();
    let mut loaded_miplevels: uint32_t = 0;
    let mut skip_levels: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut tex: *mut IDirect3DVolumeTexture9 = core::ptr::null_mut();
    let mut staging_tex: *mut IDirect3DVolumeTexture9 = core::ptr::null_mut();
    let mut dynamic_texture: BOOL = 0;
    let mut format_specified: BOOL = (FALSE) as BOOL;
    let mut src_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut dst_fmt_desc: *const pixel_format_desc = core::ptr::null();

    if device.is_null() || data.is_null() || data_size == 0 || volume_texture.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(&raw mut filter);
    if hr < 0 {
        return hr;
    }

    *volume_texture = core::ptr::null_mut();
    tex = core::ptr::null_mut();
    staging_tex = core::ptr::null_mut();
    mip_filter = d3dx9_get_mip_filter_value(mip_filter as uint32_t, &raw mut skip_levels) as DWORD;
    hr = d3dx_image_init(data, data_size as uint32_t, &raw mut image, skip_levels, 0);
    if hr < 0 {
        FIXME!("Unrecognized file format, returning failure.\n");
        return hr;
    }

    'body: {
        if d3dximage_info_from_d3dx_image(&raw mut image_info, &raw mut image) == 0 {
            hr = D3DXERR_INVALIDDATA;
            break 'body;
        }

        /* Handle default values. */
        if width == 0 || width == D3DX_DEFAULT_NONPOW2 || width == D3DX_FROM_FILE || width == D3DX_DEFAULT {
            width = (if width == D3DX_DEFAULT {
                make_pow2(image_info.Width as uint32_t) as UINT
            } else {
                image_info.Width as UINT
            });
        }
        if height == 0 || height == D3DX_DEFAULT_NONPOW2 || height == D3DX_FROM_FILE || height == D3DX_DEFAULT {
            height = (if height == D3DX_DEFAULT {
                make_pow2(image_info.Height as uint32_t) as UINT
            } else {
                image_info.Height as UINT
            });
        }
        if depth == 0 || depth == D3DX_DEFAULT_NONPOW2 || depth == D3DX_FROM_FILE || depth == D3DX_DEFAULT {
            depth = (if depth == D3DX_DEFAULT {
                make_pow2(image_info.Depth as uint32_t) as UINT
            } else {
                image_info.Depth as UINT
            });
        }

        format_specified = (format != D3DFMT_UNKNOWN && format != D3DX_DEFAULT) as BOOL;
        if format == D3DFMT_FROM_FILE || format == D3DFMT_UNKNOWN || format == D3DX_DEFAULT {
            format = image_info.Format;
        }
        mip_levels = if mip_levels == D3DX_FROM_FILE { image_info.MipLevels } else { mip_levels };

        hr = D3DXCheckVolumeTextureRequirements(device, &raw mut width, &raw mut height, &raw mut depth, &raw mut mip_levels, usage, &raw mut format, pool);
        if hr < 0 {
            FIXME!("Couldn't find suitable texture parameters.\n");
            break 'body;
        }

        if color_key != 0 && format_specified == 0 {
            format = get_alpha_replacement_format(format);
        }

        hr = IDirect3DDevice9_GetDeviceCaps(device, &raw mut caps);
        if hr < 0 {
            hr = D3DERR_INVALIDCALL;
            break 'body;
        }

        dynamic_texture = ((caps.Caps2 & D3DCAPS2_DYNAMICTEXTURES) != 0 && (usage & D3DUSAGE_DYNAMIC) != 0) as BOOL;
        if pool == D3DPOOL_DEFAULT && dynamic_texture == 0 {
            TRACE!("Creating staging texture.\n");
            hr = D3DXCreateVolumeTexture(device, width, height, depth, mip_levels, 0, format, D3DPOOL_SYSTEMMEM, &raw mut staging_tex);
            tex = staging_tex;
        } else {
            hr = D3DXCreateVolumeTexture(device, width, height, depth, mip_levels, usage, format, pool, &raw mut tex);
        }

        if hr < 0 {
            FIXME!("Texture creation failed.\n");
            break 'body;
        }

        TRACE!("Texture created correctly. Now loading the texture data into it.\n");
        dst_fmt_desc = get_format_info(format);
        src_fmt_desc = get_d3dx_pixel_format_info(image.format);
        loaded_miplevels = min!(image_info.MipLevels, IDirect3DVolumeTexture9_GetLevelCount(tex)) as uint32_t;
        i = 0;
        while i < loaded_miplevels {
            let mut src_pixels: d3dx_pixels = core::mem::zeroed();
            let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
            let mut dst_volume_desc: D3DVOLUME_DESC = core::mem::zeroed();
            let mut dst_locked_box: D3DLOCKED_BOX = core::mem::zeroed();
            let mut dst_rect: RECT = core::mem::zeroed();

            hr = d3dx_image_get_pixels(&raw mut image, 0, i, &raw mut src_pixels);
            if hr < 0 {
                break;
            }

            hr = IDirect3DVolumeTexture9_LockBox(tex, i as UINT, &raw mut dst_locked_box, core::ptr::null::<D3DBOX>(), 0);
            if hr < 0 {
                break;
            }

            IDirect3DVolumeTexture9_GetLevelDesc(tex, i as UINT, &raw mut dst_volume_desc);
            SetRect(&raw mut dst_rect, 0, 0, dst_volume_desc.Width as ::core::ffi::c_int, dst_volume_desc.Height as ::core::ffi::c_int);
            set_d3dx_pixels(
                &raw mut dst_pixels,
                dst_locked_box.pBits,
                dst_locked_box.RowPitch as uint32_t,
                dst_locked_box.SlicePitch as uint32_t,
                palette,
                dst_volume_desc.Width as uint32_t,
                dst_volume_desc.Height as uint32_t,
                dst_volume_desc.Depth as uint32_t,
                &raw mut dst_rect,
            );

            hr = d3dx_load_pixels_from_pixels(&raw mut dst_pixels, dst_fmt_desc, &raw mut src_pixels, src_fmt_desc, filter as uint32_t, color_key as uint32_t);
            IDirect3DVolumeTexture9_UnlockBox(tex, i as UINT);
            if hr < 0 {
                break;
            }
            i = i.wrapping_add(1);
        }

        if hr < 0 {
            FIXME!("Texture loading failed.\n");
            break 'body;
        }

        hr = D3DXFilterTexture(tex as *mut IDirect3DBaseTexture9, palette, (loaded_miplevels as UINT).wrapping_sub(1), mip_filter);
        if hr < 0 {
            FIXME!("Texture filtering failed.\n");
            break 'body;
        }

        /* Move the data to the actual texture if necessary. */
        if !staging_tex.is_null() {
            hr = D3DXCreateVolumeTexture(device, width, height, depth, mip_levels, usage, format, pool, volume_texture);
            if hr < 0 {
                break 'body;
            }

            (*(*device).lpVtbl).UpdateTexture.unwrap_unchecked()(
                device,
                staging_tex as *mut IDirect3DBaseTexture9,
                *volume_texture as *mut IDirect3DBaseTexture9,
            );
            IDirect3DVolumeTexture9_Release(staging_tex);
        } else {
            *volume_texture = tex;
        }

        d3dx_image_cleanup(&raw mut image);
        if !info.is_null() {
            *info = image_info;
        }

        return hr;
    }

    d3dx_image_cleanup(&raw mut image);
    if !tex.is_null() {
        IDirect3DVolumeTexture9_Release(tex);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFillTexture(
    texture: *mut IDirect3DTexture9,
    function: LPD3DXFILL2D,
    funcdata: *mut core::ffi::c_void,
) -> HRESULT {
    TRACE!("texture %p, function %p, funcdata %p.\n", texture, function, funcdata);
    let mut surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut temp_surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut miplevels: DWORD;
    let mut m: DWORD;
    let mut x: DWORD;
    let mut y: DWORD;
    let mut desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut lock_rect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut value: D3DXVECTOR4 = core::mem::zeroed();
    let mut coord: D3DXVECTOR2 = core::mem::zeroed();
    let mut size: D3DXVECTOR2 = core::mem::zeroed();
    let mut format: *const pixel_format_desc;
    let mut data: *mut BYTE;
    let mut hr: HRESULT;

    if texture.is_null() || function.is_none() {
        return D3DERR_INVALIDCALL;
    }

    miplevels = IDirect3DTexture9_GetLevelCount(texture);

    m = 0;
    while m < miplevels {
        hr = IDirect3DTexture9_GetLevelDesc(texture, m, &raw mut desc);
        if hr < 0 {
            return hr;
        }

        format = get_format_info(desc.Format);
        if is_unknown_format(format) != 0
            || is_index_format(format) != 0
            || is_compressed_format(format) != 0
        {
            FIXME!("Unsupported texture format %#x.\n", desc.Format);
            return D3DERR_INVALIDCALL;
        }

        hr = IDirect3DTexture9_GetSurfaceLevel(texture, m, &raw mut surface);
        if hr < 0 {
            return hr;
        }
        hr = lock_surface(
            surface,
            core::ptr::null::<RECT>(),
            &raw mut lock_rect,
            &raw mut temp_surface,
            (TRUE) as BOOL,
        );
        if hr < 0 {
            IDirect3DSurface9_Release(surface);
            return hr;
        }

        size.x = 1.0f32 / desc.Width as f32;
        size.y = 1.0f32 / desc.Height as f32;

        data = lock_rect.pBits as *mut BYTE;

        y = 0;
        while y < desc.Height {
            coord.y = (y as f32 + 0.5f32) / desc.Height as f32;

            x = 0;
            while x < desc.Width {
                let dst: *mut BYTE = data
                    .offset(y.wrapping_mul(lock_rect.Pitch as DWORD) as isize)
                    .offset((x as UINT).wrapping_mul((*format).bytes_per_pixel) as isize);
                let mut color: d3dx_color = core::mem::zeroed();

                coord.x = (x as f32 + 0.5f32) / desc.Width as f32;

                (function.unwrap_unchecked())(
                    &raw mut value,
                    &raw mut coord,
                    &raw mut size,
                    funcdata,
                );

                set_d3dx_color(
                    &raw mut color,
                    &raw mut value as *const vec4,
                    RANGE_FULL,
                    RANGE_FULL,
                );
                format_from_d3dx_color(format, &raw mut color, dst);

                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
        hr = unlock_surface(
            surface,
            core::ptr::null::<RECT>(),
            temp_surface,
            (TRUE) as BOOL,
        );
        if hr < 0 {
            IDirect3DSurface9_Release(surface);
            return hr;
        }
        IDirect3DSurface9_Release(surface);

        m = m.wrapping_add(1);
    }

    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTextureFromFileInMemoryEx(
    device: *mut IDirect3DDevice9,
    src_data: *const core::ffi::c_void,
    src_data_size: UINT,
    mut size: UINT,
    mut mip_levels: UINT,
    usage: DWORD,
    mut format: D3DFORMAT,
    pool: D3DPOOL,
    mut filter: DWORD,
    mut mip_filter: DWORD,
    color_key: D3DCOLOR,
    src_info: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    cube_texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, src_data %p, src_data_size %u, size %u, mip_levels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, src_info %p, palette %p, cube_texture %p.\n",
            device, src_data, src_data_size, size, mip_levels, usage, format, pool, filter,
            mip_filter, color_key, src_info, palette, cube_texture);
    let mut src_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut dst_fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut dynamic_texture: BOOL = 0;
    let mut format_specified: BOOL = (FALSE) as BOOL;
    let mut loaded_miplevels: uint32_t = 0;
    let mut skip_levels: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut tex: *mut IDirect3DCubeTexture9 = core::ptr::null_mut();
    let mut staging_tex: *mut IDirect3DCubeTexture9 = core::ptr::null_mut();
    let mut image: d3dx_image = core::mem::zeroed();
    let mut img_info: D3DXIMAGE_INFO = core::mem::zeroed();
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    if device.is_null() || cube_texture.is_null() || src_data.is_null() || src_data_size == 0 {
        return D3DERR_INVALIDCALL;
    }

    hr = d3dx9_handle_load_filter(&raw mut filter);
    if hr < 0 {
        return hr;
    }

    staging_tex = core::ptr::null_mut();
    tex = core::ptr::null_mut();
    *cube_texture = core::ptr::null_mut();
    mip_filter = d3dx9_get_mip_filter_value(mip_filter, &raw mut skip_levels) as DWORD;
    hr = d3dx_image_init(src_data, src_data_size, &raw mut image, skip_levels, 0);
    if hr < 0 {
        FIXME!("Unrecognized file format, returning failure.\n");
        return hr;
    }

    'err: {
        if d3dximage_info_from_d3dx_image(&raw mut img_info, &raw mut image) == 0 {
            hr = D3DXERR_INVALIDDATA;
            break 'err;
        }

        if img_info.ResourceType != D3DRTYPE_CUBETEXTURE {
            hr = E_FAIL;
            break 'err;
        }

        if size == 0 || size == D3DX_DEFAULT_NONPOW2 || size == D3DX_FROM_FILE {
            size = max!(img_info.Width, img_info.Height);
        } else if size == D3DX_DEFAULT {
            size = make_pow2(max!(img_info.Width, img_info.Height) as uint32_t) as UINT;
        }

        format_specified = ((format != D3DFMT_UNKNOWN && format != D3DX_DEFAULT)) as BOOL;
        if format == D3DFMT_FROM_FILE || format == D3DFMT_UNKNOWN || format == D3DX_DEFAULT {
            format = img_info.Format;
        }
        mip_levels = if mip_levels == D3DX_FROM_FILE {
            img_info.MipLevels
        } else {
            mip_levels
        };

        hr = D3DXCheckCubeTextureRequirements(device, &raw mut size, &raw mut mip_levels, usage, &raw mut format, pool);
        if hr < 0 {
            FIXME!("Couldn't find suitable texture parameters.\n");
            break 'err;
        }

        if color_key != 0 && format_specified == 0 {
            format = get_alpha_replacement_format(format);
        }

        hr = IDirect3DDevice9_GetDeviceCaps(device, &raw mut caps);
        if hr < 0 {
            hr = D3DERR_INVALIDCALL;
            break 'err;
        }

        dynamic_texture = ((caps.Caps2 & D3DCAPS2_DYNAMICTEXTURES) != 0 && (usage & D3DUSAGE_DYNAMIC) != 0) as BOOL;
        if pool == D3DPOOL_DEFAULT && dynamic_texture == 0 {
            TRACE!("Creating staging texture.\n");
            hr = D3DXCreateCubeTexture(
                device,
                size,
                mip_levels,
                0,
                format,
                D3DPOOL_SYSTEMMEM,
                &raw mut staging_tex,
            );
            tex = staging_tex;
        } else {
            hr = D3DXCreateCubeTexture(device, size, mip_levels, usage, format, pool, &raw mut tex);
        }

        if hr < 0 {
            FIXME!("Texture creation failed.\n");
            break 'err;
        }

        TRACE!("Texture created correctly. Now loading the texture data into it.\n");
        dst_fmt_desc = get_format_info(format);
        src_fmt_desc = get_d3dx_pixel_format_info(image.format);
        loaded_miplevels = min!(img_info.MipLevels, IDirect3DCubeTexture9_GetLevelCount(tex)) as uint32_t;
        i = 0;
        while i < loaded_miplevels {
            let mut src_pixels: d3dx_pixels = core::mem::zeroed();
            let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
            let mut dst_surface_desc: D3DSURFACE_DESC = core::mem::zeroed();
            let mut dst_locked_rect: D3DLOCKED_RECT = core::mem::zeroed();
            let mut dst_rect: RECT = core::mem::zeroed();
            let mut face: uint32_t = 0;

            IDirect3DCubeTexture9_GetLevelDesc(tex, i as UINT, &raw mut dst_surface_desc);
            SetRect(
                &raw mut dst_rect,
                0 as core::ffi::c_int,
                0 as core::ffi::c_int,
                dst_surface_desc.Width as core::ffi::c_int,
                dst_surface_desc.Height as core::ffi::c_int,
            );

            face = D3DCUBEMAP_FACE_POSITIVE_X;
            while face <= D3DCUBEMAP_FACE_NEGATIVE_Z {
                hr = d3dx_image_get_pixels(&raw mut image, face, i, &raw mut src_pixels);
                if hr < 0 {
                    break;
                }

                hr = IDirect3DCubeTexture9_LockRect(
                    tex,
                    face as D3DCUBEMAP_FACES,
                    i as UINT,
                    &raw mut dst_locked_rect,
                    core::ptr::null::<RECT>(),
                    0,
                );
                if hr < 0 {
                    break;
                }

                set_d3dx_pixels(
                    &raw mut dst_pixels,
                    dst_locked_rect.pBits,
                    dst_locked_rect.Pitch as uint32_t,
                    0,
                    palette,
                    dst_surface_desc.Width as uint32_t,
                    dst_surface_desc.Height as uint32_t,
                    1,
                    &raw mut dst_rect,
                );

                hr = d3dx_load_pixels_from_pixels(
                    &raw mut dst_pixels,
                    dst_fmt_desc,
                    &raw mut src_pixels,
                    src_fmt_desc,
                    filter as uint32_t,
                    color_key as uint32_t,
                );
                IDirect3DCubeTexture9_UnlockRect(tex, face as D3DCUBEMAP_FACES, i as UINT);
                if hr < 0 {
                    break;
                }
                face = face.wrapping_add(1);
            }

            if hr < 0 {
                break;
            }
            i = i.wrapping_add(1);
        }

        if hr < 0 {
            FIXME!("Texture loading failed.\n");
            break 'err;
        }

        hr = D3DXFilterTexture(
            tex as *mut IDirect3DBaseTexture9,
            palette,
            loaded_miplevels - 1,
            mip_filter,
        );
        if hr < 0 {
            FIXME!("Texture filtering failed.\n");
            break 'err;
        }

        if !staging_tex.is_null() {
            hr = D3DXCreateCubeTexture(device, size, mip_levels, usage, format, pool, cube_texture);
            if hr < 0 {
                break 'err;
            }

            IDirect3DDevice9_UpdateTexture(
                device,
                staging_tex as *mut IDirect3DBaseTexture9,
                *cube_texture as *mut IDirect3DBaseTexture9,
            );
            IDirect3DCubeTexture9_Release(staging_tex);
        } else {
            *cube_texture = tex;
        }

        d3dx_image_cleanup(&raw mut image);
        if !src_info.is_null() {
            *src_info = img_info;
        }

        return hr;
    }

    d3dx_image_cleanup(&raw mut image);
    if !tex.is_null() {
        IDirect3DCubeTexture9_Release(tex);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTextureFromFileA(
    device: *mut IDirect3DDevice9,
    src_filename: *const core::ffi::c_char,
    cube_texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, src_filename %s, cube_texture %p.\n", device, wine_dbgstr_a(src_filename), cube_texture);
    let mut len: core::ffi::c_int;
    let mut hr: HRESULT;
    let mut filename: *mut WCHAR;
    let mut data: *mut core::ffi::c_void;
    let mut data_size: DWORD;

    if src_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        src_filename as LPCSTR,
        -1,
        core::ptr::null_mut(),
        0,
    );
    filename = malloc(
        (len as size_t).wrapping_mul(core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP,
        0,
        src_filename as LPCSTR,
        -1,
        filename as LPWSTR,
        len,
    );

    data = core::ptr::null_mut();
    data_size = 0;
    hr = map_view_of_file(
        filename,
        core::ptr::addr_of_mut!(data),
        core::ptr::addr_of_mut!(data_size),
    );
    if hr < 0 {
        free(filename as *mut core::ffi::c_void);
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateCubeTextureFromFileInMemoryEx(
        device,
        data,
        data_size as UINT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        D3DFMT_UNKNOWN,
        D3DPOOL_MANAGED,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        cube_texture,
    );

    UnmapViewOfFile(data as LPCVOID);
    free(filename as *mut core::ffi::c_void);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTextureFromFileW(
    device: *mut IDirect3DDevice9,
    src_filename: *const WCHAR,
    cube_texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, src_filename %s, cube_texture %p.\n", device, wine_dbgstr_w(src_filename), cube_texture);
    let mut hr: HRESULT;
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut data_size: DWORD = 0;

    hr = map_view_of_file(src_filename, core::ptr::addr_of_mut!(data), core::ptr::addr_of_mut!(data_size));
    if hr < 0 {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateCubeTextureFromFileInMemoryEx(
        device,
        data,
        data_size as UINT,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        D3DFMT_UNKNOWN,
        D3DPOOL_MANAGED,
        D3DX_DEFAULT,
        D3DX_DEFAULT,
        0,
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        cube_texture,
    );

    UnmapViewOfFile(data as LPCVOID);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTextureFromFileExA(
    device: *mut IDirect3DDevice9,
    src_filename: *const core::ffi::c_char,
    size: UINT,
    mip_levels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mip_filter: DWORD,
    color_key: D3DCOLOR,
    image_info: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    cube_texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, src_filename %s, size %u, mip_levels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, image_info %p, palette %p, cube_texture %p.\n",
            device, wine_dbgstr_a(src_filename), size, mip_levels, usage, format, pool,
            filter, mip_filter, color_key, image_info, palette, cube_texture);
    let mut len: core::ffi::c_int = 0;
    let mut hr: HRESULT;
    let mut filename: *mut WCHAR;
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut data_size: DWORD = 0;

    if src_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP,
        0,
        src_filename as LPCSTR,
        -(1),
        core::ptr::null_mut(),
        0,
    );
    filename = malloc(
        (len as size_t).wrapping_mul(::core::mem::size_of::<WCHAR>() as size_t),
    ) as *mut WCHAR;
    if filename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP,
        0,
        src_filename as LPCSTR,
        -(1),
        filename as LPWSTR,
        len,
    );

    hr = map_view_of_file(filename, &raw mut data, &raw mut data_size);
    if hr < 0 {
        free(filename as *mut core::ffi::c_void);
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateCubeTextureFromFileInMemoryEx(
        device,
        data,
        data_size as UINT,
        size,
        mip_levels,
        usage,
        format,
        pool,
        filter,
        mip_filter,
        color_key,
        image_info,
        palette,
        cube_texture,
    );

    UnmapViewOfFile(data as LPCVOID);
    free(filename as *mut core::ffi::c_void);
    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXCreateCubeTextureFromFileExW(
    device: *mut IDirect3DDevice9,
    src_filename: *const WCHAR,
    size: UINT,
    mip_levels: UINT,
    usage: DWORD,
    format: D3DFORMAT,
    pool: D3DPOOL,
    filter: DWORD,
    mip_filter: DWORD,
    color_key: D3DCOLOR,
    image_info: *mut D3DXIMAGE_INFO,
    palette: *mut PALETTEENTRY,
    cube_texture: *mut *mut IDirect3DCubeTexture9,
) -> HRESULT {
    TRACE!("device %p, src_filename %s, size %u, mip_levels %u, usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, image_info %p, palette %p, cube_texture %p.\n",
            device, wine_dbgstr_w(src_filename), size, mip_levels, usage, format,
            pool, filter, mip_filter, color_key, image_info, palette, cube_texture);
    let mut hr: HRESULT;
    let mut data: *mut core::ffi::c_void = core::ptr::null_mut();
    let mut data_size: DWORD = 0;

    hr = map_view_of_file(src_filename, core::ptr::addr_of_mut!(data), core::ptr::addr_of_mut!(data_size));
    if ((hr) < 0) {
        return D3DXERR_INVALIDDATA;
    }

    hr = D3DXCreateCubeTextureFromFileInMemoryEx(
        device,
        data,
        data_size as UINT,
        size,
        mip_levels,
        usage,
        format,
        pool,
        filter,
        mip_filter,
        color_key,
        image_info,
        palette,
        cube_texture,
    );

    UnmapViewOfFile(data as LPCVOID);
    return hr;
}
unsafe extern "C" fn get_cube_coord(
    coord: cube_coord,
    x: ::core::ffi::c_uint,
    y: ::core::ffi::c_uint,
    size: ::core::ffi::c_uint,
) -> ::core::ffi::c_float {
    let c = coord as ::core::ffi::c_uint;
    if c == (XCOORD as u32) {
        return x as ::core::ffi::c_float + 0.5f32;
    } else if c == (XCOORDINV as u32) {
        return size.wrapping_sub(x) as ::core::ffi::c_float - 0.5f32;
    } else if c == (YCOORD as u32) {
        return y as ::core::ffi::c_float + 0.5f32;
    } else if c == (YCOORDINV as u32) {
        return size.wrapping_sub(y) as ::core::ffi::c_float - 0.5f32;
    } else if c == (ZERO as u32) {
        return 0.0f32;
    } else if c == (ONE as u32) {
        return size as ::core::ffi::c_float;
    }
    WINE_ERR!("Unexpected coordinate value\n");
    0.0f32
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFillCubeTexture(
    texture: *mut IDirect3DCubeTexture9,
    function: LPD3DXFILL3D,
    funcdata: *mut core::ffi::c_void,
) -> HRESULT {
    let mut miplevels: DWORD = 0;
    let mut m: DWORD = 0;
    let mut x: DWORD = 0;
    let mut y: DWORD = 0;
    let mut f: DWORD = 0;
    let mut desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut lock_rect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut value: D3DXVECTOR4 = core::mem::zeroed();
    let mut coord: D3DXVECTOR3 = core::mem::zeroed();
    let mut size: D3DXVECTOR3 = core::mem::zeroed();
    let mut format: *const pixel_format_desc;
    let mut data: *mut BYTE;
    static COORDMAP: [[cube_coord; 3]; 6] = [
        [(ONE as u32), (YCOORDINV as u32), (XCOORDINV as u32)],
        [(ZERO as u32), (YCOORDINV as u32), (XCOORD as u32)],
        [(XCOORD as u32), (ONE as u32), (YCOORD as u32)],
        [(XCOORD as u32), (ZERO as u32), (YCOORDINV as u32)],
        [(XCOORD as u32), (YCOORDINV as u32), (ONE as u32)],
        [(XCOORDINV as u32), (YCOORDINV as u32), (ZERO as u32)],
    ];

    if texture.is_null() || function.is_none() {
        return D3DERR_INVALIDCALL;
    }

    miplevels = IDirect3DCubeTexture9_GetLevelCount(texture);

    m = 0;
    while m < miplevels {
        if IDirect3DCubeTexture9_GetLevelDesc(texture, m as UINT, &raw mut desc)
            < 0
        {
            return D3DERR_INVALIDCALL;
        }

        format = get_format_info(desc.Format);
        if is_unknown_format(format) != 0
            || is_index_format(format) != 0
            || is_compressed_format(format) != 0
        {
            FIXME!("Unsupported texture format %#x\n", desc.Format);
            return D3DERR_INVALIDCALL;
        }

        f = 0;
        while f < 6 {
            if IDirect3DCubeTexture9_LockRect(
                texture,
                f as D3DCUBEMAP_FACES,
                m as UINT,
                &raw mut lock_rect,
                core::ptr::null::<RECT>(),
                D3DLOCK_DISCARD,
            ) < 0
            {
                return D3DERR_INVALIDCALL;
            }

            size.x = if (f == 0) || (f == 1) {
                0.0f32
            } else {
                2.0f32 / desc.Width as f32
            };
            size.y = if (f == 2) || (f == 3) {
                0.0f32
            } else {
                2.0f32 / desc.Width as f32
            };
            size.z = if (f == 4) || (f == 5) {
                0.0f32
            } else {
                2.0f32 / desc.Width as f32
            };

            data = lock_rect.pBits as *mut BYTE;

            y = 0;
            while y < desc.Height {
                x = 0;
                while x < desc.Width {
                    let dst: *mut BYTE = data
                        .offset(y.wrapping_mul(lock_rect.Pitch as DWORD) as isize)
                        .offset((x as UINT).wrapping_mul((*format).bytes_per_pixel) as isize);
                    let mut color: d3dx_color = core::mem::zeroed();

                    coord.x = get_cube_coord(
                        COORDMAP[f as usize][0 as usize],
                        x as ::core::ffi::c_uint,
                        y as ::core::ffi::c_uint,
                        desc.Width as ::core::ffi::c_uint,
                    ) / desc.Width as f32
                        * 2.0f32
                        - 1.0f32;
                    coord.y = get_cube_coord(
                        COORDMAP[f as usize][1 as usize],
                        x as ::core::ffi::c_uint,
                        y as ::core::ffi::c_uint,
                        desc.Width as ::core::ffi::c_uint,
                    ) / desc.Width as f32
                        * 2.0f32
                        - 1.0f32;
                    coord.z = get_cube_coord(
                        COORDMAP[f as usize][2 as usize],
                        x as ::core::ffi::c_uint,
                        y as ::core::ffi::c_uint,
                        desc.Width as ::core::ffi::c_uint,
                    ) / desc.Width as f32
                        * 2.0f32
                        - 1.0f32;

                    (function.unwrap_unchecked())(
                        &raw mut value,
                        &raw mut coord,
                        &raw mut size,
                        funcdata,
                    );

                    set_d3dx_color(
                        &raw mut color,
                        &raw mut value as *const vec4,
                        RANGE_FULL,
                        RANGE_FULL,
                    );
                    format_from_d3dx_color(format, &raw mut color, dst);

                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }
            IDirect3DCubeTexture9_UnlockRect(texture, f as D3DCUBEMAP_FACES, m as UINT);
            f = f.wrapping_add(1);
        }
        m = m.wrapping_add(1);
    }

    return D3D_OK;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFillVolumeTexture(
    texture: *mut IDirect3DVolumeTexture9,
    function: LPD3DXFILL3D,
    funcdata: *mut ::core::ffi::c_void,
) -> HRESULT {
    TRACE!("texture %p, function %p, funcdata %p.\n", texture, function, funcdata);
    let mut miplevels: DWORD = 0;
    let mut m: DWORD = 0;
    let mut x: DWORD = 0;
    let mut y: DWORD = 0;
    let mut z: DWORD = 0;
    let mut desc: D3DVOLUME_DESC = core::mem::zeroed();
    let mut lock_box: D3DLOCKED_BOX = core::mem::zeroed();
    let mut value: D3DXVECTOR4 = core::mem::zeroed();
    let mut coord: D3DXVECTOR3 = core::mem::zeroed();
    let mut size: D3DXVECTOR3 = core::mem::zeroed();
    let mut format: *const pixel_format_desc = core::ptr::null();
    let mut data: *mut BYTE = core::ptr::null_mut();

    if texture.is_null() || function.is_none() {
        return D3DERR_INVALIDCALL;
    }

    miplevels = IDirect3DVolumeTexture9_GetLevelCount(texture);

    m = 0;
    while m < miplevels {
        if IDirect3DVolumeTexture9_GetLevelDesc(texture, m, &mut desc) < 0 {
            return D3DERR_INVALIDCALL;
        }

        format = get_format_info(desc.Format);
        if is_unknown_format(format) != 0
            || is_index_format(format) != 0
            || is_compressed_format(format) != 0
        {
            FIXME!("Unsupported texture format %#x\n", desc.Format);
            return D3DERR_INVALIDCALL;
        }

        if IDirect3DVolumeTexture9_LockBox(
            texture,
            m,
            &mut lock_box,
            core::ptr::null(),
            D3DLOCK_DISCARD,
        ) < 0
        {
            return D3DERR_INVALIDCALL;
        }

        size.x = 1.0f32 / desc.Width as f32;
        size.y = 1.0f32 / desc.Height as f32;
        size.z = 1.0f32 / desc.Depth as f32;

        data = lock_box.pBits as *mut BYTE;

        z = 0;
        while z < desc.Depth {
            coord.z = (z as f32 + 0.5f32) / desc.Depth as f32;

            y = 0;
            while y < desc.Height {
                coord.y = (y as f32 + 0.5f32) / desc.Height as f32;

                x = 0;
                while x < desc.Width {
                    let dst: *mut BYTE = data.add(
                        (z as usize) * (lock_box.SlicePitch as usize)
                            + (y as usize) * (lock_box.RowPitch as usize)
                            + (x as usize) * ((*format).bytes_per_pixel as usize),
                    );
                    let mut color: d3dx_color = core::mem::zeroed();

                    coord.x = (x as f32 + 0.5f32) / desc.Width as f32;

                    (function.unwrap_unchecked())(&mut value, &mut coord, &mut size, funcdata);

                    set_d3dx_color(
                        &mut color,
                        &mut value as *mut D3DXVECTOR4 as *const vec4,
                        RANGE_FULL,
                        RANGE_FULL,
                    );
                    format_from_d3dx_color(format, &mut color, dst);

                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }
            z = z.wrapping_add(1);
        }
        IDirect3DVolumeTexture9_UnlockBox(texture, m);

        m = m.wrapping_add(1);
    }

    D3D_OK
}

#[no_mangle]
pub unsafe extern "system" fn D3DXFillVolumeTextureTX(
    texture: *mut IDirect3DVolumeTexture9,
    texture_shader: *mut ID3DXTextureShader,
) -> HRESULT {
    FIXME!("texture %p, texture_shader %p stub.\n", texture, texture_shader);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveTextureToFileA(
    dst_filename: *const core::ffi::c_char,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_texture: *mut IDirect3DBaseTexture9,
    src_palette: *const PALETTEENTRY,
) -> HRESULT {
    TRACE!("dst_filename %s, file_format %u, src_texture %p, src_palette %p.\n",
            wine_dbgstr_a(dst_filename), file_format, src_texture, src_palette);
    let mut len: core::ffi::c_int;
    let mut filename: *mut WCHAR;
    let mut hr: HRESULT;
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();

    if dst_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    len = MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        dst_filename as LPCSTR,
        -(1),
        core::ptr::null_mut(),
        0,
    );
    filename = malloc(
        (len as usize) * core::mem::size_of::<WCHAR>(),
    ) as *mut WCHAR;
    if filename.is_null() {
        return E_OUTOFMEMORY;
    }
    MultiByteToWideChar(
        CP_ACP as UINT,
        0 as DWORD,
        dst_filename as LPCSTR,
        -(1),
        filename as LPWSTR,
        len,
    );

    hr = D3DXSaveTextureToFileInMemory(&mut buffer, file_format, src_texture, src_palette);
    if hr >= 0 {
        hr = write_buffer_to_file(filename, buffer);
        ID3DXBuffer_Release(buffer);
    }

    free(filename as *mut core::ffi::c_void);
    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveTextureToFileW(
    dst_filename: *const WCHAR,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_texture: *mut IDirect3DBaseTexture9,
    src_palette: *const PALETTEENTRY,
) -> HRESULT {
    TRACE!("dst_filename %s, file_format %u, src_texture %p, src_palette %p.\n",
            wine_dbgstr_w(dst_filename), file_format, src_texture, src_palette);
    let mut hr: HRESULT;
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();

    if dst_filename.is_null() {
        return D3DERR_INVALIDCALL;
    }

    hr = D3DXSaveTextureToFileInMemory(core::ptr::addr_of_mut!(buffer), file_format, src_texture, src_palette);
    if hr >= 0 {
        hr = write_buffer_to_file(dst_filename, buffer);
        ID3DXBuffer_Release(buffer);
    }

    hr
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSaveTextureToFileInMemory(
    dst_buffer: *mut *mut ID3DXBuffer,
    file_format: D3DXIMAGE_FILEFORMAT,
    src_texture: *mut IDirect3DBaseTexture9,
    src_palette: *const PALETTEENTRY,
) -> HRESULT {
    let mut fmt_desc: *const pixel_format_desc = core::ptr::null();
    let mut levels: ::core::ffi::c_uint = 0;
    let mut file_size: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut image: d3dx_image = core::mem::zeroed();
    let mut type_0: D3DRESOURCETYPE = 0 as D3DRESOURCETYPE;
    let mut buffer: *mut ID3DXBuffer = core::ptr::null_mut();
    let mut size: volume = core::mem::zeroed();
    let mut hr: HRESULT = 0;

    WINE_TRACE!("dst_buffer %p, file_format %u, src_texture %p, src_palette %p.\n", dst_buffer, file_format as ::core::ffi::c_uint, src_texture, src_palette);

    if dst_buffer.is_null()
        || src_texture.is_null()
        || file_format as ::core::ffi::c_uint > D3DXIFF_PFM as ::core::ffi::c_uint
    {
        return D3DERR_INVALIDCALL;
    }

    buffer = core::ptr::null_mut();
    *dst_buffer = buffer;
    type_0 = IDirect3DBaseTexture9_GetType(src_texture);
    if (type_0 as ::core::ffi::c_uint) < D3DRTYPE_TEXTURE as ::core::ffi::c_uint
        || type_0 as ::core::ffi::c_uint > D3DRTYPE_CUBETEXTURE as ::core::ffi::c_uint
    {
        return D3DERR_INVALIDCALL;
    }

    if file_format as ::core::ffi::c_uint != D3DXIFF_DDS as ::core::ffi::c_uint {
        if type_0 as ::core::ffi::c_uint == D3DRTYPE_VOLUMETEXTURE as ::core::ffi::c_uint {
            let mut volume: *mut IDirect3DVolume9 = core::ptr::null_mut();
            hr = IDirect3DVolumeTexture9_GetVolumeLevel(
                src_texture as *mut IDirect3DVolumeTexture9,
                0,
                &raw mut volume,
            );
            if hr >= 0 {
                hr = D3DXSaveVolumeToFileInMemory(
                    dst_buffer,
                    file_format,
                    volume,
                    src_palette,
                    core::ptr::null(),
                );
                IDirect3DVolume9_Release(volume);
            }
        } else {
            let mut surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
            hr = get_surface(
                type_0,
                src_texture,
                (D3DCUBEMAP_FACE_POSITIVE_X) as i32,
                0,
                &raw mut surface,
            );
            if hr >= 0 {
                hr = D3DXSaveSurfaceToFileInMemory(
                    dst_buffer,
                    file_format,
                    surface,
                    src_palette,
                    core::ptr::null(),
                );
                IDirect3DSurface9_Release(surface);
            }
        }

        return hr;
    }

    levels = IDirect3DBaseTexture9_GetLevelCount(src_texture) as ::core::ffi::c_uint;
    match type_0 as ::core::ffi::c_uint {
        D3DRTYPE_TEXTURE => {
            let texture: *mut IDirect3DTexture9 = src_texture as *mut IDirect3DTexture9;
            let mut desc: D3DSURFACE_DESC = core::mem::zeroed();

            hr = IDirect3DTexture9_GetLevelDesc(texture, 0, &raw mut desc);
            if !(hr < 0) {
                fmt_desc = get_format_info(desc.Format);
                if is_unknown_format(fmt_desc) != 0 {
                    return E_NOTIMPL;
                }

                set_volume_struct(
                    &raw mut size,
                    desc.Width as uint32_t,
                    desc.Height as uint32_t,
                    1,
                );
            }
        }

        D3DRTYPE_CUBETEXTURE => {
            let texture: *mut IDirect3DCubeTexture9 = src_texture as *mut IDirect3DCubeTexture9;
            let mut desc: D3DSURFACE_DESC = core::mem::zeroed();

            hr = IDirect3DCubeTexture9_GetLevelDesc(
                texture,
                0,
                &raw mut desc,
            );
            if !(hr < 0) {
                fmt_desc = get_format_info(desc.Format);
                if is_unknown_format(fmt_desc) != 0 {
                    return E_NOTIMPL;
                }

                set_volume_struct(
                    &raw mut size,
                    desc.Width as uint32_t,
                    desc.Height as uint32_t,
                    1,
                );
            }
        }

        D3DRTYPE_VOLUMETEXTURE => {
            let texture: *mut IDirect3DVolumeTexture9 =
                src_texture as *mut IDirect3DVolumeTexture9;
            let mut desc: D3DVOLUME_DESC = core::mem::zeroed();

            hr = IDirect3DVolumeTexture9_GetLevelDesc(
                texture,
                0,
                &raw mut desc,
            );
            if !(hr < 0) {
                fmt_desc = get_format_info(desc.Format);
                if is_unknown_format(fmt_desc) != 0 {
                    return E_NOTIMPL;
                }

                set_volume_struct(
                    &raw mut size,
                    desc.Width as uint32_t,
                    desc.Height as uint32_t,
                    desc.Depth as uint32_t,
                );
            }
        }

        _ => {
            if 0 == 0 {
                _assert(
                    b"0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"dll/directx/wine/d3dx9_36/texture.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1970 as ::core::ffi::c_uint,
                );
            }
            return E_FAIL;
        }
    }

    if is_index_format(fmt_desc) != 0 && src_palette.is_null() {
        return E_NOTIMPL;
    }

    file_size = d3dx_calculate_layer_pixels_size(
        (*fmt_desc).format,
        size.width as uint32_t,
        size.height as uint32_t,
        size.depth as uint32_t,
        levels as uint32_t,
    ) as ::core::ffi::c_uint;
    if type_0 as ::core::ffi::c_uint == D3DRTYPE_CUBETEXTURE as ::core::ffi::c_uint {
        file_size = file_size.wrapping_mul(6 as ::core::ffi::c_uint);
    }
    let extra: usize = if is_index_format(fmt_desc) != 0 {
        (core::mem::size_of::<dds_header>()).wrapping_add(DDS_PALETTE_SIZE as usize)
    } else {
        core::mem::size_of::<dds_header>()
    };
    file_size = file_size.wrapping_add(extra as ::core::ffi::c_uint);

    hr = D3DXCreateBuffer(file_size as DWORD, &raw mut buffer);
    if hr < 0 {
        return hr;
    }

    'exit: {
        hr = d3dx_init_dds_header(
            ID3DXBuffer_GetBufferPointer(buffer) as *mut dds_header,
            d3dx_resource_type_from_d3dresourcetype(type_0),
            (*fmt_desc).format,
            &raw mut size,
            levels as uint32_t,
        );
        if hr < 0 {
            break 'exit;
        }

        if is_index_format(fmt_desc) != 0 {
            memcpy(
                (ID3DXBuffer_GetBufferPointer(buffer) as *mut uint8_t)
                    .add(core::mem::size_of::<dds_header>()) as *mut ::core::ffi::c_void,
                src_palette as *const ::core::ffi::c_void,
                DDS_PALETTE_SIZE as size_t,
            );
        }

        hr = d3dx_image_init(
            ID3DXBuffer_GetBufferPointer(buffer),
            ID3DXBuffer_GetBufferSize(buffer) as uint32_t,
            &raw mut image,
            0,
            0,
        );
        if hr < 0 {
            break 'exit;
        }

        if type_0 as ::core::ffi::c_uint != D3DRTYPE_VOLUMETEXTURE as ::core::ffi::c_uint {
            j = 0;
            while j < image.layer_count as ::core::ffi::c_uint {
                i = 0;
                while i < levels {
                    let mut src_surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
                    let mut tmp_surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
                    let mut src_pixels: d3dx_pixels = core::mem::zeroed();
                    let mut dst_pixels: d3dx_pixels = core::mem::zeroed();
                    let mut src_surface_desc: D3DSURFACE_DESC = core::mem::zeroed();
                    let mut src_locked_rect: D3DLOCKED_RECT = core::mem::zeroed();
                    let mut src_rect: RECT = core::mem::zeroed();

                    hr = d3dx_image_get_pixels(&raw mut image, j as uint32_t, i as uint32_t, &raw mut dst_pixels);
                    if hr < 0 {
                        break 'exit;
                    }

                    hr = get_surface(
                        type_0,
                        src_texture as *mut IDirect3DBaseTexture9,
                        j as ::core::ffi::c_int,
                        i as UINT,
                        &raw mut src_surface,
                    );
                    if hr < 0 {
                        break 'exit;
                    }

                    hr = lock_surface(
                        src_surface,
                        core::ptr::null(),
                        &raw mut src_locked_rect,
                        &raw mut tmp_surface,
                        (FALSE) as BOOL,
                    );
                    if hr < 0 {
                        IDirect3DSurface9_Release(src_surface);
                        break 'exit;
                    }

                    IDirect3DSurface9_GetDesc(src_surface, &raw mut src_surface_desc);
                    SetRect(
                        &raw mut src_rect,
                        0,
                        0,
                        src_surface_desc.Width as ::core::ffi::c_int,
                        src_surface_desc.Height as ::core::ffi::c_int,
                    );
                    set_d3dx_pixels(
                        &raw mut src_pixels,
                        src_locked_rect.pBits,
                        src_locked_rect.Pitch as uint32_t,
                        0,
                        src_palette,
                        src_surface_desc.Width as uint32_t,
                        src_surface_desc.Height as uint32_t,
                        1,
                        &raw mut src_rect,
                    );

                    hr = d3dx_load_pixels_from_pixels(
                        &raw mut dst_pixels,
                        fmt_desc,
                        &raw mut src_pixels,
                        fmt_desc,
                        D3DX_FILTER_NONE,
                        0,
                    );
                    if hr < 0 {
                        unlock_surface(
                            src_surface,
                            core::ptr::null(),
                            tmp_surface,
                            (FALSE) as BOOL,
                        );
                        IDirect3DSurface9_Release(src_surface);
                        break 'exit;
                    }

                    hr = unlock_surface(
                        src_surface,
                        core::ptr::null(),
                        tmp_surface,
                        (FALSE) as BOOL,
                    );
                    IDirect3DSurface9_Release(src_surface);
                    if hr < 0 {
                        break 'exit;
                    }

                    i = i.wrapping_add(1);
                }
                j = j.wrapping_add(1);
            }
        } else {
            let volume_tex: *mut IDirect3DVolumeTexture9 =
                src_texture as *mut IDirect3DVolumeTexture9;

            i = 0;
            while i < levels {
                let mut src_pixels_0: d3dx_pixels = core::mem::zeroed();
                let mut dst_pixels_0: d3dx_pixels = core::mem::zeroed();
                let mut src_volume_desc: D3DVOLUME_DESC = core::mem::zeroed();
                let mut src_locked_box: D3DLOCKED_BOX = core::mem::zeroed();
                let mut src_rect_0: RECT = core::mem::zeroed();

                hr = d3dx_image_get_pixels(
                    &raw mut image,
                    0,
                    i as uint32_t,
                    &raw mut dst_pixels_0,
                );
                if hr < 0 {
                    break 'exit;
                }

                hr = IDirect3DVolumeTexture9_LockBox(
                    volume_tex,
                    i as UINT,
                    &raw mut src_locked_box,
                    core::ptr::null(),
                    D3DLOCK_READONLY,
                );
                if hr < 0 {
                    break 'exit;
                }

                IDirect3DVolumeTexture9_GetLevelDesc(
                    volume_tex,
                    i as UINT,
                    &raw mut src_volume_desc,
                );
                SetRect(
                    &raw mut src_rect_0,
                    0,
                    0,
                    src_volume_desc.Width as ::core::ffi::c_int,
                    src_volume_desc.Height as ::core::ffi::c_int,
                );
                set_d3dx_pixels(
                    &raw mut src_pixels_0,
                    src_locked_box.pBits,
                    src_locked_box.RowPitch as uint32_t,
                    src_locked_box.SlicePitch as uint32_t,
                    src_palette,
                    src_volume_desc.Width as uint32_t,
                    src_volume_desc.Height as uint32_t,
                    src_volume_desc.Depth as uint32_t,
                    &raw mut src_rect_0,
                );

                hr = d3dx_load_pixels_from_pixels(
                    &raw mut dst_pixels_0,
                    fmt_desc,
                    &raw mut src_pixels_0,
                    fmt_desc,
                    D3DX_FILTER_NONE,
                    0,
                );
                IDirect3DVolumeTexture9_UnlockBox(volume_tex, i as UINT);
                if hr < 0 {
                    break 'exit;
                }

                i = i.wrapping_add(1);
            }
        }

        *dst_buffer = buffer;
    }

    if !buffer.is_null() && buffer != *dst_buffer {
        ID3DXBuffer_Release(buffer);
    }

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXComputeNormalMap(
    texture: *mut IDirect3DTexture9,
    src_texture: *mut IDirect3DTexture9,
    src_palette: *const PALETTEENTRY,
    flags: DWORD,
    channel: DWORD,
    amplitude: f32,
) -> HRESULT {
    FIXME!("texture %p, src_texture %p, src_palette %p, flags %#lx, channel %lu, amplitude %.8e stub.\n", texture, src_texture, src_palette, flags, channel, amplitude as core::ffi::c_double);
    D3D_OK
}
unsafe extern "C" fn set_vec3(v: *mut D3DXVECTOR3, x: f32, y: f32, z: f32) {
    (*v).x = x;
    (*v).y = y;
    (*v).z = z;
}

#[no_mangle]
pub unsafe extern "system" fn D3DXSHProjectCubeMap(
    order: UINT,
    texture: *mut IDirect3DCubeTexture9,
    red: *mut FLOAT,
    green: *mut FLOAT,
    blue: *mut FLOAT,
) -> HRESULT {
    let order_square: UINT = order.wrapping_mul(order);
    let mut format: *const pixel_format_desc = core::ptr::null();
    let mut x: UINT = 0;
    let mut y: UINT = 0;
    let mut i: UINT = 0;
    let mut face: UINT = 0;
    let mut B: f32 = 0.0;
    let mut S: f32 = 0.0;
    let mut proj_normal: f32 = 0.0;
    let mut desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut Wt: f32 = 0.0f32;
    let mut temp: *mut f32 = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    TRACE!(
        b"order %u, texture %p, red %p, green %p, blue %p.\n\0".as_ptr() as *const core::ffi::c_char,
        order,
        texture,
        red,
        green,
        blue,
    );

    if texture.is_null()
        || red.is_null()
        || order < D3DXSH_MINORDER
        || order > D3DXSH_MAXORDER
    {
        return D3DERR_INVALIDCALL;
    }

    memset(
        red as *mut core::ffi::c_void,
        0,
        (order_square as usize).wrapping_mul(core::mem::size_of::<f32>()),
    );
    if !green.is_null() {
        memset(
            green as *mut core::ffi::c_void,
            0,
            (order_square as usize).wrapping_mul(core::mem::size_of::<f32>()),
        );
    }
    if !blue.is_null() {
        memset(
            blue as *mut core::ffi::c_void,
            0,
            (order_square as usize).wrapping_mul(core::mem::size_of::<f32>()),
        );
    }

    hr = IDirect3DCubeTexture9_GetLevelDesc(texture, 0, &raw mut desc);
    if hr < 0 {
        ERR!(
            b"Failed to get level desc, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
            hr,
        );
        return hr;
    }

    format = get_d3dx_pixel_format_info(d3dx_pixel_format_id_from_d3dformat(desc.Format));
    if is_unknown_format(format) != 0
        || is_index_format(format) != 0
        || is_compressed_format(format) != 0
    {
        FIXME!(
            b"Unsupported texture format %#x.\n\0".as_ptr() as *const core::ffi::c_char,
            desc.Format as UINT,
        );
        return D3DERR_INVALIDCALL;
    }

    temp = malloc((order_square as usize).wrapping_mul(core::mem::size_of::<f32>()))
        as *mut f32;
    if temp.is_null() {
        return E_OUTOFMEMORY;
    }

    B = -1.0f32 + 1.0f32 / desc.Width as f32;
    if desc.Width > 1 {
        S = 2.0f32 * (1.0f32 - 1.0f32 / desc.Width as f32) / (desc.Width as f32 - 1.0f32);
    } else {
        S = 0.0f32;
    }

    face = 0;
    while face < 6 {
        let mut map_desc: D3DLOCKED_RECT = core::mem::zeroed();

        hr = IDirect3DCubeTexture9_LockRect(
            texture,
            face as D3DCUBEMAP_FACES,
            0,
            &raw mut map_desc,
            core::ptr::null(),
            D3DLOCK_READONLY,
        );
        if hr < 0 {
            ERR!(
                b"Failed to map texture, hr %#lx.\n\0".as_ptr() as *const core::ffi::c_char,
                hr,
            );
            free(temp as *mut core::ffi::c_void);
            return hr;
        }

        y = 0;
        while y < desc.Height {
            let row: *const BYTE = (map_desc.pBits as *const BYTE)
                .add(y.wrapping_mul(map_desc.Pitch as UINT) as usize);

            x = 0;
            while x < desc.Width {
                let mut diff_solid: f32;
                let mut x_3d: f32;
                let mut y_3d: f32;
                let u: f32 = x as f32 * S + B;
                let v: f32 = y as f32 * S + B;
                let mut colour: d3dx_color = core::mem::zeroed();
                let mut dir: D3DXVECTOR3 = core::mem::zeroed();

                x_3d = (x as f32 * 2.0f32 + 1.0f32) / desc.Width as f32 - 1.0f32;
                y_3d = (y as f32 * 2.0f32 + 1.0f32) / desc.Width as f32 - 1.0f32;

                if face == D3DCUBEMAP_FACE_POSITIVE_X {
                    set_vec3(&raw mut dir, 1.0f32, -y_3d, -x_3d);
                } else if face == D3DCUBEMAP_FACE_NEGATIVE_X {
                    set_vec3(&raw mut dir, -1.0f32, -y_3d, x_3d);
                } else if face == D3DCUBEMAP_FACE_POSITIVE_Y {
                    set_vec3(&raw mut dir, x_3d, 1.0f32, y_3d);
                } else if face == D3DCUBEMAP_FACE_NEGATIVE_Y {
                    set_vec3(&raw mut dir, x_3d, -1.0f32, -y_3d);
                } else if face == D3DCUBEMAP_FACE_POSITIVE_Z {
                    set_vec3(&raw mut dir, x_3d, -y_3d, 1.0f32);
                } else if face == D3DCUBEMAP_FACE_NEGATIVE_Z {
                    set_vec3(&raw mut dir, -x_3d, -y_3d, -1.0f32);
                }

                diff_solid = 4.0f32
                    / ((1.0f32 + u * u + v * v) * sqrtf(1.0f32 + u * u + v * v));
                Wt += diff_solid;

                D3DXVec3Normalize(&raw mut dir, &raw mut dir);
                D3DXSHEvalDirection(temp, order, &raw mut dir);

                format_to_d3dx_color(
                    format,
                    row.add((x as usize).wrapping_mul((*format).block_byte_count as usize)),
                    core::ptr::null(),
                    &raw mut colour,
                );

                i = 0;
                while i < order_square {
                    *red.add(i as usize) +=
                        *temp.add(i as usize) * colour.value.x * diff_solid;
                    if !green.is_null() {
                        *green.add(i as usize) +=
                            *temp.add(i as usize) * colour.value.y * diff_solid;
                    }
                    if !blue.is_null() {
                        *blue.add(i as usize) +=
                            *temp.add(i as usize) * colour.value.z * diff_solid;
                    }
                    i = i.wrapping_add(1);
                }

                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }

        IDirect3DCubeTexture9_UnlockRect(texture, face as D3DCUBEMAP_FACES, 0);
        face = face.wrapping_add(1);
    }

    proj_normal = ((4.0f32 as f64 * M_PI) / Wt as f64) as f32;
    D3DXSHScale(red, order, red, proj_normal);
    if !green.is_null() {
        D3DXSHScale(green, order, green, proj_normal);
    }
    if !blue.is_null() {
        D3DXSHScale(blue, order, blue, proj_normal);
    }

    free(temp as *mut core::ffi::c_void);
    return D3D_OK;
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * Copyright 2009 Tony Wasserka
//  * Copyright 2010 Christian Costa
//  * Copyright 2010 Owen Rudge for CodeWeavers
//  * Copyright 2010 Matteo Bruni for CodeWeavers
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
//  */
//
// #include <assert.h>
// #include "d3dx9_private.h"
//
// WINE_DEFAULT_DEBUG_CHANNEL(d3dx);
//
// static HRESULT get_surface(D3DRESOURCETYPE type, struct IDirect3DBaseTexture9 *tex,
//         int face, UINT level, struct IDirect3DSurface9 **surf)
// {
//     switch (type)
//     {
//         case D3DRTYPE_TEXTURE:
//             return IDirect3DTexture9_GetSurfaceLevel((IDirect3DTexture9*) tex, level, surf);
//         case D3DRTYPE_CUBETEXTURE:
//             return IDirect3DCubeTexture9_GetCubeMapSurface((IDirect3DCubeTexture9*) tex, face, level, surf);
//         default:
//             ERR("Unexpected texture type\n");
//             return E_NOTIMPL;
//     }
// }
//
// HRESULT WINAPI D3DXFilterTexture(IDirect3DBaseTexture9 *texture,
//                                  const PALETTEENTRY *palette,
//                                  UINT srclevel,
//                                  DWORD filter)
// {
//     UINT level;
//     HRESULT hr;
//     D3DRESOURCETYPE type;
//
//     TRACE("texture %p, palette %p, srclevel %u, filter %#lx.\n", texture, palette, srclevel, filter);
//
//     if (!texture)
//         return D3DERR_INVALIDCALL;
//
//     if (filter != D3DX_DEFAULT && FAILED(hr = d3dx_validate_filter(filter)))
//         return hr;
//
//     if (srclevel == D3DX_DEFAULT)
//         srclevel = 0;
//     else if (srclevel >= IDirect3DBaseTexture9_GetLevelCount(texture))
//         return D3DERR_INVALIDCALL;
//
//     switch (type = IDirect3DBaseTexture9_GetType(texture))
//     {
//         case D3DRTYPE_TEXTURE:
//         case D3DRTYPE_CUBETEXTURE:
//         {
//             IDirect3DSurface9 *topsurf, *mipsurf;
//             D3DSURFACE_DESC desc;
//             int i, numfaces;
//
//             if (type == D3DRTYPE_TEXTURE)
//             {
//                 numfaces = 1;
//                 IDirect3DTexture9_GetLevelDesc((IDirect3DTexture9*) texture, srclevel, &desc);
//             }
//             else
//             {
//                 numfaces = 6;
//                 IDirect3DCubeTexture9_GetLevelDesc((IDirect3DCubeTexture9 *)texture, srclevel, &desc);
//             }
//
//             if (filter == D3DX_DEFAULT)
//             {
//                 if (is_pow2(desc.Width) && is_pow2(desc.Height))
//                     filter = D3DX_FILTER_BOX;
//                 else
//                     filter = D3DX_FILTER_BOX | D3DX_FILTER_DITHER;
//             }
//
//             for (i = 0; i < numfaces; i++)
//             {
//                 level = srclevel + 1;
//                 hr = get_surface(type, texture, i, srclevel, &topsurf);
//
//                 if (FAILED(hr))
//                     return D3DERR_INVALIDCALL;
//
//                 while (get_surface(type, texture, i, level, &mipsurf) == D3D_OK)
//                 {
//                     hr = D3DXLoadSurfaceFromSurface(mipsurf, palette, NULL, topsurf, palette, NULL, filter, 0);
//                     IDirect3DSurface9_Release(topsurf);
//                     topsurf = mipsurf;
//
//                     if (FAILED(hr))
//                         break;
//
//                     level++;
//                 }
//
//                 IDirect3DSurface9_Release(topsurf);
//                 if (FAILED(hr))
//                     return hr;
//             }
//
//             return D3D_OK;
//         }
//
//         case D3DRTYPE_VOLUMETEXTURE:
//         {
//             D3DVOLUME_DESC desc;
//             int level, level_count;
//             IDirect3DVolume9 *top_volume, *mip_volume;
//             IDirect3DVolumeTexture9 *volume_texture = (IDirect3DVolumeTexture9*) texture;
//
//             IDirect3DVolumeTexture9_GetLevelDesc(volume_texture, srclevel, &desc);
//
//             if (filter == D3DX_DEFAULT)
//             {
//                 if (is_pow2(desc.Width) && is_pow2(desc.Height) && is_pow2(desc.Depth))
//                     filter = D3DX_FILTER_BOX;
//                 else
//                     filter = D3DX_FILTER_BOX | D3DX_FILTER_DITHER;
//             }
//
//             hr = IDirect3DVolumeTexture9_GetVolumeLevel(volume_texture, srclevel, &top_volume);
//             if (FAILED(hr))
//                 return hr;
//
//             level_count = IDirect3DVolumeTexture9_GetLevelCount(volume_texture);
//             for (level = srclevel + 1; level < level_count; level++)
//             {
//                 IDirect3DVolumeTexture9_GetVolumeLevel(volume_texture, level, &mip_volume);
//                 hr = D3DXLoadVolumeFromVolume(mip_volume, palette, NULL, top_volume, palette, NULL, filter, 0);
//                 IDirect3DVolume9_Release(top_volume);
//                 top_volume = mip_volume;
//
//                 if (FAILED(hr))
//                     break;
//             }
//
//             IDirect3DVolume9_Release(top_volume);
//             if (FAILED(hr))
//                 return hr;
//
//             return D3D_OK;
//         }
//
//         default:
//             return D3DERR_INVALIDCALL;
//     }
// }
//
// static D3DFORMAT get_replacement_format(D3DFORMAT format)
// {
//     static const struct
//     {
//         D3DFORMAT format;
//         D3DFORMAT replacement_format;
//     }
//     replacements[] =
//     {
//         {D3DFMT_L8, D3DFMT_X8R8G8B8},
//         {D3DFMT_A8L8, D3DFMT_A8R8G8B8},
//         {D3DFMT_A4L4, D3DFMT_A4R4G4B4},
//         {D3DFMT_L16, D3DFMT_A16B16G16R16},
//         {D3DFMT_DXT1, D3DFMT_A8R8G8B8},
//         {D3DFMT_DXT2, D3DFMT_A8R8G8B8},
//         {D3DFMT_DXT3, D3DFMT_A8R8G8B8},
//         {D3DFMT_DXT4, D3DFMT_A8R8G8B8},
//         {D3DFMT_DXT5, D3DFMT_A8R8G8B8},
//         {D3DFMT_CxV8U8, D3DFMT_X8L8V8U8},
//     };
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE(replacements); ++i)
//         if (format == replacements[i].format)
//             return replacements[i].replacement_format;
//     return format;
// }
//
// static HRESULT check_texture_requirements(struct IDirect3DDevice9 *device, UINT *width, UINT *height,
//         UINT *miplevels, DWORD usage, D3DFORMAT *format, D3DPOOL pool, D3DRESOURCETYPE resource_type)
// {
//     UINT w = (width && *width) ? *width : 1;
//     UINT h = (height && *height) ? *height : 1;
//     D3DCAPS9 caps;
//     D3DDEVICE_CREATION_PARAMETERS params;
//     IDirect3D9 *d3d = NULL;
//     D3DDISPLAYMODE mode;
//     HRESULT hr;
//     D3DFORMAT usedformat = D3DFMT_UNKNOWN;
//     const struct pixel_format_desc *fmt;
//
//     if (!device)
//         return D3DERR_INVALIDCALL;
//
//     /* usage */
//     if (usage == D3DX_DEFAULT)
//         usage = 0;
//     if (usage & (D3DUSAGE_WRITEONLY | D3DUSAGE_DONOTCLIP | D3DUSAGE_POINTS | D3DUSAGE_RTPATCHES | D3DUSAGE_NPATCHES))
//         return D3DERR_INVALIDCALL;
//
//     /* pool */
//     if ((pool != D3DPOOL_DEFAULT) && (pool != D3DPOOL_MANAGED) && (pool != D3DPOOL_SYSTEMMEM) && (pool != D3DPOOL_SCRATCH))
//         return D3DERR_INVALIDCALL;
//
//     /* format */
//     if (format)
//     {
//         TRACE("Requested format %x\n", *format);
//         usedformat = *format;
//     }
//
//     hr = IDirect3DDevice9_GetDirect3D(device, &d3d);
//
//     if (FAILED(hr))
//         goto cleanup;
//
//     hr = IDirect3DDevice9_GetCreationParameters(device, &params);
//
//     if (FAILED(hr))
//         goto cleanup;
//
//     hr = IDirect3DDevice9_GetDisplayMode(device, 0, &mode);
//
//     if (FAILED(hr))
//         goto cleanup;
//
//     if ((usedformat == D3DFMT_UNKNOWN) || (usedformat == D3DX_DEFAULT))
//         usedformat = D3DFMT_A8R8G8B8;
//
//     fmt = get_format_info(usedformat);
//
//     hr = IDirect3D9_CheckDeviceFormat(d3d, params.AdapterOrdinal, params.DeviceType, mode.Format,
//             usage, resource_type, usedformat);
//     if (FAILED(hr))
//     {
//         BOOL allow_24bits;
//         int bestscore = INT_MIN, i = 0, j;
//         unsigned int channels;
//         const struct pixel_format_desc *curfmt, *bestfmt = NULL;
//
//         TRACE("Requested format is not supported, looking for a fallback.\n");
//
//         if (!fmt)
//         {
//             FIXME("Pixel format %x not handled\n", usedformat);
//             goto cleanup;
//         }
//         fmt = get_format_info(get_replacement_format(usedformat));
//
//         allow_24bits = fmt->bytes_per_pixel == 3;
//         channels = !!fmt->bits[0] + !!fmt->bits[1] + !!fmt->bits[2] + !!fmt->bits[3];
//         usedformat = D3DFMT_UNKNOWN;
//
//         while ((curfmt = get_format_info_idx(i)))
//         {
//             unsigned int curchannels = !!curfmt->bits[0] + !!curfmt->bits[1]
//                     + !!curfmt->bits[2] + !!curfmt->bits[3];
//             D3DFORMAT cur_d3dfmt;
//             int score;
//
//             i++;
//
//             if ((cur_d3dfmt = d3dformat_from_d3dx_pixel_format_id(curfmt->format)) == D3DFMT_UNKNOWN)
//                 continue;
//             if (curchannels < channels)
//                 continue;
//             if (curfmt->bytes_per_pixel == 3 && !allow_24bits)
//                 continue;
//
//             hr = IDirect3D9_CheckDeviceFormat(d3d, params.AdapterOrdinal, params.DeviceType,
//                     mode.Format, usage, resource_type, cur_d3dfmt);
//             if (FAILED(hr))
//                 continue;
//
//             /* This format can be used, let's evaluate it.
//                Weights chosen quite arbitrarily... */
//             score = 512 * (format_types_match(curfmt, fmt));
//             score -= 32 * (curchannels - channels);
//
//             for (j = 0; j < 4; j++)
//             {
//                 int diff = curfmt->bits[j] - fmt->bits[j];
//                 score -= (diff < 0 ? -diff * 8 : diff) * (j == 0 ? 1 : 2);
//             }
//
//             if (score > bestscore)
//             {
//                 bestscore = score;
//                 usedformat = cur_d3dfmt;
//                 bestfmt = curfmt;
//             }
//         }
//         if (!bestfmt)
//         {
//             hr = D3DERR_NOTAVAILABLE;
//             goto cleanup;
//         }
//         fmt = bestfmt;
//         hr = D3D_OK;
//     }
//
//     if (FAILED(IDirect3DDevice9_GetDeviceCaps(device, &caps)))
//         return D3DERR_INVALIDCALL;
//
//     if ((w == D3DX_DEFAULT) && (h == D3DX_DEFAULT))
//         w = h = 256;
//     else if (w == D3DX_DEFAULT)
//         w = (height ? h : 256);
//     else if (h == D3DX_DEFAULT)
//         h = (width ? w : 256);
//
//     assert(!(fmt->block_width & (fmt->block_width - 1)));
//     assert(!(fmt->block_height & (fmt->block_height - 1)));
//     if (w & (fmt->block_width - 1))
//         w = (w + fmt->block_width) & ~(fmt->block_width - 1);
//     if (h & (fmt->block_height - 1))
//         h = (h + fmt->block_height) & ~(fmt->block_height - 1);
//
//     if ((caps.TextureCaps & D3DPTEXTURECAPS_POW2) && (!is_pow2(w)))
//         w = make_pow2(w);
//
//     if (w > caps.MaxTextureWidth)
//         w = caps.MaxTextureWidth;
//
//     if ((caps.TextureCaps & D3DPTEXTURECAPS_POW2) && (!is_pow2(h)))
//         h = make_pow2(h);
//
//     if (h > caps.MaxTextureHeight)
//         h = caps.MaxTextureHeight;
//
//     if (caps.TextureCaps & D3DPTEXTURECAPS_SQUAREONLY)
//     {
//         if (w > h)
//             h = w;
//         else
//             w = h;
//     }
//
//     if (width)
//         *width = w;
//
//     if (height)
//         *height = h;
//
//     if (miplevels && (usage & D3DUSAGE_AUTOGENMIPMAP))
//     {
//         if (*miplevels > 1)
//             *miplevels = 0;
//     }
//     else if (miplevels)
//     {
//         UINT max_mipmaps = 1;
//
//         if (!width && !height)
//             max_mipmaps = 9;    /* number of mipmaps in a 256x256 texture */
//         else
//         {
//             UINT max_dimen = max(w, h);
//
//             while (max_dimen > 1)
//             {
//                 max_dimen >>= 1;
//                 max_mipmaps++;
//             }
//         }
//
//         if (*miplevels == 0 || *miplevels > max_mipmaps)
//             *miplevels = max_mipmaps;
//     }
//
// cleanup:
//
//     if (d3d)
//         IDirect3D9_Release(d3d);
//
//     if (FAILED(hr))
//         return hr;
//
//     if (usedformat == D3DFMT_UNKNOWN)
//     {
//         WARN("Couldn't find a suitable pixel format\n");
//         return D3DERR_NOTAVAILABLE;
//     }
//
//     TRACE("Format chosen: %x\n", usedformat);
//     if (format)
//         *format = usedformat;
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCheckTextureRequirements(struct IDirect3DDevice9 *device, UINT *width, UINT *height,
//         UINT *miplevels, DWORD usage, D3DFORMAT *format, D3DPOOL pool)
// {
//     TRACE("device %p, width %p, height %p, miplevels %p, usage %#lx, format %p, pool %#x.\n",
//             device, width, height, miplevels, usage, format, pool);
//
//     return check_texture_requirements(device, width, height, miplevels, usage, format, pool, D3DRTYPE_TEXTURE);
// }
//
// HRESULT WINAPI D3DXCheckCubeTextureRequirements(struct IDirect3DDevice9 *device, UINT *size,
//         UINT *miplevels, DWORD usage, D3DFORMAT *format, D3DPOOL pool)
// {
//     D3DCAPS9 caps;
//     UINT s = (size && *size) ? *size : 256;
//     HRESULT hr;
//
//     TRACE("device %p, size %p, miplevels %p, usage %#lx, format %p, pool %#x.\n",
//             device, size, miplevels, usage, format, pool);
//
//     if (s == D3DX_DEFAULT)
//         s = 256;
//
//     if (!device || FAILED(IDirect3DDevice9_GetDeviceCaps(device, &caps)))
//         return D3DERR_INVALIDCALL;
//
//     if (!(caps.TextureCaps & D3DPTEXTURECAPS_CUBEMAP))
//         return D3DERR_NOTAVAILABLE;
//
//     if ((caps.TextureCaps & D3DPTEXTURECAPS_CUBEMAP_POW2) && (!is_pow2(s)))
//         s = make_pow2(s);
//
//     hr = check_texture_requirements(device, &s, &s, miplevels, usage, format, pool, D3DRTYPE_CUBETEXTURE);
//
//     if (!(caps.TextureCaps & D3DPTEXTURECAPS_MIPCUBEMAP))
//     {
//         if(miplevels)
//             *miplevels = 1;
//     }
//
//     if (size)
//         *size = s;
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXCheckVolumeTextureRequirements(struct IDirect3DDevice9 *device, UINT *width, UINT *height,
//         UINT *depth, UINT *miplevels, DWORD usage, D3DFORMAT *format, D3DPOOL pool)
// {
//     D3DCAPS9 caps;
//     UINT w = width ? *width : D3DX_DEFAULT;
//     UINT h = height ? *height : D3DX_DEFAULT;
//     UINT d = (depth && *depth) ? *depth : 1;
//     HRESULT hr;
//
//     TRACE("device %p, width %p, height %p, depth %p, miplevels %p, usage %#lx, format %p, pool %#x.\n",
//             device, width, height, depth, miplevels, usage, format, pool);
//
//     if (!device || FAILED(IDirect3DDevice9_GetDeviceCaps(device, &caps)))
//         return D3DERR_INVALIDCALL;
//
//     if (!(caps.TextureCaps & D3DPTEXTURECAPS_VOLUMEMAP))
//         return D3DERR_NOTAVAILABLE;
//
//     hr = check_texture_requirements(device, &w, &h, NULL, usage, format, pool, D3DRTYPE_VOLUMETEXTURE);
//     if (d == D3DX_DEFAULT)
//         d = 1;
//
//     if ((caps.TextureCaps & D3DPTEXTURECAPS_VOLUMEMAP_POW2) &&
//         (!is_pow2(w) || !is_pow2(h) || !is_pow2(d)))
//     {
//         w = make_pow2(w);
//         h = make_pow2(h);
//         d = make_pow2(d);
//     }
//
//     if (w > caps.MaxVolumeExtent)
//         w = caps.MaxVolumeExtent;
//     if (h > caps.MaxVolumeExtent)
//         h = caps.MaxVolumeExtent;
//     if (d > caps.MaxVolumeExtent)
//         d = caps.MaxVolumeExtent;
//
//     if (miplevels)
//     {
//         if (!(caps.TextureCaps & D3DPTEXTURECAPS_MIPVOLUMEMAP))
//             *miplevels = 1;
//         else if ((usage & D3DUSAGE_AUTOGENMIPMAP))
//         {
//             if (*miplevels > 1)
//                 *miplevels = 0;
//         }
//         else
//         {
//             UINT max_mipmaps = 1;
//             UINT max_dimen = max(max(w, h), d);
//
//             while (max_dimen > 1)
//             {
//                 max_dimen >>= 1;
//                 max_mipmaps++;
//             }
//
//             if (*miplevels == 0 || *miplevels > max_mipmaps)
//                 *miplevels = max_mipmaps;
//         }
//     }
//
//     if (width)
//         *width = w;
//     if (height)
//         *height = h;
//     if (depth)
//         *depth = d;
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateTexture(struct IDirect3DDevice9 *device, UINT width, UINT height,
//         UINT miplevels, DWORD usage, D3DFORMAT format, D3DPOOL pool, struct IDirect3DTexture9 **texture)
// {
//     HRESULT hr;
//
//     TRACE("device %p, width %u, height %u, miplevels %u, usage %#lx, format %#x, pool %#x, texture %p.\n",
//             device, width, height, miplevels, usage, format, pool, texture);
//
//     if (!device || !texture)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = D3DXCheckTextureRequirements(device, &width, &height, &miplevels, usage, &format, pool)))
//         return hr;
//
//     return IDirect3DDevice9_CreateTexture(device, width, height, miplevels, usage, format, pool, texture, NULL);
// }
//
// static D3DFORMAT get_alpha_replacement_format(D3DFORMAT format)
// {
//     static const struct
//     {
//         D3DFORMAT orig_format;
//         D3DFORMAT replacement_format;
//     }
//     replacement_formats[] =
//     {
//         {D3DFMT_X8R8G8B8, D3DFMT_A8R8G8B8},
//         {D3DFMT_X1R5G5B5, D3DFMT_A1R5G5B5},
//         {D3DFMT_X4R4G4B4, D3DFMT_A4R4G4B4},
//         {D3DFMT_X8B8G8R8, D3DFMT_A8B8G8R8},
//         {D3DFMT_L8, D3DFMT_A8L8},
//     };
//     unsigned int i;
//
//     for (i = 0; i < ARRAY_SIZE(replacement_formats); ++i)
//         if (replacement_formats[i].orig_format == format)
//             return replacement_formats[i].replacement_format;
//     return format;
// }
//
// static uint32_t d3dx9_get_mip_filter_value(uint32_t mip_filter, uint32_t *skip_levels)
// {
//     uint32_t filter = (mip_filter == D3DX_DEFAULT) ? D3DX_FILTER_BOX : mip_filter & ~D3DX9_FILTER_INVALID_BITS;
//
//     *skip_levels = mip_filter != D3DX_DEFAULT ? mip_filter >> D3DX_SKIP_DDS_MIP_LEVELS_SHIFT : 0;
//     *skip_levels &= D3DX_SKIP_DDS_MIP_LEVELS_MASK;
//     if (!(filter & 0x7) || (filter & 0x7) > D3DX_FILTER_BOX)
//         filter = (filter & 0x007f0000) | D3DX_FILTER_BOX;
//     return filter;
// }
//
// HRESULT WINAPI D3DXCreateTextureFromFileInMemoryEx(struct IDirect3DDevice9 *device, const void *srcdata,
//         UINT srcdatasize, UINT width, UINT height, UINT miplevels, DWORD usage, D3DFORMAT format,
//         D3DPOOL pool, DWORD filter, DWORD mipfilter, D3DCOLOR colorkey, D3DXIMAGE_INFO *srcinfo,
//         PALETTEENTRY *palette, struct IDirect3DTexture9 **texture)
// {
//     const struct pixel_format_desc *src_fmt_desc, *dst_fmt_desc;
//     BOOL dynamic_texture, format_specified = FALSE;
//     uint32_t loaded_miplevels, skip_levels, i;
//     IDirect3DTexture9 *staging_tex, *tex;
//     struct d3dx_image image;
//     D3DXIMAGE_INFO imginfo;
//     D3DCAPS9 caps;
//     HRESULT hr;
//
//     TRACE("device %p, srcdata %p, srcdatasize %u, width %u, height %u, miplevels %u, "
//             "usage %#lx, format %#x, pool %#x, filter %#lx, mipfilter %#lx, colorkey %#lx, "
//             "srcinfo %p, palette %p, texture %p.\n",
//             device, srcdata, srcdatasize, width, height, miplevels, usage, format, pool,
//             filter, mipfilter, colorkey, srcinfo, palette, texture);
//
//     /* check for invalid parameters */
//     if (!device || !texture || !srcdata || !srcdatasize)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     staging_tex = tex = *texture = NULL;
//     mipfilter = d3dx9_get_mip_filter_value(mipfilter, &skip_levels);
//     hr = d3dx_image_init(srcdata, srcdatasize, &image, skip_levels, 0);
//     if (FAILED(hr))
//     {
//         FIXME("Unrecognized file format, returning failure.\n");
//         return hr;
//     }
//
//     if (!d3dximage_info_from_d3dx_image(&imginfo, &image))
//     {
//         hr = D3DXERR_INVALIDDATA;
//         goto err;
//     }
//
//     /* handle default values */
//     if (!width || width == D3DX_DEFAULT_NONPOW2 || width == D3DX_FROM_FILE || width == D3DX_DEFAULT)
//         width = (width == D3DX_DEFAULT) ? make_pow2(imginfo.Width) : imginfo.Width;
//     if (!height || height == D3DX_DEFAULT_NONPOW2 || height == D3DX_FROM_FILE || height == D3DX_DEFAULT)
//         height = (height == D3DX_DEFAULT) ? make_pow2(imginfo.Height) : imginfo.Height;
//
//     format_specified = (format != D3DFMT_UNKNOWN && format != D3DX_DEFAULT);
//     if (format == D3DFMT_FROM_FILE || format == D3DFMT_UNKNOWN || format == D3DX_DEFAULT)
//         format = imginfo.Format;
//     miplevels = (miplevels == D3DX_FROM_FILE) ? imginfo.MipLevels : miplevels;
//
//     /* Fix up texture creation parameters. */
//     hr = D3DXCheckTextureRequirements(device, &width, &height, &miplevels, usage, &format, pool);
//     if (FAILED(hr))
//     {
//         FIXME("Couldn't find suitable texture parameters.\n");
//         goto err;
//     }
//
//     if (colorkey && !format_specified)
//         format = get_alpha_replacement_format(format);
//
//     if (FAILED(IDirect3DDevice9_GetDeviceCaps(device, &caps)))
//     {
//         hr = D3DERR_INVALIDCALL;
//         goto err;
//     }
//
//     /* Create the to-be-filled texture */
//     dynamic_texture = (caps.Caps2 & D3DCAPS2_DYNAMICTEXTURES) && (usage & D3DUSAGE_DYNAMIC);
//     if (pool == D3DPOOL_DEFAULT && !dynamic_texture)
//     {
//         TRACE("Creating staging texture.\n");
//         hr = D3DXCreateTexture(device, width, height, miplevels, 0, format, D3DPOOL_SYSTEMMEM, &staging_tex);
//         tex = staging_tex;
//     }
//     else
//     {
//         hr = D3DXCreateTexture(device, width, height, miplevels, usage, format, pool, &tex);
//     }
//
//     if (FAILED(hr))
//     {
//         FIXME("Texture creation failed.\n");
//         goto err;
//     }
//
//     TRACE("Texture created correctly. Now loading the texture data into it.\n");
//     dst_fmt_desc = get_format_info(format);
//     src_fmt_desc = get_d3dx_pixel_format_info(image.format);
//     loaded_miplevels = min(imginfo.MipLevels, IDirect3DTexture9_GetLevelCount(tex));
//     for (i = 0; i < loaded_miplevels; i++)
//     {
//         struct d3dx_pixels src_pixels, dst_pixels;
//         D3DSURFACE_DESC dst_surface_desc;
//         D3DLOCKED_RECT dst_locked_rect;
//         RECT dst_rect;
//
//         hr = d3dx_image_get_pixels(&image, 0, i, &src_pixels);
//         if (FAILED(hr))
//             break;
//
//         hr = IDirect3DTexture9_LockRect(tex, i, &dst_locked_rect, NULL, 0);
//         if (FAILED(hr))
//             break;
//
//         IDirect3DTexture9_GetLevelDesc(tex, i, &dst_surface_desc);
//         SetRect(&dst_rect, 0, 0, dst_surface_desc.Width, dst_surface_desc.Height);
//         set_d3dx_pixels(&dst_pixels, dst_locked_rect.pBits, dst_locked_rect.Pitch, 0, palette,
//                 dst_surface_desc.Width, dst_surface_desc.Height, 1, &dst_rect);
//
//         hr = d3dx_load_pixels_from_pixels(&dst_pixels, dst_fmt_desc, &src_pixels, src_fmt_desc, filter, colorkey);
//         IDirect3DTexture9_UnlockRect(tex, i);
//         if (FAILED(hr))
//             break;
//     }
//
//     if (FAILED(hr))
//     {
//         FIXME("Texture loading failed.\n");
//         goto err;
//     }
//
//     hr = D3DXFilterTexture((IDirect3DBaseTexture9 *)tex, palette, loaded_miplevels - 1, mipfilter);
//     if (FAILED(hr))
//     {
//         FIXME("Texture filtering failed.\n");
//         goto err;
//     }
//
//     /* Move the data to the actual texture if necessary */
//     if (staging_tex)
//     {
//         hr = D3DXCreateTexture(device, width, height, miplevels, usage, format, pool, texture);
//         if (FAILED(hr))
//             goto err;
//
//         IDirect3DDevice9_UpdateTexture(device, (IDirect3DBaseTexture9 *)staging_tex, (IDirect3DBaseTexture9 *)(*texture));
//         IDirect3DTexture9_Release(staging_tex);
//     }
//     else
//     {
//         *texture = tex;
//     }
//
//     d3dx_image_cleanup(&image);
//     if (srcinfo)
//         *srcinfo = imginfo;
//
//     return hr;
//
// err:
//     d3dx_image_cleanup(&image);
//     if (tex)
//         IDirect3DTexture9_Release(tex);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateTextureFromFileInMemory(struct IDirect3DDevice9 *device,
//         const void *srcdata, UINT srcdatasize, struct IDirect3DTexture9 **texture)
// {
//     TRACE("device %p, srcdata %p, srcdatasize %u, texture %p.\n", device, srcdata, srcdatasize, texture);
//
//     return D3DXCreateTextureFromFileInMemoryEx(device, srcdata, srcdatasize, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN,
//                                                D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, texture);
// }
//
// HRESULT WINAPI D3DXCreateTextureFromFileExW(struct IDirect3DDevice9 *device, const WCHAR *srcfile,
//         UINT width, UINT height, UINT miplevels, DWORD usage, D3DFORMAT format,
//         D3DPOOL pool, DWORD filter, DWORD mipfilter, D3DCOLOR colorkey, D3DXIMAGE_INFO *srcinfo,
//         PALETTEENTRY *palette, struct IDirect3DTexture9 **texture)
// {
//     void *buffer;
//     HRESULT hr;
//     DWORD size;
//
//     TRACE("device %p, srcfile %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, "
//             "pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n",
//             device, debugstr_w(srcfile), width, height, miplevels, usage, format,
//             pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
//
//     if (!srcfile)
//         return D3DERR_INVALIDCALL;
//
//     hr = map_view_of_file(srcfile, &buffer, &size);
//     if (FAILED(hr))
//     {
//         WARN("Failed to open file.\n");
//         return D3DXERR_INVALIDDATA;
//     }
//
//     hr = D3DXCreateTextureFromFileInMemoryEx(device, buffer, size, width, height, miplevels, usage, format, pool,
//         filter, mipfilter, colorkey, srcinfo, palette, texture);
//
//     UnmapViewOfFile(buffer);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateTextureFromFileExA(struct IDirect3DDevice9 *device, const char *srcfile,
//         UINT width, UINT height, UINT miplevels, DWORD usage, D3DFORMAT format,
//         D3DPOOL pool, DWORD filter, DWORD mipfilter, D3DCOLOR colorkey, D3DXIMAGE_INFO *srcinfo,
//         PALETTEENTRY *palette, struct IDirect3DTexture9 **texture)
// {
//     WCHAR *widename;
//     HRESULT hr;
//     DWORD len;
//
//     TRACE("device %p, srcfile %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, "
//             "pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n",
//             device, debugstr_a(srcfile), width, height, miplevels, usage, format,
//             pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
//
//     if (!device || !srcfile || !texture)
//         return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, srcfile, -1, NULL, 0);
//     widename = malloc(len * sizeof(*widename));
//     if (!widename) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, srcfile, -1, widename, len);
//
//     hr = D3DXCreateTextureFromFileExW(device, widename, width, height, miplevels,
//                                       usage, format, pool, filter, mipfilter,
//                                       colorkey, srcinfo, palette, texture);
//
//     free(widename);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateTextureFromFileA(struct IDirect3DDevice9 *device,
//         const char *srcfile, struct IDirect3DTexture9 **texture)
// {
//     TRACE("device %p, srcfile %s, texture %p.\n", device, debugstr_a(srcfile), texture);
//
//     return D3DXCreateTextureFromFileExA(device, srcfile, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN,
//                                         D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, texture);
// }
//
// HRESULT WINAPI D3DXCreateTextureFromFileW(struct IDirect3DDevice9 *device,
//         const WCHAR *srcfile, struct IDirect3DTexture9 **texture)
// {
//     TRACE("device %p, srcfile %s, texture %p.\n", device, debugstr_w(srcfile), texture);
//
//     return D3DXCreateTextureFromFileExW(device, srcfile, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN,
//                                         D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, texture);
// }
//
//
// HRESULT WINAPI D3DXCreateTextureFromResourceA(struct IDirect3DDevice9 *device,
//         HMODULE srcmodule, const char *resource, struct IDirect3DTexture9 **texture)
// {
//     TRACE("device %p, srcmodule %p, resource %s, texture %p.\n",
//             device, srcmodule, debugstr_a(resource), texture);
//
//     return D3DXCreateTextureFromResourceExA(device, srcmodule, resource, D3DX_DEFAULT, D3DX_DEFAULT,
//             D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL,
//             NULL, texture);
// }
//
// HRESULT WINAPI D3DXCreateTextureFromResourceW(struct IDirect3DDevice9 *device,
//         HMODULE srcmodule, const WCHAR *resource, struct IDirect3DTexture9 **texture)
// {
//     TRACE("device %p, srcmodule %p, resource %s, texture %p.\n",
//             device, srcmodule, debugstr_w(resource), texture);
//
//     return D3DXCreateTextureFromResourceExW(device, srcmodule, resource, D3DX_DEFAULT, D3DX_DEFAULT,
//             D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL,
//             NULL, texture);
// }
//
// HRESULT WINAPI D3DXCreateTextureFromResourceExA(struct IDirect3DDevice9 *device, HMODULE srcmodule,
//         const char *resource, UINT width, UINT height, UINT miplevels, DWORD usage, D3DFORMAT format,
//         D3DPOOL pool, DWORD filter, DWORD mipfilter, D3DCOLOR colorkey, D3DXIMAGE_INFO *srcinfo,
//         PALETTEENTRY *palette, struct IDirect3DTexture9 **texture)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("device %p, srcmodule %p, resource %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, "
//             "pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n",
//             device, srcmodule, debugstr_a(resource), width, height, miplevels, usage, format,
//             pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
//
//     if (!device || !texture)
//         return D3DERR_INVALIDCALL;
//
//     if (!(resinfo = FindResourceA(srcmodule, resource, (const char *)RT_RCDATA))
//             /* Try loading the resource as bitmap data (which is in DIB format D3DXIFF_DIB) */
//             && !(resinfo = FindResourceA(srcmodule, resource, (const char *)RT_BITMAP)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(srcmodule, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXCreateTextureFromFileInMemoryEx(device, buffer, size, width, height, miplevels,
//             usage, format, pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
// }
//
// HRESULT WINAPI D3DXCreateTextureFromResourceExW(struct IDirect3DDevice9 *device, HMODULE srcmodule,
//         const WCHAR *resource, UINT width, UINT height, UINT miplevels, DWORD usage, D3DFORMAT format,
//         D3DPOOL pool, DWORD filter, DWORD mipfilter, D3DCOLOR colorkey, D3DXIMAGE_INFO *srcinfo,
//         PALETTEENTRY *palette, struct IDirect3DTexture9 **texture)
// {
//     HRSRC resinfo;
//     void *buffer;
//     DWORD size;
//
//     TRACE("device %p, srcmodule %p, resource %s, width %u, height %u, miplevels %u, usage %#lx, format %#x, "
//             "pool %#x, filter %#lx, mipfilter %#lx, colorkey 0x%08lx, srcinfo %p, palette %p, texture %p.\n",
//             device, srcmodule, debugstr_w(resource), width, height, miplevels, usage, format,
//             pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
//
//     if (!device || !texture)
//         return D3DERR_INVALIDCALL;
//
//     if (!(resinfo = FindResourceW(srcmodule, resource, (const WCHAR *)RT_RCDATA))
//             /* Try loading the resource as bitmap data (which is in DIB format D3DXIFF_DIB) */
//             && !(resinfo = FindResourceW(srcmodule, resource, (const WCHAR *)RT_BITMAP)))
//         return D3DXERR_INVALIDDATA;
//
//     if (FAILED(load_resource_into_memory(srcmodule, resinfo, &buffer, &size)))
//         return D3DXERR_INVALIDDATA;
//
//     return D3DXCreateTextureFromFileInMemoryEx(device, buffer, size, width, height, miplevels,
//             usage, format, pool, filter, mipfilter, colorkey, srcinfo, palette, texture);
// }
//
// HRESULT WINAPI D3DXCreateCubeTexture(struct IDirect3DDevice9 *device, UINT size, UINT miplevels,
//         DWORD usage, D3DFORMAT format, D3DPOOL pool, struct IDirect3DCubeTexture9 **texture)
// {
//     HRESULT hr;
//
//     TRACE("device %p, size %u, miplevels %u, usage %#lx, format %#x, pool %#x, texture %p.\n",
//             device, size, miplevels, usage, format, pool, texture);
//
//     if (!device || !texture)
//         return D3DERR_INVALIDCALL;
//
//     hr = D3DXCheckCubeTextureRequirements(device, &size, &miplevels, usage, &format, pool);
//
//     if (FAILED(hr))
//     {
//         TRACE("D3DXCheckCubeTextureRequirements failed\n");
//         return hr;
//     }
//
//     return IDirect3DDevice9_CreateCubeTexture(device, size, miplevels, usage, format, pool, texture, NULL);
// }
//
// HRESULT WINAPI D3DXCreateCubeTextureFromFileInMemory(struct IDirect3DDevice9 *device,
//         const void *data, UINT datasize, struct IDirect3DCubeTexture9 **texture)
// {
//     TRACE("device %p, data %p, datasize %u, texture %p.\n", device, data, datasize, texture);
//
//     return D3DXCreateCubeTextureFromFileInMemoryEx(device, data, datasize, D3DX_DEFAULT, D3DX_DEFAULT,
//         0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, texture);
// }
//
// HRESULT WINAPI D3DXCreateVolumeTexture(struct IDirect3DDevice9 *device, UINT width, UINT height, UINT depth,
//         UINT miplevels, DWORD usage, D3DFORMAT format, D3DPOOL pool, struct IDirect3DVolumeTexture9 **texture)
// {
//     HRESULT hr;
//
//     TRACE("device %p, width %u, height %u, depth %u, miplevels %u, usage %#lx, format %#x, pool %#x, texture %p.\n",
//             device, width, height, depth, miplevels, usage, format, pool, texture);
//
//     if (!device || !texture)
//         return D3DERR_INVALIDCALL;
//
//     hr = D3DXCheckVolumeTextureRequirements(device, &width, &height, &depth,
//                                             &miplevels, usage, &format, pool);
//
//     if (FAILED(hr))
//     {
//         TRACE("D3DXCheckVolumeTextureRequirements failed\n");
//         return hr;
//     }
//
//     return IDirect3DDevice9_CreateVolumeTexture(device, width, height, depth, miplevels,
//                                                 usage, format, pool, texture, NULL);
// }
//
// HRESULT WINAPI D3DXCreateVolumeTextureFromFileA(IDirect3DDevice9 *device,
//                                                 const char *filename,
//                                                 IDirect3DVolumeTexture9 **volume_texture)
// {
//     int len;
//     HRESULT hr;
//     void *data;
//     DWORD data_size;
//     WCHAR *filenameW;
//
//     TRACE("device %p, filename %s, volume_texture %p.\n", device, debugstr_a(filename), volume_texture);
//
//     if (!filename) return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filenameW = malloc(len * sizeof(WCHAR));
//     if (!filenameW) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filenameW, len);
//
//     hr = map_view_of_file(filenameW, &data, &data_size);
//     free(filenameW);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     hr = D3DXCreateVolumeTextureFromFileInMemoryEx(device, data, data_size, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT,
//             D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, volume_texture);
//
//     UnmapViewOfFile(data);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateVolumeTextureFromFileW(IDirect3DDevice9 *device,
//                                                 const WCHAR *filename,
//                                                 IDirect3DVolumeTexture9 **volume_texture)
// {
//     HRESULT hr;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, filename %s, volume_texture %p.\n", device, debugstr_w(filename), volume_texture);
//
//     if (!filename) return D3DERR_INVALIDCALL;
//
//     hr = map_view_of_file(filename, &data, &data_size);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     hr = D3DXCreateVolumeTextureFromFileInMemoryEx(device, data, data_size, D3DX_DEFAULT, D3DX_DEFAULT, D3DX_DEFAULT,
//             D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, volume_texture);
//
//     UnmapViewOfFile(data);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateVolumeTextureFromFileExA(IDirect3DDevice9 *device,
//                                                   const char *filename,
//                                                   UINT width,
//                                                   UINT height,
//                                                   UINT depth,
//                                                   UINT mip_levels,
//                                                   DWORD usage,
//                                                   D3DFORMAT format,
//                                                   D3DPOOL pool,
//                                                   DWORD filter,
//                                                   DWORD mip_filter,
//                                                   D3DCOLOR color_key,
//                                                   D3DXIMAGE_INFO *src_info,
//                                                   PALETTEENTRY *palette,
//                                                   IDirect3DVolumeTexture9 **volume_texture)
// {
//     int len;
//     HRESULT hr;
//     WCHAR *filenameW;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, filename %s, width %u, height %u, depth %u, mip_levels %u, usage %#lx, "
//             "format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, src_info %p, "
//             "palette %p, volume_texture %p.\n",
//             device, debugstr_a(filename), width, height, depth, mip_levels, usage,
//             format, pool, filter, mip_filter, color_key, src_info, palette, volume_texture);
//
//     if (!filename) return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, filename, -1, NULL, 0);
//     filenameW = malloc(len * sizeof(WCHAR));
//     if (!filenameW) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, filename, -1, filenameW, len);
//
//     hr = map_view_of_file(filenameW, &data, &data_size);
//     free(filenameW);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     hr = D3DXCreateVolumeTextureFromFileInMemoryEx(device, data, data_size, width, height, depth,
//             mip_levels, usage, format, pool, filter, mip_filter, color_key, src_info, palette,
//             volume_texture);
//
//     UnmapViewOfFile(data);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateVolumeTextureFromFileExW(IDirect3DDevice9 *device,
//                                                   const WCHAR *filename,
//                                                   UINT width,
//                                                   UINT height,
//                                                   UINT depth,
//                                                   UINT mip_levels,
//                                                   DWORD usage,
//                                                   D3DFORMAT format,
//                                                   D3DPOOL pool,
//                                                   DWORD filter,
//                                                   DWORD mip_filter,
//                                                   D3DCOLOR color_key,
//                                                   D3DXIMAGE_INFO *src_info,
//                                                   PALETTEENTRY *palette,
//                                                   IDirect3DVolumeTexture9 **volume_texture)
// {
//     HRESULT hr;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, filename %s, width %u, height %u, depth %u, mip_levels %u, usage %#lx, "
//             "format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, src_info %p, "
//             "palette %p, volume_texture %p.\n",
//             device, debugstr_w(filename), width, height, depth, mip_levels, usage,
//             format, pool, filter, mip_filter, color_key, src_info, palette, volume_texture);
//
//     if (!filename) return D3DERR_INVALIDCALL;
//
//     hr = map_view_of_file(filename, &data, &data_size);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     hr = D3DXCreateVolumeTextureFromFileInMemoryEx(device, data, data_size, width, height, depth,
//             mip_levels, usage, format, pool, filter, mip_filter, color_key, src_info, palette,
//             volume_texture);
//
//     UnmapViewOfFile(data);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateVolumeTextureFromFileInMemory(IDirect3DDevice9 *device,
//                                                        const void *data,
//                                                        UINT data_size,
//                                                        IDirect3DVolumeTexture9 **volume_texture)
// {
//     TRACE("device %p, data %p, data_size %u, volume_texture %p.\n", device, data, data_size, volume_texture);
//
//     return D3DXCreateVolumeTextureFromFileInMemoryEx(device, data, data_size, D3DX_DEFAULT, D3DX_DEFAULT,
//         D3DX_DEFAULT, D3DX_DEFAULT, 0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT,
//         0, NULL, NULL, volume_texture);
// }
//
// HRESULT WINAPI D3DXCreateVolumeTextureFromFileInMemoryEx(IDirect3DDevice9 *device, const void *data,
//         UINT data_size, UINT width, UINT height, UINT depth, UINT mip_levels, DWORD usage,
//         D3DFORMAT format, D3DPOOL pool, DWORD filter, DWORD mip_filter, D3DCOLOR color_key,
//         D3DXIMAGE_INFO *info, PALETTEENTRY *palette, IDirect3DVolumeTexture9 **volume_texture)
// {
//     HRESULT hr;
//     D3DCAPS9 caps;
//     struct d3dx_image image;
//     D3DXIMAGE_INFO image_info;
//     uint32_t loaded_miplevels, skip_levels, i;
//     IDirect3DVolumeTexture9 *tex, *staging_tex;
//     BOOL dynamic_texture, format_specified = FALSE;
//     const struct pixel_format_desc *src_fmt_desc, *dst_fmt_desc;
//
//     TRACE("device %p, data %p, data_size %u, width %u, height %u, depth %u, mip_levels %u, "
//             "usage %#lx, format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, "
//             "info %p, palette %p, volume_texture %p.\n",
//             device, data, data_size, width, height, depth, mip_levels, usage, format, pool,
//             filter, mip_filter, color_key, info, palette, volume_texture);
//
//     if (!device || !data || !data_size || !volume_texture)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     staging_tex = tex = *volume_texture = NULL;
//     mip_filter = d3dx9_get_mip_filter_value(mip_filter, &skip_levels);
//     hr = d3dx_image_init(data, data_size, &image, skip_levels, 0);
//     if (FAILED(hr))
//     {
//         FIXME("Unrecognized file format, returning failure.\n");
//         return hr;
//     }
//
//     if (!d3dximage_info_from_d3dx_image(&image_info, &image))
//     {
//         hr = D3DXERR_INVALIDDATA;
//         goto err;
//     }
//
//     /* Handle default values. */
//     if (!width || width == D3DX_DEFAULT_NONPOW2 || width == D3DX_FROM_FILE || width == D3DX_DEFAULT)
//         width = (width == D3DX_DEFAULT) ? make_pow2(image_info.Width) : image_info.Width;
//     if (!height || height == D3DX_DEFAULT_NONPOW2 || height == D3DX_FROM_FILE || height == D3DX_DEFAULT)
//         height = (height == D3DX_DEFAULT) ? make_pow2(image_info.Height) : image_info.Height;
//     if (!depth || depth == D3DX_DEFAULT_NONPOW2 || depth == D3DX_FROM_FILE || depth == D3DX_DEFAULT)
//         depth = (depth == D3DX_DEFAULT) ? make_pow2(image_info.Depth) : image_info.Depth;
//
//     format_specified = (format != D3DFMT_UNKNOWN && format != D3DX_DEFAULT);
//     if (format == D3DFMT_FROM_FILE || format == D3DFMT_UNKNOWN || format == D3DX_DEFAULT)
//          format = image_info.Format;
//     mip_levels = (mip_levels == D3DX_FROM_FILE) ? image_info.MipLevels : mip_levels;
//
//     hr = D3DXCheckVolumeTextureRequirements(device, &width, &height, &depth, &mip_levels, usage, &format, pool);
//     if (FAILED(hr))
//     {
//         FIXME("Couldn't find suitable texture parameters.\n");
//         goto err;
//     }
//
//     if (color_key && !format_specified)
//         format = get_alpha_replacement_format(format);
//
//     hr = IDirect3DDevice9_GetDeviceCaps(device, &caps);
//     if (FAILED(hr))
//     {
//         hr = D3DERR_INVALIDCALL;
//         goto err;
//     }
//
//     dynamic_texture = (caps.Caps2 & D3DCAPS2_DYNAMICTEXTURES) && (usage & D3DUSAGE_DYNAMIC);
//     if (pool == D3DPOOL_DEFAULT && !dynamic_texture)
//     {
//         TRACE("Creating staging texture.\n");
//         hr = D3DXCreateVolumeTexture(device, width, height, depth, mip_levels, 0, format, D3DPOOL_SYSTEMMEM, &staging_tex);
//         tex = staging_tex;
//     }
//     else
//     {
//         hr = D3DXCreateVolumeTexture(device, width, height, depth, mip_levels, usage, format, pool, &tex);
//     }
//
//     if (FAILED(hr))
//     {
//         FIXME("Texture creation failed.\n");
//         goto err;
//     }
//
//     TRACE("Texture created correctly. Now loading the texture data into it.\n");
//     dst_fmt_desc = get_format_info(format);
//     src_fmt_desc = get_d3dx_pixel_format_info(image.format);
//     loaded_miplevels = min(image_info.MipLevels, IDirect3DVolumeTexture9_GetLevelCount(tex));
//     for (i = 0; i < loaded_miplevels; i++)
//     {
//         struct d3dx_pixels src_pixels, dst_pixels;
//         D3DVOLUME_DESC dst_volume_desc;
//         D3DLOCKED_BOX dst_locked_box;
//         RECT dst_rect;
//
//         hr = d3dx_image_get_pixels(&image, 0, i, &src_pixels);
//         if (FAILED(hr))
//             break;
//
//         hr = IDirect3DVolumeTexture9_LockBox(tex, i, &dst_locked_box, NULL, 0);
//         if (FAILED(hr))
//             break;
//
//         IDirect3DVolumeTexture9_GetLevelDesc(tex, i, &dst_volume_desc);
//         SetRect(&dst_rect, 0, 0, dst_volume_desc.Width, dst_volume_desc.Height);
//         set_d3dx_pixels(&dst_pixels, dst_locked_box.pBits, dst_locked_box.RowPitch, dst_locked_box.SlicePitch, palette,
//                 dst_volume_desc.Width, dst_volume_desc.Height, dst_volume_desc.Depth, &dst_rect);
//
//         hr = d3dx_load_pixels_from_pixels(&dst_pixels, dst_fmt_desc, &src_pixels, src_fmt_desc, filter, color_key);
//         IDirect3DVolumeTexture9_UnlockBox(tex, i);
//         if (FAILED(hr))
//             break;
//     }
//
//     if (FAILED(hr))
//     {
//         FIXME("Texture loading failed.\n");
//         goto err;
//     }
//
//     hr = D3DXFilterTexture((IDirect3DBaseTexture9 *)tex, palette, loaded_miplevels - 1, mip_filter);
//     if (FAILED(hr))
//     {
//         FIXME("Texture filtering failed.\n");
//         goto err;
//     }
//
//     /* Move the data to the actual texture if necessary. */
//     if (staging_tex)
//     {
//         hr = D3DXCreateVolumeTexture(device, width, height, depth, mip_levels, usage, format, pool, volume_texture);
//         if (FAILED(hr))
//             goto err;
//
//         IDirect3DDevice9_UpdateTexture(device, (IDirect3DBaseTexture9 *)staging_tex, (IDirect3DBaseTexture9 *)(*volume_texture));
//         IDirect3DVolumeTexture9_Release(staging_tex);
//     }
//     else
//     {
//         *volume_texture = tex;
//     }
//
//     d3dx_image_cleanup(&image);
//     if (info)
//         *info = image_info;
//
//     return hr;
//
// err:
//     d3dx_image_cleanup(&image);
//     if (tex)
//         IDirect3DVolumeTexture9_Release(tex);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXFillTexture(struct IDirect3DTexture9 *texture, LPD3DXFILL2D function, void *funcdata)
// {
//     IDirect3DSurface9 *surface, *temp_surface;
//     DWORD miplevels;
//     DWORD m, x, y;
//     D3DSURFACE_DESC desc;
//     D3DLOCKED_RECT lock_rect;
//     D3DXVECTOR4 value;
//     D3DXVECTOR2 coord, size;
//     const struct pixel_format_desc *format;
//     BYTE *data;
//     HRESULT hr;
//
//     TRACE("texture %p, function %p, funcdata %p.\n", texture, function, funcdata);
//
//     if (!texture || !function)
//         return D3DERR_INVALIDCALL;
//
//     miplevels = IDirect3DTexture9_GetLevelCount(texture);
//
//     for (m = 0; m < miplevels; m++)
//     {
//         if (FAILED(hr = IDirect3DTexture9_GetLevelDesc(texture, m, &desc)))
//             return hr;
//
//         format = get_format_info(desc.Format);
//         if (is_unknown_format(format) || is_index_format(format) || is_compressed_format(format))
//         {
//             FIXME("Unsupported texture format %#x.\n", desc.Format);
//             return D3DERR_INVALIDCALL;
//         }
//
//         if (FAILED(hr = IDirect3DTexture9_GetSurfaceLevel(texture, m, &surface)))
//             return hr;
//         if (FAILED(hr = lock_surface(surface, NULL, &lock_rect, &temp_surface, TRUE)))
//         {
//             IDirect3DSurface9_Release(surface);
//             return hr;
//         }
//
//         size.x = 1.0f / desc.Width;
//         size.y = 1.0f / desc.Height;
//
//         data = lock_rect.pBits;
//
//         for (y = 0; y < desc.Height; y++)
//         {
//             /* The callback function expects the coordinates of the center
//                of the texel */
//             coord.y = (y + 0.5f) / desc.Height;
//
//             for (x = 0; x < desc.Width; x++)
//             {
//                 BYTE *dst = data + y * lock_rect.Pitch + x * format->bytes_per_pixel;
//                 struct d3dx_color color;
//
//                 coord.x = (x + 0.5f) / desc.Width;
//
//                 function(&value, &coord, &size, funcdata);
//
//                 set_d3dx_color(&color, (const struct vec4 *)&value, RANGE_FULL, RANGE_FULL);
//                 format_from_d3dx_color(format, &color, dst);
//             }
//         }
//         if (FAILED(hr = unlock_surface(surface, NULL, temp_surface, TRUE)))
//         {
//             IDirect3DSurface9_Release(surface);
//             return hr;
//         }
//         IDirect3DSurface9_Release(surface);
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXCreateCubeTextureFromFileInMemoryEx(IDirect3DDevice9 *device, const void *src_data,
//         UINT src_data_size, UINT size, UINT mip_levels, DWORD usage, D3DFORMAT format, D3DPOOL pool,
//         DWORD filter, DWORD mip_filter, D3DCOLOR color_key, D3DXIMAGE_INFO *src_info,
//         PALETTEENTRY *palette, IDirect3DCubeTexture9 **cube_texture)
// {
//     const struct pixel_format_desc *src_fmt_desc, *dst_fmt_desc;
//     BOOL dynamic_texture, format_specified = FALSE;
//     uint32_t loaded_miplevels, skip_levels, i;
//     IDirect3DCubeTexture9 *tex, *staging_tex;
//     struct d3dx_image image;
//     D3DXIMAGE_INFO img_info;
//     D3DCAPS9 caps;
//     HRESULT hr;
//
//     TRACE("device %p, src_data %p, src_data_size %u, size %u, mip_levels %u, usage %#lx, "
//             "format %#x, pool %#x, filter %#lx, mip_filter %#lx, color_key 0x%08lx, src_info %p, "
//             "palette %p, cube_texture %p.\n",
//             device, src_data, src_data_size, size, mip_levels, usage, format, pool, filter,
//             mip_filter, color_key, src_info, palette, cube_texture);
//
//     if (!device || !cube_texture || !src_data || !src_data_size)
//         return D3DERR_INVALIDCALL;
//
//     if (FAILED(hr = d3dx9_handle_load_filter(&filter)))
//         return hr;
//
//     staging_tex = tex = *cube_texture = NULL;
//     mip_filter = d3dx9_get_mip_filter_value(mip_filter, &skip_levels);
//     hr = d3dx_image_init(src_data, src_data_size, &image, skip_levels, 0);
//     if (FAILED(hr))
//     {
//         FIXME("Unrecognized file format, returning failure.\n");
//         return hr;
//     }
//
//     if (!d3dximage_info_from_d3dx_image(&img_info, &image))
//     {
//         hr = D3DXERR_INVALIDDATA;
//         goto err;
//     }
//
//     if (img_info.ResourceType != D3DRTYPE_CUBETEXTURE)
//     {
//         hr = E_FAIL;
//         goto err;
//     }
//
//     /* Handle default values. */
//     if (!size || size == D3DX_DEFAULT_NONPOW2 || size == D3DX_FROM_FILE)
//         size = max(img_info.Width, img_info.Height);
//     else if (size == D3DX_DEFAULT)
//         size = make_pow2(max(img_info.Width, img_info.Height));
//
//     format_specified = (format != D3DFMT_UNKNOWN && format != D3DX_DEFAULT);
//     if (format == D3DFMT_FROM_FILE || format == D3DFMT_UNKNOWN || format == D3DX_DEFAULT)
//         format = img_info.Format;
//     mip_levels = (mip_levels == D3DX_FROM_FILE) ? img_info.MipLevels : mip_levels;
//
//     hr = D3DXCheckCubeTextureRequirements(device, &size, &mip_levels, usage, &format, pool);
//     if (FAILED(hr))
//     {
//         FIXME("Couldn't find suitable texture parameters.\n");
//         goto err;
//     }
//
//     if (color_key && !format_specified)
//         format = get_alpha_replacement_format(format);
//
//     hr = IDirect3DDevice9_GetDeviceCaps(device, &caps);
//     if (FAILED(hr))
//     {
//         hr = D3DERR_INVALIDCALL;
//         goto err;
//     }
//
//     dynamic_texture = (caps.Caps2 & D3DCAPS2_DYNAMICTEXTURES) && (usage & D3DUSAGE_DYNAMIC);
//     if (pool == D3DPOOL_DEFAULT && !dynamic_texture)
//     {
//         TRACE("Creating staging texture.\n");
//         hr = D3DXCreateCubeTexture(device, size, mip_levels, 0, format, D3DPOOL_SYSTEMMEM, &staging_tex);
//         tex = staging_tex;
//     }
//     else
//     {
//         hr = D3DXCreateCubeTexture(device, size, mip_levels, usage, format, pool, &tex);
//     }
//
//     if (FAILED(hr))
//     {
//         FIXME("Texture creation failed.\n");
//         goto err;
//     }
//
//     TRACE("Texture created correctly. Now loading the texture data into it.\n");
//     dst_fmt_desc = get_format_info(format);
//     src_fmt_desc = get_d3dx_pixel_format_info(image.format);
//     loaded_miplevels = min(img_info.MipLevels, IDirect3DCubeTexture9_GetLevelCount(tex));
//     for (i = 0; i < loaded_miplevels; ++i)
//     {
//         struct d3dx_pixels src_pixels, dst_pixels;
//         D3DSURFACE_DESC dst_surface_desc;
//         D3DLOCKED_RECT dst_locked_rect;
//         RECT dst_rect;
//         uint32_t face;
//
//         IDirect3DCubeTexture9_GetLevelDesc(tex, i, &dst_surface_desc);
//         SetRect(&dst_rect, 0, 0, dst_surface_desc.Width, dst_surface_desc.Height);
//         for (face = D3DCUBEMAP_FACE_POSITIVE_X; face <= D3DCUBEMAP_FACE_NEGATIVE_Z; ++face)
//         {
//             hr = d3dx_image_get_pixels(&image, face, i, &src_pixels);
//             if (FAILED(hr))
//                 break;
//
//             hr = IDirect3DCubeTexture9_LockRect(tex, face, i, &dst_locked_rect, NULL, 0);
//             if (FAILED(hr))
//                 break;
//
//             set_d3dx_pixels(&dst_pixels, dst_locked_rect.pBits, dst_locked_rect.Pitch, 0, palette,
//                     dst_surface_desc.Width, dst_surface_desc.Height, 1, &dst_rect);
//
//             hr = d3dx_load_pixels_from_pixels(&dst_pixels, dst_fmt_desc, &src_pixels, src_fmt_desc, filter, color_key);
//             IDirect3DCubeTexture9_UnlockRect(tex, face, i);
//             if (FAILED(hr))
//                 break;
//         }
//
//         if (FAILED(hr))
//             break;
//     }
//
//     if (FAILED(hr))
//     {
//         FIXME("Texture loading failed.\n");
//         goto err;
//     }
//
//     hr = D3DXFilterTexture((IDirect3DBaseTexture9*) tex, palette, loaded_miplevels - 1, mip_filter);
//     if (FAILED(hr))
//     {
//         FIXME("Texture filtering failed.\n");
//         goto err;
//     }
//
//     if (staging_tex)
//     {
//         hr = D3DXCreateCubeTexture(device, size, mip_levels, usage, format, pool, cube_texture);
//         if (FAILED(hr))
//             goto err;
//
//         IDirect3DDevice9_UpdateTexture(device, (IDirect3DBaseTexture9 *)staging_tex, (IDirect3DBaseTexture9 *)(*cube_texture));
//         IDirect3DCubeTexture9_Release(staging_tex);
//     }
//     else
//     {
//         *cube_texture = tex;
//     }
//
//     d3dx_image_cleanup(&image);
//     if (src_info)
//         *src_info = img_info;
//
//     return hr;
//
// err:
//     d3dx_image_cleanup(&image);
//     if (tex)
//         IDirect3DCubeTexture9_Release(tex);
//
//     return hr;
// }
//
//
// HRESULT WINAPI D3DXCreateCubeTextureFromFileA(IDirect3DDevice9 *device,
//                                               const char *src_filename,
//                                               IDirect3DCubeTexture9 **cube_texture)
// {
//     int len;
//     HRESULT hr;
//     WCHAR *filename;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, src_filename %s, cube_texture %p.\n", device, wine_dbgstr_a(src_filename), cube_texture);
//
//     if (!src_filename) return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, src_filename, -1, NULL, 0);
//     filename = malloc(len * sizeof(WCHAR));
//     if (!filename) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, src_filename, -1, filename, len);
//
//     hr = map_view_of_file(filename, &data, &data_size);
//     if (FAILED(hr))
//     {
//         free(filename);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     hr = D3DXCreateCubeTextureFromFileInMemoryEx(device, data, data_size, D3DX_DEFAULT, D3DX_DEFAULT,
//         0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, cube_texture);
//
//     UnmapViewOfFile(data);
//     free(filename);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateCubeTextureFromFileW(IDirect3DDevice9 *device,
//                                               const WCHAR *src_filename,
//                                               IDirect3DCubeTexture9 **cube_texture)
// {
//     HRESULT hr;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, src_filename %s, cube_texture %p.\n", device, wine_dbgstr_w(src_filename), cube_texture);
//
//     hr = map_view_of_file(src_filename, &data, &data_size);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     hr = D3DXCreateCubeTextureFromFileInMemoryEx(device, data, data_size, D3DX_DEFAULT, D3DX_DEFAULT,
//         0, D3DFMT_UNKNOWN, D3DPOOL_MANAGED, D3DX_DEFAULT, D3DX_DEFAULT, 0, NULL, NULL, cube_texture);
//
//     UnmapViewOfFile(data);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateCubeTextureFromFileExA(IDirect3DDevice9 *device, const char *src_filename,
//         UINT size, UINT mip_levels, DWORD usage, D3DFORMAT format, D3DPOOL pool, DWORD filter,
//         DWORD mip_filter, D3DCOLOR color_key, D3DXIMAGE_INFO *image_info, PALETTEENTRY *palette,
//         IDirect3DCubeTexture9 **cube_texture)
// {
//     int len;
//     HRESULT hr;
//     WCHAR *filename;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, src_filename %s, size %u, mip_levels %u, usage %#lx, format %#x, pool %#x, "
//             "filter %#lx, mip_filter %#lx, color_key 0x%08lx, image_info %p, palette %p, cube_texture %p.\n",
//             device, wine_dbgstr_a(src_filename), size, mip_levels, usage, format, pool,
//             filter, mip_filter, color_key, image_info, palette, cube_texture);
//
//     if (!src_filename) return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, src_filename, -1, NULL, 0);
//     filename = malloc(len * sizeof(WCHAR));
//     if (!filename) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, src_filename, -1, filename, len);
//
//     hr = map_view_of_file(filename, &data, &data_size);
//     if (FAILED(hr))
//     {
//         free(filename);
//         return D3DXERR_INVALIDDATA;
//     }
//
//     hr = D3DXCreateCubeTextureFromFileInMemoryEx(device, data, data_size, size, mip_levels,
//         usage, format, pool, filter, mip_filter, color_key, image_info, palette, cube_texture);
//
//     UnmapViewOfFile(data);
//     free(filename);
//     return hr;
// }
//
// HRESULT WINAPI D3DXCreateCubeTextureFromFileExW(IDirect3DDevice9 *device, const WCHAR *src_filename,
//         UINT size, UINT mip_levels, DWORD usage, D3DFORMAT format, D3DPOOL pool, DWORD filter,
//         DWORD mip_filter, D3DCOLOR color_key, D3DXIMAGE_INFO *image_info, PALETTEENTRY *palette,
//         IDirect3DCubeTexture9 **cube_texture)
// {
//     HRESULT hr;
//     void *data;
//     DWORD data_size;
//
//     TRACE("device %p, src_filename %s, size %u, mip_levels %u, usage %#lx, format %#x, pool %#x, "
//             "filter %#lx, mip_filter %#lx, color_key 0x%08lx, image_info %p, palette %p, cube_texture %p.\n",
//             device, wine_dbgstr_w(src_filename), size, mip_levels, usage, format,
//             pool, filter, mip_filter, color_key, image_info, palette, cube_texture);
//
//     hr = map_view_of_file(src_filename, &data, &data_size);
//     if (FAILED(hr)) return D3DXERR_INVALIDDATA;
//
//     hr = D3DXCreateCubeTextureFromFileInMemoryEx(device, data, data_size, size, mip_levels,
//         usage, format, pool, filter, mip_filter, color_key, image_info, palette, cube_texture);
//
//     UnmapViewOfFile(data);
//     return hr;
// }
//
// enum cube_coord
// {
//     XCOORD = 0,
//     XCOORDINV = 1,
//     YCOORD = 2,
//     YCOORDINV = 3,
//     ZERO = 4,
//     ONE = 5
// };
//
// static float get_cube_coord(enum cube_coord coord, unsigned int x, unsigned int y, unsigned int size)
// {
//     switch (coord)
//     {
//         case XCOORD:
//             return x + 0.5f;
//         case XCOORDINV:
//             return size - x - 0.5f;
//         case YCOORD:
//             return y + 0.5f;
//         case YCOORDINV:
//             return size - y - 0.5f;
//         case ZERO:
//             return 0.0f;
//         case ONE:
//             return size;
//        default:
//            ERR("Unexpected coordinate value\n");
//            return 0.0f;
//     }
// }
//
// HRESULT WINAPI D3DXFillCubeTexture(struct IDirect3DCubeTexture9 *texture, LPD3DXFILL3D function, void *funcdata)
// {
//     DWORD miplevels;
//     DWORD m, x, y, f;
//     D3DSURFACE_DESC desc;
//     D3DLOCKED_RECT lock_rect;
//     D3DXVECTOR4 value;
//     D3DXVECTOR3 coord, size;
//     const struct pixel_format_desc *format;
//     BYTE *data;
//     static const enum cube_coord coordmap[6][3] =
//         {
//             {ONE, YCOORDINV, XCOORDINV},
//             {ZERO, YCOORDINV, XCOORD},
//             {XCOORD, ONE, YCOORD},
//             {XCOORD, ZERO, YCOORDINV},
//             {XCOORD, YCOORDINV, ONE},
//             {XCOORDINV, YCOORDINV, ZERO}
//         };
//
//     TRACE("texture %p, function %p, funcdata %p.\n", texture, function, funcdata);
//
//     if (texture == NULL || function == NULL)
//         return D3DERR_INVALIDCALL;
//
//     miplevels = IDirect3DCubeTexture9_GetLevelCount(texture);
//
//     for (m = 0; m < miplevels; m++)
//     {
//         if (FAILED(IDirect3DCubeTexture9_GetLevelDesc(texture, m, &desc)))
//             return D3DERR_INVALIDCALL;
//
//         format = get_format_info(desc.Format);
//         if (is_unknown_format(format) || is_index_format(format) || is_compressed_format(format))
//         {
//             FIXME("Unsupported texture format %#x\n", desc.Format);
//             return D3DERR_INVALIDCALL;
//         }
//
//         for (f = 0; f < 6; f++)
//         {
//             if (FAILED(IDirect3DCubeTexture9_LockRect(texture, f, m, &lock_rect, NULL, D3DLOCK_DISCARD)))
//                 return D3DERR_INVALIDCALL;
//
//             size.x = (f == 0) || (f == 1) ? 0.0f : 2.0f / desc.Width;
//             size.y = (f == 2) || (f == 3) ? 0.0f : 2.0f / desc.Width;
//             size.z = (f == 4) || (f == 5) ? 0.0f : 2.0f / desc.Width;
//
//             data = lock_rect.pBits;
//
//             for (y = 0; y < desc.Height; y++)
//             {
//                 for (x = 0; x < desc.Width; x++)
//                 {
//                     BYTE *dst = data + y * lock_rect.Pitch + x * format->bytes_per_pixel;
//                     struct d3dx_color color;
//
//                     coord.x = get_cube_coord(coordmap[f][0], x, y, desc.Width) / desc.Width * 2.0f - 1.0f;
//                     coord.y = get_cube_coord(coordmap[f][1], x, y, desc.Width) / desc.Width * 2.0f - 1.0f;
//                     coord.z = get_cube_coord(coordmap[f][2], x, y, desc.Width) / desc.Width * 2.0f - 1.0f;
//
//                     function(&value, &coord, &size, funcdata);
//
//                     set_d3dx_color(&color, (const struct vec4 *)&value, RANGE_FULL, RANGE_FULL);
//                     format_from_d3dx_color(format, &color, dst);
//                 }
//             }
//             IDirect3DCubeTexture9_UnlockRect(texture, f, m);
//         }
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXFillVolumeTexture(struct IDirect3DVolumeTexture9 *texture, LPD3DXFILL3D function, void *funcdata)
// {
//     DWORD miplevels;
//     DWORD m, x, y, z;
//     D3DVOLUME_DESC desc;
//     D3DLOCKED_BOX lock_box;
//     D3DXVECTOR4 value;
//     D3DXVECTOR3 coord, size;
//     const struct pixel_format_desc *format;
//     BYTE *data;
//
//     TRACE("texture %p, function %p, funcdata %p.\n", texture, function, funcdata);
//
//     if (texture == NULL || function == NULL)
//         return D3DERR_INVALIDCALL;
//
//     miplevels = IDirect3DVolumeTexture9_GetLevelCount(texture);
//
//     for (m = 0; m < miplevels; m++)
//     {
//         if (FAILED(IDirect3DVolumeTexture9_GetLevelDesc(texture, m, &desc)))
//             return D3DERR_INVALIDCALL;
//
//         format = get_format_info(desc.Format);
//         if (is_unknown_format(format) || is_index_format(format) || is_compressed_format(format))
//         {
//             FIXME("Unsupported texture format %#x\n", desc.Format);
//             return D3DERR_INVALIDCALL;
//         }
//
//         if (FAILED(IDirect3DVolumeTexture9_LockBox(texture, m, &lock_box, NULL, D3DLOCK_DISCARD)))
//             return D3DERR_INVALIDCALL;
//
//         size.x = 1.0f / desc.Width;
//         size.y = 1.0f / desc.Height;
//         size.z = 1.0f / desc.Depth;
//
//         data = lock_box.pBits;
//
//         for (z = 0; z < desc.Depth; z++)
//         {
//             /* The callback function expects the coordinates of the center
//                of the texel */
//             coord.z = (z + 0.5f) / desc.Depth;
//
//             for (y = 0; y < desc.Height; y++)
//             {
//                 coord.y = (y + 0.5f) / desc.Height;
//
//                 for (x = 0; x < desc.Width; x++)
//                 {
//                     BYTE *dst = data + z * lock_box.SlicePitch + y * lock_box.RowPitch + x * format->bytes_per_pixel;
//                     struct d3dx_color color;
//
//                     coord.x = (x + 0.5f) / desc.Width;
//
//                     function(&value, &coord, &size, funcdata);
//
//                     set_d3dx_color(&color, (const struct vec4 *)&value, RANGE_FULL, RANGE_FULL);
//                     format_from_d3dx_color(format, &color, dst);
//                 }
//             }
//         }
//         IDirect3DVolumeTexture9_UnlockBox(texture, m);
//     }
//
//     return D3D_OK;
// }
//
// HRESULT WINAPI D3DXFillVolumeTextureTX(struct IDirect3DVolumeTexture9 *texture, ID3DXTextureShader *texture_shader)
// {
//     FIXME("texture %p, texture_shader %p stub.\n", texture, texture_shader);
//     return E_NOTIMPL;
// }
//
// HRESULT WINAPI D3DXSaveTextureToFileA(const char *dst_filename, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DBaseTexture9 *src_texture, const PALETTEENTRY *src_palette)
// {
//     int len;
//     WCHAR *filename;
//     HRESULT hr;
//     ID3DXBuffer *buffer;
//
//     TRACE("dst_filename %s, file_format %u, src_texture %p, src_palette %p.\n",
//             wine_dbgstr_a(dst_filename), file_format, src_texture, src_palette);
//
//     if (!dst_filename) return D3DERR_INVALIDCALL;
//
//     len = MultiByteToWideChar(CP_ACP, 0, dst_filename, -1, NULL, 0);
//     filename = malloc(len * sizeof(WCHAR));
//     if (!filename) return E_OUTOFMEMORY;
//     MultiByteToWideChar(CP_ACP, 0, dst_filename, -1, filename, len);
//
//     hr = D3DXSaveTextureToFileInMemory(&buffer, file_format, src_texture, src_palette);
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
// HRESULT WINAPI D3DXSaveTextureToFileW(const WCHAR *dst_filename, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DBaseTexture9 *src_texture, const PALETTEENTRY *src_palette)
// {
//     HRESULT hr;
//     ID3DXBuffer *buffer;
//
//     TRACE("dst_filename %s, file_format %u, src_texture %p, src_palette %p.\n",
//             wine_dbgstr_w(dst_filename), file_format, src_texture, src_palette);
//
//     if (!dst_filename) return D3DERR_INVALIDCALL;
//
//     hr = D3DXSaveTextureToFileInMemory(&buffer, file_format, src_texture, src_palette);
//     if (SUCCEEDED(hr))
//     {
//         hr = write_buffer_to_file(dst_filename, buffer);
//         ID3DXBuffer_Release(buffer);
//     }
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXSaveTextureToFileInMemory(ID3DXBuffer **dst_buffer, D3DXIMAGE_FILEFORMAT file_format,
//         IDirect3DBaseTexture9 *src_texture, const PALETTEENTRY *src_palette)
// {
//     const struct pixel_format_desc *fmt_desc = NULL;
//     unsigned int levels, file_size, i, j;
//     struct d3dx_image image;
//     D3DRESOURCETYPE type;
//     ID3DXBuffer *buffer;
//     struct volume size;
//     HRESULT hr;
//
//     TRACE("dst_buffer %p, file_format %u, src_texture %p, src_palette %p.\n",
//             dst_buffer, file_format, src_texture, src_palette);
//
//     if (!dst_buffer || !src_texture || file_format > D3DXIFF_PFM)
//         return D3DERR_INVALIDCALL;
//
//     *dst_buffer = buffer = NULL;
//     type = IDirect3DBaseTexture9_GetType(src_texture);
//     if (type < D3DRTYPE_TEXTURE || type > D3DRTYPE_CUBETEXTURE)
//         return D3DERR_INVALIDCALL;
//
//     if (file_format != D3DXIFF_DDS)
//     {
//         if (type == D3DRTYPE_VOLUMETEXTURE)
//         {
//             IDirect3DVolume9 *volume;
//
//             hr = IDirect3DVolumeTexture9_GetVolumeLevel((IDirect3DVolumeTexture9 *)src_texture, 0, &volume);
//             if (SUCCEEDED(hr))
//             {
//                 hr = D3DXSaveVolumeToFileInMemory(dst_buffer, file_format, volume, src_palette, NULL);
//                 IDirect3DVolume9_Release(volume);
//             }
//         }
//         else
//         {
//             IDirect3DSurface9 *surface;
//
//             hr = get_surface(type, src_texture, D3DCUBEMAP_FACE_POSITIVE_X, 0, &surface);
//             if (SUCCEEDED(hr))
//             {
//                 hr = D3DXSaveSurfaceToFileInMemory(dst_buffer, file_format, surface, src_palette, NULL);
//                 IDirect3DSurface9_Release(surface);
//             }
//         }
//
//         return hr;
//     }
//
//     levels = IDirect3DBaseTexture9_GetLevelCount(src_texture);
//     switch (type)
//     {
//         case D3DRTYPE_TEXTURE:
//         {
//             IDirect3DTexture9 *texture = (IDirect3DTexture9 *)src_texture;
//             D3DSURFACE_DESC desc;
//
//             hr = IDirect3DTexture9_GetLevelDesc(texture, 0, &desc);
//             if (FAILED(hr))
//                 break;
//
//             fmt_desc = get_format_info(desc.Format);
//             if (is_unknown_format(fmt_desc))
//                 return E_NOTIMPL;
//
//             set_volume_struct(&size, desc.Width, desc.Height, 1);
//             break;
//         }
//
//         case D3DRTYPE_CUBETEXTURE:
//         {
//             IDirect3DCubeTexture9 *texture = (IDirect3DCubeTexture9 *)src_texture;
//             D3DSURFACE_DESC desc;
//
//             hr = IDirect3DCubeTexture9_GetLevelDesc(texture, 0, &desc);
//             if (FAILED(hr))
//                 break;
//
//             fmt_desc = get_format_info(desc.Format);
//             if (is_unknown_format(fmt_desc))
//                 return E_NOTIMPL;
//
//             set_volume_struct(&size, desc.Width, desc.Height, 1);
//             break;
//         }
//
//         case D3DRTYPE_VOLUMETEXTURE:
//         {
//             IDirect3DVolumeTexture9 *texture = (IDirect3DVolumeTexture9 *)src_texture;
//             D3DVOLUME_DESC desc;
//
//             hr = IDirect3DVolumeTexture9_GetLevelDesc(texture, 0, &desc);
//             if (FAILED(hr))
//                 break;
//
//             fmt_desc = get_format_info(desc.Format);
//             if (is_unknown_format(fmt_desc))
//                 return E_NOTIMPL;
//
//             set_volume_struct(&size, desc.Width, desc.Height, desc.Depth);
//             break;
//         }
//
//         default:
//             assert(0); /* Should not happen. */
//             return E_FAIL;
//     }
//
//     if (is_index_format(fmt_desc) && !src_palette)
//         return E_NOTIMPL;
//
//     file_size = d3dx_calculate_layer_pixels_size(fmt_desc->format, size.width, size.height, size.depth, levels);
//     if (type == D3DRTYPE_CUBETEXTURE)
//         file_size *= 6;
//     file_size += is_index_format(fmt_desc) ? sizeof(struct dds_header) + DDS_PALETTE_SIZE : sizeof(struct dds_header);
//
//     hr = D3DXCreateBuffer(file_size, &buffer);
//     if (FAILED(hr))
//         return hr;
//
//     hr = d3dx_init_dds_header((struct dds_header *)ID3DXBuffer_GetBufferPointer(buffer),
//             d3dx_resource_type_from_d3dresourcetype(type), fmt_desc->format, &size, levels);
//     if (FAILED(hr))
//         goto exit;
//
//     if (is_index_format(fmt_desc))
//         memcpy((uint8_t *)ID3DXBuffer_GetBufferPointer(buffer) + sizeof(struct dds_header), src_palette,
//                 DDS_PALETTE_SIZE);
//
//     hr = d3dx_image_init(ID3DXBuffer_GetBufferPointer(buffer), ID3DXBuffer_GetBufferSize(buffer), &image, 0, 0);
//     if (FAILED(hr))
//         goto exit;
//
//     if (type != D3DRTYPE_VOLUMETEXTURE)
//     {
//         for (j = 0; j < image.layer_count; ++j)
//         {
//             for (i = 0; i < levels; ++i)
//             {
//                 IDirect3DSurface9 *src_surface, *tmp_surface;
//                 struct d3dx_pixels src_pixels, dst_pixels;
//                 D3DSURFACE_DESC src_surface_desc;
//                 D3DLOCKED_RECT src_locked_rect;
//                 RECT src_rect;
//
//                 hr = d3dx_image_get_pixels(&image, j, i, &dst_pixels);
//                 if (FAILED(hr))
//                     goto exit;
//
//                 hr = get_surface(type, src_texture, j, i, &src_surface);
//                 if (FAILED(hr))
//                     goto exit;
//
//                 hr = lock_surface(src_surface, NULL, &src_locked_rect, &tmp_surface, FALSE);
//                 if (FAILED(hr))
//                 {
//                     IDirect3DSurface9_Release(src_surface);
//                     goto exit;
//                 }
//
//                 IDirect3DSurface9_GetDesc(src_surface, &src_surface_desc);
//                 SetRect(&src_rect, 0, 0, src_surface_desc.Width, src_surface_desc.Height);
//                 set_d3dx_pixels(&src_pixels, src_locked_rect.pBits, src_locked_rect.Pitch, 0, src_palette,
//                         src_surface_desc.Width, src_surface_desc.Height, 1, &src_rect);
//
//                 hr = d3dx_load_pixels_from_pixels(&dst_pixels, fmt_desc, &src_pixels, fmt_desc, D3DX_FILTER_NONE, 0);
//                 if (FAILED(hr))
//                 {
//                     unlock_surface(src_surface, NULL, tmp_surface, FALSE);
//                     IDirect3DSurface9_Release(src_surface);
//                     goto exit;
//                 }
//
//                 hr = unlock_surface(src_surface, NULL, tmp_surface, FALSE);
//                 IDirect3DSurface9_Release(src_surface);
//                 if (FAILED(hr))
//                     goto exit;
//             }
//         }
//     }
//     else
//     {
//         IDirect3DVolumeTexture9 *volume_tex = (IDirect3DVolumeTexture9 *)src_texture;
//
//         for (i = 0; i < levels; ++i)
//         {
//             struct d3dx_pixels src_pixels, dst_pixels;
//             D3DVOLUME_DESC src_volume_desc;
//             D3DLOCKED_BOX src_locked_box;
//             RECT src_rect;
//
//             hr = d3dx_image_get_pixels(&image, 0, i, &dst_pixels);
//             if (FAILED(hr))
//                 goto exit;
//
//             hr = IDirect3DVolumeTexture9_LockBox(volume_tex, i, &src_locked_box, NULL, D3DLOCK_READONLY);
//             if (FAILED(hr))
//                 goto exit;
//
//             IDirect3DVolumeTexture9_GetLevelDesc(volume_tex, i, &src_volume_desc);
//             SetRect(&src_rect, 0, 0, src_volume_desc.Width, src_volume_desc.Height);
//             set_d3dx_pixels(&src_pixels, src_locked_box.pBits, src_locked_box.RowPitch, src_locked_box.SlicePitch,
//                     src_palette, src_volume_desc.Width, src_volume_desc.Height, src_volume_desc.Depth, &src_rect);
//
//             hr = d3dx_load_pixels_from_pixels(&dst_pixels, fmt_desc, &src_pixels, fmt_desc, D3DX_FILTER_NONE, 0);
//             IDirect3DVolumeTexture9_UnlockBox(volume_tex, i);
//             if (FAILED(hr))
//                 goto exit;
//         }
//     }
//     *dst_buffer = buffer;
//
// exit:
//     if (buffer && (buffer != *dst_buffer))
//         ID3DXBuffer_Release(buffer);
//
//     return hr;
// }
//
// HRESULT WINAPI D3DXComputeNormalMap(IDirect3DTexture9 *texture, IDirect3DTexture9 *src_texture,
//         const PALETTEENTRY *src_palette, DWORD flags, DWORD channel, float amplitude)
// {
//     FIXME("texture %p, src_texture %p, src_palette %p, flags %#lx, channel %lu, amplitude %.8e stub.\n",
//             texture, src_texture, src_palette, flags, channel, amplitude);
//
//     return D3D_OK;
// }
//
// static void set_vec3(D3DXVECTOR3 *v, float x, float y, float z)
// {
//     v->x = x;
//     v->y = y;
//     v->z = z;
// }
//
// /*
//  * The following implementation of D3DXSHProjectCubeMap is based on the
//  * SHProjectCubeMap() implementation from Microsoft's DirectXMath library,
//  * covered under the following copyright:
//  *
//  * Copyright (c) Microsoft Corporation.
//  * Licensed under the MIT License.
//  */
// HRESULT WINAPI D3DXSHProjectCubeMap(unsigned int order, IDirect3DCubeTexture9 *texture, float *red, float *green, float *blue)
// {
//     const unsigned int order_square = order * order;
//     const struct pixel_format_desc *format;
//     unsigned int x, y, i, face;
//     float B, S, proj_normal;
//     D3DSURFACE_DESC desc;
//     float Wt = 0.0f;
//     float *temp;
//     HRESULT hr;
//
//     TRACE("order %u, texture %p, red %p, green %p, blue %p.\n", order, texture, red, green, blue);
//
//     if (!texture || !red || order < D3DXSH_MINORDER || order > D3DXSH_MAXORDER)
//         return D3DERR_INVALIDCALL;
//
//     memset(red, 0, order_square * sizeof(float));
//     if (green)
//         memset(green, 0, order_square * sizeof(float));
//     if (blue)
//         memset(blue, 0, order_square * sizeof(float));
//
//     if (FAILED(hr = IDirect3DCubeTexture9_GetLevelDesc(texture, 0, &desc)))
//     {
//         ERR("Failed to get level desc, hr %#lx.\n", hr);
//         return hr;
//     }
//
//     format = get_d3dx_pixel_format_info(d3dx_pixel_format_id_from_d3dformat(desc.Format));
//     if (is_unknown_format(format) || is_index_format(format) || is_compressed_format(format))
//     {
//         FIXME("Unsupported texture format %#x.\n", desc.Format);
//         return D3DERR_INVALIDCALL;
//     }
//
//     if (!(temp = malloc(order_square * sizeof(*temp))))
//         return E_OUTOFMEMORY;
//
//     B = -1.0f + 1.0f / desc.Width;
//     if (desc.Width > 1)
//         S = 2.0f * (1.0f - 1.0f / desc.Width) / (desc.Width - 1.0f);
//     else
//         S = 0.0f;
//
//     for (face = 0; face < 6; ++face)
//     {
//         D3DLOCKED_RECT map_desc;
//
//         if (FAILED(hr = IDirect3DCubeTexture9_LockRect(texture, face, 0, &map_desc, NULL, D3DLOCK_READONLY)))
//         {
//             ERR("Failed to map texture, hr %#lx.\n", hr);
//             free(temp);
//             return hr;
//         }
//
//         for (y = 0; y < desc.Height; ++y)
//         {
//             const BYTE *row = (const BYTE *)map_desc.pBits + y * map_desc.Pitch;
//
//             for (x = 0; x < desc.Width; ++x)
//             {
//                 float diff_solid, x_3d, y_3d;
//                 const float u = x * S + B;
//                 const float v = y * S + B;
//                 struct d3dx_color colour;
//                 D3DXVECTOR3 dir;
//
//                 x_3d = (x * 2.0f + 1.0f) / desc.Width - 1.0f;
//                 y_3d = (y * 2.0f + 1.0f) / desc.Width - 1.0f;
//
//                 switch (face)
//                 {
//                     case D3DCUBEMAP_FACE_POSITIVE_X:
//                         set_vec3(&dir, 1.0f, -y_3d, -x_3d);
//                         break;
//
//                     case D3DCUBEMAP_FACE_NEGATIVE_X:
//                         set_vec3(&dir, -1.0f, -y_3d, x_3d);
//                         break;
//
//                     case D3DCUBEMAP_FACE_POSITIVE_Y:
//                         set_vec3(&dir, x_3d, 1.0f, y_3d);
//                         break;
//
//                     case D3DCUBEMAP_FACE_NEGATIVE_Y:
//                         set_vec3(&dir, x_3d, -1.0f, -y_3d);
//                         break;
//
//                     case D3DCUBEMAP_FACE_POSITIVE_Z:
//                         set_vec3(&dir, x_3d, -y_3d, 1.0f);
//                         break;
//
//                     case D3DCUBEMAP_FACE_NEGATIVE_Z:
//                         set_vec3(&dir, -x_3d, -y_3d, -1.0f);
//                         break;
//                 }
//
//                 /* This is more complex than powf(..., 1.5f), but also happens
//                  * to be slightly more accurate, and slightly faster as well. */
//                 diff_solid = 4.0f / ((1.0f + u * u + v * v) * sqrtf(1.0f + u * u + v * v));
//                 Wt += diff_solid;
//
//                 D3DXVec3Normalize(&dir, &dir);
//                 D3DXSHEvalDirection(temp, order, &dir);
//
//                 format_to_d3dx_color(format, &row[x * format->block_byte_count], NULL, &colour);
//
//                 for (i = 0; i < order_square; ++i)
//                 {
//                     red[i] += temp[i] * colour.value.x * diff_solid;
//                     if (green)
//                         green[i] += temp[i] * colour.value.y * diff_solid;
//                     if (blue)
//                         blue[i] += temp[i] * colour.value.z * diff_solid;
//                 }
//             }
//         }
//
//         IDirect3DCubeTexture9_UnlockRect(texture, face, 0);
//     }
//
//     proj_normal = (4.0f * M_PI) / Wt;
//     D3DXSHScale(red, order, red, proj_normal);
//     if (green)
//         D3DXSHScale(green, order, green, proj_normal);
//     if (blue)
//         D3DXSHScale(blue, order, blue, proj_normal);
//
//     free(temp);
//     return D3D_OK;
// }
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
