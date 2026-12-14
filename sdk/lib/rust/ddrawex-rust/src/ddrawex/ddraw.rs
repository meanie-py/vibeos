use crate::ddrawex::surface::dds_get_outer;
use crate::ddrawex::surface::prepare_permanent_dc;
use crate::ddrawex::surface::unsafe_impl_from_IDirectDrawSurface4;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
#[repr(C)]
#[derive(Copy, Clone)]
pub struct enummodes_ctx {
    pub orig_cb: LPDDENUMMODESCALLBACK,
    pub orig_ctx: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumsurfaces4_ctx {
    pub orig_cb: LPDDENUMSURFACESCALLBACK2,
    pub orig_ctx: *mut core::ffi::c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct enumsurfaces_ctx {
    pub orig_cb: LPDDENUMSURFACESCALLBACK,
    pub orig_ctx: *mut core::ffi::c_void,
}
unsafe extern "C" fn impl_from_IDirectDraw(iface: *mut IDirectDraw) -> *mut ddrawex {
    return CONTAINING_RECORD!(iface, ddrawex, IDirectDraw_iface);
}

unsafe extern "C" fn impl_from_IDirectDraw2(iface: *mut IDirectDraw2) -> *mut ddrawex {
    return CONTAINING_RECORD!(iface, ddrawex, IDirectDraw2_iface);
}
unsafe extern "C" fn impl_from_IDirectDraw3(iface: *mut IDirectDraw3) -> *mut ddrawex {
    CONTAINING_RECORD!(iface, ddrawex, IDirectDraw3_iface)
}

unsafe extern "C" fn impl_from_IDirectDraw4(iface: *mut IDirectDraw4) -> *mut ddrawex {
    return CONTAINING_RECORD!(iface, ddrawex, IDirectDraw4_iface);
}
unsafe extern "system" fn ddrawex4_QueryInterface(iface: *mut IDirectDraw4, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    if riid.is_null() {
        *out = core::ptr::null_mut();
        return DDERR_INVALIDPARAMS;
    }

    if IsEqualGUID!(&IID_IDirectDraw4, riid) || IsEqualGUID!(&IID_IUnknown, riid) {
        *out = core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IDirectDraw3, riid) {
        *out = core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IDirectDraw2, riid) {
        *out = core::ptr::addr_of_mut!((*ddrawex).IDirectDraw2_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(&IID_IDirectDraw, riid) {
        *out = core::ptr::addr_of_mut!((*ddrawex).IDirectDraw_iface) as *mut core::ffi::c_void;
    } else {
        *out = core::ptr::null_mut();
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(riid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ddrawex3_QueryInterface(iface: *mut IDirectDraw3, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    ddrawex4_QueryInterface(&raw mut (*ddrawex).IDirectDraw4_iface, riid, out)
}
unsafe extern "system" fn ddrawex2_QueryInterface(iface: *mut IDirectDraw2, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_QueryInterface(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), riid, out);
}
unsafe extern "system" fn ddrawex1_QueryInterface(iface: *mut IDirectDraw, riid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_QueryInterface(&raw mut (*ddrawex).IDirectDraw4_iface, riid, out);
}
unsafe extern "system" fn ddrawex4_AddRef(iface: *mut IDirectDraw4) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*ddrawex).ref_) as *mut core::ffi::c_long) as ULONG;

    return refcount;
}
unsafe extern "system" fn ddrawex3_AddRef(iface: *mut IDirectDraw3) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_AddRef(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex2_AddRef(iface: *mut IDirectDraw2) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_AddRef(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex1_AddRef(iface: *mut IDirectDraw) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);
    return ddrawex4_AddRef(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex4_Release(iface: *mut IDirectDraw4) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*ddrawex).ref_) as *mut core::ffi::c_long) as ULONG;

    if refcount == 0 {
        IDirectDraw4_Release((*ddrawex).parent);
        free((ddrawex).cast());
    }

