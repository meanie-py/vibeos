use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "quartz";

#[repr(C)]
pub struct vmr7_presenter {
    pub IVMRImagePresenter_iface: IVMRImagePresenter,
    pub IVMRSurfaceAllocator_iface: IVMRSurfaceAllocator,
    pub IVMRWindowlessControl_iface: IVMRWindowlessControl,
    pub refcount: LONG,

    pub notify: *mut IVMRSurfaceAllocatorNotify,

    pub ddraw: *mut IDirectDraw7,
    pub frontbuffer: *mut IDirectDrawSurface7,
    pub primary: *mut IDirectDrawSurface7,
    pub window: HWND,

    pub native_size: SIZE,
    pub aspect_ratio: SIZE,
}

static mut __RUSTCONV_UNUSED_SURFACE_DESC_GUARD: u8 = 0;

unsafe extern "C" fn impl_from_IVMRImagePresenter(iface: *mut IVMRImagePresenter) -> *mut vmr7_presenter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(vmr7_presenter, IVMRImagePresenter_iface)) as *mut vmr7_presenter;
}

unsafe extern "system" fn image_presenter_QueryInterface(iface: *mut IVMRImagePresenter, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRImagePresenter(iface);

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IUnknown)) != false || IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRImagePresenter)) != false {
        *out = iface as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRSurfaceAllocator)) != false {
        *out = core::ptr::addr_of_mut!((*presenter).IVMRSurfaceAllocator_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRWindowlessControl)) != false {
        *out = core::ptr::addr_of_mut!((*presenter).IVMRWindowlessControl_iface) as *mut core::ffi::c_void;
    } else {
        *out = core::ptr::null_mut();
        WARN!("%s not implemented, returning E_NOINTERFACE.\n", debugstr_guid(iid));
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn image_presenter_AddRef(iface: *mut IVMRImagePresenter) -> ULONG {
    let presenter: *mut vmr7_presenter = impl_from_IVMRImagePresenter(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*presenter).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn image_presenter_Release(iface: *mut IVMRImagePresenter) -> ULONG {
    let presenter: *mut vmr7_presenter = impl_from_IVMRImagePresenter(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*presenter).refcount)) as ULONG;

    if refcount == 0 {
        if !(*presenter).frontbuffer.is_null() {
            IDirectDrawSurface7_Release((*presenter).frontbuffer);
        }
        IDirectDrawSurface7_Release((*presenter).primary);
        IDirectDraw7_Release((*presenter).ddraw);
        free(presenter as *mut core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn image_presenter_StartPresenting(
    iface: *mut IVMRImagePresenter,
    cookie: DWORD_PTR,
) -> HRESULT {
    // FIXME("iface %p, cookie %#Ix, stub!\n", iface, cookie);
    E_NOTIMPL
}
unsafe extern "system" fn image_presenter_StopPresenting(
    iface: *mut IVMRImagePresenter,
    cookie: DWORD_PTR,
) -> HRESULT {
    // FIXME("iface %p, cookie %#Ix, stub!\n", iface, cookie);
    E_NOTIMPL
}

unsafe extern "system" fn image_presenter_PresentImage(
    iface: *mut IVMRImagePresenter,
    cookie: DWORD_PTR,
    info: *mut VMRPRESENTATIONINFO,
) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRImagePresenter(iface);
    let mut point: POINT = POINT { x: 0, y: 0 };
    let mut hr: HRESULT = 0;
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    if (*info).dwFlags & VMRSample_SrcDstRectsValid as DWORD != 0 {
        FIXME!("Ignoring src/dst rects.\n");
    }

    GetClientRect((*presenter).window, core::ptr::addr_of_mut!(rect));
    point.y = 0;
    point.x = point.y;
    ClientToScreen((*presenter).window, core::ptr::addr_of_mut!(point));
    OffsetRect(core::ptr::addr_of_mut!(rect), point.x, point.y);
    hr = IDirectDrawSurface7_Blt(
        (*presenter).primary,
        core::ptr::addr_of_mut!(rect),
        (*info).lpSurf as LPDIRECTDRAWSURFACE7,
        core::ptr::null_mut(),
        DDBLT_WAIT,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        ERR!("Failed to blit, hr %#lx.\n", hr);
    }

    return S_OK;
}

unsafe extern "C" fn impl_from_IVMRSurfaceAllocator(iface: *mut IVMRSurfaceAllocator) -> *mut vmr7_presenter {
    return CONTAINING_RECORD!(iface, vmr7_presenter, IVMRSurfaceAllocator_iface);
}

unsafe extern "system" fn surface_allocator_QueryInterface(iface: *mut IVMRSurfaceAllocator, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRSurfaceAllocator(iface);

    return IVMRImagePresenter_QueryInterface(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter_iface), iid, out);
}

unsafe extern "system" fn surface_allocator_AddRef(iface: *mut IVMRSurfaceAllocator) -> ULONG {
    let presenter: *mut vmr7_presenter = impl_from_IVMRSurfaceAllocator(iface);

    return IVMRImagePresenter_AddRef(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter_iface));
}

