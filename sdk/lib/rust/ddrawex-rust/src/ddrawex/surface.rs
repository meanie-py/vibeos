use crate::ddrawex::ddraw::DDSD2_to_DDSD;
use crate::ddrawex::ddraw::DDSD_to_DDSD2;
use crate::ddrawex::ddraw::dd_get_inner;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumsurfaces_wrap {
    pub orig_cb: LPDDENUMSURFACESCALLBACK2,
    pub orig_ctx: *mut core::ffi::c_void,
}
pub type Penumsurfaces_wrap = *mut enumsurfaces_wrap;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumsurfaces_thunk {
    pub orig_cb: LPDDENUMSURFACESCALLBACK,
    pub orig_ctx: *mut core::ffi::c_void,
}
pub type Penumsurfaces_thunk = *mut enumsurfaces_thunk;
unsafe extern "C" fn impl_from_IDirectDrawSurface3(iface: *mut IDirectDrawSurface3) -> *mut ddrawex_surface {
    return CONTAINING_RECORD!(iface, ddrawex_surface, IDirectDrawSurface3_iface);
}

unsafe extern "C" fn impl_from_IDirectDrawSurface4(iface: *mut IDirectDrawSurface4) -> *mut ddrawex_surface {
    return CONTAINING_RECORD!(iface, ddrawex_surface, IDirectDrawSurface4_iface);
}

unsafe extern "system" fn ddrawex_surface4_QueryInterface(iface: *mut IDirectDrawSurface4, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    if riid.is_null() {
        *out = core::ptr::null_mut();
        return DDERR_INVALIDPARAMS;
    }

    if IsEqualGUID!(riid, &raw const IID_IDirectDrawSurface4)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *out = &raw mut (*surface).IDirectDrawSurface4_iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(riid, &raw const IID_IDirectDrawSurface3)
        || IsEqualGUID!(riid, &raw const IID_IDirectDrawSurface2)
        || IsEqualGUID!(riid, &raw const IID_IDirectDrawSurface)
    {
        *out = &raw mut (*surface).IDirectDrawSurface3_iface as *mut core::ffi::c_void;
    } else {
        if IsEqualGUID!(riid, &raw const IID_IDirectDrawGammaControl) {
            FIXME!("Implement IDirectDrawGammaControl in ddrawex.\n");
        } else if IsEqualGUID!(riid, &raw const IID_IDirect3DHALDevice)
            || IsEqualGUID!(riid, &raw const IID_IDirect3DRGBDevice)
        {
            FIXME!("Test IDirect3DDevice in ddrawex.\n");
        } else if IsEqualGUID!(&raw const IID_IDirect3DTexture2, riid)
            || IsEqualGUID!(&raw const IID_IDirect3DTexture, riid)
        {
            FIXME!("Implement IDirect3DTexture in ddrawex.\n");
        }

        *out = core::ptr::null_mut();
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn ddrawex_surface3_QueryInterface(iface: *mut IDirectDrawSurface3, riid: *const IID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_QueryInterface(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), riid, out);
}

unsafe extern "system" fn ddrawex_surface4_AddRef(iface: *mut IDirectDrawSurface4) -> ULONG {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let refcount: ULONG = InterlockedIncrement(&raw mut (*surface).ref_ as *mut ::core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn ddrawex_surface3_AddRef(iface: *mut IDirectDrawSurface3) -> ULONG {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_AddRef(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface));
}

unsafe extern "system" fn ddrawex_surface4_Release(iface: *mut IDirectDrawSurface4) -> ULONG {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut refcount: ULONG = InterlockedDecrement(addr_of_mut!((*surface).ref_)) as ULONG;

    if refcount == 0 {
        IDirectDrawSurface4_FreePrivateData((*surface).parent, &IID_DDrawexPriv);
        IDirectDrawSurface4_Release((*surface).parent);
        free((surface).cast());
    }

    return refcount;
}
unsafe extern "system" fn ddrawex_surface3_Release(iface: *mut IDirectDrawSurface3) -> ULONG {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_Release(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface));
}
unsafe extern "system" fn ddrawex_surface4_AddAttachedSurface(
    iface: *mut IDirectDrawSurface4,
    attachment: *mut IDirectDrawSurface4,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let attachment_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(attachment);

    IDirectDrawSurface4_AddAttachedSurface((*surface).parent, (*attachment_impl).parent)
}
unsafe extern "system" fn ddrawex_surface3_AddAttachedSurface(
    iface: *mut IDirectDrawSurface3,
    attachment: *mut IDirectDrawSurface3,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let attachment_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(attachment);

    return ddrawex_surface4_AddAttachedSurface(
        &raw mut (*surface).IDirectDrawSurface4_iface,
        if !attachment_impl.is_null() {
            &raw mut (*attachment_impl).IDirectDrawSurface4_iface
        } else {
            core::ptr::null_mut::<IDirectDrawSurface4>()
        },
    );
}
unsafe extern "system" fn ddrawex_surface4_AddOverlayDirtyRect(iface: *mut IDirectDrawSurface4, rect: *mut RECT) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    IDirectDrawSurface4_AddOverlayDirtyRect((*surface).parent, rect)
}
unsafe extern "system" fn ddrawex_surface3_AddOverlayDirtyRect(iface: *mut IDirectDrawSurface3, rect: *mut RECT) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_AddOverlayDirtyRect(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), rect);
}
unsafe extern "system" fn ddrawex_surface4_Blt(iface: *mut IDirectDrawSurface4, dst_rect: *mut RECT, src_surface: *mut IDirectDrawSurface4, src_rect: *mut RECT, flags: DWORD, fx: *mut DDBLTFX) -> HRESULT {
    let mut dst: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut src: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(src_surface);

    return IDirectDrawSurface4_Blt((*dst).parent, dst_rect, if !src.is_null() { (*src).parent } else { core::ptr::null_mut() }, src_rect, flags, fx);
}
unsafe extern "system" fn ddrawex_surface3_Blt(
    iface: *mut IDirectDrawSurface3,
    dst_rect: *mut RECT,
    src_surface: *mut IDirectDrawSurface3,
    src_rect: *mut RECT,
    flags: DWORD,
    fx: *mut DDBLTFX,
) -> HRESULT {
    let dst: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let src: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(src_surface);

    WINE_TRACE!("iface %p, dst_rect %s, src_surface %p, src_rect %s, flags %#lx, fx %p.\n", iface, wine_dbgstr_rect(dst_rect), src_surface, wine_dbgstr_rect(src_rect), flags, fx);

    return ddrawex_surface4_Blt(
        &raw mut (*dst).IDirectDrawSurface4_iface,
        dst_rect,
        if !src.is_null() {
            &raw mut (*src).IDirectDrawSurface4_iface
        } else {
            core::ptr::null_mut::<IDirectDrawSurface4>()
        },
        src_rect,
        flags,
        fx,
    );
}