    return refcount;
}
unsafe extern "system" fn ddrawex3_Release(iface: *mut IDirectDraw3) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_Release(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex2_Release(iface: *mut IDirectDraw2) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_Release(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex1_Release(iface: *mut IDirectDraw) -> ULONG {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_Release(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}

unsafe extern "system" fn ddrawex4_Compact(iface: *mut IDirectDraw4) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_Compact((*ddrawex).parent);
}
unsafe extern "system" fn ddrawex3_Compact(iface: *mut IDirectDraw3) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    return ddrawex4_Compact(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex2_Compact(iface: *mut IDirectDraw2) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    DPRINT1!("iface {:p}.\n", iface);

    return ddrawex4_Compact(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex1_Compact(iface: *mut IDirectDraw) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_Compact(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}

unsafe extern "system" fn ddrawex4_CreateClipper(
    iface: *mut IDirectDraw4,
    flags: DWORD,
    clipper: *mut *mut IDirectDrawClipper,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    if !outer_unknown.is_null() {
        FIXME!("Test and implement aggregation for ddrawex clippers.\n");
    }

    return IDirectDraw4_CreateClipper((*ddrawex).parent, flags, clipper, outer_unknown);
}
unsafe extern "system" fn ddrawex3_CreateClipper(iface: *mut IDirectDraw3, flags: DWORD, clipper: *mut *mut IDirectDrawClipper, outer_unknown: *mut IUnknown) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_CreateClipper(&raw mut (*ddrawex).IDirectDraw4_iface, flags, clipper, outer_unknown);
}
unsafe extern "system" fn ddrawex2_CreateClipper(iface: *mut IDirectDraw2, flags: DWORD, clipper: *mut *mut IDirectDrawClipper, outer_unknown: *mut IUnknown) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_CreateClipper(&raw mut (*ddrawex).IDirectDraw4_iface, flags, clipper, outer_unknown);
}
unsafe extern "system" fn ddrawex1_CreateClipper(iface: *mut IDirectDraw, flags: DWORD, clipper: *mut *mut IDirectDrawClipper, outer_unknown: *mut IUnknown) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_CreateClipper(&raw mut (*ddrawex).IDirectDraw4_iface, flags, clipper, outer_unknown);
}

unsafe extern "system" fn ddrawex4_CreatePalette(
    iface: *mut IDirectDraw4,
    flags: DWORD,
    entries: *mut PALETTEENTRY,
    palette: *mut *mut IDirectDrawPalette,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    /* This may require a wrapper interface for palettes too which handles this. */
    if !outer_unknown.is_null() {
        FIXME!("Test and implement aggregation for ddrawex palettes.\n");
    }

    return IDirectDraw4_CreatePalette(
        (*ddrawex).parent,
        flags,
        entries,
        palette,
        outer_unknown,
    );
}
unsafe extern "system" fn ddrawex3_CreatePalette(
    iface: *mut IDirectDraw3,
    flags: DWORD,
    entries: *mut PALETTEENTRY,
    palette: *mut *mut IDirectDrawPalette,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_CreatePalette(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        flags,
        entries,
        palette,
        outer_unknown,
    );
}
unsafe extern "system" fn ddrawex2_CreatePalette(
    iface: *mut IDirectDraw2,
    flags: DWORD,
    entries: *mut PALETTEENTRY,
    palette: *mut *mut IDirectDrawPalette,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_CreatePalette(
        &raw mut (*ddrawex).IDirectDraw4_iface,
        flags,
        entries,
        palette,
        outer_unknown,
    );
}
unsafe extern "system" fn ddrawex1_CreatePalette(
    iface: *mut IDirectDraw,
    flags: DWORD,
    entries: *mut PALETTEENTRY,
    palette: *mut *mut IDirectDrawPalette,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);
    return ddrawex4_CreatePalette(
        &raw mut (*ddrawex).IDirectDraw4_iface,
        flags,
        entries,
        palette,
        outer_unknown,
    );
}
unsafe extern "system" fn ddrawex4_CreateSurface(
    iface: *mut IDirectDraw4,
    desc: *mut DDSURFACEDESC2,
    surface: *mut *mut IDirectDrawSurface4,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    let mut hr: HRESULT = 0;
    let perm_dc_flags: DWORD = DDSCAPS_VIDEOMEMORY | DDSCAPS_SYSTEMMEMORY;
    let mut permanent_dc: BOOL;
    let mut inner_surface: *mut IDirectDrawSurface4 = core::ptr::null_mut();

    if !outer_unknown.is_null() {
        FIXME!("Implement aggregation for ddrawex surfaces.\n");
    }

    if ((*desc).ddsCaps.dwCaps & perm_dc_flags) == perm_dc_flags {
        permanent_dc = (TRUE) as BOOL;
        (*desc).ddsCaps.dwCaps &= !DDSCAPS_VIDEOMEMORY;
        (*desc).ddsCaps.dwCaps |= DDSCAPS_OWNDC;
    } else {
        permanent_dc = (FALSE) as BOOL;
    }

    hr = IDirectDraw4_CreateSurface((*ddrawex).parent, desc, &mut inner_surface, outer_unknown);
    if ((hr) < 0) {
        *surface = core::ptr::null_mut();
        return hr;
    }

    *surface = dds_get_outer(inner_surface);
    IDirectDrawSurface4_Release(inner_surface);

    if permanent_dc != 0 {
        prepare_permanent_dc(*surface);
    }

    hr
}
#[no_mangle]
pub unsafe extern "C" fn DDSD_to_DDSD2(in_: *const DDSURFACEDESC, out: *mut DDSURFACEDESC2) {
    memset(out as *mut ::core::ffi::c_void, 0 as i32, ::core::mem::size_of::<DDSURFACEDESC2>());
    (*out).dwSize = ::core::mem::size_of::<DDSURFACEDESC2>() as DWORD;
    (*out).dwFlags = (*in_).dwFlags;
    if (*in_).dwFlags & DDSD_WIDTH as DWORD != 0 {
        (*out).dwWidth = (*in_).dwWidth;
    }
    if (*in_).dwFlags & DDSD_HEIGHT as DWORD != 0 {
        (*out).dwHeight = (*in_).dwHeight;
    }
    if (*in_).dwFlags & DDSD_PIXELFORMAT as DWORD != 0 {
        (*out).__bindgen_anon_5.ddpfPixelFormat = (*in_).ddpfPixelFormat;
    }
    if (*in_).dwFlags & DDSD_CAPS as DWORD != 0 {
        (*out).ddsCaps.dwCaps = (*in_).ddsCaps.dwCaps;
    }
    if (*in_).dwFlags & DDSD_PITCH as DWORD != 0 {
        (*out).__bindgen_anon_1.lPitch = (*in_).__bindgen_anon_1.lPitch;
    }
    if (*in_).dwFlags & DDSD_BACKBUFFERCOUNT as DWORD != 0 {
        (*out).__bindgen_anon_2.dwBackBufferCount = (*in_).dwBackBufferCount;
    }
    if (*in_).dwFlags & DDSD_ZBUFFERBITDEPTH as DWORD != 0 {
        (*out).__bindgen_anon_3.dwMipMapCount = (*in_).__bindgen_anon_2.dwZBufferBitDepth;
    }
    if (*in_).dwFlags & DDSD_ALPHABITDEPTH as DWORD != 0 {
        (*out).dwAlphaBitDepth = (*in_).dwAlphaBitDepth;
    }
    (*out).lpSurface = (*in_).lpSurface;
    if (*in_).dwFlags & DDSD_CKDESTOVERLAY as DWORD != 0 {
        (*out).__bindgen_anon_4.ddckCKDestOverlay = (*in_).ddckCKDestOverlay;
    }
    if (*in_).dwFlags & DDSD_CKDESTBLT as DWORD != 0 {
        (*out).ddckCKDestBlt = (*in_).ddckCKDestBlt;
    }
    if (*in_).dwFlags & DDSD_CKSRCOVERLAY as DWORD != 0 {
        (*out).ddckCKSrcOverlay = (*in_).ddckCKSrcOverlay;
    }
    if (*in_).dwFlags & DDSD_CKSRCBLT as DWORD != 0 {
        (*out).ddckCKSrcBlt = (*in_).ddckCKSrcBlt;
    }
    if (*in_).dwFlags & DDSD_MIPMAPCOUNT as DWORD != 0 {
        (*out).__bindgen_anon_3.dwMipMapCount = (*in_).__bindgen_anon_2.dwMipMapCount;
    }
    if (*in_).dwFlags & DDSD_REFRESHRATE as DWORD != 0 {
        (*out).__bindgen_anon_3.dwRefreshRate = (*in_).__bindgen_anon_2.dwRefreshRate;
    }
    if (*in_).dwFlags & DDSD_LINEARSIZE as DWORD != 0 {
        (*out).__bindgen_anon_1.dwLinearSize = (*in_).__bindgen_anon_1.dwLinearSize;
    }
}
#[no_mangle]
pub unsafe extern "C" fn DDSD2_to_DDSD(in_: *const DDSURFACEDESC2, out: *mut DDSURFACEDESC) {
    memset(
        out as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DDSURFACEDESC>(),
    );
    (*out).dwSize = core::mem::size_of::<DDSURFACEDESC>() as DWORD;
    (*out).dwFlags = (*in_).dwFlags;
    if (*in_).dwFlags & DDSD_WIDTH as DWORD != 0 {
        (*out).dwWidth = (*in_).dwWidth;
    }
    if (*in_).dwFlags & DDSD_HEIGHT as DWORD != 0 {
        (*out).dwHeight = (*in_).dwHeight;
    }
    if (*in_).dwFlags & DDSD_PIXELFORMAT as DWORD != 0 {
        (*out).ddpfPixelFormat = (*in_).__bindgen_anon_5.ddpfPixelFormat;
    }
    if (*in_).dwFlags & DDSD_CAPS as DWORD != 0 {
        (*out).ddsCaps.dwCaps = (*in_).ddsCaps.dwCaps;
    }
    if (*in_).dwFlags & DDSD_PITCH as DWORD != 0 {
        (*out).__bindgen_anon_1.lPitch = (*in_).__bindgen_anon_1.lPitch;
    }
    if (*in_).dwFlags & DDSD_BACKBUFFERCOUNT as DWORD != 0 {
        (*out).dwBackBufferCount = (*in_).__bindgen_anon_2.dwBackBufferCount;
    }
    if (*in_).dwFlags & DDSD_ZBUFFERBITDEPTH as DWORD != 0 {
        (*out).__bindgen_anon_2.dwZBufferBitDepth = (*in_).__bindgen_anon_3.dwMipMapCount;
    }
    if (*in_).dwFlags & DDSD_ALPHABITDEPTH as DWORD != 0 {
        (*out).dwAlphaBitDepth = (*in_).dwAlphaBitDepth;
    }
    (*out).lpSurface = (*in_).lpSurface;
    if (*in_).dwFlags & DDSD_CKDESTOVERLAY as DWORD != 0 {
        (*out).ddckCKDestOverlay = (*in_).__bindgen_anon_4.ddckCKDestOverlay;
    }
    if (*in_).dwFlags & DDSD_CKDESTBLT as DWORD != 0 {
        (*out).ddckCKDestBlt = (*in_).ddckCKDestBlt;
    }
    if (*in_).dwFlags & DDSD_CKSRCOVERLAY as DWORD != 0 {
        (*out).ddckCKSrcOverlay = (*in_).ddckCKSrcOverlay;
    }
    if (*in_).dwFlags & DDSD_CKSRCBLT as DWORD != 0 {
        (*out).ddckCKSrcBlt = (*in_).ddckCKSrcBlt;
    }
    if (*in_).dwFlags & DDSD_MIPMAPCOUNT as DWORD != 0 {
        (*out).__bindgen_anon_2.dwMipMapCount = (*in_).__bindgen_anon_3.dwMipMapCount;
    }
    if (*in_).dwFlags & DDSD_REFRESHRATE as DWORD != 0 {
        (*out).__bindgen_anon_2.dwRefreshRate = (*in_).__bindgen_anon_3.dwRefreshRate;
    }
    if (*in_).dwFlags & DDSD_LINEARSIZE as DWORD != 0 {
        (*out).__bindgen_anon_1.dwLinearSize = (*in_).__bindgen_anon_1.dwLinearSize;
    }
    if (*in_).dwFlags & DDSD_TEXTURESTAGE as DWORD != 0 {
        WARN!("Does not exist in DDSURFACEDESC: DDSD_TEXTURESTAGE\n");
    }
    if (*in_).dwFlags & DDSD_FVF as DWORD != 0 {
        WARN!("Does not exist in DDSURFACEDESC: DDSD_FVF\n");
    }
    if (*in_).dwFlags & DDSD_SRCVBHANDLE as DWORD != 0 {
        WARN!("Does not exist in DDSURFACEDESC: DDSD_SRCVBHANDLE\n");
    }
    (*out).dwFlags &= !(DDSD_TEXTURESTAGE | DDSD_FVF | DDSD_SRCVBHANDLE)
        as DWORD;
}