unsafe extern "system" fn surface_allocator_Release(iface: *mut IVMRSurfaceAllocator) -> ULONG {
    let presenter: *mut vmr7_presenter = impl_from_IVMRSurfaceAllocator(iface);

    return IVMRImagePresenter_Release(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter_iface));
}

unsafe extern "system" fn surface_allocator_AllocateSurface(
    iface: *mut IVMRSurfaceAllocator,
    id: DWORD_PTR,
    info: *mut VMRALLOCATIONINFO,
    count: *mut DWORD,
    surface: *mut *mut IDirectDrawSurface7,
) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRSurfaceAllocator(iface);
    let mut surface_desc: DDSURFACEDESC2 = _DDSURFACEDESC2 {
        dwSize: ::core::mem::size_of::<DDSURFACEDESC2>() as DWORD,
        dwFlags: 0,
        dwHeight: 0,
        dwWidth: 0,
        __bindgen_anon_1: _DDSURFACEDESC2__bindgen_ty_1 { lPitch: 0 },
        __bindgen_anon_2: _DDSURFACEDESC2__bindgen_ty_2 { dwBackBufferCount: 0,
        },
        __bindgen_anon_3: _DDSURFACEDESC2__bindgen_ty_3 { dwMipMapCount: 0 },
        dwAlphaBitDepth: 0,
        dwReserved: 0,
        lpSurface: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        __bindgen_anon_4: _DDSURFACEDESC2__bindgen_ty_4 { ddckCKDestOverlay: _DDCOLORKEY {
                dwColorSpaceLowValue: 0,
                dwColorSpaceHighValue: 0,
            },
        },
        ddckCKDestBlt: _DDCOLORKEY {
            dwColorSpaceLowValue: 0,
            dwColorSpaceHighValue: 0,
        },
        ddckCKSrcOverlay: _DDCOLORKEY {
            dwColorSpaceLowValue: 0,
            dwColorSpaceHighValue: 0,
        },
        ddckCKSrcBlt: _DDCOLORKEY {
            dwColorSpaceLowValue: 0,
            dwColorSpaceHighValue: 0,
        },
        __bindgen_anon_5: _DDSURFACEDESC2__bindgen_ty_5 { ddpfPixelFormat: _DDPIXELFORMAT {
                dwSize: 0,
                dwFlags: 0,
                dwFourCC: 0,
                __bindgen_anon_1: _DDPIXELFORMAT__bindgen_ty_1 { dwRGBBitCount: 0 },
                __bindgen_anon_2: _DDPIXELFORMAT__bindgen_ty_2 { dwRBitMask: 0 },
                __bindgen_anon_3: _DDPIXELFORMAT__bindgen_ty_3 { dwGBitMask: 0 },
                __bindgen_anon_4: _DDPIXELFORMAT__bindgen_ty_4 { dwBBitMask: 0 },
                __bindgen_anon_5: _DDPIXELFORMAT__bindgen_ty_5 { dwRGBAlphaBitMask: 0,
                },
            },
        },
        ddsCaps: _DDSCAPS2 {
            dwCaps: 0,
            dwCaps2: 0,
            dwCaps3: 0,
            __bindgen_anon_1: _DDSCAPS2__bindgen_ty_1 { dwCaps4: 0 },
        },
        dwTextureStage: 0,
    };
    let mut hr: HRESULT = 0;

    TRACE!(
        "presenter %p, id %#Ix, info %p, count %p, surface %p.\n",
        presenter,
        id,
        info,
        count,
        surface
    );

    if (*(*info).lpHdr).biSize as usize != ::core::mem::size_of::<tagBITMAPINFOHEADER>() as usize {
        WARN!(
            "Invalid BITMAPINFOHEADER size %lu.\n",
            (*(*info).lpHdr).biSize
        );
        return DDERR_INVALIDPIXELFORMAT;
    }

    surface_desc.dwFlags = (DDSD_WIDTH
        | DDSD_HEIGHT
        | DDSD_PIXELFORMAT
        | DDSD_CAPS
        | DDSD_BACKBUFFERCOUNT) as DWORD;
    surface_desc.dwWidth = (*(*info).lpHdr).biWidth as DWORD;
    surface_desc.dwHeight = (*(*info).lpHdr).biHeight as DWORD;
    surface_desc.__bindgen_anon_5.ddpfPixelFormat.dwSize =
        ::core::mem::size_of::<DDPIXELFORMAT>() as DWORD;
    surface_desc.ddsCaps.dwCaps = (DDSCAPS_FLIP
        | DDSCAPS_COMPLEX
        | DDSCAPS_OFFSCREENPLAIN) as DWORD;
    surface_desc.__bindgen_anon_2.dwBackBufferCount = *count;

    if (*(*info).lpHdr).biCompression == BI_RGB as DWORD
        || (*(*info).lpHdr).biCompression == BI_BITFIELDS as DWORD
    {
        let mut primary_desc: DDSURFACEDESC2 = _DDSURFACEDESC2 {
            dwSize: 0,
            dwFlags: 0,
            dwHeight: 0,
            dwWidth: 0,
            __bindgen_anon_1: _DDSURFACEDESC2__bindgen_ty_1 { lPitch: 0 },
            __bindgen_anon_2: _DDSURFACEDESC2__bindgen_ty_2 { dwBackBufferCount: 0,
            },
            __bindgen_anon_3: _DDSURFACEDESC2__bindgen_ty_3 { dwMipMapCount: 0 },
            dwAlphaBitDepth: 0,
            dwReserved: 0,
            lpSurface: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            __bindgen_anon_4: _DDSURFACEDESC2__bindgen_ty_4 { ddckCKDestOverlay: _DDCOLORKEY {
                    dwColorSpaceLowValue: 0,
                    dwColorSpaceHighValue: 0,
                },
            },
            ddckCKDestBlt: _DDCOLORKEY {
                dwColorSpaceLowValue: 0,
                dwColorSpaceHighValue: 0,
            },
            ddckCKSrcOverlay: _DDCOLORKEY {
                dwColorSpaceLowValue: 0,
                dwColorSpaceHighValue: 0,
            },
            ddckCKSrcBlt: _DDCOLORKEY {
                dwColorSpaceLowValue: 0,
                dwColorSpaceHighValue: 0,
            },
            __bindgen_anon_5: _DDSURFACEDESC2__bindgen_ty_5 { ddpfPixelFormat: _DDPIXELFORMAT {
                    dwSize: 0,
                    dwFlags: 0,
                    dwFourCC: 0,
                    __bindgen_anon_1: _DDPIXELFORMAT__bindgen_ty_1 { dwRGBBitCount: 0 },
                    __bindgen_anon_2: _DDPIXELFORMAT__bindgen_ty_2 { dwRBitMask: 0 },
                    __bindgen_anon_3: _DDPIXELFORMAT__bindgen_ty_3 { dwGBitMask: 0 },
                    __bindgen_anon_4: _DDPIXELFORMAT__bindgen_ty_4 { dwBBitMask: 0 },
                    __bindgen_anon_5: _DDPIXELFORMAT__bindgen_ty_5 { dwRGBAlphaBitMask: 0,
                    },
                },
            },
            ddsCaps: _DDSCAPS2 {
                dwCaps: 0,
                dwCaps2: 0,
                dwCaps3: 0,
                __bindgen_anon_1: _DDSCAPS2__bindgen_ty_1 { dwCaps4: 0 },
            },
            dwTextureStage: 0,
        };
        let mut mask: *mut DWORD = ::core::ptr::null_mut::<DWORD>();

        primary_desc.dwSize = ::core::mem::size_of::<DDSURFACEDESC2>() as DWORD;
        if {
            hr = IDirectDrawSurface7_GetSurfaceDesc(
                (*presenter).primary,
                core::ptr::addr_of_mut!(primary_desc),
            );
            hr
        } < 0
        {
            return hr;
        }
        if (*(*info).lpHdr).biBitCount as DWORD
            != primary_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_1.dwRGBBitCount
        {
            return E_FAIL;
        }

        if (*(*info).lpHdr).biCompression == BI_RGB as DWORD {
            if (*(*info).lpHdr).biBitCount as DWORD != 32 as DWORD {
                FIXME!(
                    "Unhandled bit depth %u.\n",
                    (*(*info).lpHdr).biBitCount as ::core::ffi::c_int
                );
                return E_NOTIMPL;
            }

            surface_desc.__bindgen_anon_5.ddpfPixelFormat.dwFlags = DDPF_RGB as DWORD;
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_1.dwRGBBitCount = 32 as DWORD;
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_2.dwRBitMask = 0x00ff0000 as DWORD;
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_3.dwGBitMask = 0x0000ff00 as DWORD;
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_4.dwBBitMask = 0x000000ff as DWORD;
        } else {
            mask = core::ptr::addr_of_mut!((*((*info).lpHdr as *mut BITMAPINFO)).bmiColors)
                as *mut RGBQUAD as *mut DWORD;
            surface_desc.__bindgen_anon_5.ddpfPixelFormat.dwFlags = DDPF_RGB as DWORD;
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_1.dwRGBBitCount = (*(*info).lpHdr).biBitCount as DWORD;
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_2.dwRBitMask = *mask.offset(0 as isize);
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_3.dwGBitMask = *mask.offset(1 as isize);
            surface_desc

                .__bindgen_anon_5.ddpfPixelFormat

                .__bindgen_anon_4.dwBBitMask = *mask.offset(2 as isize);
        }
    } else {
        surface_desc.__bindgen_anon_5.ddpfPixelFormat.dwFlags = DDPF_FOURCC as DWORD;
        surface_desc.__bindgen_anon_5.ddpfPixelFormat.dwFourCC = (*(*info).lpHdr).biCompression;
    }

    if {
        hr = IDirectDraw7_CreateSurface(
            (*presenter).ddraw,
            core::ptr::addr_of_mut!(surface_desc),
            core::ptr::addr_of_mut!((*presenter).frontbuffer),
            core::ptr::null_mut::<IUnknown>(),
        );
        hr
    } < 0
    {
        WARN!("Failed to create surface, hr %#lx.\n", hr);
        return hr;
    }
    *surface = (*presenter).frontbuffer;
    *count = (*count).wrapping_add(1);

    (*presenter).native_size = (*info).szNativeSize;
    (*presenter).aspect_ratio = (*info).szAspectRatio;

    return S_OK;
}