unsafe extern "system" fn ddrawex_surface4_BltBatch(
    iface: *mut IDirectDrawSurface4,
    batch: *mut DDBLTBATCH,
    count: DWORD,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    IDirectDrawSurface4_BltBatch((*surface).parent, batch, count, flags)
}
unsafe extern "system" fn ddrawex_surface3_BltBatch(
    iface: *mut IDirectDrawSurface3,
    batch: *mut DDBLTBATCH,
    count: DWORD,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_BltBatch(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        batch,
        count,
        flags,
    );
}

unsafe extern "system" fn ddrawex_surface4_BltFast(
    iface: *mut IDirectDrawSurface4,
    dst_x: DWORD,
    dst_y: DWORD,
    src_surface: *mut IDirectDrawSurface4,
    src_rect: *mut RECT,
    flags: DWORD,
) -> HRESULT {
    let dst: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let src: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(src_surface);

    return IDirectDrawSurface4_BltFast(
        (*dst).parent,
        dst_x,
        dst_y,
        if !src.is_null() { (*src).parent } else { core::ptr::null_mut() },
        src_rect,
        flags,
    );
}
unsafe extern "system" fn ddrawex_surface3_BltFast(
    iface: *mut IDirectDrawSurface3,
    dst_x: DWORD,
    dst_y: DWORD,
    src_surface: *mut IDirectDrawSurface3,
    src_rect: *mut RECT,
    flags: DWORD,
) -> HRESULT {
    let dst: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let src: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(src_surface);

    WINE_TRACE!("iface %p, dst_x %lu, dst_y %lu, src_surface %p, src_rect %s, flags %#lx.\n", iface, dst_x, dst_y, src_surface, wine_dbgstr_rect(src_rect), flags);
    return ddrawex_surface4_BltFast(
        &raw mut (*dst).IDirectDrawSurface4_iface,
        dst_x,
        dst_y,
        if !src.is_null() {
            &raw mut (*src).IDirectDrawSurface4_iface
        } else {
            core::ptr::null_mut::<IDirectDrawSurface4>()
        },
        src_rect,
        flags,
    );
}
unsafe extern "system" fn ddrawex_surface4_DeleteAttachedSurface(iface: *mut IDirectDrawSurface4, flags: DWORD, attachment: *mut IDirectDrawSurface4) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let attachment_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(attachment);

    return IDirectDrawSurface4_DeleteAttachedSurface((*surface).parent, flags, if !attachment_impl.is_null() { (*attachment_impl).parent } else { core::ptr::null_mut() });
}
unsafe extern "system" fn ddrawex_surface3_DeleteAttachedSurface(iface: *mut IDirectDrawSurface3, flags: DWORD, attachment: *mut IDirectDrawSurface3) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let attachment_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(attachment);

    TRACE!("iface %p, flags %#lx, attachment %p.\n", iface, flags, attachment);

    return ddrawex_surface4_DeleteAttachedSurface(
        &raw mut (*surface).IDirectDrawSurface4_iface,
        flags,
        if !attachment_impl.is_null() {
            &raw mut (*attachment_impl).IDirectDrawSurface4_iface
        } else {
            core::ptr::null_mut::<IDirectDrawSurface4>()
        },
    );
}
unsafe extern "system" fn enumsurfaces_wrap_cb(surf: *mut IDirectDrawSurface4, desc: *mut DDSURFACEDESC2, vctx: *mut ::core::ffi::c_void) -> HRESULT {
    let ctx: *mut enumsurfaces_wrap = vctx as *mut enumsurfaces_wrap;
    let outer: *mut IDirectDrawSurface4 = dds_get_outer(surf);

    IDirectDrawSurface4_AddRef(outer);
    IDirectDrawSurface4_Release(surf);
    return (*ctx).orig_cb.unwrap_unchecked()(
        outer as LPDIRECTDRAWSURFACE4,
        desc as LPDDSURFACEDESC2,
        vctx as LPVOID,
    );
}
unsafe extern "system" fn ddrawex_surface4_EnumAttachedSurfaces(
    iface: *mut IDirectDrawSurface4,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK2,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut cb_ctx: enumsurfaces_wrap = enumsurfaces_wrap {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut(),
    };

    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    IDirectDrawSurface4_EnumAttachedSurfaces(
        (*surface).parent,
        &raw mut cb_ctx as *mut core::ffi::c_void,
        Some(enumsurfaces_wrap_cb),
    )
}