unsafe extern "system" fn ddrawex3_CreateSurface(
    iface: *mut IDirectDraw3,
    desc: *mut DDSURFACEDESC,
    surface: *mut *mut IDirectDrawSurface,
    outer_unknown: *mut IUnknown,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();
    let mut surf4: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut hr: HRESULT;

    DDSD_to_DDSD2(desc, &mut ddsd2 as *mut DDSURFACEDESC2);
    hr = ddrawex4_CreateSurface(
        &mut (*ddrawex).IDirectDraw4_iface,
        &mut ddsd2 as *mut DDSURFACEDESC2,
        &mut surf4 as *mut *mut IDirectDrawSurface4,
        outer_unknown,
    );
    if hr < 0 {
        *surface = core::ptr::null_mut();
        return hr;
    }

    IDirectDrawSurface4_QueryInterface(
        surf4,
        &IID_IDirectDrawSurface,
        surface as *mut *mut core::ffi::c_void,
    );
    IDirectDrawSurface4_Release(surf4);
    hr
}
unsafe extern "system" fn ddrawex2_CreateSurface(iface: *mut IDirectDraw2, desc: *mut DDSURFACEDESC, surface: *mut *mut IDirectDrawSurface, outer_unknown: *mut IUnknown) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex3_CreateSurface(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), desc, surface, outer_unknown);
}
unsafe extern "system" fn ddrawex1_CreateSurface(iface: *mut IDirectDraw, desc: *mut DDSURFACEDESC, surface: *mut *mut IDirectDrawSurface, outer_unknown: *mut IUnknown) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex3_CreateSurface(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), desc, surface, outer_unknown);
}

unsafe extern "system" fn ddrawex4_DuplicateSurface(
    iface: *mut IDirectDraw4,
    src: *mut IDirectDrawSurface4,
    dst: *mut *mut IDirectDrawSurface4,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    let src_impl: *mut ddrawex_surface = unsafe_impl_from_IDirectDrawSurface4(src);

    return IDirectDraw4_DuplicateSurface(
        (*ddrawex).parent,
        if !src_impl.is_null() { (*src_impl).parent } else { core::ptr::null_mut() },
        dst,
    );
}

unsafe extern "system" fn ddrawex3_DuplicateSurface(
    iface: *mut IDirectDraw3,
    src: *mut IDirectDrawSurface,
    dst: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut src_4: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut dst_4: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut hr: HRESULT;

    IDirectDrawSurface_QueryInterface(
        src,
        core::ptr::addr_of!(IID_IDirectDrawSurface4),
        &mut src_4 as *mut *mut IDirectDrawSurface4 as *mut *mut core::ffi::c_void,
    );
    hr = ddrawex4_DuplicateSurface(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        src_4,
        &mut dst_4,
    );
    IDirectDrawSurface4_Release(src_4);
    if hr < 0 {
        *dst = core::ptr::null_mut();
        return hr;
    }

    IDirectDrawSurface4_QueryInterface(
        dst_4,
        core::ptr::addr_of!(IID_IDirectDrawSurface),
        dst as *mut *mut core::ffi::c_void,
    );
    IDirectDrawSurface4_Release(dst_4);

    hr
}
unsafe extern "system" fn ddrawex2_DuplicateSurface(
    iface: *mut IDirectDraw2,
    src: *mut IDirectDrawSurface,
    dst: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex3_DuplicateSurface(&raw mut (*ddrawex).IDirectDraw3_iface, src, dst);
}
unsafe extern "system" fn ddrawex1_DuplicateSurface(
    iface: *mut IDirectDraw,
    src: *mut IDirectDrawSurface,
    dst: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex3_DuplicateSurface(&raw mut (*ddrawex).IDirectDraw3_iface, src, dst);
}