unsafe extern "system" fn surface_allocator_FreeSurface(iface: *mut IVMRSurfaceAllocator, id: DWORD_PTR) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRSurfaceAllocator(iface);
    let mut surface_desc: DDSURFACEDESC2 = core::mem::zeroed();
    surface_desc.dwSize = core::mem::size_of::<DDSURFACEDESC2>() as DWORD;

    if !(*presenter).frontbuffer.is_null() {
        IDirectDrawSurface7_Release((*presenter).frontbuffer);
        (*presenter).frontbuffer = core::ptr::null_mut();
    }

    return S_OK;
}
unsafe extern "system" fn surface_allocator_PrepareSurface(
    iface: *mut IVMRSurfaceAllocator,
    id: DWORD_PTR,
    surface: *mut IDirectDrawSurface7,
    flags: DWORD,
) -> HRESULT {
    // TRACE("iface %p, id %#Ix, surface %p, flags %#lx.\n", iface, id, surface, flags);
    S_OK
}

unsafe extern "system" fn surface_allocator_AdviseNotify(
    iface: *mut IVMRSurfaceAllocator,
    notify: *mut IVMRSurfaceAllocatorNotify,
) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRSurfaceAllocator(iface);
    let mut rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    TRACE!("presenter %p, notify %p.\n", presenter, notify);
    (*presenter).notify = notify;
    IVMRSurfaceAllocatorNotify_SetDDrawDevice(
        notify,
        (*presenter).ddraw,
        MonitorFromRect(core::ptr::addr_of_mut!(rect), MONITOR_DEFAULTTOPRIMARY),
    );
    return S_OK;
}