unsafe extern "system" fn enumsurfaces_thunk_cb(
    surf: *mut IDirectDrawSurface4,
    desc2: *mut DDSURFACEDESC2,
    vctx: *mut core::ffi::c_void,
) -> HRESULT {
    let surface: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(surf);
    let ctx: *mut enumsurfaces_thunk = vctx as *mut enumsurfaces_thunk;
    let mut desc: DDSURFACEDESC = core::mem::zeroed();

    IDirectDrawSurface3_AddRef(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface3_iface));
    IDirectDrawSurface3_Release((surf).cast());
    DDSD2_to_DDSD(desc2, core::ptr::addr_of_mut!(desc));
    return (*ctx).orig_cb.unwrap_unchecked()(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface3_iface) as *mut IDirectDrawSurface,
        core::ptr::addr_of_mut!(desc),
        (*ctx).orig_ctx,
    );
}
unsafe extern "system" fn ddrawex_surface3_EnumAttachedSurfaces(
    iface: *mut IDirectDrawSurface3,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut cb_ctx: enumsurfaces_thunk = enumsurfaces_thunk {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut::<core::ffi::c_void>(),
    };

    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    return ddrawex_surface4_EnumAttachedSurfaces(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        core::ptr::addr_of_mut!(cb_ctx) as *mut core::ffi::c_void,
        Some(enumsurfaces_thunk_cb),
    );
}

unsafe extern "system" fn ddrawex_surface4_EnumOverlayZOrders(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK2,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut cb_ctx: enumsurfaces_wrap = enumsurfaces_wrap {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut(),
    };

    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    IDirectDrawSurface4_EnumOverlayZOrders(
        (*surface).parent,
        flags,
        core::ptr::addr_of_mut!(cb_ctx) as LPVOID,
        Some(enumsurfaces_wrap_cb),
    )
}

unsafe extern "system" fn ddrawex_surface3_EnumOverlayZOrders(
    iface: *mut IDirectDrawSurface3,
    flags: DWORD,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut cb_ctx: enumsurfaces_thunk = enumsurfaces_thunk {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut(),
    };

    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    return ddrawex_surface4_EnumOverlayZOrders(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        flags,
        core::ptr::addr_of_mut!(cb_ctx) as *mut core::ffi::c_void,
        Some(enumsurfaces_thunk_cb),
    );
}

unsafe extern "system" fn ddrawex_surface4_Flip(
    iface: *mut IDirectDrawSurface4,
    dst: *mut IDirectDrawSurface4,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let dst_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(dst);

    return IDirectDrawSurface4_Flip(
        (*surface).parent,
        if !dst_impl.is_null() {
            (*dst_impl).parent
        } else {
            core::ptr::null_mut()
        },
        flags,
    );
}
unsafe extern "system" fn ddrawex_surface3_Flip(
    iface: *mut IDirectDrawSurface3,
    dst: *mut IDirectDrawSurface3,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let dst_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(dst);

    return ddrawex_surface4_Flip(
        &raw mut (*surface).IDirectDrawSurface4_iface,
        if !dst_impl.is_null() {
            &raw mut (*dst_impl).IDirectDrawSurface4_iface
        } else {
            core::ptr::null_mut::<IDirectDrawSurface4>()
        },
        flags,
    );
}
unsafe extern "system" fn ddrawex_surface4_GetAttachedSurface(
    iface: *mut IDirectDrawSurface4,
    caps: *mut DDSCAPS2,
    attachment: *mut *mut IDirectDrawSurface4,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut inner: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IDirectDrawSurface4_GetAttachedSurface((*surface).parent, caps, &mut inner);
    if hr >= 0 {
        *attachment = dds_get_outer(inner);
        IDirectDrawSurface4_AddRef(*attachment);
        IDirectDrawSurface4_Release(inner);
    } else {
        *attachment = core::ptr::null_mut();
    }
    return hr;
}

unsafe extern "system" fn ddrawex_surface3_GetAttachedSurface(
    iface: *mut IDirectDrawSurface3,
    caps: *mut DDSCAPS,
    attachment: *mut *mut IDirectDrawSurface3,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut surf4: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut caps2: DDSCAPS2 = core::mem::zeroed();
    let mut hr: HRESULT;

    memset(&mut caps2 as *mut DDSCAPS2 as *mut core::ffi::c_void, 0, core::mem::size_of::<DDSCAPS2>());
    caps2.dwCaps = (*caps).dwCaps;
    hr = ddrawex_surface4_GetAttachedSurface(&mut (*surface).IDirectDrawSurface4_iface, &mut caps2, &mut surf4);
    if hr >= 0 {
        IDirectDrawSurface4_QueryInterface(surf4, &IID_IDirectDrawSurface3, attachment as *mut *mut core::ffi::c_void);
        IDirectDrawSurface4_Release(surf4);
    } else {
        *attachment = core::ptr::null_mut();
    }
    hr
}

unsafe extern "system" fn ddrawex_surface4_GetBltStatus(iface: *mut IDirectDrawSurface4, flags: DWORD) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetBltStatus((*surface).parent, flags);
}
unsafe extern "system" fn ddrawex_surface3_GetBltStatus(iface: *mut IDirectDrawSurface3, flags: DWORD) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetBltStatus(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), flags);
}
unsafe extern "system" fn ddrawex_surface4_GetCaps(
    iface: *mut IDirectDrawSurface4,
    caps: *mut DDSCAPS2,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetCaps((*surface).parent, caps);
}