unsafe extern "system" fn ddrawex4_EnumDisplayModes(
    iface: *mut IDirectDraw4,
    flags: DWORD,
    desc: *mut DDSURFACEDESC2,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMMODESCALLBACK2,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_EnumDisplayModes((*ddrawex).parent, flags, desc, ctx, cb);
}

unsafe extern "system" fn enum_modes_cb2(ddsd2: *mut DDSURFACEDESC2, vctx: *mut ::core::ffi::c_void) -> HRESULT {
    let ctx: *mut enummodes_ctx = vctx as *mut enummodes_ctx;
    let mut ddsd: DDSURFACEDESC = core::mem::zeroed();
    DDSD2_to_DDSD(ddsd2, &mut ddsd as *mut DDSURFACEDESC);
    return ((*ctx).orig_cb.unwrap_unchecked())(
        &mut ddsd as *mut DDSURFACEDESC,
        (*ctx).orig_ctx as LPVOID,
    );
}

unsafe extern "system" fn ddrawex3_EnumDisplayModes(
    iface: *mut IDirectDraw3,
    flags: DWORD,
    desc: *mut DDSURFACEDESC,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMMODESCALLBACK,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut cb_ctx: enummodes_ctx = enummodes_ctx {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut::<core::ffi::c_void>(),
    };
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();

    if !desc.is_null() {
        DDSD_to_DDSD2(desc, core::ptr::addr_of_mut!(ddsd2));
    }
    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    return ddrawex4_EnumDisplayModes(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        flags,
        if !desc.is_null() {
            core::ptr::addr_of_mut!(ddsd2)
        } else {
            core::ptr::null_mut::<DDSURFACEDESC2>()
        },
        core::ptr::addr_of_mut!(cb_ctx) as *mut core::ffi::c_void,
        Some(enum_modes_cb2),
    );
}
unsafe extern "system" fn ddrawex2_EnumDisplayModes(
    iface: *mut IDirectDraw2,
    flags: DWORD,
    desc: *mut DDSURFACEDESC,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMMODESCALLBACK,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex3_EnumDisplayModes(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), flags, desc, ctx, cb);
}
unsafe extern "system" fn ddrawex1_EnumDisplayModes(iface: *mut IDirectDraw, flags: DWORD, desc: *mut DDSURFACEDESC, ctx: *mut core::ffi::c_void, cb: LPDDENUMMODESCALLBACK) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex3_EnumDisplayModes(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), flags, desc, ctx, cb);
}
unsafe extern "system" fn enum_surfaces_wrapper(surf4: *mut IDirectDrawSurface4, ddsd2: *mut DDSURFACEDESC2, vctx: *mut ::core::ffi::c_void) -> HRESULT {
    let ctx: *mut enumsurfaces4_ctx = vctx as *mut enumsurfaces4_ctx;
    let outer: *mut IDirectDrawSurface4 = dds_get_outer(surf4);
    IDirectDrawSurface4_AddRef(outer);
    IDirectDrawSurface4_Release(surf4);

    return ((*ctx).orig_cb).unwrap_unchecked()(
        outer,
        ddsd2,
        (*ctx).orig_ctx,
    );
}

unsafe extern "system" fn ddrawex4_EnumSurfaces(
    iface: *mut IDirectDraw4,
    flags: DWORD,
    desc: *mut DDSURFACEDESC2,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK2,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    let mut cb_ctx: enumsurfaces4_ctx = enumsurfaces4_ctx {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut::<core::ffi::c_void>(),
    };

    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    return IDirectDraw4_EnumSurfaces(
        (*ddrawex).parent,
        flags,
        desc,
        core::ptr::addr_of_mut!(cb_ctx) as LPVOID,
        Some(enum_surfaces_wrapper),
    );
}
unsafe extern "system" fn enum_surfaces_cb2(surf4: *mut IDirectDrawSurface4, ddsd2: *mut DDSURFACEDESC2, vctx: *mut ::core::ffi::c_void) -> HRESULT {
    let ctx: *mut enumsurfaces_ctx = vctx as *mut enumsurfaces_ctx;
    let mut surf1: *mut IDirectDrawSurface = core::ptr::null_mut::<IDirectDrawSurface>();
    let mut ddsd: DDSURFACEDESC = core::mem::zeroed();

    /* Keep the reference, it goes to the application */
    IDirectDrawSurface4_QueryInterface(
        surf4,
        core::ptr::addr_of!(IID_IDirectDrawSurface),
        core::ptr::addr_of_mut!(surf1) as *mut *mut core::ffi::c_void,
    );
    /* Release the reference this function got */
    IDirectDrawSurface4_Release(surf4);

    DDSD2_to_DDSD(ddsd2, core::ptr::addr_of_mut!(ddsd));
    return ((*ctx).orig_cb.unwrap_unchecked())(
        surf1 as LPDIRECTDRAWSURFACE,
        core::ptr::addr_of_mut!(ddsd),
        (*ctx).orig_ctx as LPVOID,
    );
}