unsafe extern "C" fn impl_from_IVMRWindowlessControl(iface: *mut IVMRWindowlessControl) -> *mut vmr7_presenter {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(vmr7_presenter, IVMRWindowlessControl_iface)) as *mut vmr7_presenter;
}

unsafe extern "system" fn windowless_control_QueryInterface(iface: *mut IVMRWindowlessControl, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut presenter: *mut vmr7_presenter = impl_from_IVMRWindowlessControl(iface);

    return IVMRImagePresenter_QueryInterface(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter_iface), iid, out);
}

unsafe extern "system" fn windowless_control_AddRef(iface: *mut IVMRWindowlessControl) -> ULONG {
    let presenter: *mut vmr7_presenter = impl_from_IVMRWindowlessControl(iface);

    return IVMRImagePresenter_AddRef(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter_iface));
}

unsafe extern "system" fn windowless_control_Release(iface: *mut IVMRWindowlessControl) -> ULONG {
    let presenter: *mut vmr7_presenter = impl_from_IVMRWindowlessControl(iface);

    return IVMRImagePresenter_Release(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter_iface));
}
unsafe extern "system" fn windowless_control_GetNativeVideoSize(
    iface: *mut IVMRWindowlessControl,
    width: *mut LONG,
    height: *mut LONG,
    aspect_width: *mut LONG,
    aspect_height: *mut LONG,
) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRWindowlessControl(iface);

    WINE_TRACE!("iface %p, width %p, height %p, aspect_width %p, aspect_height %p.\n", iface, width, height, aspect_width, aspect_height);

    if !width.is_null() {
        *width = (*presenter).native_size.cx;
    }
    if !height.is_null() {
        *height = (*presenter).native_size.cy;
    }
    if !aspect_width.is_null() {
        *aspect_width = (*presenter).aspect_ratio.cx;
    }
    if !aspect_height.is_null() {
        *aspect_height = (*presenter).aspect_ratio.cy;
    }

    WINE_TRACE!("Returning size (%ld, %ld), aspect ratio (%ld, %ld).\n", (*presenter).native_size.cx, (*presenter).native_size.cy, (*presenter).aspect_ratio.cx, (*presenter).aspect_ratio.cy);

    return S_OK;
}
unsafe extern "system" fn windowless_control_GetMinIdealVideoSize(
    iface: *mut IVMRWindowlessControl,
    width: *mut LONG,
    height: *mut LONG,
) -> HRESULT {
    // FIXME("iface %p, width %p, height %p, stub!\n", iface, width, height);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_GetMaxIdealVideoSize(
    iface: *mut IVMRWindowlessControl,
    width: *mut LONG,
    height: *mut LONG,
) -> HRESULT {
    // FIXME("iface %p, width %p, height %p, stub!\n", iface, width, height);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_SetVideoPosition(
    iface: *mut IVMRWindowlessControl,
    source: *const RECT,
    dest: *const RECT,
) -> HRESULT {
    // FIXME("iface %p, source %s, dest %s, stub!.\n", iface, wine_dbgstr_rect(source), wine_dbgstr_rect(dest));
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_GetVideoPosition(
    iface: *mut IVMRWindowlessControl,
    source: *mut RECT,
    dest: *mut RECT,
) -> HRESULT {
    // FIXME("iface %p, source %p, dest %p.\n", iface, source, dest);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_GetAspectRatioMode(
    iface: *mut IVMRWindowlessControl,
    mode: *mut DWORD,
) -> HRESULT {
    // FIXME("iface %p, mode %p, stub!\n", iface, mode);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_SetAspectRatioMode(
    iface: *mut IVMRWindowlessControl,
    mode: DWORD,
) -> HRESULT {
    // FIXME("iface %p, mode %#lx, stub!\n", iface, mode);
    E_NOTIMPL
}

unsafe extern "system" fn windowless_control_SetVideoClippingWindow(
    iface: *mut IVMRWindowlessControl,
    window: HWND,
) -> HRESULT {
    let presenter: *mut vmr7_presenter = impl_from_IVMRWindowlessControl(iface);
    let mut clipper: *mut IDirectDrawClipper = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IDirectDraw7_CreateClipper(
        (*presenter).ddraw,
        0,
        core::ptr::addr_of_mut!(clipper),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        ERR!("Failed to create clipper, hr %#lx.\n", hr);
    }
    hr = IDirectDrawClipper_SetHWnd(clipper, 0, window);
    if hr < 0 {
        ERR!("Failed to set clip window, hr %#lx.\n", hr);
    }
    hr = IDirectDrawSurface7_SetClipper((*presenter).primary, clipper);
    if hr < 0 {
        ERR!("Failed to set clipper, hr %#lx.\n", hr);
    }
    IDirectDrawClipper_Release(clipper);

    (*presenter).window = window;

    return S_OK;
}
unsafe extern "system" fn windowless_control_RepaintVideo(
    iface: *mut IVMRWindowlessControl,
    window: HWND,
    dc: HDC,
) -> HRESULT {
    // FIXME("iface %p, window %p, dc %p, stub!\n", iface, window, dc);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_DisplayModeChanged(
    iface: *mut IVMRWindowlessControl,
) -> HRESULT {
    // FIXME("iface %p, stub!\n", iface);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_GetCurrentImage(
    iface: *mut IVMRWindowlessControl,
    image: *mut *mut BYTE,
) -> HRESULT {
    // FIXME("iface %p, image %p, stub!\n", iface, image);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_SetBorderColor(
    iface: *mut IVMRWindowlessControl,
    color: COLORREF,
) -> HRESULT {
    // FIXME("iface %p, color %#08lx, stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_GetBorderColor(
    iface: *mut IVMRWindowlessControl,
    color: *mut COLORREF,
) -> HRESULT {
    // FIXME("iface %p, color %p, stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_SetColorKey(
    iface: *mut IVMRWindowlessControl,
    color: COLORREF,
) -> HRESULT {
    // FIXME("iface %p, color %#08lx, stub!\n", iface, color);
    E_NOTIMPL
}
unsafe extern "system" fn windowless_control_GetColorKey(
    iface: *mut IVMRWindowlessControl,
    color: *mut COLORREF,
) -> HRESULT {
    // FIXME("iface %p, color %p, stub!\n", iface, color);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn vmr7_presenter_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut vmr7_presenter = core::ptr::null_mut();
    let mut hr: HRESULT;

    let mut primary_desc: DDSURFACEDESC2 = core::mem::zeroed();
    primary_desc.dwSize = core::mem::size_of::<DDSURFACEDESC2>() as DWORD;
    primary_desc.dwFlags = DDSD_CAPS as DWORD;
    primary_desc.ddsCaps.dwCaps = DDSCAPS_PRIMARYSURFACE as DWORD;

    if !outer.is_null() {
        FIXME!("Ignoring outer %p.\n", outer);
    }

    object = calloc((1 as size_t) as _, (core::mem::size_of::<vmr7_presenter>() as size_t) as _) as *mut vmr7_presenter;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    (*object).IVMRImagePresenter_iface.lpVtbl = core::ptr::addr_of!(image_presenter_vtbl);
    (*object).IVMRSurfaceAllocator_iface.lpVtbl = core::ptr::addr_of!(surface_allocator_vtbl);
    (*object).IVMRWindowlessControl_iface.lpVtbl = core::ptr::addr_of!(windowless_control_vtbl);
    (*object).refcount = 1 as LONG;

    hr = DirectDrawCreateEx(
        core::ptr::null_mut(),
        core::ptr::addr_of_mut!((*object).ddraw) as *mut LPVOID,
        core::ptr::addr_of!(IID_IDirectDraw7),
        core::ptr::null_mut(),
    );
    if hr < 0 {
        ERR!("Failed to create ddraw object, hr %#lx.\n", hr);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    hr = IDirectDraw7_SetCooperativeLevel((*object).ddraw, core::ptr::null_mut(), DDSCL_NORMAL as DWORD);
    if hr < 0 {
        ERR!("Failed to set cooperative level, hr %#lx.\n", hr);
    }

    hr = IDirectDraw7_CreateSurface((*object).ddraw, core::ptr::addr_of_mut!(primary_desc), core::ptr::addr_of_mut!((*object).primary), core::ptr::null_mut());
    if hr < 0 {
        ERR!("Failed to create primary surface, hr %#lx.\n", hr);
    }

    *out = core::ptr::addr_of_mut!((*object).IVMRSurfaceAllocator_iface) as *mut IUnknown;
    return S_OK;
}

// COM vtable tables — generated from vmr7_presenter.c by vtbl_gen.py
/// vmr7_presenter.c:140 `static const IVMRImagePresenterVtbl image_presenter_vtbl`  (slot order: rust:types_amd64.rs)
pub static image_presenter_vtbl: IVMRImagePresenterVtbl = IVMRImagePresenterVtbl {
    QueryInterface: Some(image_presenter_QueryInterface),
    AddRef: Some(image_presenter_AddRef),
    Release: Some(image_presenter_Release),
    StartPresenting: Some(image_presenter_StartPresenting),
    StopPresenting: Some(image_presenter_StopPresenting),
    PresentImage: Some(image_presenter_PresentImage),
};

/// vmr7_presenter.c:291 `static const IVMRSurfaceAllocatorVtbl surface_allocator_vtbl`  (slot order: rust:types_amd64.rs)
pub static surface_allocator_vtbl: IVMRSurfaceAllocatorVtbl = IVMRSurfaceAllocatorVtbl {
    QueryInterface: Some(surface_allocator_QueryInterface),
    AddRef: Some(surface_allocator_AddRef),
    Release: Some(surface_allocator_Release),
    AllocateSurface: Some(surface_allocator_AllocateSurface),
    FreeSurface: Some(surface_allocator_FreeSurface),
    PrepareSurface: Some(surface_allocator_PrepareSurface),
    AdviseNotify: Some(surface_allocator_AdviseNotify),
};

/// vmr7_presenter.c:458 `static const IVMRWindowlessControlVtbl windowless_control_vtbl`  (slot order: rust:types_amd64.rs)
pub static windowless_control_vtbl: IVMRWindowlessControlVtbl = IVMRWindowlessControlVtbl {
    QueryInterface: Some(windowless_control_QueryInterface),
    AddRef: Some(windowless_control_AddRef),
    Release: Some(windowless_control_Release),
    GetNativeVideoSize: Some(windowless_control_GetNativeVideoSize),
    GetMinIdealVideoSize: Some(windowless_control_GetMinIdealVideoSize),
    GetMaxIdealVideoSize: Some(windowless_control_GetMaxIdealVideoSize),
    SetVideoPosition: Some(windowless_control_SetVideoPosition),
    GetVideoPosition: Some(windowless_control_GetVideoPosition),
    GetAspectRatioMode: Some(windowless_control_GetAspectRatioMode),
    SetAspectRatioMode: Some(windowless_control_SetAspectRatioMode),
    SetVideoClippingWindow: Some(windowless_control_SetVideoClippingWindow),
    RepaintVideo: Some(windowless_control_RepaintVideo),
    DisplayModeChanged: Some(windowless_control_DisplayModeChanged),
    GetCurrentImage: Some(windowless_control_GetCurrentImage),
    SetBorderColor: Some(windowless_control_SetBorderColor),
    GetBorderColor: Some(windowless_control_GetBorderColor),
    SetColorKey: Some(windowless_control_SetColorKey),
    GetColorKey: Some(windowless_control_GetColorKey),
};