unsafe extern "system" fn ddrawex_surface3_GetCaps(iface: *mut IDirectDrawSurface3, caps: *mut DDSCAPS) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut caps2: DDSCAPS2 = core::mem::zeroed();
    let mut hr: HRESULT;

    memset(&mut caps2 as *mut DDSCAPS2 as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<DDSCAPS2>());
    memset(caps as *mut core::ffi::c_void, 0 as core::ffi::c_int, core::mem::size_of::<DDSCAPS>());
    hr = IDirectDrawSurface4_GetCaps(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), &mut caps2);
    (*caps).dwCaps = caps2.dwCaps;
    return hr;
}
unsafe extern "system" fn ddrawex_surface4_GetClipper(
    iface: *mut IDirectDrawSurface4,
    clipper: *mut *mut IDirectDrawClipper,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    IDirectDrawSurface4_GetClipper((*surface).parent, clipper)
}
unsafe extern "system" fn ddrawex_surface3_GetClipper(
    iface: *mut IDirectDrawSurface3,
    clipper: *mut *mut IDirectDrawClipper,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetClipper(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), clipper);
}
unsafe extern "system" fn ddrawex_surface4_GetColorKey(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
    color_key: *mut DDCOLORKEY,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetColorKey((*surface).parent, flags, color_key);
}
unsafe extern "system" fn ddrawex_surface3_GetColorKey(
    iface: *mut IDirectDrawSurface3,
    flags: DWORD,
    color_key: *mut DDCOLORKEY,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetColorKey(&raw mut (*surface).IDirectDrawSurface4_iface, flags, color_key);
}

unsafe extern "system" fn ddrawex_surface4_GetDC(
    iface: *mut IDirectDrawSurface4,
    dc: *mut HDC,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    if (*surface).permanent_dc != 0 {
        *dc = (*surface).hdc;
        return DD_OK;
    }

    return IDirectDrawSurface4_GetDC((*surface).parent, dc);
}
unsafe extern "system" fn ddrawex_surface3_GetDC(iface: *mut IDirectDrawSurface3, dc: *mut HDC) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetDC(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), dc);
}

unsafe extern "system" fn ddrawex_surface4_GetFlipStatus(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetFlipStatus((*surface).parent, flags);
}

unsafe extern "system" fn ddrawex_surface3_GetFlipStatus(
    iface: *mut IDirectDrawSurface3,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetFlipStatus(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), flags);
}
unsafe extern "system" fn ddrawex_surface4_GetOverlayPosition(
    iface: *mut IDirectDrawSurface4,
    x: *mut LONG,
    y: *mut LONG,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetOverlayPosition((*surface).parent, x, y);
}
unsafe extern "system" fn ddrawex_surface3_GetOverlayPosition(iface: *mut IDirectDrawSurface3, x: *mut LONG, y: *mut LONG) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetOverlayPosition(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), x, y);
}
unsafe extern "system" fn ddrawex_surface4_GetPalette(
    iface: *mut IDirectDrawSurface4,
    palette: *mut *mut IDirectDrawPalette,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetPalette((*surface).parent, palette);
}
unsafe extern "system" fn ddrawex_surface3_GetPalette(
    iface: *mut IDirectDrawSurface3,
    palette: *mut *mut IDirectDrawPalette,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_GetPalette(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), palette);
}

unsafe extern "system" fn ddrawex_surface4_GetPixelFormat(
    iface: *mut IDirectDrawSurface4,
    pixel_format: *mut DDPIXELFORMAT,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetPixelFormat((*surface).parent, pixel_format);
}
unsafe extern "system" fn ddrawex_surface3_GetPixelFormat(iface: *mut IDirectDrawSurface3, pixel_format: *mut DDPIXELFORMAT) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    return ddrawex_surface4_GetPixelFormat(&raw mut (*surface).IDirectDrawSurface4_iface, pixel_format);
}
unsafe extern "system" fn ddrawex_surface4_GetSurfaceDesc(
    iface: *mut IDirectDrawSurface4,
    desc: *mut DDSURFACEDESC2,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut hr: HRESULT;

    if {
        hr = IDirectDrawSurface4_GetSurfaceDesc((*surface).parent, desc);
        hr
    } >= 0
        && (*surface).permanent_dc != 0
    {
        (*desc).ddsCaps.dwCaps |= DDSCAPS_VIDEOMEMORY;
        (*desc).ddsCaps.dwCaps &= !DDSCAPS_OWNDC;
    }

    hr
}
unsafe extern "system" fn ddrawex_surface3_GetSurfaceDesc(
    iface: *mut IDirectDrawSurface3,
    desc: *mut DDSURFACEDESC,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();
    let hr: HRESULT;

    memset(
        &mut ddsd2 as *mut DDSURFACEDESC2 as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DDSURFACEDESC2>(),
    );
    ddsd2.dwSize = core::mem::size_of::<DDSURFACEDESC2>() as DWORD;
    hr = ddrawex_surface4_GetSurfaceDesc(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        &mut ddsd2,
    );
    DDSD2_to_DDSD(&mut ddsd2, desc);

    hr
}
unsafe extern "system" fn ddrawex_surface4_Initialize(
    iface: *mut IDirectDrawSurface4,
    ddraw: *mut IDirectDraw,
    desc: *mut DDSURFACEDESC2,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut outer_DD4: *mut IDirectDraw4 = core::ptr::null_mut();
    let mut inner_DD4: *mut IDirectDraw4 = core::ptr::null_mut();
    let mut inner_DD: *mut IDirectDraw = core::ptr::null_mut();
    let mut hr: HRESULT;

    IDirectDraw_QueryInterface(
        ddraw,
        core::ptr::addr_of!(IID_IDirectDraw4),
        core::ptr::addr_of_mut!(outer_DD4) as *mut *mut core::ffi::c_void,
    );
    inner_DD4 = dd_get_inner(outer_DD4);
    IDirectDraw4_Release(outer_DD4);
    IDirectDraw4_QueryInterface(
        inner_DD4,
        core::ptr::addr_of!(IID_IDirectDraw4),
        core::ptr::addr_of_mut!(inner_DD) as *mut *mut core::ffi::c_void,
    );
    hr = IDirectDrawSurface4_Initialize((*surface).parent, inner_DD, desc);
    IDirectDraw_Release(inner_DD);
    return hr;
}
unsafe extern "system" fn ddrawex_surface3_Initialize(
    iface: *mut IDirectDrawSurface3,
    ddraw: *mut IDirectDraw,
    desc: *mut DDSURFACEDESC,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();

    DDSD_to_DDSD2(desc, core::ptr::addr_of_mut!(ddsd2));
    return ddrawex_surface4_Initialize(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        ddraw,
        core::ptr::addr_of_mut!(ddsd2),
    );
}
unsafe extern "system" fn ddrawex_surface4_IsLost(iface: *mut IDirectDrawSurface4) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_IsLost((*surface).parent);
}
unsafe extern "system" fn ddrawex_surface3_IsLost(iface: *mut IDirectDrawSurface3) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_IsLost(&raw mut (*surface).IDirectDrawSurface4_iface);
}
unsafe extern "system" fn ddrawex_surface4_Lock(
    iface: *mut IDirectDrawSurface4,
    rect: *mut RECT,
    desc: *mut DDSURFACEDESC2,
    flags: DWORD,
    h: HANDLE,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let mut hr: HRESULT;

    hr = IDirectDrawSurface4_Lock((*surface).parent, rect, desc, flags, h);
    if (hr >= 0) && (*surface).permanent_dc != 0 {
        (*desc).ddsCaps.dwCaps |= DDSCAPS_VIDEOMEMORY;
        (*desc).ddsCaps.dwCaps &= !DDSCAPS_OWNDC;
    }

    return hr;
}
unsafe extern "system" fn ddrawex_surface3_Lock(iface: *mut IDirectDrawSurface3, rect: *mut RECT, desc: *mut DDSURFACEDESC, flags: DWORD, h: HANDLE) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();
    let mut hr: HRESULT;

    memset(&mut ddsd2 as *mut DDSURFACEDESC2 as *mut core::ffi::c_void, 0, core::mem::size_of::<DDSURFACEDESC2>());
    ddsd2.dwSize = core::mem::size_of::<DDSURFACEDESC2>() as DWORD;
    hr = ddrawex_surface4_Lock(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), rect, &mut ddsd2, flags, h);
    DDSD2_to_DDSD(&mut ddsd2, desc);

    return hr;
}