unsafe extern "system" fn ddrawex3_EnumSurfaces(
    iface: *mut IDirectDraw3,
    flags: DWORD,
    desc: *mut DDSURFACEDESC,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();
    let mut cb_ctx: enumsurfaces_ctx = enumsurfaces_ctx {
        orig_cb: None,
        orig_ctx: core::ptr::null_mut(),
    };

    DDSD_to_DDSD2(desc, core::ptr::addr_of_mut!(ddsd2));
    cb_ctx.orig_cb = cb;
    cb_ctx.orig_ctx = ctx;
    return ddrawex4_EnumSurfaces(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        flags,
        core::ptr::addr_of_mut!(ddsd2),
        core::ptr::addr_of_mut!(cb_ctx) as *mut core::ffi::c_void,
        Some(enum_surfaces_cb2),
    );
}
unsafe extern "system" fn ddrawex2_EnumSurfaces(
    iface: *mut IDirectDraw2,
    flags: DWORD,
    desc: *mut DDSURFACEDESC,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex3_EnumSurfaces(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), flags, desc, ctx, cb);
}
unsafe extern "system" fn ddrawex1_EnumSurfaces(
    iface: *mut IDirectDraw,
    flags: DWORD,
    desc: *mut DDSURFACEDESC,
    ctx: *mut core::ffi::c_void,
    cb: LPDDENUMSURFACESCALLBACK,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex3_EnumSurfaces(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), flags, desc, ctx, cb);
}
unsafe extern "system" fn ddrawex4_FlipToGDISurface(iface: *mut IDirectDraw4) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_FlipToGDISurface((*ddrawex).parent);
}
unsafe extern "system" fn ddrawex3_FlipToGDISurface(iface: *mut IDirectDraw3) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    ddrawex4_FlipToGDISurface(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface))
}
unsafe extern "system" fn ddrawex2_FlipToGDISurface(iface: *mut IDirectDraw2) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_FlipToGDISurface(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex1_FlipToGDISurface(iface: *mut IDirectDraw) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_FlipToGDISurface(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex4_GetCaps(
    iface: *mut IDirectDraw4,
    driver_caps: *mut DDCAPS,
    hel_caps: *mut DDCAPS,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_GetCaps((*ddrawex).parent, driver_caps, hel_caps);
}
unsafe extern "system" fn ddrawex3_GetCaps(
    iface: *mut IDirectDraw3,
    driver_caps: *mut DDCAPS,
    hel_caps: *mut DDCAPS,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_GetCaps(&raw mut (*ddrawex).IDirectDraw4_iface, driver_caps, hel_caps);
}
unsafe extern "system" fn ddrawex2_GetCaps(
    iface: *mut IDirectDraw2,
    driver_caps: *mut DDCAPS,
    hel_caps: *mut DDCAPS,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_GetCaps(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        driver_caps,
        hel_caps,
    );
}
unsafe extern "system" fn ddrawex1_GetCaps(
    iface: *mut IDirectDraw,
    driver_caps: *mut DDCAPS,
    hel_caps: *mut DDCAPS,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_GetCaps(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        driver_caps,
        hel_caps,
    );
}

unsafe extern "system" fn ddrawex4_GetDisplayMode(iface: *mut IDirectDraw4, desc: *mut DDSURFACEDESC2) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_GetDisplayMode((*ddrawex).parent, desc);
}

unsafe extern "system" fn ddrawex3_GetDisplayMode(iface: *mut IDirectDraw3, desc: *mut DDSURFACEDESC) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut ddsd2: DDSURFACEDESC2 = core::mem::zeroed();
    let mut hr: HRESULT;

    hr = ddrawex4_GetDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), core::ptr::addr_of_mut!(ddsd2));
    DDSD2_to_DDSD(core::ptr::addr_of_mut!(ddsd2), desc);

    return hr;
}
unsafe extern "system" fn ddrawex2_GetDisplayMode(iface: *mut IDirectDraw2, desc: *mut DDSURFACEDESC) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex3_GetDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), desc);
}
unsafe extern "system" fn ddrawex1_GetDisplayMode(
    iface: *mut IDirectDraw,
    desc: *mut DDSURFACEDESC,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex3_GetDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw3_iface), desc);
}
unsafe extern "system" fn ddrawex4_GetFourCCCodes(
    iface: *mut IDirectDraw4,
    code_count: *mut DWORD,
    codes: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_GetFourCCCodes((*ddrawex).parent, code_count, codes);
}
unsafe extern "system" fn ddrawex3_GetFourCCCodes(
    iface: *mut IDirectDraw3,
    code_count: *mut DWORD,
    codes: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_GetFourCCCodes(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), code_count, codes);
}
unsafe extern "system" fn ddrawex2_GetFourCCCodes(
    iface: *mut IDirectDraw2,
    code_count: *mut DWORD,
    codes: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_GetFourCCCodes(&raw mut (*ddrawex).IDirectDraw4_iface, code_count, codes);
}
unsafe extern "system" fn ddrawex1_GetFourCCCodes(
    iface: *mut IDirectDraw,
    code_count: *mut DWORD,
    codes: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_GetFourCCCodes(&raw mut (*ddrawex).IDirectDraw4_iface, code_count, codes);
}

unsafe extern "system" fn ddrawex4_GetGDISurface(
    iface: *mut IDirectDraw4,
    gdi_surface: *mut *mut IDirectDrawSurface4,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    let mut inner: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IDirectDraw4_GetGDISurface((*ddrawex).parent, &mut inner);
    if 0 > hr {
        *gdi_surface = core::ptr::null_mut();
        return hr;
    }

    *gdi_surface = dds_get_outer(inner);
    IDirectDrawSurface4_AddRef(*gdi_surface);
    IDirectDrawSurface4_Release(inner);
    return hr;
}

unsafe extern "system" fn ddrawex3_GetGDISurface(
    iface: *mut IDirectDraw3,
    gdi_surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut surf4: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = ddrawex4_GetGDISurface(&raw mut (*ddrawex).IDirectDraw4_iface, &raw mut surf4);
    if hr < 0 {
        *gdi_surface = core::ptr::null_mut();
        return hr;
    }

    IDirectDrawSurface4_QueryInterface(
        surf4,
        &raw const IID_IDirectDrawSurface,
        gdi_surface as *mut *mut core::ffi::c_void,
    );
    IDirectDrawSurface4_Release(surf4);
    return hr;
}
unsafe extern "system" fn ddrawex2_GetGDISurface(
    iface: *mut IDirectDraw2,
    gdi_surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex3_GetGDISurface(&raw mut (*ddrawex).IDirectDraw3_iface, gdi_surface);
}
unsafe extern "system" fn ddrawex1_GetGDISurface(
    iface: *mut IDirectDraw,
    gdi_surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex3_GetGDISurface(&raw mut (*ddrawex).IDirectDraw3_iface, gdi_surface);
}
unsafe extern "system" fn ddrawex4_GetMonitorFrequency(
    iface: *mut IDirectDraw4,
    frequency: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_GetMonitorFrequency((*ddrawex).parent, frequency);
}
unsafe extern "system" fn ddrawex3_GetMonitorFrequency(iface: *mut IDirectDraw3, frequency: *mut DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_GetMonitorFrequency(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), frequency);
}
unsafe extern "system" fn ddrawex2_GetMonitorFrequency(iface: *mut IDirectDraw2, frequency: *mut DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_GetMonitorFrequency(&raw mut (*ddrawex).IDirectDraw4_iface, frequency);
}
unsafe extern "system" fn ddrawex1_GetMonitorFrequency(iface: *mut IDirectDraw, frequency: *mut DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_GetMonitorFrequency(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), frequency);
}

unsafe extern "system" fn ddrawex4_GetScanLine(iface: *mut IDirectDraw4, line: *mut DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_GetScanLine((*ddrawex).parent, line);
}
unsafe extern "system" fn ddrawex3_GetScanLine(iface: *mut IDirectDraw3, line: *mut DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_GetScanLine(&raw mut (*ddrawex).IDirectDraw4_iface, line);
}
unsafe extern "system" fn ddrawex2_GetScanLine(iface: *mut IDirectDraw2, line: *mut DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_GetScanLine(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), line);
}
unsafe extern "system" fn ddrawex1_GetScanLine(
    iface: *mut IDirectDraw,
    line: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);
    return ddrawex4_GetScanLine(&raw mut (*ddrawex).IDirectDraw4_iface, line);
}