unsafe extern "system" fn ddrawex_surface4_ReleaseDC(iface: *mut IDirectDrawSurface4, dc: HDC) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    if (*surface).permanent_dc != 0 {
        return DD_OK;
    }

    IDirectDrawSurface4_ReleaseDC((*surface).parent, dc)
}
unsafe extern "system" fn ddrawex_surface3_ReleaseDC(iface: *mut IDirectDrawSurface3, dc: HDC) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_ReleaseDC(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), dc);
}

unsafe extern "system" fn ddrawex_surface4_Restore(iface: *mut IDirectDrawSurface4) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_Restore((*surface).parent);
}
unsafe extern "system" fn ddrawex_surface3_Restore(iface: *mut IDirectDrawSurface3) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_Restore(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface));
}
unsafe extern "system" fn ddrawex_surface4_SetClipper(
    iface: *mut IDirectDrawSurface4,
    clipper: *mut IDirectDrawClipper,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    IDirectDrawSurface4_SetClipper((*surface).parent, clipper)
}
unsafe extern "system" fn ddrawex_surface3_SetClipper(
    iface: *mut IDirectDrawSurface3,
    clipper: *mut IDirectDrawClipper,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_SetClipper(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), clipper);
}

unsafe extern "system" fn ddrawex_surface4_SetColorKey(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
    color_key: *mut DDCOLORKEY,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_SetColorKey((*surface).parent, flags, color_key);
}
unsafe extern "system" fn ddrawex_surface3_SetColorKey(
    iface: *mut IDirectDrawSurface3,
    flags: DWORD,
    color_key: *mut DDCOLORKEY,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_SetColorKey(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        flags,
        color_key,
    );
}
unsafe extern "system" fn ddrawex_surface4_SetOverlayPosition(iface: *mut IDirectDrawSurface4, x: LONG, y: LONG) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_SetOverlayPosition((*surface).parent, x, y);
}

unsafe extern "system" fn ddrawex_surface3_SetOverlayPosition(
    iface: *mut IDirectDrawSurface3,
    x: LONG,
    y: LONG,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_SetOverlayPosition(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), x, y);
}
unsafe extern "system" fn ddrawex_surface4_SetPalette(
    iface: *mut IDirectDrawSurface4,
    palette: *mut IDirectDrawPalette,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_SetPalette((*surface).parent, palette);
}
unsafe extern "system" fn ddrawex_surface3_SetPalette(
    iface: *mut IDirectDrawSurface3,
    palette: *mut IDirectDrawPalette,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_SetPalette(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), palette);
}

unsafe extern "system" fn ddrawex_surface4_Unlock(iface: *mut IDirectDrawSurface4, rect: *mut RECT) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    return IDirectDrawSurface4_Unlock((*surface).parent, rect);
}
unsafe extern "system" fn ddrawex_surface3_Unlock(
    iface: *mut IDirectDrawSurface3,
    data: *mut core::ffi::c_void,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    WINE_TRACE!("iface %p, data %p.\n", iface, data);
    ddrawex_surface4_Unlock(
        core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface),
        core::ptr::null_mut::<RECT>(),
    )
}

unsafe extern "system" fn ddrawex_surface4_UpdateOverlay(iface: *mut IDirectDrawSurface4, src_rect: *mut RECT, dst_surface: *mut IDirectDrawSurface4, dst_rect: *mut RECT, flags: DWORD, fx: *mut DDOVERLAYFX) -> HRESULT {
    let src_impl: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let dst_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(dst_surface);

    return IDirectDrawSurface4_UpdateOverlay((*src_impl).parent, src_rect,
            if !dst_impl.is_null() { (*dst_impl).parent } else { core::ptr::null_mut() }, dst_rect, flags, fx);
}

unsafe extern "system" fn ddrawex_surface3_UpdateOverlay(iface: *mut IDirectDrawSurface3, src_rect: *mut RECT, dst_surface: *mut IDirectDrawSurface3, dst_rect: *mut RECT, flags: DWORD, fx: *mut DDOVERLAYFX) -> HRESULT {
    let src_impl: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let dst_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(dst_surface);

    return ddrawex_surface4_UpdateOverlay(
        &raw mut (*src_impl).IDirectDrawSurface4_iface,
        src_rect,
        if !dst_impl.is_null() {
            &raw mut (*dst_impl).IDirectDrawSurface4_iface
        } else {
            core::ptr::null_mut::<IDirectDrawSurface4>()
        },
        dst_rect,
        flags,
        fx,
    );
}

unsafe extern "system" fn ddrawex_surface4_UpdateOverlayDisplay(iface: *mut IDirectDrawSurface4, flags: DWORD) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    return IDirectDrawSurface4_UpdateOverlayDisplay((*surface).parent, flags);
}
unsafe extern "system" fn ddrawex_surface3_UpdateOverlayDisplay(iface: *mut IDirectDrawSurface3, flags: DWORD) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_UpdateOverlayDisplay(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), flags);
}
unsafe extern "system" fn ddrawex_surface4_UpdateOverlayZOrder(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
    reference: *mut IDirectDrawSurface4,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);
    let reference_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(reference);

    IDirectDrawSurface4_UpdateOverlayZOrder(
        (*surface).parent,
        flags,
        if !reference_impl.is_null() {
            (*reference_impl).parent
        } else {
            core::ptr::null_mut()
        },
    )
}
unsafe extern "system" fn ddrawex_surface3_UpdateOverlayZOrder(
    iface: *mut IDirectDrawSurface3,
    flags: DWORD,
    reference: *mut IDirectDrawSurface3,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let reference_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface3(reference);

    return ddrawex_surface4_UpdateOverlayZOrder(
        &raw mut (*surface).IDirectDrawSurface4_iface,
        flags,
        if !reference_impl.is_null() {
            &raw mut (*reference_impl).IDirectDrawSurface4_iface
        } else {
            ::core::ptr::null_mut::<IDirectDrawSurface4>()
        },
    );
}

unsafe extern "system" fn ddrawex_surface4_GetDDInterface(
    iface: *mut IDirectDrawSurface4,
    ddraw: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let _ = iface;
    *ddraw = core::ptr::null_mut();
    E_FAIL
}
unsafe extern "system" fn ddrawex_surface3_GetDDInterface(
    iface: *mut IDirectDrawSurface3,
    ddraw: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let _ = iface;
    *ddraw = core::ptr::null_mut();
    E_FAIL
}
unsafe extern "system" fn ddrawex_surface4_PageLock(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_PageLock((*surface).parent, flags);
}
unsafe extern "system" fn ddrawex_surface3_PageLock(iface: *mut IDirectDrawSurface3, flags: DWORD) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    return ddrawex_surface4_PageLock(&raw mut (*surface).IDirectDrawSurface4_iface, flags);
}
unsafe extern "system" fn ddrawex_surface4_PageUnlock(
    iface: *mut IDirectDrawSurface4,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_PageUnlock((*surface).parent, flags);
}

unsafe extern "system" fn ddrawex_surface3_PageUnlock(
    iface: *mut IDirectDrawSurface3,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);

    return ddrawex_surface4_PageUnlock(core::ptr::addr_of_mut!((*surface).IDirectDrawSurface4_iface), flags);
}
unsafe extern "system" fn ddrawex_surface4_SetSurfaceDesc(
    iface: *mut IDirectDrawSurface4,
    desc: *mut DDSURFACEDESC2,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_SetSurfaceDesc((*surface).parent, desc, flags);
}

unsafe extern "system" fn ddrawex_surface3_SetSurfaceDesc(
    iface: *mut IDirectDrawSurface3,
    desc: *mut DDSURFACEDESC,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface3(iface);
    let mut ddsd: DDSURFACEDESC2 = core::mem::zeroed();

    DDSD_to_DDSD2(desc, &mut ddsd);
    return ddrawex_surface4_SetSurfaceDesc(&mut (*surface).IDirectDrawSurface4_iface, &mut ddsd, flags);
}

unsafe extern "system" fn ddrawex_surface4_SetPrivateData(
    iface: *mut IDirectDrawSurface4,
    tag: REFGUID,
    data: *mut core::ffi::c_void,
    data_size: DWORD,
    flags: DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    if IsEqualGUID!(&IID_DDrawexPriv, tag) != false {
        FIXME!("Application uses ddrawex's private GUID.\n");
    }

    return IDirectDrawSurface4_SetPrivateData(
        (*surface).parent,
        tag,
        data,
        data_size,
        flags,
    );
}
unsafe extern "system" fn ddrawex_surface4_GetPrivateData(
    iface: *mut IDirectDrawSurface4,
    tag: REFGUID,
    data: *mut core::ffi::c_void,
    data_size: *mut DWORD,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    /* To completely avoid this we'd have to clone the private data API in
     * ddrawex. */
    if IsEqualGUID!(&IID_DDrawexPriv, tag) {
        FIXME!("Application uses ddrawex's private GUID.\n");
    }

    return IDirectDrawSurface4_GetPrivateData((*surface).parent, tag, data, data_size);
}