unsafe extern "system" fn ddrawex4_GetVerticalBlankStatus(iface: *mut IDirectDraw4, status: *mut BOOL) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    return IDirectDraw4_GetVerticalBlankStatus((*ddrawex).parent, status);
}

unsafe extern "system" fn ddrawex3_GetVerticalBlankStatus(iface: *mut IDirectDraw3, status: *mut BOOL) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_GetVerticalBlankStatus(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), status);
}
unsafe extern "system" fn ddrawex2_GetVerticalBlankStatus(iface: *mut IDirectDraw2, status: *mut BOOL) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_GetVerticalBlankStatus(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), status);
}

static ddrawex1_GetVerticalBlankStatus: unsafe extern "system" fn(*mut IDirectDraw, *mut BOOL) -> HRESULT = {
    unsafe extern "system" fn ddrawex1_GetVerticalBlankStatus(iface: *mut IDirectDraw, status: *mut BOOL) -> HRESULT {
        let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);
        return ddrawex4_GetVerticalBlankStatus(&raw mut (*ddrawex).IDirectDraw4_iface, status);
    }
    ddrawex1_GetVerticalBlankStatus
};

unsafe extern "system" fn ddrawex4_Initialize(iface: *mut IDirectDraw4, guid: *mut GUID) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    WINE_TRACE!("iface %p, guid %s.\n", iface, debugstr_guid(guid));
    IDirectDraw4_Initialize((*ddrawex).parent, guid)
}
unsafe extern "system" fn ddrawex3_Initialize(iface: *mut IDirectDraw3, guid: *mut GUID) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_Initialize(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), guid);
}
unsafe extern "system" fn ddrawex2_Initialize(iface: *mut IDirectDraw2, guid: *mut GUID) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_Initialize(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), guid);
}

unsafe extern "system" fn ddrawex1_Initialize(iface: *mut IDirectDraw, guid: *mut GUID) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);
    return ddrawex4_Initialize(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), guid);
}
unsafe extern "system" fn ddrawex4_RestoreDisplayMode(iface: *mut IDirectDraw4) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_RestoreDisplayMode((*ddrawex).parent);
}

unsafe extern "system" fn ddrawex3_RestoreDisplayMode(iface: *mut IDirectDraw3) -> HRESULT {
    let mut ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_RestoreDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}

unsafe extern "system" fn ddrawex2_RestoreDisplayMode(iface: *mut IDirectDraw2) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_RestoreDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}
unsafe extern "system" fn ddrawex1_RestoreDisplayMode(iface: *mut IDirectDraw) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_RestoreDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface));
}

unsafe extern "system" fn ddrawex4_SetCooperativeLevel(iface: *mut IDirectDraw4, window: HWND, flags: DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    IDirectDraw4_SetCooperativeLevel((*ddrawex).parent, window, flags)
}
unsafe extern "system" fn ddrawex3_SetCooperativeLevel(iface: *mut IDirectDraw3, window: HWND, flags: DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_SetCooperativeLevel(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), window, flags);
}
unsafe extern "system" fn ddrawex2_SetCooperativeLevel(iface: *mut IDirectDraw2, window: HWND, flags: DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_SetCooperativeLevel(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), window, flags);
}
unsafe extern "system" fn ddrawex1_SetCooperativeLevel(
    iface: *mut IDirectDraw,
    window: HWND,
    flags: DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_SetCooperativeLevel(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), window, flags);
}

unsafe extern "system" fn ddrawex4_SetDisplayMode(
    iface: *mut IDirectDraw4,
    width: DWORD,
    height: DWORD,
    bpp: DWORD,
    refresh_rate: DWORD,
    flags: DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    IDirectDraw4_SetDisplayMode((*ddrawex).parent, width, height, bpp, refresh_rate, flags)
}
unsafe extern "system" fn ddrawex3_SetDisplayMode(iface: *mut IDirectDraw3, width: DWORD, height: DWORD, bpp: DWORD, refresh_rate: DWORD, flags: DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_SetDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), width, height, bpp, refresh_rate, flags);
}
unsafe extern "system" fn ddrawex2_SetDisplayMode(iface: *mut IDirectDraw2, width: DWORD, height: DWORD, bpp: DWORD, refresh_rate: DWORD, flags: DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_SetDisplayMode(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), width, height, bpp, refresh_rate, flags);
}
unsafe extern "system" fn ddrawex1_SetDisplayMode(iface: *mut IDirectDraw, width: DWORD, height: DWORD, bpp: DWORD) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);
    return ddrawex4_SetDisplayMode(&raw mut (*ddrawex).IDirectDraw4_iface, width, height, bpp, 0, 0);
}

unsafe extern "system" fn ddrawex4_WaitForVerticalBlank(iface: *mut IDirectDraw4, flags: DWORD, event: HANDLE) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);
    return IDirectDraw4_WaitForVerticalBlank((*ddrawex).parent, flags, event);
}
unsafe extern "system" fn ddrawex3_WaitForVerticalBlank(iface: *mut IDirectDraw3, flags: DWORD, event: HANDLE) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);

    return ddrawex4_WaitForVerticalBlank(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), flags, event);
}
unsafe extern "system" fn ddrawex2_WaitForVerticalBlank(
    iface: *mut IDirectDraw2,
    flags: DWORD,
    event: HANDLE,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);

    return ddrawex4_WaitForVerticalBlank(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), flags, event);
}

unsafe extern "system" fn ddrawex1_WaitForVerticalBlank(
    iface: *mut IDirectDraw,
    flags: DWORD,
    event: HANDLE,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw(iface);

    return ddrawex4_WaitForVerticalBlank(core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface), flags, event);
}

unsafe extern "system" fn ddrawex4_GetAvailableVidMem(
    iface: *mut IDirectDraw4,
    caps: *mut DDSCAPS2,
    total: *mut DWORD,
    free: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    IDirectDraw4_GetAvailableVidMem((*ddrawex).parent, caps, total, free)
}
unsafe extern "system" fn ddrawex3_GetAvailableVidMem(
    iface: *mut IDirectDraw3,
    caps: *mut DDSCAPS,
    total: *mut DWORD,
    free: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut caps2: DDSCAPS2 = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(caps2) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DDSCAPS2>(),
    );
    caps2.dwCaps = (*caps).dwCaps;
    return ddrawex4_GetAvailableVidMem(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        core::ptr::addr_of_mut!(caps2),
        total,
        free,
    );
}