unsafe extern "system" fn ddrawex_surface4_FreePrivateData(
    iface: *mut IDirectDrawSurface4,
    tag: REFGUID,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    if IsEqualGUID!(&IID_DDrawexPriv, tag) != false {
        FIXME!("Application uses ddrawex's private GUID.\n");
    }

    IDirectDrawSurface4_FreePrivateData((*surface).parent, tag)
}

unsafe extern "system" fn ddrawex_surface4_GetUniquenessValue(iface: *mut IDirectDrawSurface4, value: *mut DWORD) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    return IDirectDrawSurface4_GetUniquenessValue((*surface).parent, value);
}

unsafe extern "system" fn ddrawex_surface4_ChangeUniquenessValue(
    iface: *mut IDirectDrawSurface4,
) -> HRESULT {
    let surface: *mut ddrawex_surface = impl_from_IDirectDrawSurface4(iface);

    IDirectDrawSurface4_ChangeUniquenessValue((*surface).parent)
}
unsafe extern "C" fn unsafe_impl_from_IDirectDrawSurface3(iface: *mut IDirectDrawSurface3) -> *mut ddrawex_surface {
    if iface.is_null() || (*iface).lpVtbl != &raw const ddrawex_surface3_vtbl {
        return core::ptr::null_mut();
    }
    return impl_from_IDirectDrawSurface3(iface);
}
#[no_mangle]
pub unsafe extern "C" fn unsafe_impl_from_IDirectDrawSurface4(iface: *mut IDirectDrawSurface4) -> *mut ddrawex_surface {
    if iface.is_null() || (*iface).lpVtbl != &raw const ddrawex_surface4_vtbl {
        return core::ptr::null_mut();
    }
    return impl_from_IDirectDrawSurface4(iface);
}
#[no_mangle]
pub unsafe extern "C" fn dds_get_outer(inner: *mut IDirectDrawSurface4) -> *mut IDirectDrawSurface4 {
    let mut outer: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut size: DWORD = core::mem::size_of::<*mut IDirectDrawSurface4>() as DWORD;
    let mut hr: HRESULT;
    if inner.is_null() {
        return core::ptr::null_mut();
    }

    hr = IDirectDrawSurface4_GetPrivateData(
        inner,
        &raw const IID_DDrawexPriv,
        &raw mut outer as LPVOID,
        &raw mut size,
    );
    if (hr < 0) || outer.is_null() {
        let mut impl_: *mut ddrawex_surface = core::ptr::null_mut();

        impl_ = (calloc(1, (core::mem::size_of::<ddrawex_surface>()) as _)).cast();
        (*impl_).ref_ = 1;
        (*impl_).IDirectDrawSurface3_iface.lpVtbl = &raw const ddrawex_surface3_vtbl as *const IDirectDrawSurface3Vtbl;
        (*impl_).IDirectDrawSurface4_iface.lpVtbl = &raw const ddrawex_surface4_vtbl as *const IDirectDrawSurface4Vtbl;
        IDirectDrawSurface4_AddRef(inner);
        (*impl_).parent = inner;

        outer = &raw mut (*impl_).IDirectDrawSurface4_iface;

        hr = IDirectDrawSurface4_SetPrivateData(
            inner,
            &raw const IID_DDrawexPriv,
            &raw mut outer as LPVOID,
            core::mem::size_of::<*mut IDirectDrawSurface4>() as DWORD,
            0, /* Flags */
        );
        if hr < 0 {
            ERR!("IDirectDrawSurface4_SetPrivateData failed\n");
        }
    }

    outer
}
#[no_mangle]
pub unsafe extern "C" fn prepare_permanent_dc(iface: *mut IDirectDrawSurface4) -> HRESULT {
    let surface: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(iface);
    let mut hr: HRESULT;

    (*surface).permanent_dc = (TRUE as i32);
    hr = IDirectDrawSurface4_GetDC((*surface).parent, &raw mut (*surface).hdc);
    if hr < 0 {
        return hr;
    }
    return IDirectDrawSurface4_ReleaseDC((*surface).parent, (*surface).hdc);
}

// COM vtable tables — generated from surface.c by vtbl_gen.py
/// surface.c:1078 `static const IDirectDrawSurface3Vtbl ddrawex_surface3_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex_surface3_vtbl: IDirectDrawSurface3Vtbl = IDirectDrawSurface3Vtbl {
    QueryInterface: Some(ddrawex_surface3_QueryInterface),
    AddRef: Some(ddrawex_surface3_AddRef),
    Release: Some(ddrawex_surface3_Release),
    AddAttachedSurface: Some(ddrawex_surface3_AddAttachedSurface),
    AddOverlayDirtyRect: Some(ddrawex_surface3_AddOverlayDirtyRect),
    Blt: Some(ddrawex_surface3_Blt),
    BltBatch: Some(ddrawex_surface3_BltBatch),
    BltFast: Some(ddrawex_surface3_BltFast),
    DeleteAttachedSurface: Some(ddrawex_surface3_DeleteAttachedSurface),
    EnumAttachedSurfaces: Some(ddrawex_surface3_EnumAttachedSurfaces),
    EnumOverlayZOrders: Some(ddrawex_surface3_EnumOverlayZOrders),
    Flip: Some(ddrawex_surface3_Flip),
    GetAttachedSurface: Some(ddrawex_surface3_GetAttachedSurface),
    GetBltStatus: Some(ddrawex_surface3_GetBltStatus),
    GetCaps: Some(ddrawex_surface3_GetCaps),
    GetClipper: Some(ddrawex_surface3_GetClipper),
    GetColorKey: Some(ddrawex_surface3_GetColorKey),
    GetDC: Some(ddrawex_surface3_GetDC),
    GetFlipStatus: Some(ddrawex_surface3_GetFlipStatus),
    GetOverlayPosition: Some(ddrawex_surface3_GetOverlayPosition),
    GetPalette: Some(ddrawex_surface3_GetPalette),
    GetPixelFormat: Some(ddrawex_surface3_GetPixelFormat),
    GetSurfaceDesc: Some(ddrawex_surface3_GetSurfaceDesc),
    Initialize: Some(ddrawex_surface3_Initialize),
    IsLost: Some(ddrawex_surface3_IsLost),
    Lock: Some(ddrawex_surface3_Lock),
    ReleaseDC: Some(ddrawex_surface3_ReleaseDC),
    Restore: Some(ddrawex_surface3_Restore),
    SetClipper: Some(ddrawex_surface3_SetClipper),
    SetColorKey: Some(ddrawex_surface3_SetColorKey),
    SetOverlayPosition: Some(ddrawex_surface3_SetOverlayPosition),
    SetPalette: Some(ddrawex_surface3_SetPalette),
    Unlock: Some(ddrawex_surface3_Unlock),
    UpdateOverlay: Some(ddrawex_surface3_UpdateOverlay),
    UpdateOverlayDisplay: Some(ddrawex_surface3_UpdateOverlayDisplay),
    UpdateOverlayZOrder: Some(ddrawex_surface3_UpdateOverlayZOrder),
    GetDDInterface: Some(ddrawex_surface3_GetDDInterface),
    PageLock: Some(ddrawex_surface3_PageLock),
    PageUnlock: Some(ddrawex_surface3_PageUnlock),
    SetSurfaceDesc: Some(ddrawex_surface3_SetSurfaceDesc),
};

/// surface.c:1122 `static const IDirectDrawSurface4Vtbl ddrawex_surface4_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex_surface4_vtbl: IDirectDrawSurface4Vtbl = IDirectDrawSurface4Vtbl {
    QueryInterface: Some(ddrawex_surface4_QueryInterface),
    AddRef: Some(ddrawex_surface4_AddRef),
    Release: Some(ddrawex_surface4_Release),
    AddAttachedSurface: Some(ddrawex_surface4_AddAttachedSurface),
    AddOverlayDirtyRect: Some(ddrawex_surface4_AddOverlayDirtyRect),
    Blt: Some(ddrawex_surface4_Blt),
    BltBatch: Some(ddrawex_surface4_BltBatch),
    BltFast: Some(ddrawex_surface4_BltFast),
    DeleteAttachedSurface: Some(ddrawex_surface4_DeleteAttachedSurface),
    EnumAttachedSurfaces: Some(ddrawex_surface4_EnumAttachedSurfaces),
    EnumOverlayZOrders: Some(ddrawex_surface4_EnumOverlayZOrders),
    Flip: Some(ddrawex_surface4_Flip),
    GetAttachedSurface: Some(ddrawex_surface4_GetAttachedSurface),
    GetBltStatus: Some(ddrawex_surface4_GetBltStatus),
    GetCaps: Some(ddrawex_surface4_GetCaps),
    GetClipper: Some(ddrawex_surface4_GetClipper),
    GetColorKey: Some(ddrawex_surface4_GetColorKey),
    GetDC: Some(ddrawex_surface4_GetDC),
    GetFlipStatus: Some(ddrawex_surface4_GetFlipStatus),
    GetOverlayPosition: Some(ddrawex_surface4_GetOverlayPosition),
    GetPalette: Some(ddrawex_surface4_GetPalette),
    GetPixelFormat: Some(ddrawex_surface4_GetPixelFormat),
    GetSurfaceDesc: Some(ddrawex_surface4_GetSurfaceDesc),
    Initialize: Some(ddrawex_surface4_Initialize),
    IsLost: Some(ddrawex_surface4_IsLost),
    Lock: Some(ddrawex_surface4_Lock),
    ReleaseDC: Some(ddrawex_surface4_ReleaseDC),
    Restore: Some(ddrawex_surface4_Restore),
    SetClipper: Some(ddrawex_surface4_SetClipper),
    SetColorKey: Some(ddrawex_surface4_SetColorKey),
    SetOverlayPosition: Some(ddrawex_surface4_SetOverlayPosition),
    SetPalette: Some(ddrawex_surface4_SetPalette),
    Unlock: Some(ddrawex_surface4_Unlock),
    UpdateOverlay: Some(ddrawex_surface4_UpdateOverlay),
    UpdateOverlayDisplay: Some(ddrawex_surface4_UpdateOverlayDisplay),
    UpdateOverlayZOrder: Some(ddrawex_surface4_UpdateOverlayZOrder),
    GetDDInterface: Some(ddrawex_surface4_GetDDInterface),
    PageLock: Some(ddrawex_surface4_PageLock),
    PageUnlock: Some(ddrawex_surface4_PageUnlock),
    SetSurfaceDesc: Some(ddrawex_surface4_SetSurfaceDesc),
    SetPrivateData: Some(ddrawex_surface4_SetPrivateData),
    GetPrivateData: Some(ddrawex_surface4_GetPrivateData),
    FreePrivateData: Some(ddrawex_surface4_FreePrivateData),
    GetUniquenessValue: Some(ddrawex_surface4_GetUniquenessValue),
    ChangeUniquenessValue: Some(ddrawex_surface4_ChangeUniquenessValue),
};