unsafe extern "system" fn ddrawex2_GetAvailableVidMem(
    iface: *mut IDirectDraw2,
    caps: *mut DDSCAPS,
    total: *mut DWORD,
    free: *mut DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw2(iface);
    let mut caps2: DDSCAPS2 = core::mem::zeroed();

    memset(
        core::ptr::addr_of_mut!(caps2) as *mut core::ffi::c_void,
        0,
        core::mem::size_of::<DDSCAPS2>(),
    );
    caps2.dwCaps = (*caps).dwCaps;
    return ddrawex4_GetAvailableVidMem(
        core::ptr::addr_of_mut!((*ddrawex).IDirectDraw4_iface),
        core::ptr::addr_of_mut!(caps2),
        total,
        free,
    );
}
unsafe extern "system" fn ddrawex4_GetSurfaceFromDC(
    iface: *mut IDirectDraw4,
    dc: HDC,
    surface: *mut *mut IDirectDrawSurface4,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_GetSurfaceFromDC((*ddrawex).parent, dc, surface);
}

unsafe extern "system" fn ddrawex3_GetSurfaceFromDC(
    iface: *mut IDirectDraw3,
    dc: HDC,
    surface: *mut *mut IDirectDrawSurface,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw3(iface);
    let mut surf4: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut outer: *mut IDirectDrawSurface4 = core::ptr::null_mut();
    let mut inner: *mut IDirectDrawSurface = core::ptr::null_mut();
    let mut hr: HRESULT;

    if surface.is_null() {
        return E_POINTER;
    }

    hr = IDirectDraw4_GetSurfaceFromDC((*ddrawex).parent, dc, &raw mut inner as *mut *mut IDirectDrawSurface4);
    if hr < 0 {
        *surface = core::ptr::null_mut();
        return hr;
    }

    hr = IDirectDrawSurface_QueryInterface(inner, &raw const IID_IDirectDrawSurface4, &raw mut surf4 as *mut LPVOID);
    IDirectDrawSurface_Release(inner);
    if hr < 0 {
        *surface = core::ptr::null_mut();
        return hr;
    }

    outer = dds_get_outer(surf4);
    hr = IDirectDrawSurface4_QueryInterface(outer, &raw const IID_IDirectDrawSurface, surface as *mut LPVOID);
    IDirectDrawSurface4_Release(surf4);
    return hr;
}

unsafe extern "system" fn ddrawex4_RestoreAllSurfaces(iface: *mut IDirectDraw4) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_RestoreAllSurfaces((*ddrawex).parent);
}

unsafe extern "system" fn ddrawex4_TestCooperativeLevel(iface: *mut IDirectDraw4) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    return IDirectDraw4_TestCooperativeLevel((*ddrawex).parent);
}

unsafe extern "system" fn ddrawex4_GetDeviceIdentifier(
    iface: *mut IDirectDraw4,
    identifier: *mut DDDEVICEIDENTIFIER,
    flags: DWORD,
) -> HRESULT {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(iface);

    IDirectDraw4_GetDeviceIdentifier((*ddrawex).parent, identifier, flags)
}

#[no_mangle]
pub unsafe extern "system" fn ddrawex_factory_CreateDirectDraw(iface: *mut IDirectDrawFactory, guid: *mut GUID, window: HWND, coop_level: DWORD, reserved: DWORD, outer_unknown: *mut IUnknown, ddraw: *mut *mut IDirectDraw) -> HRESULT {
    let mut parent: *mut IDirectDraw = core::ptr::null_mut();
    let mut object: *mut ddrawex = core::ptr::null_mut();
    let mut hr: HRESULT;

    TRACE!(
        "iface %p, guid %s, window %p, coop_level %#lx, reserved %#lx, outer_unknown %p, ddraw %p.\n",
        iface,
        debugstr_guid(guid),
        window,
        coop_level,
        reserved,
        outer_unknown,
        ddraw
    );

    if !outer_unknown.is_null() {
        FIXME!("Implement aggregation in ddrawex's IDirectDraw interface.\n");
    }

    object = calloc(1, (core::mem::size_of::<ddrawex>()) as _) as *mut ddrawex;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).ref_ = 1;
    (*object).IDirectDraw_iface.lpVtbl = &ddrawex1_vtbl;
    (*object).IDirectDraw2_iface.lpVtbl = &ddrawex2_vtbl;
    (*object).IDirectDraw3_iface.lpVtbl = &ddrawex3_vtbl;
    (*object).IDirectDraw4_iface.lpVtbl = &ddrawex4_vtbl;

    'err: {
        hr = DirectDrawCreate(guid, &mut parent, core::ptr::null_mut());
        if hr < 0 {
            break 'err;
        }
        hr = IDirectDraw_QueryInterface(parent, &IID_IDirectDraw4, &mut (*object).parent as *mut _ as *mut *mut core::ffi::c_void);
        if hr < 0 {
            break 'err;
        }
        hr = IDirectDraw_SetCooperativeLevel(&mut (*object).IDirectDraw_iface, window, coop_level);
        if hr < 0 {
            break 'err;
        }

        *ddraw = &mut (*object).IDirectDraw_iface;
        IDirectDraw_Release(parent);
        return DD_OK;
    }

    // err:
    if !object.is_null() && !(*object).parent.is_null() {
        IDirectDraw4_Release((*object).parent);
    }
    if !parent.is_null() {
        IDirectDraw_Release(parent);
    }
    free(object as *mut core::ffi::c_void);
    *ddraw = core::ptr::null_mut();
    hr
}

#[no_mangle]
pub unsafe extern "C" fn dd_get_inner(outer: *mut IDirectDraw4) -> *mut IDirectDraw4 {
    let ddrawex: *mut ddrawex = impl_from_IDirectDraw4(outer);

    if (*outer).lpVtbl != core::ptr::addr_of!(ddrawex4_vtbl) {
        return core::ptr::null_mut();
    }
    return (*ddrawex).parent;
}

// COM vtable tables — generated from ddraw.c by vtbl_gen.py
/// ddraw.c:1301 `static const IDirectDraw4Vtbl ddrawex4_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex4_vtbl: IDirectDraw4Vtbl = IDirectDraw4Vtbl {
    QueryInterface: Some(ddrawex4_QueryInterface),
    AddRef: Some(ddrawex4_AddRef),
    Release: Some(ddrawex4_Release),
    Compact: Some(ddrawex4_Compact),
    CreateClipper: Some(ddrawex4_CreateClipper),
    CreatePalette: Some(ddrawex4_CreatePalette),
    CreateSurface: Some(ddrawex4_CreateSurface),
    DuplicateSurface: Some(ddrawex4_DuplicateSurface),
    EnumDisplayModes: Some(ddrawex4_EnumDisplayModes),
    EnumSurfaces: Some(ddrawex4_EnumSurfaces),
    FlipToGDISurface: Some(ddrawex4_FlipToGDISurface),
    GetCaps: Some(ddrawex4_GetCaps),
    GetDisplayMode: Some(ddrawex4_GetDisplayMode),
    GetFourCCCodes: Some(ddrawex4_GetFourCCCodes),
    GetGDISurface: Some(ddrawex4_GetGDISurface),
    GetMonitorFrequency: Some(ddrawex4_GetMonitorFrequency),
    GetScanLine: Some(ddrawex4_GetScanLine),
    GetVerticalBlankStatus: Some(ddrawex4_GetVerticalBlankStatus),
    Initialize: Some(ddrawex4_Initialize),
    RestoreDisplayMode: Some(ddrawex4_RestoreDisplayMode),
    SetCooperativeLevel: Some(ddrawex4_SetCooperativeLevel),
    SetDisplayMode: Some(ddrawex4_SetDisplayMode),
    WaitForVerticalBlank: Some(ddrawex4_WaitForVerticalBlank),
    GetAvailableVidMem: Some(ddrawex4_GetAvailableVidMem),
    GetSurfaceFromDC: Some(ddrawex4_GetSurfaceFromDC),
    RestoreAllSurfaces: Some(ddrawex4_RestoreAllSurfaces),
    TestCooperativeLevel: Some(ddrawex4_TestCooperativeLevel),
    GetDeviceIdentifier: Some(ddrawex4_GetDeviceIdentifier),
};

/// ddraw.c:1333 `static const IDirectDraw3Vtbl ddrawex3_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex3_vtbl: IDirectDraw3Vtbl = IDirectDraw3Vtbl {
    QueryInterface: Some(ddrawex3_QueryInterface),
    AddRef: Some(ddrawex3_AddRef),
    Release: Some(ddrawex3_Release),
    Compact: Some(ddrawex3_Compact),
    CreateClipper: Some(ddrawex3_CreateClipper),
    CreatePalette: Some(ddrawex3_CreatePalette),
    CreateSurface: Some(ddrawex3_CreateSurface),
    DuplicateSurface: Some(ddrawex3_DuplicateSurface),
    EnumDisplayModes: Some(ddrawex3_EnumDisplayModes),
    EnumSurfaces: Some(ddrawex3_EnumSurfaces),
    FlipToGDISurface: Some(ddrawex3_FlipToGDISurface),
    GetCaps: Some(ddrawex3_GetCaps),
    GetDisplayMode: Some(ddrawex3_GetDisplayMode),
    GetFourCCCodes: Some(ddrawex3_GetFourCCCodes),
    GetGDISurface: Some(ddrawex3_GetGDISurface),
    GetMonitorFrequency: Some(ddrawex3_GetMonitorFrequency),
    GetScanLine: Some(ddrawex3_GetScanLine),
    GetVerticalBlankStatus: Some(ddrawex3_GetVerticalBlankStatus),
    Initialize: Some(ddrawex3_Initialize),
    RestoreDisplayMode: Some(ddrawex3_RestoreDisplayMode),
    SetCooperativeLevel: Some(ddrawex3_SetCooperativeLevel),
    SetDisplayMode: Some(ddrawex3_SetDisplayMode),
    WaitForVerticalBlank: Some(ddrawex3_WaitForVerticalBlank),
    GetAvailableVidMem: Some(ddrawex3_GetAvailableVidMem),
    GetSurfaceFromDC: Some(ddrawex3_GetSurfaceFromDC),
};

/// ddraw.c:1362 `static const IDirectDraw2Vtbl ddrawex2_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex2_vtbl: IDirectDraw2Vtbl = IDirectDraw2Vtbl {
    QueryInterface: Some(ddrawex2_QueryInterface),
    AddRef: Some(ddrawex2_AddRef),
    Release: Some(ddrawex2_Release),
    Compact: Some(ddrawex2_Compact),
    CreateClipper: Some(ddrawex2_CreateClipper),
    CreatePalette: Some(ddrawex2_CreatePalette),
    CreateSurface: Some(ddrawex2_CreateSurface),
    DuplicateSurface: Some(ddrawex2_DuplicateSurface),
    EnumDisplayModes: Some(ddrawex2_EnumDisplayModes),
    EnumSurfaces: Some(ddrawex2_EnumSurfaces),
    FlipToGDISurface: Some(ddrawex2_FlipToGDISurface),
    GetCaps: Some(ddrawex2_GetCaps),
    GetDisplayMode: Some(ddrawex2_GetDisplayMode),
    GetFourCCCodes: Some(ddrawex2_GetFourCCCodes),
    GetGDISurface: Some(ddrawex2_GetGDISurface),
    GetMonitorFrequency: Some(ddrawex2_GetMonitorFrequency),
    GetScanLine: Some(ddrawex2_GetScanLine),
    GetVerticalBlankStatus: Some(ddrawex2_GetVerticalBlankStatus),
    Initialize: Some(ddrawex2_Initialize),
    RestoreDisplayMode: Some(ddrawex2_RestoreDisplayMode),
    SetCooperativeLevel: Some(ddrawex2_SetCooperativeLevel),
    SetDisplayMode: Some(ddrawex2_SetDisplayMode),
    WaitForVerticalBlank: Some(ddrawex2_WaitForVerticalBlank),
    GetAvailableVidMem: Some(ddrawex2_GetAvailableVidMem),
};

/// ddraw.c:1390 `static const IDirectDrawVtbl ddrawex1_vtbl`  (slot order: rust:types_amd64.rs)
pub static ddrawex1_vtbl: IDirectDrawVtbl = IDirectDrawVtbl {
    QueryInterface: Some(ddrawex1_QueryInterface),
    AddRef: Some(ddrawex1_AddRef),
    Release: Some(ddrawex1_Release),
    Compact: Some(ddrawex1_Compact),
    CreateClipper: Some(ddrawex1_CreateClipper),
    CreatePalette: Some(ddrawex1_CreatePalette),
    CreateSurface: Some(ddrawex1_CreateSurface),
    DuplicateSurface: Some(ddrawex1_DuplicateSurface),
    EnumDisplayModes: Some(ddrawex1_EnumDisplayModes),
    EnumSurfaces: Some(ddrawex1_EnumSurfaces),
    FlipToGDISurface: Some(ddrawex1_FlipToGDISurface),
    GetCaps: Some(ddrawex1_GetCaps),
    GetDisplayMode: Some(ddrawex1_GetDisplayMode),
    GetFourCCCodes: Some(ddrawex1_GetFourCCCodes),
    GetGDISurface: Some(ddrawex1_GetGDISurface),
    GetMonitorFrequency: Some(ddrawex1_GetMonitorFrequency),
    GetScanLine: Some(ddrawex1_GetScanLine),
    GetVerticalBlankStatus: Some(ddrawex1_GetVerticalBlankStatus),
    Initialize: Some(ddrawex1_Initialize),
    RestoreDisplayMode: Some(ddrawex1_RestoreDisplayMode),
    SetCooperativeLevel: Some(ddrawex1_SetCooperativeLevel),
    SetDisplayMode: Some(ddrawex1_SetDisplayMode),
    WaitForVerticalBlank: Some(ddrawex1_WaitForVerticalBlank),
};
