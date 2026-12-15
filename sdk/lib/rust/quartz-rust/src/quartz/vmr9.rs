use crate::quartz::filtergraph::filter;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_46 {
    pub subtype: *const GUID,
    pub format: D3DFORMAT,
    pub flags: DWORD,
}

pub static RUSTCONV_WSTR_EAC7C10A7946: [u16; 11] = [
    0x0056u16, 0x004D, 0x0052, 0x0020, 0x0049, 0x006E, 0x0070, 0x0075, 0x0074, 0x0030,
    0x0000,
];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut renderer_ops: strmbase_renderer_ops =
    strmbase_renderer_ops {
        renderer_query_accept: Some(
            vmr_query_accept
                as unsafe extern "C" fn(*mut strmbase_renderer, *const AM_MEDIA_TYPE) -> HRESULT,
        ),
        renderer_render: Some(
            vmr_render
                as unsafe extern "C" fn(*mut strmbase_renderer, *mut IMediaSample) -> HRESULT,
        ),
        renderer_init_stream: Some(
            vmr_init_stream as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_start_stream: Some(
            vmr_start_stream as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_stop_stream: Some(
            vmr_stop_stream as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_connect: Some(
            vmr_connect
                as unsafe extern "C" fn(*mut strmbase_renderer, *const AM_MEDIA_TYPE) -> HRESULT,
        ),
        renderer_disconnect: Some(
            vmr_disconnect as unsafe extern "C" fn(*mut strmbase_renderer) -> (),
        ),
        renderer_destroy: Some(vmr_destroy as unsafe extern "C" fn(*mut strmbase_renderer) -> ()),
        renderer_query_interface: Some(
            vmr_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_renderer,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
        renderer_pin_query_interface: Some(
            vmr_pin_query_interface
                as unsafe extern "C" fn(
                    *mut strmbase_renderer,
                    *const IID,
                    *mut *mut ::core::ffi::c_void,
                ) -> HRESULT,
        ),
    };

static mut window_ops: video_window_ops =
    video_window_ops {
        get_default_rect: Some(
            vmr_get_default_rect as unsafe extern "C" fn(*mut video_window, *mut RECT) -> (),
        ),
        get_current_image: Some(
            vmr_get_current_image
                as unsafe extern "C" fn(*mut video_window, *mut LONG, *mut LONG) -> HRESULT,
        ),
    };

#[repr(C)]
pub struct quartz_vmr {
    pub renderer: strmbase_renderer,
    pub window: video_window,

    pub IAMCertifiedOutputProtection_iface: IAMCertifiedOutputProtection,
    pub IAMFilterMiscFlags_iface: IAMFilterMiscFlags,
    pub IVMRAspectRatioControl9_iface: IVMRAspectRatioControl9,
    pub IVMRFilterConfig9_iface: IVMRFilterConfig9,
    pub IVMRMixerBitmap9_iface: IVMRMixerBitmap9,
    pub IVMRMixerControl9_iface: IVMRMixerControl9,
    pub IVMRMonitorConfig9_iface: IVMRMonitorConfig9,
    pub IVMRSurfaceAllocatorNotify9_iface: IVMRSurfaceAllocatorNotify9,
    pub IVMRWindowlessControl9_iface: IVMRWindowlessControl9,

    /* Devil May Cry 3 releases the last IBaseFilter reference while still
     * holding an IVMRSurfaceAllocatorNotify9 reference, and depends on
     * IVMRSurfaceAllocator9::TerminateDevice() being called as a result.
     * Native uses a separate reference count for IVMRSurfaceAllocatorNotify9. */
    pub IVMRSurfaceAllocatorNotify9_refcount: i32,

    pub IAMVideoAccelerator_iface: IAMVideoAccelerator,
    pub IOverlay_iface: IOverlay,

    pub allocator: *mut IVMRSurfaceAllocator9,
    pub presenter: *mut IVMRImagePresenter9,

    pub stream_count: u32,
    pub mixing_prefs: u32,

    /*
     * The Video Mixing Renderer supports 3 modes, renderless, windowless and windowed
     * What I do is implement windowless as a special case of renderless, and then
     * windowed also as a special case of windowless. This is probably the easiest way.
     */
    pub mode: VMR9Mode,

    pub hD3d9: HMODULE,

    /* Presentation related members */
    pub allocator_d3d9_dev: *mut IDirect3DDevice9,
    pub surfaces: *mut *mut IDirect3DSurface9,
    pub num_surfaces: u32,
    pub cur_surface: u32,
    pub cookie: DWORD_PTR,

    pub clipping_window: HWND,

    pub aspect_mode: VMR9AspectRatioMode,
}

#[repr(C)]
pub struct default_presenter {
    pub IVMRImagePresenter9_iface: IVMRImagePresenter9,
    pub IVMRSurfaceAllocator9_iface: IVMRSurfaceAllocator9,

    pub refCount: i32,

    pub d3d9_dev: *mut IDirect3DDevice9,
    pub d3d9_ptr: *mut IDirect3D9,
    pub d3d9_surfaces: *mut *mut IDirect3DSurface9,
    pub hMon: HMONITOR,
    pub num_surfaces: u32,

    pub info: VMR9AllocationInfo,

    pub pVMR9: *mut quartz_vmr,
    pub SurfaceAllocatorNotify: *mut IVMRSurfaceAllocatorNotify9,
}

#[repr(C)]
pub struct get_available_monitors_args {
    pub info7: *mut VMRMONITORINFO,
    pub info9: *mut VMR9MonitorInfo,
    pub arraysize: u32,
    pub numdev: u32,
}

// WINE_DEFAULT_DEBUG_CHANNEL(quartz)

const VMR9Mode_Windowed: u32 = 0x1;

unsafe extern "C" fn debugstr_normalized_rect(
    rect: *const VMR9NormalizedRect,
) -> *const ::core::ffi::c_char {
    if rect.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    return wine_dbg_sprintf(
        b"(%.8e,%.8e)-(%.8e,%.8e)\0".as_ptr() as *const ::core::ffi::c_char,
        (*rect).left as ::core::ffi::c_double,
        (*rect).top as ::core::ffi::c_double,
        (*rect).right as ::core::ffi::c_double,
        (*rect).bottom as ::core::ffi::c_double,
    );
}

unsafe extern "C" fn get_bitmap_header(mt: *const AM_MEDIA_TYPE) -> *const BITMAPINFOHEADER {
    if IsEqualGUID!(
        core::ptr::addr_of!((*mt).formattype),
        core::ptr::addr_of!(FORMAT_VideoInfo),
    ) != false
    {
        return core::ptr::addr_of!((*((*mt).pbFormat as *mut VIDEOINFOHEADER)).bmiHeader);
    } else {
        return core::ptr::addr_of!((*((*mt).pbFormat as *mut VIDEOINFOHEADER2)).bmiHeader);
    }
}

unsafe extern "C" fn get_filter_bitmap_header(filter: *const quartz_vmr) -> *const BITMAPINFOHEADER {
    return get_bitmap_header(core::ptr::addr_of!((*filter).renderer.sink.pin.mt));
}

unsafe extern "C" fn impl_from_video_window(iface: *mut video_window) -> *mut quartz_vmr {
    return CONTAINING_RECORD!(iface, quartz_vmr, window);
}

unsafe extern "C" fn impl_from_IAMCertifiedOutputProtection(
    iface: *mut IAMCertifiedOutputProtection,
) -> *mut quartz_vmr {
    return (iface as *mut u8).sub(core::mem::offset_of!(quartz_vmr, IAMCertifiedOutputProtection_iface))
        as *mut quartz_vmr;
}

unsafe extern "C" fn impl_from_IAMFilterMiscFlags(iface: *mut IAMFilterMiscFlags) -> *mut quartz_vmr {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(quartz_vmr, IAMFilterMiscFlags_iface)) as *mut quartz_vmr;
}

unsafe extern "C" fn impl_from_IVMRFilterConfig9(iface: *mut IVMRFilterConfig9) -> *mut quartz_vmr {
    return CONTAINING_RECORD!(iface, quartz_vmr, IVMRFilterConfig9_iface);
}

unsafe extern "C" fn impl_from_IVMRMonitorConfig9(mut iface: *mut IVMRMonitorConfig9) -> *mut quartz_vmr {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(quartz_vmr, IVMRMonitorConfig9_iface)) as *mut quartz_vmr;
}

unsafe extern "C" fn impl_from_IVMRSurfaceAllocatorNotify9(iface: *mut IVMRSurfaceAllocatorNotify9) -> *mut quartz_vmr {
    return CONTAINING_RECORD!(iface, quartz_vmr, IVMRSurfaceAllocatorNotify9_iface);
}

unsafe extern "C" fn impl_from_IVMRWindowlessControl9(iface: *mut IVMRWindowlessControl9) -> *mut quartz_vmr {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(quartz_vmr, IVMRWindowlessControl9_iface)) as *mut quartz_vmr;
}

unsafe extern "C" fn impl_from_IVMRImagePresenter9(
    iface: *mut IVMRImagePresenter9,
) -> *mut default_presenter {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(default_presenter, IVMRImagePresenter9_iface),
    ) as *mut default_presenter;
}

unsafe extern "C" fn impl_from_IVMRSurfaceAllocator9(iface: *mut IVMRSurfaceAllocator9) -> *mut default_presenter {
    return ((iface as usize).wrapping_sub(core::mem::offset_of!(default_presenter, IVMRSurfaceAllocator9_iface))) as *mut default_presenter;
}

unsafe extern "C" fn impl_from_IBaseFilter(iface: *mut IBaseFilter) -> *mut quartz_vmr {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(quartz_vmr, renderer.filter.IBaseFilter_iface) as usize,
    ) as *mut quartz_vmr;
}

unsafe extern "C" fn copy_plane(dstp: *mut *mut BYTE, dst_pitch: ::core::ffi::c_uint, dst_height: ::core::ffi::c_uint, srcp: *mut *const BYTE, src_pitch: ::core::ffi::c_uint, mut src_height: ::core::ffi::c_int) {
    let mut copy_size: size_t = min!(src_pitch, dst_pitch) as size_t;
    let mut src: *const BYTE = *srcp;
    let mut dst: *mut BYTE = *dstp;
    let mut i: ::core::ffi::c_uint;
    if src_height < 0 {
        src_height = -src_height;
        src = src.offset((src_height as ::core::ffi::c_uint).wrapping_mul(src_pitch) as isize);
        i = 0;
        while i < src_height as ::core::ffi::c_uint {
            src = src.offset(-(src_pitch as isize));
            memcpy(dst as *mut ::core::ffi::c_void, src as *const ::core::ffi::c_void, copy_size);
            dst = dst.offset(dst_pitch as isize);
            i = i.wrapping_add(1);
        }
    } else {
        i = 0;
        while i < src_height as ::core::ffi::c_uint {
            memcpy(dst as *mut ::core::ffi::c_void, src as *const ::core::ffi::c_void, copy_size);
            dst = dst.offset(dst_pitch as isize);
            src = src.offset(src_pitch as isize);
            i = i.wrapping_add(1);
        }
    }
    *srcp = (*srcp).offset(src_pitch.wrapping_mul(src_height as ::core::ffi::c_uint) as isize);
    *dstp = (*dstp).offset(dst_pitch.wrapping_mul(dst_height) as isize);
}

unsafe extern "C" fn vmr_render(
    iface: *mut strmbase_renderer,
    sample: *mut IMediaSample,
) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));
    let mut data_size: u32;
    let mut width: u32;
    let mut depth: u32;
    let mut src_pitch: u32;
    let mut bitmap_header: *const BITMAPINFOHEADER = core::ptr::null();
    let mut start_time: REFERENCE_TIME = 0;
    let mut end_time: REFERENCE_TIME = 0;
    let mut info: VMR9PresentationInfo = core::mem::zeroed();
    let mut locked_rect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut dst_desc: D3DSURFACE_DESC = core::mem::zeroed();
    let mut data: *mut BYTE = core::ptr::null_mut();
    let mut hr: HRESULT;
    let mut height: i32;

    /* It is possible that there is no device at this point */

    if (*filter).allocator.is_null() || (*filter).presenter.is_null() {
        ERR!("NO PRESENTER!!\n");
        return S_FALSE;
    }

    info.dwFlags = VMR9Sample_SrcDstRectsValid as DWORD;

    hr = IMediaSample_GetTime(sample, core::ptr::addr_of_mut!(start_time), core::ptr::addr_of_mut!(end_time));
    if hr >= 0 {
        info.dwFlags |= VMR9Sample_TimeValid as DWORD;
    }

    if IMediaSample_IsDiscontinuity(sample) == S_OK {
        info.dwFlags |= VMR9Sample_Discontinuity as DWORD;
    }

    if IMediaSample_IsPreroll(sample) == S_OK {
        info.dwFlags |= VMR9Sample_Preroll as DWORD;
    }

    if IMediaSample_IsSyncPoint(sample) == S_OK {
        info.dwFlags |= VMR9Sample_SyncPoint as DWORD;
    }

    hr = IMediaSample_GetPointer(sample, core::ptr::addr_of_mut!(data));
    if hr < 0 {
        ERR!("Failed to get pointer to sample data, hr %#lx.\n", hr);
        return hr;
    }
    data_size = IMediaSample_GetActualDataLength(sample) as u32;

    bitmap_header = get_filter_bitmap_header(filter);
    width = (*bitmap_header).biWidth as u32;
    height = (*bitmap_header).biHeight as i32;
    depth = (*bitmap_header).biBitCount as u32;
    if (*bitmap_header).biCompression == mmioFOURCC!('N' as i32, 'V' as i32, '1' as i32, '2' as i32)
        || (*bitmap_header).biCompression == mmioFOURCC!('Y' as i32, 'V' as i32, '1' as i32, '2' as i32)
    {
        src_pitch = (width + 3) & !3;
    } else {
        /* packed YUV (UYVY or YUY2) or RGB */
        src_pitch = ((width * depth / 8) + 3) & !3;
    }

    info.rtStart = start_time;
    info.rtEnd = end_time;
    info.szAspectRatio.cx = width as LONG;
    info.szAspectRatio.cy = height as LONG;
    (*filter).cur_surface = (*filter).cur_surface.wrapping_add(1);
    info.lpSurf = *(*filter).surfaces.offset(((*filter).cur_surface % (*filter).num_surfaces) as isize);

    hr = IDirect3DSurface9_GetDesc(info.lpSurf, core::ptr::addr_of_mut!(dst_desc));
    if hr < 0 {
        ERR!("Failed to get rendering surface description.\n");
        return hr;
    }

    if width > dst_desc.Width || (abs(height) as UINT) > dst_desc.Height {
        FIXME!("src surface (%ux%u) larger than rendering surface (%ux%u).\n", width, height,
                dst_desc.Width, dst_desc.Height);
    }

    hr = IDirect3DSurface9_LockRect(
        info.lpSurf,
        core::ptr::addr_of_mut!(locked_rect),
        core::ptr::null(),
        D3DLOCK_DISCARD,
    );
    if hr < 0 {
        ERR!("Failed to lock surface, hr %#lx.\n", hr);
        return hr;
    }

    if (*bitmap_header).biCompression == mmioFOURCC!('N' as i32, 'V' as i32, '1' as i32, '2' as i32) {
        let mut dst: *mut BYTE = locked_rect.pBits as *mut BYTE;
        let mut src: *const BYTE = data;

        copy_plane(
            core::ptr::addr_of_mut!(dst),
            locked_rect.Pitch as u32,
            dst_desc.Height as u32,
            core::ptr::addr_of_mut!(src),
            src_pitch,
            height,
        );
        copy_plane(
            core::ptr::addr_of_mut!(dst),
            locked_rect.Pitch as u32,
            dst_desc.Height / 2,
            core::ptr::addr_of_mut!(src),
            src_pitch,
            height / 2,
        );
    } else if (*bitmap_header).biCompression == mmioFOURCC!('Y' as i32, 'V' as i32, '1' as i32, '2' as i32) {
        let mut dst: *mut BYTE = locked_rect.pBits as *mut BYTE;
        let mut src: *const BYTE = data;

        copy_plane(
            core::ptr::addr_of_mut!(dst),
            locked_rect.Pitch as u32,
            dst_desc.Height as u32,
            core::ptr::addr_of_mut!(src),
            src_pitch,
            height,
        );
        copy_plane(
            core::ptr::addr_of_mut!(dst),
            (locked_rect.Pitch as i32 / 2) as u32,
            dst_desc.Height / 2,
            core::ptr::addr_of_mut!(src),
            src_pitch / 2,
            height / 2,
        );
        copy_plane(
            core::ptr::addr_of_mut!(dst),
            (locked_rect.Pitch as i32 / 2) as u32,
            dst_desc.Height / 2,
            core::ptr::addr_of_mut!(src),
            src_pitch / 2,
            height / 2,
        );
    } else if height > 0 && (*bitmap_header).biCompression == BI_RGB {
        let mut dst: *mut BYTE = locked_rect.pBits as *mut BYTE;
        let mut src: *const BYTE = data;

        copy_plane(
            core::ptr::addr_of_mut!(dst),
            locked_rect.Pitch as u32,
            dst_desc.Height as u32,
            core::ptr::addr_of_mut!(src),
            src_pitch,
            -height,
        );
    } else if locked_rect.Pitch as u32 != src_pitch {
        let mut dst: *mut BYTE = locked_rect.pBits as *mut BYTE;
        let mut src: *const BYTE = data;

        TRACE!(
            "Source pitch %u does not match dest pitch %u; copying manually.\n",
            src_pitch,
            locked_rect.Pitch,
        );
        height = abs(height);
        copy_plane(
            core::ptr::addr_of_mut!(dst),
            locked_rect.Pitch as u32,
            dst_desc.Height as u32,
            core::ptr::addr_of_mut!(src),
            src_pitch,
            height,
        );
    } else {
        memcpy(
            locked_rect.pBits,
            data as *const core::ffi::c_void,
            data_size as usize,
        );
    }

    IDirect3DSurface9_UnlockRect(info.lpSurf);

    return IVMRImagePresenter9_PresentImage((*filter).presenter, (*filter).cookie, core::ptr::addr_of_mut!(info));
}

unsafe extern "C" fn vmr_query_accept(iface: *mut strmbase_renderer, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    if IsEqualIID!(core::ptr::addr_of!((*mt).majortype), core::ptr::addr_of!(MEDIATYPE_Video)) == 0
        || (*mt).pbFormat.is_null()
    {
        return S_FALSE;
    }

    if IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo)) == false
        && IsEqualGUID!(core::ptr::addr_of!((*mt).formattype), core::ptr::addr_of!(FORMAT_VideoInfo2)) == false
    {
        return S_FALSE;
    }

    return S_OK;
}

unsafe extern "C" fn initialize_device(filter: *mut quartz_vmr, info: *mut VMR9AllocationInfo, mut count: DWORD) -> HRESULT {
    let mut hr: HRESULT;
    let mut i: DWORD;

    hr = IVMRSurfaceAllocator9_InitializeDevice(
        (*filter).allocator,
        (*filter).cookie,
        info,
        core::ptr::addr_of_mut!(count),
    );
    if hr < 0 {
        WARN!("Failed to initialize device (flags %#lx), hr %#lx.\n", (*info).dwFlags, hr);
        return hr;
    }

    i = 0;
    while i < count {
        hr = IVMRSurfaceAllocator9_GetSurface(
            (*filter).allocator,
            (*filter).cookie,
            i,
            0,
            (*filter).surfaces.offset(i as isize) as *mut *mut IDirect3DSurface9,
        );
        if hr < 0 {
            ERR!("Failed to get surface %lu, hr %#lx.\n", i, hr);
            loop {
                let fresh20 = i;
                i = i.wrapping_sub(1);
                if !(fresh20 != 0) {
                    break;
                }
                IDirect3DSurface9_Release(*(*filter).surfaces.offset(i as isize));
            }
            IVMRSurfaceAllocator9_TerminateDevice((*filter).allocator, (*filter).cookie);
            return hr;
        }
        i = i.wrapping_add(1);
    }

    return hr;
}

unsafe extern "C" fn allocate_surfaces(mut filter: *mut quartz_vmr, mut mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let mut info: VMR9AllocationInfo = core::mem::zeroed();
    let mut hr: HRESULT = E_FAIL;
    let mut count: DWORD = 1;
    let mut i: ::core::ffi::c_uint;
    let bmiheader: *const BITMAPINFOHEADER = get_bitmap_header(mt);

    static mut formats: [C2RustUnnamed_46; 11] =
        [
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_ARGB1555,
                format: D3DFMT_A1R5G5B5,
                flags: VMR9AllocFlag_TextureSurface as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_ARGB32,
                format: D3DFMT_A8R8G8B8,
                flags: VMR9AllocFlag_TextureSurface as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_ARGB4444,
                format: D3DFMT_A4R4G4B4,
                flags: VMR9AllocFlag_TextureSurface as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_RGB24,
                format: D3DFMT_R8G8B8,
                flags: (VMR9AllocFlag_TextureSurface | VMR9AllocFlag_OffscreenSurface) as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_RGB32,
                format: D3DFMT_X8R8G8B8,
                flags: (VMR9AllocFlag_TextureSurface | VMR9AllocFlag_OffscreenSurface) as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_RGB555,
                format: D3DFMT_X1R5G5B5,
                flags: (VMR9AllocFlag_TextureSurface | VMR9AllocFlag_OffscreenSurface) as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_RGB565,
                format: D3DFMT_R5G6B5,
                flags: (VMR9AllocFlag_TextureSurface | VMR9AllocFlag_OffscreenSurface) as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_NV12,
                format: MAKEFOURCC!('N', 'V', '1', '2') as D3DFORMAT,
                flags: VMR9AllocFlag_OffscreenSurface as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_UYVY,
                format: D3DFMT_UYVY,
                flags: VMR9AllocFlag_OffscreenSurface as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_YUY2,
                format: D3DFMT_YUY2,
                flags: VMR9AllocFlag_OffscreenSurface as DWORD,
            },
            C2RustUnnamed_46 {
                subtype: &raw const MEDIASUBTYPE_YV12,
                format: MAKEFOURCC!('Y', 'V', '1', '2') as D3DFORMAT,
                flags: VMR9AllocFlag_OffscreenSurface as DWORD,
            },
        ];

    if (*filter).mode as u32 == VMR9Mode_Windowless as u32 && (*filter).clipping_window.is_null() {
        return S_OK;
    }
    info.Pool = D3DPOOL_DEFAULT;
    info.MinBuffers = count;
    info.szNativeSize.cx = (*bmiheader).biWidth;
    info.szAspectRatio.cx = info.szNativeSize.cx;
    info.dwWidth = info.szAspectRatio.cx as DWORD;
    info.szNativeSize.cy = (*bmiheader).biHeight;
    info.szAspectRatio.cy = info.szNativeSize.cy;
    info.dwHeight = info.szAspectRatio.cy as DWORD;

    (*filter).surfaces = calloc(
        (count as size_t) as _,
        (core::mem::size_of::<*mut IDirect3DSurface9>() as size_t) as _,
    ) as *mut *mut IDirect3DSurface9;
    if (*filter).surfaces.is_null() {
        return E_OUTOFMEMORY;
    }
    (*filter).num_surfaces = count;
    (*filter).cur_surface = 0;

    i = 0;
    while (i as usize) < (ARRAY_SIZE!(formats)) as usize {
        if IsEqualGUID!(&raw const (*mt).subtype, formats[i as usize].subtype) != false {
            info.Format = formats[i as usize].format;

            if formats[i as usize].flags & VMR9AllocFlag_TextureSurface as DWORD != 0 {
                info.dwFlags = VMR9AllocFlag_TextureSurface as DWORD;
                hr = initialize_device(filter, &raw mut info, count);
                if hr >= 0 {
                    return hr;
                }
            }

            if formats[i as usize].flags & VMR9AllocFlag_OffscreenSurface as DWORD != 0 {
                info.dwFlags = VMR9AllocFlag_OffscreenSurface as DWORD;
                hr = initialize_device(filter, &raw mut info, count);
                if hr >= 0 {
                    return hr;
                }
            }
        }
        i = i.wrapping_add(1);
    }

    free((*filter).surfaces as *mut ::core::ffi::c_void);
    return VFW_E_TYPE_NOT_ACCEPTED;
}

unsafe extern "C" fn vmr_init_stream(iface: *mut strmbase_renderer) {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));

    if !(*filter).window.hwnd.is_null() && (*filter).window.AutoShow != 0 {
        ShowWindow((*filter).window.hwnd, (SW_SHOW as i32));
    }
}

unsafe extern "C" fn vmr_start_stream(iface: *mut strmbase_renderer) {
    let filter: *mut quartz_vmr =
        impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));

    IVMRImagePresenter9_StartPresenting((*filter).presenter, (*filter).cookie);
}

unsafe extern "C" fn vmr_stop_stream(iface: *mut strmbase_renderer) {
    let mut This: *mut quartz_vmr =
        impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));

    TRACE!("(%p)\n", This);

    if (*This).renderer.filter.state as ::core::ffi::c_uint
        == State_Running as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        IVMRImagePresenter9_StopPresenting((*This).presenter, (*This).cookie);
    }
}

unsafe extern "C" fn vmr_connect(iface: *mut strmbase_renderer, mt: *const AM_MEDIA_TYPE) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));
    let bitmap_header: *const BITMAPINFOHEADER = get_bitmap_header(mt);
    let window: HWND = (*filter).window.hwnd;
    let mut hr: HRESULT = 0;
    let mut rect: RECT = core::mem::zeroed();

    SetRect(
        core::ptr::addr_of_mut!(rect),
        0,
        0,
        (*bitmap_header).biWidth,
        (*bitmap_header).biHeight,
    );
    (*filter).window.src = rect;

    AdjustWindowRectEx(
        core::ptr::addr_of_mut!(rect),
        GetWindowLongW(window, GWL_STYLE) as DWORD,
        (FALSE) as BOOL,
        GetWindowLongW(window, GWL_EXSTYLE) as DWORD,
    );
    SetWindowPos(
        window,
        core::ptr::null_mut(),
        0,
        0,
        rect.right - rect.left,
        rect.bottom - rect.top,
        (SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE) as UINT,
    );
    GetClientRect(window, core::ptr::addr_of_mut!((*filter).window.dst));

    if (*filter).mode as ::core::ffi::c_uint != 0
        || {
            hr = IVMRFilterConfig9_SetRenderingMode(
                core::ptr::addr_of_mut!((*filter).IVMRFilterConfig9_iface),
                VMR9Mode_Windowed as DWORD,
            );
            hr >= 0
        }
    {
        hr = allocate_surfaces(filter, mt);
    }

    return hr;
}

unsafe extern "C" fn deallocate_surfaces(filter: *mut quartz_vmr) {
    let mut i: DWORD;
    if (*filter).mode as ::core::ffi::c_uint != 0
        && !(*filter).allocator.is_null()
        && !(*filter).presenter.is_null()
    {
        i = 0;
        while i < (*filter).num_surfaces {
            IDirect3DSurface9_Release(*(*filter).surfaces.offset(i as isize));
            i = i.wrapping_add(1);
        }
        free((*filter).surfaces as *mut ::core::ffi::c_void);

        IVMRSurfaceAllocator9_TerminateDevice((*filter).allocator, (*filter).cookie);
        (*filter).num_surfaces = 0;
    }
}

unsafe extern "C" fn vmr_disconnect(This: *mut strmbase_renderer) {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*This).filter.IBaseFilter_iface));
    deallocate_surfaces(filter);
}

unsafe extern "C" fn vmr_destroy(iface: *mut strmbase_renderer) {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));

    video_window_cleanup(core::ptr::addr_of_mut!((*filter).window));

    /* Devil May Cry 3 releases the IVMRSurfaceAllocatorNotify9 interface from
     * TerminateDevice(). Artificially increase the reference count so that we
     * don't free the filter yet. */
    InterlockedIncrement(core::ptr::addr_of_mut!((*filter).renderer.filter.refcount));

    if !(*filter).allocator.is_null() {
        IVMRSurfaceAllocator9_TerminateDevice((*filter).allocator, (*filter).cookie);
        IVMRSurfaceAllocator9_Release((*filter).allocator);
    }
    if !(*filter).presenter.is_null() {
        IVMRImagePresenter9_Release((*filter).presenter);
    }

    (*filter).num_surfaces = 0;
    if !(*filter).allocator_d3d9_dev.is_null() {
        IDirect3DDevice9_Release((*filter).allocator_d3d9_dev);
        (*filter).allocator_d3d9_dev = core::ptr::null_mut();
    }

    FreeLibrary((*filter).hD3d9);
    strmbase_renderer_cleanup(core::ptr::addr_of_mut!((*filter).renderer));
    if (*filter).IVMRSurfaceAllocatorNotify9_refcount == 0 {
        free(filter as *mut core::ffi::c_void);
    }
}

unsafe extern "C" fn vmr_query_interface(
    iface: *mut strmbase_renderer,
    iid: *const IID,
    out: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVideoWindow)) != false {
        *out = core::ptr::addr_of_mut!((*filter).window.IVideoWindow_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IBasicVideo)) != false {
        *out = core::ptr::addr_of_mut!((*filter).window.IBasicVideo_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMCertifiedOutputProtection)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMCertifiedOutputProtection_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMFilterMiscFlags)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMFilterMiscFlags_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRAspectRatioControl9)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IVMRAspectRatioControl9_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRFilterConfig9)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IVMRFilterConfig9_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRMixerBitmap9)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IVMRMixerBitmap9_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRMixerControl9)) != false && (*filter).stream_count != 0 {
        *out = core::ptr::addr_of_mut!((*filter).IVMRMixerControl9_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRMonitorConfig9)) != false && (*filter).mode != VMR9Mode_Renderless {
        *out = core::ptr::addr_of_mut!((*filter).IVMRMonitorConfig9_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRSurfaceAllocatorNotify9)) != false && (*filter).mode == VMR9Mode_Renderless {
        *out = core::ptr::addr_of_mut!((*filter).IVMRSurfaceAllocatorNotify9_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IVMRWindowlessControl9)) != false && (*filter).mode == VMR9Mode_Windowless {
        *out = core::ptr::addr_of_mut!((*filter).IVMRWindowlessControl9_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn vmr_pin_query_interface(iface: *mut strmbase_renderer, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IBaseFilter(core::ptr::addr_of_mut!((*iface).filter.IBaseFilter_iface));

    if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IAMVideoAccelerator)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IAMVideoAccelerator_iface) as *mut core::ffi::c_void;
    } else if IsEqualGUID!(iid, core::ptr::addr_of!(IID_IOverlay)) != false {
        *out = core::ptr::addr_of_mut!((*filter).IOverlay_iface) as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*out as *mut IUnknown);
    return S_OK;
}

unsafe extern "C" fn vmr_get_default_rect(iface: *mut video_window, rect: *mut RECT) {
    let filter: *mut quartz_vmr = impl_from_video_window(iface);
    let bitmap_header: *const BITMAPINFOHEADER = get_filter_bitmap_header(filter);

    SetRect(rect as LPRECT, 0, 0, (*bitmap_header).biWidth, (*bitmap_header).biHeight);
}

unsafe extern "C" fn vmr_get_current_image(iface: *mut video_window, size: *mut LONG, image: *mut LONG) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_video_window(iface);
    let mut rt: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut surface: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut locked_rect: D3DLOCKED_RECT = core::mem::zeroed();
    let mut device: *mut IDirect3DDevice9 = core::ptr::null_mut();
    let mut row_size: core::ffi::c_uint = 0;
    let mut bih: BITMAPINFOHEADER = core::mem::zeroed();
    let mut i: LONG = 0;
    let mut size_left: LONG = 0;
    let mut dst: *mut core::ffi::c_char = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
    device = (*filter).allocator_d3d9_dev;

    bih = *get_filter_bitmap_header(filter);
    bih.biSizeImage = (bih.biWidth as core::ffi::c_int
        * bih.biHeight as core::ffi::c_int
        * bih.biBitCount as core::ffi::c_int
        / 8) as DWORD;

    if image.is_null() {
        *size = (core::mem::size_of::<BITMAPINFOHEADER>() as usize)
            .wrapping_add(bih.biSizeImage as usize) as LONG;
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
        return S_OK;
    }

    'out: {
        hr = IDirect3DDevice9_GetRenderTarget(
            device,
            0 as DWORD,
            core::ptr::addr_of_mut!(rt),
        );
        if hr < 0 {
            break 'out;
        }

        hr = IDirect3DDevice9_CreateOffscreenPlainSurface(
            device,
            bih.biWidth as UINT,
            bih.biHeight as UINT,
            D3DFMT_X8R8G8B8,
            D3DPOOL_SYSTEMMEM,
            core::ptr::addr_of_mut!(surface),
            core::ptr::null_mut(),
        );
        if hr < 0 {
            break 'out;
        }

        hr = IDirect3DDevice9_GetRenderTargetData(device, rt, surface);
        if hr < 0 {
            break 'out;
        }

        hr = IDirect3DSurface9_LockRect(
            surface,
            core::ptr::addr_of_mut!(locked_rect),
            core::ptr::null(),
            D3DLOCK_READONLY as DWORD,
        );
        if hr < 0 {
            break 'out;
        }

        size_left = *size;
        memcpy(
            image as *mut core::ffi::c_void,
            core::ptr::addr_of_mut!(bih) as *const core::ffi::c_void,
            min!(
                size_left as usize,
                core::mem::size_of::<BITMAPINFOHEADER>() as usize,
            ) as size_t,
        );
        size_left -= core::mem::size_of::<BITMAPINFOHEADER>() as LONG;

        dst = (image as *mut core::ffi::c_char)
            .offset(core::mem::size_of::<BITMAPINFOHEADER>() as isize);
        row_size = (bih.biWidth as core::ffi::c_int
            * bih.biBitCount as core::ffi::c_int
            / 8) as core::ffi::c_uint;

        i = 0 as LONG;
        while i < bih.biHeight && size_left > 0 {
            memcpy(
                dst as *mut core::ffi::c_void,
                (locked_rect.pBits as *mut core::ffi::c_char)
                    .offset((i * locked_rect.Pitch) as isize)
                    as *const core::ffi::c_void,
                min!(row_size as usize, size_left as usize) as size_t,
            );
            dst = dst.offset(row_size as isize);
            size_left -= row_size as LONG;
            i += 1;
        }

        IDirect3DSurface9_UnlockRect(surface);
    }

    if !surface.is_null() {
        IDirect3DSurface9_Release(surface);
    }
    if !rt.is_null() {
        IDirect3DSurface9_Release(rt);
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.stream_cs));
    return hr;
}

unsafe extern "system" fn AMCertifiedOutputProtection_QueryInterface(iface: *mut IAMCertifiedOutputProtection, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);
    return IUnknown_QueryInterface((*This).renderer.filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn AMCertifiedOutputProtection_AddRef(iface: *mut IAMCertifiedOutputProtection) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);
    return IUnknown_AddRef((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn AMCertifiedOutputProtection_Release(iface: *mut IAMCertifiedOutputProtection) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);
    return IUnknown_Release((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn AMCertifiedOutputProtection_KeyExchange(
    iface: *mut IAMCertifiedOutputProtection,
    pRandom: *mut GUID,
    VarLenCertGH: *mut *mut BYTE,
    pdwLengthCertGH: *mut DWORD,
) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);
    FIXME!(
        "(%p/%p)->(%p, %p, %p) stub\n",
        iface,
        This,
        pRandom,
        VarLenCertGH,
        pdwLengthCertGH
    );
    return VFW_E_NO_COPP_HW;
}

unsafe extern "system" fn AMCertifiedOutputProtection_SessionSequenceStart(iface: *mut IAMCertifiedOutputProtection, pSig: *mut AMCOPPSignature) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);
    WINE_FIXME!("(%p/%p)->(%p) stub\n", iface, This, pSig);
    return VFW_E_NO_COPP_HW;
}

unsafe extern "system" fn AMCertifiedOutputProtection_ProtectionCommand(iface: *mut IAMCertifiedOutputProtection, cmd: *const AMCOPPCommand) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);

    return VFW_E_NO_COPP_HW;
}

unsafe extern "system" fn AMCertifiedOutputProtection_ProtectionStatus(iface: *mut IAMCertifiedOutputProtection, pStatusInput: *const AMCOPPStatusInput, pStatusOutput: *mut AMCOPPStatusOutput) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IAMCertifiedOutputProtection(iface);
    let _ = (pStatusInput, pStatusOutput, This);
    return VFW_E_NO_COPP_HW;
}

unsafe extern "system" fn AMFilterMiscFlags_QueryInterface(iface: *mut IAMFilterMiscFlags, riid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_QueryInterface((*This).renderer.filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn AMFilterMiscFlags_AddRef(iface: *mut IAMFilterMiscFlags) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_AddRef((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn AMFilterMiscFlags_Release(mut iface: *mut IAMFilterMiscFlags) -> ULONG {
    let mut This: *mut quartz_vmr = impl_from_IAMFilterMiscFlags(iface);
    return IUnknown_Release((*This).renderer.filter.outer_unk);
}
unsafe extern "system" fn AMFilterMiscFlags_GetMiscFlags(
    iface: *mut IAMFilterMiscFlags,
) -> ULONG {
    AM_FILTER_MISC_FLAGS_IS_RENDERER
}
unsafe extern "system" fn get_available_monitors_proc(
    mut hmon: HMONITOR,
    mut hdc: HDC,
    mut lprc: LPRECT,
    mut lparam: LPARAM,
) -> BOOL {
    let mut args: *mut get_available_monitors_args = lparam as *mut get_available_monitors_args;
    let mut mi: MONITORINFOEXW = tagMONITORINFOEXW {
        cbSize: 0,
        rcMonitor: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        rcWork: tagRECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        dwFlags: 0,
        szDevice: [0; 32],
    };
    if !(*args).info7.is_null() || !(*args).info9.is_null() {
        if (*args).arraysize == 0 {
            return (FALSE) as BOOL;
        }
        mi.cbSize = ::core::mem::size_of::<MONITORINFOEXW>() as DWORD;
        if GetMonitorInfoW(hmon, &raw mut mi as LPMONITORINFO) == 0 {
            return (TRUE) as BOOL;
        }
        if !(*args).info7.is_null() {
            let fresh21 = (*args).info7;
            (*args).info7 = (*args).info7.offset(1);
            let mut info: *mut VMRMONITORINFO = fresh21;
            memset(
                info as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<VMRMONITORINFO>() as size_t,
            );
            if (*args).numdev > 0 as DWORD {
                (*info).guid.pGUID = &raw mut (*info).guid.GUID;
                (*info).guid.GUID.Data4[7 as usize] =
                    (*args).numdev as ::core::ffi::c_uchar;
            } else {
                (*info).guid.pGUID = ::core::ptr::null_mut::<_GUID>();
            }
            (*info).rcMonitor = mi.rcMonitor;
            (*info).hMon = hmon;
            (*info).dwFlags = mi.dwFlags;
            lstrcpynW(
                &raw mut (*info).szDevice as LPWSTR,
                &raw mut mi.szDevice as *mut WCHAR as LPCWSTR,
                (::core::mem::size_of::<[WCHAR; 32]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as ::core::ffi::c_int,
            );
            (*info).szDescription[0 as usize] = 0 as WCHAR;
        }
        if !(*args).info9.is_null() {
            let fresh22 = (*args).info9;
            (*args).info9 = (*args).info9.offset(1);
            let mut info_0: *mut VMR9MonitorInfo = fresh22;
            memset(
                info_0 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<VMR9MonitorInfo>() as size_t,
            );
            (*info_0).uDevID = 0 as UINT;
            (*info_0).rcMonitor = mi.rcMonitor;
            (*info_0).hMon = hmon;
            (*info_0).dwFlags = mi.dwFlags;
            lstrcpynW(
                &raw mut (*info_0).szDevice as LPWSTR,
                &raw mut mi.szDevice as *mut WCHAR as LPCWSTR,
                (::core::mem::size_of::<[WCHAR; 32]>() as usize)
                    .wrapping_div(::core::mem::size_of::<WCHAR>() as usize)
                    as ::core::ffi::c_int,
            );
            (*info_0).szDescription[0 as usize] = 0 as WCHAR;
            (*info_0).dwVendorId = 0 as DWORD;
            (*info_0).dwDeviceId = 0 as DWORD;
            (*info_0).dwSubSysId = 0 as DWORD;
            (*info_0).dwRevision = 0 as DWORD;
        }
        (*args).arraysize = (*args).arraysize.wrapping_sub(1);
    }
    (*args).numdev = (*args).numdev.wrapping_add(1);
    return (TRUE) as BOOL;
}

unsafe extern "system" fn VMR9MonitorConfig_QueryInterface(iface: *mut IVMRMonitorConfig9, riid: *const GUID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);
    return IUnknown_QueryInterface((*This).renderer.filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn VMR9MonitorConfig_AddRef(iface: *mut IVMRMonitorConfig9) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);
    return IUnknown_AddRef((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn VMR9MonitorConfig_Release(iface: *mut IVMRMonitorConfig9) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);
    return IUnknown_Release((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn VMR9MonitorConfig_SetMonitor(iface: *mut IVMRMonitorConfig9, uDev: UINT) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);

    return S_OK;
}

unsafe extern "system" fn VMR9MonitorConfig_GetMonitor(iface: *mut IVMRMonitorConfig9, uDev: *mut UINT) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);

    if uDev.is_null() {
        return E_POINTER;
    }

    *uDev = 0;
    return S_OK;
}

unsafe extern "system" fn VMR9MonitorConfig_SetDefaultMonitor(iface: *mut IVMRMonitorConfig9, uDev: UINT) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);
    WINE_FIXME!("(%p/%p)->(%u) stub\n", iface, This, uDev);
    return S_OK;
}
unsafe extern "system" fn VMR9MonitorConfig_GetDefaultMonitor(iface: *mut IVMRMonitorConfig9, uDev: *mut UINT) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);

    FIXME!("(%p/%p)->(%p) stub\n", iface, This, uDev);

    if uDev.is_null() {
        return E_POINTER;
    }

    *uDev = 0;
    return S_OK;
}
unsafe extern "system" fn VMR9MonitorConfig_GetAvailableMonitors(
    mut iface: *mut IVMRMonitorConfig9,
    mut info: *mut VMR9MonitorInfo,
    mut arraysize: DWORD,
    mut numdev: *mut DWORD,
) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRMonitorConfig9(iface);
    let mut args: get_available_monitors_args = get_available_monitors_args {
        info7: ::core::ptr::null_mut::<VMRMONITORINFO>(),
        info9: ::core::ptr::null_mut::<VMR9MonitorInfo>(),
        arraysize: 0,
        numdev: 0,
    };
    WINE_TRACE!("filter %p, info %p, arraysize %lu, numdev %p.\n", This, info, arraysize, numdev);
    if numdev.is_null() {
        return E_POINTER;
    }
    if !info.is_null() && arraysize == 0 {
        return E_INVALIDARG;
    }
    args.info7 = ::core::ptr::null_mut::<VMRMONITORINFO>();
    args.info9 = info;
    args.arraysize = arraysize;
    args.numdev = 0;
    EnumDisplayMonitors(
        ::core::ptr::null_mut::<HDC__>(),
        ::core::ptr::null::<RECT>(),
        Some(
            get_available_monitors_proc,
        ),
        &raw mut args as LPARAM,
    );
    *numdev = args.numdev;
    return S_OK;
}

unsafe extern "system" fn VMR9FilterConfig_QueryInterface(iface: *mut IVMRFilterConfig9, riid: *const IID, ppv: *mut LPVOID) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);
    return IUnknown_QueryInterface((*This).renderer.filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn VMR9FilterConfig_AddRef(iface: *mut IVMRFilterConfig9) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);
    return IUnknown_AddRef((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn VMR9FilterConfig_Release(mut iface: *mut IVMRFilterConfig9) -> ULONG {
    let mut This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);
    return IUnknown_Release((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn VMR9FilterConfig_SetImageCompositor(
    mut iface: *mut IVMRFilterConfig9,
    mut compositor: *mut IVMRImageCompositor9,
) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);
    let _ = compositor;
    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9FilterConfig_SetNumberOfStreams(iface: *mut IVMRFilterConfig9, count: DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);

    if count == 0 {
        WARN!("Application requested zero streams; returning E_INVALIDARG.\n");
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));

    if (*filter).stream_count != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
        WARN!("Stream count is already set; returning VFW_E_WRONG_STATE.\n");
        return VFW_E_WRONG_STATE;
    }

    (*filter).stream_count = count;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn VMR9FilterConfig_GetNumberOfStreams(iface: *mut IVMRFilterConfig9, count: *mut DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));

    if (*filter).stream_count == 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
        return VFW_E_VMR_NOT_IN_MIXER_MODE;
    }

    *count = (*filter).stream_count;

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn VMR9FilterConfig_SetRenderingPrefs(iface: *mut IVMRFilterConfig9, flags: DWORD) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);
    let _ = flags;
    let _ = filter;
    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9FilterConfig_GetRenderingPrefs(mut iface: *mut IVMRFilterConfig9, mut renderflags: *mut DWORD) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);
    WINE_FIXME!("(%p/%p)->(%p) stub\n", iface, This, renderflags);
    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9FilterConfig_SetRenderingMode(iface: *mut IVMRFilterConfig9, mode: DWORD) -> HRESULT {
    let mut default_presenter: *mut default_presenter = core::ptr::null_mut();
    let mut hr: HRESULT = S_OK;
    let mut This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);

    TRACE!("filter %p, mode %lu.\n", This, mode);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
    if (*This).mode as u64 != 0 {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
        return VFW_E_WRONG_STATE;
    }

    match mode {
        // VMR9Mode_Windowed (1), VMR9Mode_Windowless (2)
        1 | 2 => {
            hr = default_presenter_create(This, core::ptr::addr_of_mut!(default_presenter));
            if hr < 0 {
                ERR!("Failed to create default presenter, hr %#lx.\n", hr);
                LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
                return hr;
            }
            (*This).allocator = core::ptr::addr_of_mut!((*default_presenter).IVMRSurfaceAllocator9_iface);
            (*This).presenter = core::ptr::addr_of_mut!((*default_presenter).IVMRImagePresenter9_iface);
            IVMRImagePresenter9_AddRef((*This).presenter);

            IVMRSurfaceAllocator9_AdviseNotify(
                (*This).allocator,
                core::ptr::addr_of_mut!((*This).IVMRSurfaceAllocatorNotify9_iface),
            );
            // break;
        }
        // VMR9Mode_Renderless (4)
        4 => {}
        _ => {
            LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
            return E_INVALIDARG;
        }
    }

    // VMR9Mode_Windowed (1)
    if mode != 1 as DWORD {
        video_window_cleanup(core::ptr::addr_of_mut!((*This).window));
    }

    (*This).mode = mode as VMR9Mode;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
    return hr;
}

unsafe extern "system" fn VMR9FilterConfig_GetRenderingMode(iface: *mut IVMRFilterConfig9, mode: *mut DWORD) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRFilterConfig9(iface);

    if mode.is_null() {
        return E_POINTER;
    }

    let rendering_mode: DWORD = if (*This).mode as u64 != 0 {
        (*This).mode as DWORD
    } else {
        VMR9Mode_Windowed as DWORD
    };
    unsafe { mode.write(rendering_mode) };

    return S_OK;
}

unsafe extern "system" fn VMR9WindowlessControl_QueryInterface(iface: *mut IVMRWindowlessControl9, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    return IUnknown_QueryInterface((*This).renderer.filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn VMR9WindowlessControl_AddRef(iface: *mut IVMRWindowlessControl9) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    return IUnknown_AddRef((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn VMR9WindowlessControl_Release(iface: *mut IVMRWindowlessControl9) -> ULONG {
    let This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    return IUnknown_Release((*This).renderer.filter.outer_unk);
}

unsafe extern "system" fn VMR9WindowlessControl_GetNativeVideoSize(iface: *mut IVMRWindowlessControl9, width: *mut LONG, height: *mut LONG, aspect_width: *mut LONG, aspect_height: *mut LONG) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    let bmiheader: *const BITMAPINFOHEADER = get_filter_bitmap_header(filter);

    if width.is_null() || height.is_null() {
        return E_POINTER;
    }

    *width = (*bmiheader).biWidth;
    *height = (*bmiheader).biHeight;
    if !aspect_width.is_null() {
        *aspect_width = (*bmiheader).biWidth;
    }
    if !aspect_height.is_null() {
        *aspect_height = (*bmiheader).biHeight;
    }

    return S_OK;
}

unsafe extern "system" fn VMR9WindowlessControl_GetMinIdealVideoSize(iface: *mut IVMRWindowlessControl9, width: *mut LONG, height: *mut LONG) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9WindowlessControl_GetMaxIdealVideoSize(iface: *mut IVMRWindowlessControl9, width: *mut LONG, height: *mut LONG) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    if (*__wine_dbch___default).flags as i32 & (1i32) << __WINE_DBCL_FIXME as i32 != 0 {
        FIXME!("(%p/%p)->(...) stub\n", iface, This);
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9WindowlessControl_SetVideoPosition(
    iface: *mut IVMRWindowlessControl9,
    src: *const RECT,
    dst: *const RECT,
) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));

    if !src.is_null() {
        (*filter).window.src = *src;
    }
    if !dst.is_null() {
        (*filter).window.dst = *dst;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));

    return S_OK;
}

unsafe extern "system" fn VMR9WindowlessControl_GetVideoPosition(iface: *mut IVMRWindowlessControl9, src: *mut RECT, dst: *mut RECT) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    if !src.is_null() {
        *src = (*filter).window.src;
    }

    if !dst.is_null() {
        *dst = (*filter).window.dst;
    }

    return S_OK;
}

unsafe extern "system" fn VMR9WindowlessControl_GetAspectRatioMode(iface: *mut IVMRWindowlessControl9, mode: *mut DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    *mode = (*filter).aspect_mode;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn VMR9WindowlessControl_SetAspectRatioMode(iface: *mut IVMRWindowlessControl9, mode: DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    (*filter).aspect_mode = mode as VMR9AspectRatioMode;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn VMR9WindowlessControl_SetVideoClippingWindow(iface: *mut IVMRWindowlessControl9, window: HWND) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    let mut hr: HRESULT = 0;

    if IsWindow(window) == 0 {
        WARN!("Invalid window %p, returning E_INVALIDARG.\n", window);
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));

    if !(*filter).renderer.sink.pin.peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
        WARN!("Attempt to set the clipping window while connected; returning VFW_E_WRONG_STATE.\n");
        return VFW_E_WRONG_STATE;
    }

    (*filter).clipping_window = window;

    hr = IVMRFilterConfig9_SetNumberOfStreams(core::ptr::addr_of_mut!((*filter).IVMRFilterConfig9_iface), 4);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return hr;
}

unsafe extern "system" fn VMR9WindowlessControl_RepaintVideo(iface: *mut IVMRWindowlessControl9, hwnd: HWND, hdc: HDC) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);
    let mut hr: HRESULT;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
    if hwnd != (*This).clipping_window {
        ERR!("Not handling changing windows yet!!!\n");
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
        return S_OK;
    }

    if (*This).allocator_d3d9_dev.is_null() {
        ERR!("No d3d9 device!\n");
        LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));
        return VFW_E_WRONG_STATE;
    }

    /* Windowless extension */
    hr = IDirect3DDevice9_Present(
        (*This).allocator_d3d9_dev,
        core::ptr::null::<RECT>(),
        core::ptr::null::<RECT>(),
        core::ptr::null_mut::<HWND__>(),
        core::ptr::null::<RGNDATA>(),
    );
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).renderer.filter.filter_cs));

    return hr;
}

unsafe extern "system" fn VMR9WindowlessControl_DisplayModeChanged(iface: *mut IVMRWindowlessControl9) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9WindowlessControl_GetCurrentImage(iface: *mut IVMRWindowlessControl9, dib: *mut *mut BYTE) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9WindowlessControl_SetBorderColor(iface: *mut IVMRWindowlessControl9, color: COLORREF) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9WindowlessControl_GetBorderColor(iface: *mut IVMRWindowlessControl9, color: *mut COLORREF) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRWindowlessControl9(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_QueryInterface(iface: *mut IVMRSurfaceAllocatorNotify9, riid: REFIID, ppv: *mut LPVOID) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    return IUnknown_QueryInterface((*This).renderer.filter.outer_unk, riid, ppv);
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_AddRef(iface: *mut IVMRSurfaceAllocatorNotify9) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*filter).IVMRSurfaceAllocatorNotify9_refcount)) as ULONG;

    return refcount;
}
unsafe extern "system" fn VMR9SurfaceAllocatorNotify_Release(
    mut iface: *mut IVMRSurfaceAllocatorNotify9,
) -> ULONG {
    let mut filter: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    let mut refcount: ULONG = InterlockedDecrement(
        &raw mut (*filter).IVMRSurfaceAllocatorNotify9_refcount as *mut ::core::ffi::c_long
            as *mut ::core::ffi::c_long,
    ) as ULONG;
    WINE_TRACE!("%p decreasing refcount to %lu.\n", iface, refcount);
    if refcount == 0 && (*filter).renderer.filter.refcount == 0 {
        free(filter as *mut ::core::ffi::c_void);
    }
    return refcount;
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_AdviseSurfaceAllocator(
    iface: *mut IVMRSurfaceAllocatorNotify9,
    cookie: DWORD_PTR,
    allocator: *mut IVMRSurfaceAllocator9,
) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    let mut presenter: *mut IVMRImagePresenter9 = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));

    (*filter).cookie = cookie;

    if !(*filter).renderer.sink.pin.peer.is_null() {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
        WARN!("Attempt to set allocator while connected; returning VFW_E_WRONG_STATE.\n");
        return VFW_E_WRONG_STATE;
    }

    if (IVMRSurfaceAllocator9_QueryInterface(
        allocator,
        core::ptr::addr_of!(IID_IVMRImagePresenter9),
        &mut presenter as *mut *mut IVMRImagePresenter9 as *mut *mut core::ffi::c_void,
    )) < 0
    {
        LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
        return E_NOINTERFACE;
    }

    if !(*filter).allocator.is_null() {
        IVMRImagePresenter9_Release((*filter).presenter);
        IVMRSurfaceAllocator9_Release((*filter).allocator);
    }
    (*filter).allocator = allocator;
    (*filter).presenter = presenter;
    IVMRSurfaceAllocator9_AddRef(allocator);

    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_SetD3DDevice(
    mut iface: *mut IVMRSurfaceAllocatorNotify9,
    mut device: *mut IDirect3DDevice9,
    mut monitor: HMONITOR,
) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    WINE_TRACE!("filter %p, device %p, monitor %p.\n", filter, device, monitor);
    if !(*filter).allocator_d3d9_dev.is_null() {
        IDirect3DDevice9_Release((*filter).allocator_d3d9_dev);
    }
    (*filter).allocator_d3d9_dev = device;
    IDirect3DDevice9_AddRef(device);
    return S_OK;
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_ChangeD3DDevice(iface: *mut IVMRSurfaceAllocatorNotify9, device: *mut IDirect3DDevice9, monitor: HMONITOR) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);

    if !(*This).allocator_d3d9_dev.is_null() {
        IDirect3DDevice9_Release((*This).allocator_d3d9_dev);
    }
    (*This).allocator_d3d9_dev = device;
    IDirect3DDevice9_AddRef((*This).allocator_d3d9_dev);

    if !(*This).surfaces.is_null() {
        deallocate_surfaces(This);
        allocate_surfaces(This, core::ptr::addr_of_mut!((*This).renderer.sink.pin.mt));
    }

    return S_OK;
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_AllocateSurfaceHelper(
    iface: *mut IVMRSurfaceAllocatorNotify9,
    allocinfo: *mut VMR9AllocationInfo,
    numbuffers: *mut DWORD,
    surface: *mut *mut IDirect3DSurface9,
) -> HRESULT {
    let This: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    let mut i: DWORD = 0;
    let mut hr: HRESULT = S_OK;

    TRACE!(
        "filter %p, allocinfo %p, numbuffers %p, surface %p.\n",
        This,
        numbuffers,
        allocinfo,
        surface
    );

    if allocinfo.is_null() || numbuffers.is_null() || surface.is_null() {
        return E_POINTER;
    }

    TRACE!(
        "Flags %#lx, size %lux%lu, format %u (%#x), pool %u, minimum buffers %lu.\n",
        (*allocinfo).dwFlags,
        (*allocinfo).dwWidth,
        (*allocinfo).dwHeight,
        (*allocinfo).Format as u32,
        (*allocinfo).Format as u32,
        (*allocinfo).Pool as u32,
        (*allocinfo).MinBuffers
    );

    if (*allocinfo).dwFlags & VMR9AllocFlag_TextureSurface as DWORD != 0
        && (*allocinfo).dwFlags & VMR9AllocFlag_OffscreenSurface as DWORD != 0
    {
        WARN!("Invalid flags specified; returning E_INVALIDARG.\n");
        return E_INVALIDARG;
    }

    if (*allocinfo).Format as u64 == 0 {
        let mut backbuffer: *mut IDirect3DSurface9 = core::ptr::null_mut();
        let mut desc: D3DSURFACE_DESC = core::mem::zeroed();

        IDirect3DDevice9_GetBackBuffer(
            (*This).allocator_d3d9_dev,
            0 as UINT,
            0 as UINT,
            D3DBACKBUFFER_TYPE_MONO,
            core::ptr::addr_of_mut!(backbuffer),
        );
        IDirect3DSurface9_GetDesc(backbuffer, core::ptr::addr_of_mut!(desc));
        IDirect3DSurface9_Release(backbuffer);
        (*allocinfo).Format = desc.Format;
    }

    if *numbuffers == 0 || *numbuffers < (*allocinfo).MinBuffers {
        WARN!(
            "%lu surfaces requested (minimum %lu); returning E_INVALIDARG.\n",
            *numbuffers,
            (*allocinfo).MinBuffers
        );
        return E_INVALIDARG;
    }

    if (*This).allocator_d3d9_dev.is_null() {
        WARN!("No Direct3D device; returning VFW_E_WRONG_STATE.\n");
        return VFW_E_WRONG_STATE;
    }

    if (*allocinfo).dwFlags == VMR9AllocFlag_OffscreenSurface as DWORD {
        i = 0;
        while i < *numbuffers {
            hr = IDirect3DDevice9_CreateOffscreenPlainSurface(
                (*This).allocator_d3d9_dev,
                (*allocinfo).dwWidth as UINT,
                (*allocinfo).dwHeight as UINT,
                (*allocinfo).Format,
                (*allocinfo).Pool,
                surface.offset(i as isize),
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
    } else if (*allocinfo).dwFlags == VMR9AllocFlag_TextureSurface as DWORD {
        i = 0;
        while i < *numbuffers {
            let mut texture: *mut IDirect3DTexture9 = core::ptr::null_mut();

            hr = IDirect3DDevice9_CreateTexture(
                (*This).allocator_d3d9_dev,
                (*allocinfo).dwWidth as UINT,
                (*allocinfo).dwHeight as UINT,
                1 as UINT,
                D3DUSAGE_DYNAMIC as DWORD,
                (*allocinfo).Format,
                (*allocinfo).Pool,
                core::ptr::addr_of_mut!(texture),
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break;
            }
            IDirect3DTexture9_GetSurfaceLevel(
                texture,
                0 as UINT,
                surface.offset(i as isize),
            );
            IDirect3DTexture9_Release(texture);
            i = i.wrapping_add(1);
        }
    } else if (*allocinfo).dwFlags == VMR9AllocFlag_3DRenderTarget as DWORD {
        i = 0;
        while i < *numbuffers {
            hr = IDirect3DDevice9_CreateRenderTarget(
                (*This).allocator_d3d9_dev,
                (*allocinfo).dwWidth as UINT,
                (*allocinfo).dwHeight as UINT,
                (*allocinfo).Format,
                D3DMULTISAMPLE_NONE,
                0 as DWORD,
                FALSE as BOOL,
                surface.offset(i as isize),
                core::ptr::null_mut(),
            );
            if hr < 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
    } else {
        FIXME!(
            "Unhandled flags %#lx.\n",
            (*allocinfo).dwFlags
        );
        return E_NOTIMPL;
    }

    if hr < 0 {
        WARN!(
            "%lu/%lu surfaces allocated, hr %#lx.\n",
            i,
            *numbuffers,
            hr
        );
    }

    if i >= (*allocinfo).MinBuffers {
        hr = S_OK;
        *numbuffers = i;
    } else {
        while i > 0 {
            IDirect3DSurface9_Release(
                *surface.offset((i - 1) as isize),
            );
            i = i.wrapping_sub(1);
        }
        *numbuffers = 0;
    }
    return hr;
}

unsafe extern "system" fn VMR9SurfaceAllocatorNotify_NotifyEvent(iface: *mut IVMRSurfaceAllocatorNotify9, code: LONG, param1: LONG_PTR, param2: LONG_PTR) -> HRESULT {
    let mut This: *mut quartz_vmr = impl_from_IVMRSurfaceAllocatorNotify9(iface);
    let mut sink: *mut IMediaEventSink = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = IFilterGraph_QueryInterface((*This).renderer.filter.graph, core::ptr::addr_of!(IID_IMediaEventSink), core::ptr::addr_of_mut!(sink) as *mut *mut core::ffi::c_void);
    if hr < 0 {
        return hr;
    }
    hr = IMediaEventSink_Notify(sink, code, param1, param2);
    IMediaEventSink_Release(sink);
    return hr;
}

unsafe extern "C" fn impl_from_IVMRMixerControl9(iface: *mut IVMRMixerControl9) -> *mut quartz_vmr {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(quartz_vmr, IVMRMixerControl9_iface)) as *mut quartz_vmr;
}

unsafe extern "system" fn mixer_control9_QueryInterface(iface: *mut IVMRMixerControl9, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    return IUnknown_QueryInterface((*filter).renderer.filter.outer_unk, iid, out);
}

unsafe extern "system" fn mixer_control9_AddRef(iface: *mut IVMRMixerControl9) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    return IUnknown_AddRef((*filter).renderer.filter.outer_unk);
}

unsafe extern "system" fn mixer_control9_Release(iface: *mut IVMRMixerControl9) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    return IUnknown_Release((*filter).renderer.filter.outer_unk);
}
unsafe extern "system" fn mixer_control9_SetAlpha(iface: *mut IVMRMixerControl9, stream: DWORD, alpha: f32) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    WINE_FIXME!("filter %p, stream %lu, alpha %.8e, stub!\n", filter, stream, alpha as f64);
    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_GetAlpha(iface: *mut IVMRMixerControl9, stream: DWORD, alpha: *mut f32) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);

    FIXME!("filter %p, stream %lu, alpha %p, stub!\n", filter, stream, alpha);

    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_SetZOrder(iface: *mut IVMRMixerControl9, stream: DWORD, z: DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    WINE_FIXME!("filter %p, stream %lu, z %lu, stub!\n", filter, stream, z);
    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_GetZOrder(iface: *mut IVMRMixerControl9, stream: DWORD, z: *mut DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    FIXME!("filter %p, stream %lu, z %p, stub!\n", filter, stream, z);
    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_SetOutputRect(
    mut iface: *mut IVMRMixerControl9,
    mut stream: DWORD,
    mut rect: *const VMR9NormalizedRect,
) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    WINE_FIXME!("filter %p, stream %lu, rect %s, stub!\n", filter, stream, debugstr_normalized_rect(rect));
    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_GetOutputRect(
    iface: *mut IVMRMixerControl9,
    stream: DWORD,
    rect: *mut VMR9NormalizedRect,
) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    FIXME!("filter %p, stream %lu, rect %p, stub!\n", filter, stream, rect);
    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_SetBackgroundClr(iface: *mut IVMRMixerControl9, color: COLORREF) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    let _ = filter;
    let _ = color;

    return E_NOTIMPL;
}
unsafe extern "system" fn mixer_control9_GetBackgroundClr(
    mut iface: *mut IVMRMixerControl9,
    mut color: *mut COLORREF,
) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);
    WINE_FIXME!("filter %p, color %p, stub!\n", filter, color);
    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_SetMixingPrefs(iface: *mut IVMRMixerControl9, flags: DWORD) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    (*filter).mixing_prefs = flags;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn mixer_control9_GetMixingPrefs(iface: *mut IVMRMixerControl9, flags: *mut DWORD) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    *flags = (*filter).mixing_prefs;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "system" fn mixer_control9_SetProcAmpControl(iface: *mut IVMRMixerControl9, stream: DWORD, settings: *mut VMR9ProcAmpControl) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);

    WARN!("filter %p, settings %p, stub!\n", filter, settings);

    return E_NOTIMPL;
}
unsafe extern "system" fn mixer_control9_GetProcAmpControl(iface: *mut IVMRMixerControl9, stream: DWORD, settings: *mut VMR9ProcAmpControl) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn mixer_control9_GetProcAmpControlRange(
    iface: *mut IVMRMixerControl9,
    stream: DWORD,
    settings: *mut VMR9ProcAmpControlRange,
) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerControl9(iface);

    FIXME!("filter %p, settings %p, stub!\n", filter, settings);

    return E_NOTIMPL;
}

unsafe extern "C" fn impl_from_IVMRMixerBitmap9(iface: *mut IVMRMixerBitmap9) -> *mut quartz_vmr {
    return CONTAINING_RECORD!(iface, quartz_vmr, IVMRMixerBitmap9_iface);
}

unsafe extern "system" fn mixer_bitmap9_QueryInterface(iface: *mut IVMRMixerBitmap9, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerBitmap9(iface);
    return IUnknown_QueryInterface((*filter).renderer.filter.outer_unk, iid, out);
}
unsafe extern "system" fn mixer_bitmap9_AddRef(mut iface: *mut IVMRMixerBitmap9) -> ULONG {
    let mut filter: *mut quartz_vmr = impl_from_IVMRMixerBitmap9(iface);
    return IUnknown_AddRef((*filter).renderer.filter.outer_unk);
}

unsafe extern "system" fn mixer_bitmap9_Release(iface: *mut IVMRMixerBitmap9) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IVMRMixerBitmap9(iface);
    return IUnknown_Release((*filter).renderer.filter.outer_unk);
}

unsafe extern "system" fn mixer_bitmap9_SetAlphaBitmap(
    iface: *mut IVMRMixerBitmap9,
    bitmap: *const VMR9AlphaBitmap,
) -> HRESULT {
    FIXME!("iface %p, bitmap %p, stub!\n", iface, bitmap);
    TRACE!(
        "dwFlags %#lx, hdc %p, pDDS %p, rSrc %s, rDest %s, fAlpha %.8e, clrSrcKey #%06lx, dwFilterMode %#lx.\n",
        (*bitmap).dwFlags,
        (*bitmap).hdc,
        (*bitmap).pDDS,
        wine_dbgstr_rect(core::ptr::addr_of!((*bitmap).rSrc)),
        debugstr_normalized_rect(core::ptr::addr_of!((*bitmap).rDest)),
        (*bitmap).fAlpha as f64,
        (*bitmap).clrSrcKey,
        (*bitmap).dwFilterMode
    );
    return E_NOTIMPL;
}
unsafe extern "system" fn mixer_bitmap9_UpdateAlphaBitmapParameters(
    iface: *mut IVMRMixerBitmap9,
    bitmap: *const VMR9AlphaBitmap,
) -> HRESULT {
    // FIXME("iface %p, bitmap %p, stub!\n", iface, bitmap);
    E_NOTIMPL
}
unsafe extern "system" fn mixer_bitmap9_GetAlphaBitmapParameters(
    iface: *mut IVMRMixerBitmap9,
    bitmap: *mut VMR9AlphaBitmap,
) -> HRESULT {
    // FIXME("iface %p, bitmap %p, stub!\n", iface, bitmap);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IVMRAspectRatioControl9(iface: *mut IVMRAspectRatioControl9) -> *mut quartz_vmr {
    return (iface as *mut u8).sub(core::mem::offset_of!(quartz_vmr, IVMRAspectRatioControl9_iface)) as *mut quartz_vmr;
}

unsafe extern "system" fn aspect_ratio_control9_QueryInterface(iface: *mut IVMRAspectRatioControl9, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IVMRAspectRatioControl9(iface);
    return IUnknown_QueryInterface((*filter).renderer.filter.outer_unk, iid, out);
}
unsafe extern "system" fn aspect_ratio_control9_AddRef(iface: *mut IVMRAspectRatioControl9) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IVMRAspectRatioControl9(iface);
    return IUnknown_AddRef((*filter).renderer.filter.outer_unk);
}

unsafe extern "system" fn aspect_ratio_control9_Release(iface: *mut IVMRAspectRatioControl9) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IVMRAspectRatioControl9(iface);
    return IUnknown_Release((*filter).renderer.filter.outer_unk);
}

unsafe extern "system" fn aspect_ratio_control9_GetAspectRatioMode(iface: *mut IVMRAspectRatioControl9, mode: *mut DWORD) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRAspectRatioControl9(iface);
    TRACE!("filter %p, mode %p.\n", filter, mode);
    EnterCriticalSection(&raw mut (*filter).renderer.filter.filter_cs);
    *mode = (*filter).aspect_mode as DWORD;
    LeaveCriticalSection(&raw mut (*filter).renderer.filter.filter_cs);
    return S_OK;
}

unsafe extern "system" fn aspect_ratio_control9_SetAspectRatioMode(iface: *mut IVMRAspectRatioControl9, mode: DWORD) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IVMRAspectRatioControl9(iface);
    TRACE!("filter %p, mode %lu.\n", filter, mode);
    EnterCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    (*filter).aspect_mode = mode as VMR9AspectRatioMode;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*filter).renderer.filter.filter_cs));
    return S_OK;
}

unsafe extern "C" fn impl_from_IAMVideoAccelerator(iface: *mut IAMVideoAccelerator) -> *mut quartz_vmr {
    return CONTAINING_RECORD!(iface, quartz_vmr, IAMVideoAccelerator_iface);
}

unsafe extern "system" fn video_accelerator_QueryInterface(iface: *mut IAMVideoAccelerator, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut filter: *mut quartz_vmr = impl_from_IAMVideoAccelerator(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn video_accelerator_AddRef(iface: *mut IAMVideoAccelerator) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IAMVideoAccelerator(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface));
}

unsafe extern "system" fn video_accelerator_Release(iface: *mut IAMVideoAccelerator) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IAMVideoAccelerator(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface));
}
unsafe extern "system" fn video_accelerator_GetVideoAcceleratorGUIDs(
    iface: *mut IAMVideoAccelerator,
    count: *mut DWORD,
    accelerators: *mut GUID,
) -> HRESULT {
    // FIXME("iface %p, count %p, accelerators %p, stub!\n", iface, count, accelerators);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_GetUncompFormatsSupported(
    iface: *mut IAMVideoAccelerator,
    accelerator: *const GUID,
    count: *mut DWORD,
    formats: *mut DDPIXELFORMAT,
) -> HRESULT {
    // FIXME("iface %p, accelerator %s, count %p, formats %p, stub!\n", iface, debugstr_guid(accelerator), count, formats);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_GetInternalMemInfo(
    iface: *mut IAMVideoAccelerator,
    accelerator: *const GUID,
    format_info: *const AMVAUncompDataInfo,
    mem_info: *mut AMVAInternalMemInfo,
) -> HRESULT {
    // FIXME("iface %p, accelerator %s, format_info %p, mem_info %p, stub!\n", iface, debugstr_guid(accelerator), format_info, mem_info);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_GetCompBufferInfo(
    iface: *mut IAMVideoAccelerator,
    accelerator: *const GUID,
    uncompressed_info: *const AMVAUncompDataInfo,
    compressed_info_count: *mut DWORD,
    compressed_infos: *mut AMVACompBufferInfo,
) -> HRESULT {
    // FIXME("iface %p, accelerator %s, uncompressed_info %p, compressed_info_count %p, compressed_infos %p, stub!\n", iface, debugstr_guid(accelerator), uncompressed_info, compressed_info_count, compressed_infos);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_GetInternalCompBufferInfo(
    iface: *mut IAMVideoAccelerator,
    count: *mut DWORD,
    infos: *mut AMVACompBufferInfo,
) -> HRESULT {
    // FIXME("iface %p, count %p, infos %p, stub!\n", iface, count, infos);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_BeginFrame(
    iface: *mut IAMVideoAccelerator,
    info: *const AMVABeginFrameInfo,
) -> HRESULT {
    // FIXME("iface %p, info %p, stub!\n", iface, info);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_EndFrame(
    iface: *mut IAMVideoAccelerator,
    info: *const AMVAEndFrameInfo,
) -> HRESULT {
    // FIXME("iface %p, info %p, stub!\n", iface, info);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_GetBuffer(
    iface: *mut IAMVideoAccelerator,
    type_index: DWORD,
    buffer_index: DWORD,
    read_only: BOOL,
    buffer: *mut *mut core::ffi::c_void,
    stride: *mut LONG,
) -> HRESULT {
    // FIXME("iface %p, type_index %lu, buffer_index %lu, read_only %d, buffer %p, stride %p, stub!\n", iface, type_index, buffer_index, read_only, buffer, stride);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_ReleaseBuffer(
    iface: *mut IAMVideoAccelerator,
    type_index: DWORD,
    buffer_index: DWORD,
) -> HRESULT {
    // FIXME("iface %p, type_index %lu, buffer_index %lu, stub!\n", iface, type_index, buffer_index);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_Execute(
    iface: *mut IAMVideoAccelerator,
    function: DWORD,
    in_data: *mut core::ffi::c_void,
    in_size: DWORD,
    out_data: *mut core::ffi::c_void,
    out_size: DWORD,
    buffer_count: DWORD,
    buffers: *const AMVABUFFERINFO,
) -> HRESULT {
    // FIXME("iface %p, function %#lx, in_data %p, in_size %lu, out_data %p, out_size %lu, buffer_count %lu, buffers %p, stub!\n", iface, function, in_data, in_size, out_data, out_size, buffer_count, buffers);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_QueryRenderStatus(
    iface: *mut IAMVideoAccelerator,
    type_index: DWORD,
    buffer_index: DWORD,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, type_index %lu, buffer_index %lu, flags %#lx, stub!\n", iface, type_index, buffer_index, flags);
    E_NOTIMPL
}
unsafe extern "system" fn video_accelerator_DisplayFrame(
    iface: *mut IAMVideoAccelerator,
    index: DWORD,
    sample: *mut IMediaSample,
) -> HRESULT {
    // FIXME("iface %p, index %lu, sample %p, stub!\n", iface, index, sample);
    E_NOTIMPL
}

unsafe extern "C" fn impl_from_IOverlay(iface: *mut IOverlay) -> *mut quartz_vmr {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(quartz_vmr, IOverlay_iface)) as *mut quartz_vmr;
}

unsafe extern "system" fn overlay_QueryInterface(iface: *mut IOverlay, iid: REFIID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IOverlay(iface);
    return IPin_QueryInterface(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface), iid, out);
}

unsafe extern "system" fn overlay_AddRef(iface: *mut IOverlay) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IOverlay(iface);
    return IPin_AddRef(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface));
}

unsafe extern "system" fn overlay_Release(iface: *mut IOverlay) -> ULONG {
    let filter: *mut quartz_vmr = impl_from_IOverlay(iface);
    return IPin_Release(core::ptr::addr_of_mut!((*filter).renderer.sink.pin.IPin_iface));
}
unsafe extern "system" fn overlay_GetPalette(
    iface: *mut IOverlay,
    count: *mut DWORD,
    palette: *mut *mut PALETTEENTRY,
) -> HRESULT {
    // FIXME("iface %p, count %p, palette %p, stub!\n", iface, count, palette);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_SetPalette(
    iface: *mut IOverlay,
    count: DWORD,
    palette: *mut PALETTEENTRY,
) -> HRESULT {
    // FIXME("iface %p, count %lu, palette %p, stub!\n", iface, count, palette);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_GetDefaultColorKey(
    iface: *mut IOverlay,
    key: *mut COLORKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p, stub!\n", iface, key);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_GetColorKey(
    iface: *mut IOverlay,
    key: *mut COLORKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p, stub!\n", iface, key);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_SetColorKey(
    iface: *mut IOverlay,
    key: *mut COLORKEY,
) -> HRESULT {
    // FIXME("iface %p, key %p, stub!\n", iface, key);
    E_NOTIMPL
}

unsafe extern "system" fn overlay_GetWindowHandle(iface: *mut IOverlay, window: *mut HWND) -> HRESULT {
    let filter: *mut quartz_vmr = impl_from_IOverlay(iface);

    if (*filter).window.hwnd.is_null() {
        return VFW_E_WRONG_STATE;
    }

    *window = (*filter).window.hwnd;
    return S_OK;
}
unsafe extern "system" fn overlay_GetClipList(
    iface: *mut IOverlay,
    source: *mut RECT,
    dest: *mut RECT,
    region: *mut *mut RGNDATA,
) -> HRESULT {
    // FIXME("iface %p, source %p, dest %p, region %p, stub!\n", iface, source, dest, region);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_GetVideoPosition(
    iface: *mut IOverlay,
    source: *mut RECT,
    dest: *mut RECT,
) -> HRESULT {
    // FIXME("iface %p, source %p, dest %p, stub!\n", iface, source, dest);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_Advise(
    iface: *mut IOverlay,
    sink: *mut IOverlayNotify,
    flags: DWORD,
) -> HRESULT {
    // FIXME("iface %p, sink %p, flags %#lx, stub!\n", iface, sink, flags);
    E_NOTIMPL
}
unsafe extern "system" fn overlay_Unadvise(iface: *mut IOverlay) -> HRESULT {
    // FIXME("iface %p, stub!\n", iface);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn vmr9_create(outer: *mut IUnknown, out: *mut *mut IUnknown) -> HRESULT {
    let mut object: *mut quartz_vmr = core::ptr::null_mut();
    let mut hr: HRESULT;

    object = calloc((1 as size_t) as _, (core::mem::size_of::<quartz_vmr>() as size_t) as _) as *mut quartz_vmr;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).hD3d9 = LoadLibraryA(b"d3d9.dll\0".as_ptr() as LPCSTR) as HMODULE;
    if (*object).hD3d9.is_null() {
        WARN!("Could not load d3d9.dll\n");
        free(object as *mut core::ffi::c_void);
        return VFW_E_DDRAW_CAPS_NOT_SUITABLE;
    }

    strmbase_renderer_init(
        &raw mut (*object).renderer,
        outer,
        &raw const CLSID_VideoMixingRenderer9,
        RUSTCONV_WSTR_EAC7C10A7946.as_ptr(),
        &raw const renderer_ops,
    );
    (*object).IAMCertifiedOutputProtection_iface.lpVtbl = &raw const IAMCertifiedOutputProtection_Vtbl;
    (*object).IAMFilterMiscFlags_iface.lpVtbl = &raw const IAMFilterMiscFlags_Vtbl;
    (*object).IVMRAspectRatioControl9_iface.lpVtbl = &raw const aspect_ratio_control9_vtbl;
    (*object).IVMRFilterConfig9_iface.lpVtbl = &raw const VMR9_FilterConfig_Vtbl;
    (*object).IVMRMixerBitmap9_iface.lpVtbl = &raw const mixer_bitmap9_vtbl;
    (*object).IVMRMixerControl9_iface.lpVtbl = &raw const mixer_control9_vtbl;
    (*object).IVMRMonitorConfig9_iface.lpVtbl = &raw const VMR9_MonitorConfig_Vtbl;
    (*object).IVMRSurfaceAllocatorNotify9_iface.lpVtbl = &raw const VMR9_SurfaceAllocatorNotify_Vtbl;
    (*object).IVMRWindowlessControl9_iface.lpVtbl = &raw const VMR9_WindowlessControl_Vtbl;

    (*object).IAMVideoAccelerator_iface.lpVtbl = &raw const video_accelerator_vtbl;
    (*object).IOverlay_iface.lpVtbl = &raw const overlay_vtbl;

    video_window_init(
        &raw mut (*object).window,
        &raw const IVideoWindow_VTable,
        &raw mut (*object).renderer.filter,
        &raw mut (*object).renderer.sink.pin,
        &raw const window_ops,
    );

    hr = video_window_create_window(&raw mut (*object).window);
    if hr < 0 {
        video_window_cleanup(&raw mut (*object).window);
        strmbase_renderer_cleanup(&raw mut (*object).renderer);
        FreeLibrary((*object).hD3d9);
        free(object as *mut core::ffi::c_void);
        return hr;
    }

    // MixerPref9_NoDecimation = 0x00000001
    // MixerPref9_ARAdjustXorY = 0x00000004
    // MixerPref9_BiLinearFiltering = 0x00000100
    // MixerPref9_RenderTargetRGB = 0x00000400
    (*object).mixing_prefs = (0x00000001u32
        | 0x00000004u32
        | 0x00000100u32
        | 0x00000400u32) as DWORD;

    *out = &raw mut (*object).renderer.filter.IUnknown_inner;
    return S_OK;
}

unsafe extern "system" fn VMR9_ImagePresenter_QueryInterface(iface: *mut IVMRImagePresenter9, riid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut default_presenter = impl_from_IVMRImagePresenter9(iface);

    *ppv = core::ptr::null_mut();

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0 || IsEqualIID!(riid, core::ptr::addr_of!(IID_IVMRImagePresenter9)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IVMRImagePresenter9_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IVMRSurfaceAllocator9)) != 0 {
        *ppv = core::ptr::addr_of_mut!((*This).IVMRSurfaceAllocator9_iface) as *mut core::ffi::c_void;
    }

    if !(*ppv).is_null() {
        IUnknown_AddRef((*ppv) as *mut IUnknown);
        return S_OK;
    }

    return E_NOINTERFACE;
}

unsafe extern "system" fn VMR9_ImagePresenter_AddRef(iface: *mut IVMRImagePresenter9) -> ULONG {
    let presenter: *mut default_presenter = impl_from_IVMRImagePresenter9(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*presenter).refCount)) as ULONG;

    TRACE!("%p increasing refcount to %lu.\n", presenter, refcount);

    return refcount;
}

unsafe extern "system" fn VMR9_ImagePresenter_Release(iface: *mut IVMRImagePresenter9) -> ULONG {
    let mut This: *mut default_presenter = impl_from_IVMRImagePresenter9(iface);
    let mut refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).refCount)) as ULONG;

    if refcount == 0 {
        let mut i: DWORD = 0;

        IDirect3D9_Release((*This).d3d9_ptr);

        i = 0;
        while i < (*This).num_surfaces {
            let mut surface: *mut IDirect3DSurface9 = *(*This).d3d9_surfaces.offset(i as isize);
            if !surface.is_null() {
                IDirect3DSurface9_Release(surface);
            }
            i += 1;
        }

        if !(*This).d3d9_dev.is_null() {
            IDirect3DDevice9_Release((*This).d3d9_dev);
        }
        free((*This).d3d9_surfaces as *mut core::ffi::c_void);
        (*This).d3d9_surfaces = core::ptr::null_mut();
        (*This).num_surfaces = 0;
        free(This as *mut core::ffi::c_void);
        return 0;
    }
    return refcount;
}

unsafe extern "system" fn VMR9_ImagePresenter_StartPresenting(iface: *mut IVMRImagePresenter9, cookie: DWORD_PTR) -> HRESULT {
    let mut presenter: *mut default_presenter = impl_from_IVMRImagePresenter9(iface);

    return S_OK;
}

unsafe extern "system" fn VMR9_ImagePresenter_StopPresenting(iface: *mut IVMRImagePresenter9, cookie: DWORD_PTR) -> HRESULT {
    let mut presenter: *mut default_presenter = impl_from_IVMRImagePresenter9(iface);
    let _ = presenter;
    let _ = cookie;

    return S_OK;
}

unsafe extern "system" fn VMR9_ImagePresenter_PresentImage(
    iface: *mut IVMRImagePresenter9,
    cookie: DWORD_PTR,
    info: *mut VMR9PresentationInfo,
) -> HRESULT {
    let mut presenter: *mut default_presenter = impl_from_IVMRImagePresenter9(iface);
    let filter: *const quartz_vmr = (*presenter).pVMR9;
    let device: *mut IDirect3DDevice9 = (*presenter).d3d9_dev;
    let src: RECT = (*filter).window.src;
    let mut backbuffer: *mut IDirect3DSurface9 = core::ptr::null_mut();
    let mut dst: RECT = (*filter).window.dst;
    let mut hr: HRESULT = 0;

    /* This might happen if we don't have active focus (eg on a different virtual desktop) */
    if device.is_null() {
        return S_OK;
    }

    hr = IDirect3DDevice9_Clear(device, 0, core::ptr::null(), D3DCLEAR_TARGET,
            D3DCOLOR_XRGB!(0, 0, 0), 1.0f32, 0);
    if hr < 0 {
        ERR!("Failed to clear, hr %#lx.\n", hr);
    }

    hr = IDirect3DDevice9_BeginScene(device);
    if hr < 0 {
        ERR!("Failed to begin scene, hr %#lx.\n", hr);
    }

    hr = IDirect3DDevice9_GetBackBuffer(device, 0, 0, D3DBACKBUFFER_TYPE_MONO, core::ptr::addr_of_mut!(backbuffer));
    if hr < 0 {
        ERR!("Failed to get backbuffer, hr %#lx.\n", hr);
        return hr;
    }

    hr = IDirect3DDevice9_StretchRect(device, (*info).lpSurf, core::ptr::null(), backbuffer, core::ptr::null(), D3DTEXF_POINT);
    if hr < 0 {
        ERR!("Failed to blit image, hr %#lx.\n", hr);
    }
    IDirect3DSurface9_Release(backbuffer);

    hr = IDirect3DDevice9_EndScene(device);
    if hr < 0 {
        ERR!("Failed to end scene, hr %#lx.\n", hr);
    }

    if (*filter).aspect_mode == VMR9ARMode_LetterBox {
        let src_width: u32 = (src.right - src.left) as u32;
        let src_height: u32 = (src.bottom - src.top) as u32;
        let dst_width: u32 = (dst.right - dst.left) as u32;
        let dst_height: u32 = (dst.bottom - dst.top) as u32;

        if src_width.wrapping_mul(dst_height) > dst_width.wrapping_mul(src_height) {
            /* src is "wider" than dst. */
            let dst_center: u32 = ((dst.top as i32 + dst.bottom as i32) / 2) as u32;
            let scaled_height: u32 = src_height.wrapping_mul(dst_width).wrapping_div(src_width);

            dst.top = dst_center.wrapping_sub(scaled_height.wrapping_div(2 as u32)) as LONG;
            dst.bottom = (dst.top as u32).wrapping_add(scaled_height) as LONG;
        } else if src_width.wrapping_mul(dst_height) < dst_width.wrapping_mul(src_height) {
            /* src is "taller" than dst. */
            let dst_center_0: u32 = ((dst.left as i32 + dst.right as i32) / 2) as u32;
            let scaled_width: u32 = src_width.wrapping_mul(dst_height).wrapping_div(src_height);

            dst.left = dst_center_0.wrapping_sub(scaled_width.wrapping_div(2 as u32)) as LONG;
            dst.right = (dst.left as u32).wrapping_add(scaled_width) as LONG;
        }
    }

    hr = IDirect3DDevice9_Present(device, core::ptr::addr_of!(src), core::ptr::addr_of_mut!(dst), core::ptr::null_mut(), core::ptr::null());
    if hr < 0 {
        ERR!("Failed to present, hr %#lx.\n", hr);
    }

    return S_OK;
}

unsafe extern "system" fn VMR9_SurfaceAllocator_QueryInterface(iface: *mut IVMRSurfaceAllocator9, iid: *const GUID, out: *mut *mut core::ffi::c_void) -> HRESULT {
    let presenter: *mut default_presenter = impl_from_IVMRSurfaceAllocator9(iface);
    return IVMRImagePresenter9_QueryInterface(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter9_iface), iid, out);
}

unsafe extern "system" fn VMR9_SurfaceAllocator_AddRef(iface: *mut IVMRSurfaceAllocator9) -> ULONG {
    let presenter: *mut default_presenter = impl_from_IVMRSurfaceAllocator9(iface);
    return IVMRImagePresenter9_AddRef(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter9_iface));
}

unsafe extern "system" fn VMR9_SurfaceAllocator_Release(iface: *mut IVMRSurfaceAllocator9) -> ULONG {
    let presenter: *mut default_presenter = impl_from_IVMRSurfaceAllocator9(iface);
    return IVMRImagePresenter9_Release(core::ptr::addr_of_mut!((*presenter).IVMRImagePresenter9_iface));
}

unsafe extern "C" fn adjust_surface_size(caps: *const D3DCAPS9, allocinfo: *mut VMR9AllocationInfo) {
    let mut width: UINT;
    let mut height: UINT;

    /* There are no restrictions on the size of offscreen surfaces. */
    if (*allocinfo).dwFlags & VMR9AllocFlag_TextureSurface as DWORD == 0 {
        return;
    }

    if ((*caps).TextureCaps & D3DPTEXTURECAPS_POW2 == 0)
        || ((*caps).TextureCaps & D3DPTEXTURECAPS_SQUAREONLY != 0)
    {
        width = (*allocinfo).dwWidth as UINT;
        height = (*allocinfo).dwHeight as UINT;
    } else {
        height = 1 as UINT;
        width = height;
        while width < (*allocinfo).dwWidth {
            width = width.wrapping_mul(2 as UINT);
        }

        while height < (*allocinfo).dwHeight {
            height = height.wrapping_mul(2 as UINT);
        }

        WINE_FIXME!("NPOW2 support missing, not using proper surfaces!\n");
    }

    if (*caps).TextureCaps & D3DPTEXTURECAPS_SQUAREONLY != 0 {
        if height > width {
            width = height;
        } else {
            height = width;
        }

        WINE_FIXME!("Square texture support required..\n");
    }

    (*allocinfo).dwHeight = height as DWORD;
    (*allocinfo).dwWidth = width as DWORD;
}

unsafe extern "C" fn d3d9_adapter_from_hwnd(
    mut d3d9: *mut IDirect3D9,
    mut hwnd: HWND,
    mut mon_out: *mut HMONITOR,
) -> UINT {
    let mut d3d9_adapter: UINT;
    let mut mon: HMONITOR;

    mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
    if mon.is_null() {
        d3d9_adapter = 0;
    } else {
        d3d9_adapter = 0;
        while d3d9_adapter < IDirect3D9_GetAdapterCount(d3d9) {
            if mon == IDirect3D9_GetAdapterMonitor(d3d9, d3d9_adapter) {
                break;
            }
            d3d9_adapter = d3d9_adapter.wrapping_add(1);
        }
        if d3d9_adapter >= IDirect3D9_GetAdapterCount(d3d9) {
            d3d9_adapter = 0;
        }
    }
    if !mon_out.is_null() {
        *mon_out = mon;
    }
    return d3d9_adapter;
}

unsafe extern "system" fn VMR9_SurfaceAllocator_InitializeDevice(
    iface: *mut IVMRSurfaceAllocator9,
    cookie: DWORD_PTR,
    info: *mut VMR9AllocationInfo,
    numbuffers: *mut DWORD,
) -> HRESULT {
    let This: *mut default_presenter = impl_from_IVMRSurfaceAllocator9(iface);
    let mut d3dpp: D3DPRESENT_PARAMETERS = core::mem::zeroed();
    let mut device: *mut IDirect3DDevice9 = core::ptr::null_mut();
    let mut d3d9_adapter: DWORD = 0;
    let mut caps: D3DCAPS9 = core::mem::zeroed();
    let mut window: HWND = core::ptr::null_mut();
    let mut hr: HRESULT = 0;

    (*This).info = *info;

    if (*(*This).pVMR9).mode == VMR9Mode_Windowed {
        window = (*(*This).pVMR9).window.hwnd;
    } else {
        window = (*(*This).pVMR9).clipping_window;
    }

    /* Obtain a monitor and d3d9 device */
    d3d9_adapter = d3d9_adapter_from_hwnd(
        (*This).d3d9_ptr,
        window,
        core::ptr::addr_of_mut!((*This).hMon),
    );

    /* Now try to create the d3d9 device */
    ZeroMemory!(
        core::ptr::addr_of_mut!(d3dpp) as *mut core::ffi::c_void,
        core::mem::size_of::<D3DPRESENT_PARAMETERS>(),
    );
    d3dpp.Windowed = (TRUE as i32);
    d3dpp.hDeviceWindow = window;
    d3dpp.SwapEffect = D3DSWAPEFFECT_COPY;
    d3dpp.BackBufferWidth = (*info).dwWidth;
    d3dpp.BackBufferHeight = (*info).dwHeight;

    hr = IDirect3D9_CreateDevice(
        (*This).d3d9_ptr,
        d3d9_adapter,
        D3DDEVTYPE_HAL,
        core::ptr::null_mut(),
        (D3DCREATE_MIXED_VERTEXPROCESSING) as DWORD,
        core::ptr::addr_of_mut!(d3dpp),
        core::ptr::addr_of_mut!(device),
    );
    if hr < 0 {
        ERR!("Failed to create device, hr %#lx.\n", hr);
        return hr;
    }

    IDirect3DDevice9_GetDeviceCaps(device, core::ptr::addr_of_mut!(caps));
    if (caps.DevCaps2 & (D3DDEVCAPS2_CAN_STRETCHRECT_FROM_TEXTURES as u32)) == 0 {
        WARN!("Device does not support blitting from textures.\n");
        IDirect3DDevice9_Release(device);
        return VFW_E_DDRAW_CAPS_NOT_SUITABLE;
    }

    (*This).d3d9_dev = device;
    IVMRSurfaceAllocatorNotify9_SetD3DDevice((*This).SurfaceAllocatorNotify, (*This).d3d9_dev, (*This).hMon);

    (*This).d3d9_surfaces = calloc(
        (*numbuffers as usize) as _,
        (core::mem::size_of::<*mut IDirect3DSurface9>()) as _,
    ) as *mut *mut IDirect3DSurface9;
    if (*This).d3d9_surfaces.is_null() {
        return E_OUTOFMEMORY;
    }

    adjust_surface_size(core::ptr::addr_of_mut!(caps), info);

    hr = IVMRSurfaceAllocatorNotify9_AllocateSurfaceHelper(
        (*This).SurfaceAllocatorNotify,
        info,
        numbuffers,
        (*This).d3d9_surfaces,
    );
    if hr < 0 {
        ERR!("Failed to allocate surfaces, hr %#lx.\n", hr);
        IVMRSurfaceAllocator9_TerminateDevice((*(*This).pVMR9).allocator, (*(*This).pVMR9).cookie);
        return hr;
    }

    (*This).num_surfaces = *numbuffers;

    return S_OK;
}
unsafe extern "system" fn VMR9_SurfaceAllocator_TerminateDevice(
    iface: *mut IVMRSurfaceAllocator9,
    cookie: DWORD_PTR,
) -> HRESULT {
    // TRACE("iface %p, cookie %#Ix.\n", iface, cookie);
    S_OK
}

unsafe extern "system" fn VMR9_SurfaceAllocator_GetSurface(iface: *mut IVMRSurfaceAllocator9, cookie: DWORD_PTR, surfaceindex: DWORD, flags: DWORD, surface: *mut *mut IDirect3DSurface9) -> HRESULT {
    let mut This: *mut default_presenter = impl_from_IVMRSurfaceAllocator9(iface);

    /* Update everything first, this is needed because the surface might be destroyed in the reset */
    if (*This).d3d9_dev.is_null() {
        return E_FAIL;
    }

    if surfaceindex >= (*This).num_surfaces {
        ERR!("surfaceindex is greater than num_surfaces\n");
        return E_FAIL;
    }
    *surface = *(*This).d3d9_surfaces.offset(surfaceindex as isize);
    IDirect3DSurface9_AddRef(*surface);

    return S_OK;
}

unsafe extern "system" fn VMR9_SurfaceAllocator_AdviseNotify(
    iface: *mut IVMRSurfaceAllocator9,
    notify: *mut IVMRSurfaceAllocatorNotify9,
) -> HRESULT {
    let mut presenter: *mut default_presenter = impl_from_IVMRSurfaceAllocator9(iface);

    /* No AddRef taken here or the base VMR9 filter would never be destroyed */
    (*presenter).SurfaceAllocatorNotify = notify;
    return S_OK;
}

unsafe extern "C" fn init_d3d9(d3d9_handle: HMODULE) -> *mut IDirect3D9 {
    let mut d3d9_create: unsafe extern "system" fn(UINT) -> *mut IDirect3D9;
    d3d9_create = core::mem::transmute::<*mut core::ffi::c_void, unsafe extern "system" fn(UINT) -> *mut IDirect3D9>(
        (GetProcAddress(
            d3d9_handle as HINSTANCE,
            b"Direct3DCreate9\0".as_ptr() as LPCSTR,
        )).map_or(core::ptr::null_mut(), |f| f as *mut core::ffi::c_void),
    );
    if (d3d9_create as *mut core::ffi::c_void).is_null() {
        return core::ptr::null_mut();
    }

    return d3d9_create(D3D_SDK_VERSION);
}

unsafe extern "C" fn default_presenter_create(parent: *mut quartz_vmr, presenter: *mut *mut default_presenter) -> HRESULT {
    let mut object: *mut default_presenter = core::ptr::null_mut();

    object = calloc(1, (core::mem::size_of::<default_presenter>()) as _) as *mut default_presenter;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).d3d9_ptr = init_d3d9((*parent).hD3d9);
    if (*object).d3d9_ptr.is_null() {
        WARN!("Could not initialize d3d9.dll\n");
        free(object as *mut core::ffi::c_void);
        return VFW_E_DDRAW_CAPS_NOT_SUITABLE;
    }

    (*object).IVMRImagePresenter9_iface.lpVtbl = core::ptr::addr_of!(VMR9_ImagePresenter);
    (*object).IVMRSurfaceAllocator9_iface.lpVtbl = core::ptr::addr_of!(VMR9_SurfaceAllocator);

    (*object).refCount = 1;
    (*object).pVMR9 = parent;

    *presenter = object;
    return S_OK;
}

// COM vtable tables — generated from vmr9.c by vtbl_gen.py
/// vmr9.c:693 `static const IVideoWindowVtbl IVideoWindow_VTable`  (slot order: rust:types_amd64.rs)
pub static IVideoWindow_VTable: IVideoWindowVtbl = IVideoWindowVtbl {
    QueryInterface: Some(BaseControlWindowImpl_QueryInterface),
    AddRef: Some(BaseControlWindowImpl_AddRef),
    Release: Some(BaseControlWindowImpl_Release),
    GetTypeInfoCount: Some(BaseControlWindowImpl_GetTypeInfoCount),
    GetTypeInfo: Some(BaseControlWindowImpl_GetTypeInfo),
    GetIDsOfNames: Some(BaseControlWindowImpl_GetIDsOfNames),
    Invoke: Some(BaseControlWindowImpl_Invoke),
    put_Caption: Some(BaseControlWindowImpl_put_Caption),
    get_Caption: Some(BaseControlWindowImpl_get_Caption),
    put_WindowStyle: Some(BaseControlWindowImpl_put_WindowStyle),
    get_WindowStyle: Some(BaseControlWindowImpl_get_WindowStyle),
    put_WindowStyleEx: Some(BaseControlWindowImpl_put_WindowStyleEx),
    get_WindowStyleEx: Some(BaseControlWindowImpl_get_WindowStyleEx),
    put_AutoShow: Some(BaseControlWindowImpl_put_AutoShow),
    get_AutoShow: Some(BaseControlWindowImpl_get_AutoShow),
    put_WindowState: Some(BaseControlWindowImpl_put_WindowState),
    get_WindowState: Some(BaseControlWindowImpl_get_WindowState),
    put_BackgroundPalette: Some(BaseControlWindowImpl_put_BackgroundPalette),
    get_BackgroundPalette: Some(BaseControlWindowImpl_get_BackgroundPalette),
    put_Visible: Some(BaseControlWindowImpl_put_Visible),
    get_Visible: Some(BaseControlWindowImpl_get_Visible),
    put_Left: Some(BaseControlWindowImpl_put_Left),
    get_Left: Some(BaseControlWindowImpl_get_Left),
    put_Width: Some(BaseControlWindowImpl_put_Width),
    get_Width: Some(BaseControlWindowImpl_get_Width),
    put_Top: Some(BaseControlWindowImpl_put_Top),
    get_Top: Some(BaseControlWindowImpl_get_Top),
    put_Height: Some(BaseControlWindowImpl_put_Height),
    get_Height: Some(BaseControlWindowImpl_get_Height),
    put_Owner: Some(BaseControlWindowImpl_put_Owner),
    get_Owner: Some(BaseControlWindowImpl_get_Owner),
    put_MessageDrain: Some(BaseControlWindowImpl_put_MessageDrain),
    get_MessageDrain: Some(BaseControlWindowImpl_get_MessageDrain),
    get_BorderColor: Some(BaseControlWindowImpl_get_BorderColor),
    put_BorderColor: Some(BaseControlWindowImpl_put_BorderColor),
    get_FullScreenMode: Some(BaseControlWindowImpl_get_FullScreenMode),
    put_FullScreenMode: Some(BaseControlWindowImpl_put_FullScreenMode),
    SetWindowForeground: Some(BaseControlWindowImpl_SetWindowForeground),
    NotifyOwnerMessage: Some(BaseControlWindowImpl_NotifyOwnerMessage),
    SetWindowPosition: Some(BaseControlWindowImpl_SetWindowPosition),
    GetWindowPosition: Some(BaseControlWindowImpl_GetWindowPosition),
    GetMinIdealImageSize: Some(BaseControlWindowImpl_GetMinIdealImageSize),
    GetMaxIdealImageSize: Some(BaseControlWindowImpl_GetMaxIdealImageSize),
    GetRestorePosition: Some(BaseControlWindowImpl_GetRestorePosition),
    HideCursor: Some(BaseControlWindowImpl_HideCursor),
    IsCursorHidden: Some(BaseControlWindowImpl_IsCursorHidden),
};

/// vmr9.c:800 `static const IAMCertifiedOutputProtectionVtbl IAMCertifiedOutputProtection_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IAMCertifiedOutputProtection_Vtbl: IAMCertifiedOutputProtectionVtbl = IAMCertifiedOutputProtectionVtbl {
    QueryInterface: Some(AMCertifiedOutputProtection_QueryInterface),
    AddRef: Some(AMCertifiedOutputProtection_AddRef),
    Release: Some(AMCertifiedOutputProtection_Release),
    KeyExchange: Some(AMCertifiedOutputProtection_KeyExchange),
    SessionSequenceStart: Some(AMCertifiedOutputProtection_SessionSequenceStart),
    ProtectionCommand: Some(AMCertifiedOutputProtection_ProtectionCommand),
    ProtectionStatus: Some(AMCertifiedOutputProtection_ProtectionStatus),
};

/// vmr9.c:830 `static const IAMFilterMiscFlagsVtbl IAMFilterMiscFlags_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IAMFilterMiscFlags_Vtbl: IAMFilterMiscFlagsVtbl = IAMFilterMiscFlagsVtbl {
    QueryInterface: Some(AMFilterMiscFlags_QueryInterface),
    AddRef: Some(AMFilterMiscFlags_AddRef),
    Release: Some(AMFilterMiscFlags_Release),
    GetMiscFlags: Some(AMFilterMiscFlags_GetMiscFlags),
};

/// vmr9.c:1000 `static const IVMRMonitorConfig9Vtbl VMR9_MonitorConfig_Vtbl`  (slot order: rust:types_amd64.rs)
pub static VMR9_MonitorConfig_Vtbl: IVMRMonitorConfig9Vtbl = IVMRMonitorConfig9Vtbl {
    QueryInterface: Some(VMR9MonitorConfig_QueryInterface),
    AddRef: Some(VMR9MonitorConfig_AddRef),
    Release: Some(VMR9MonitorConfig_Release),
    SetMonitor: Some(VMR9MonitorConfig_SetMonitor),
    GetMonitor: Some(VMR9MonitorConfig_GetMonitor),
    SetDefaultMonitor: Some(VMR9MonitorConfig_SetDefaultMonitor),
    GetDefaultMonitor: Some(VMR9MonitorConfig_GetDefaultMonitor),
    GetAvailableMonitors: Some(VMR9MonitorConfig_GetAvailableMonitors),
};

/// vmr9.c:1164 `static const IVMRFilterConfig9Vtbl VMR9_FilterConfig_Vtbl`  (slot order: rust:types_amd64.rs)
pub static VMR9_FilterConfig_Vtbl: IVMRFilterConfig9Vtbl = IVMRFilterConfig9Vtbl {
    QueryInterface: Some(VMR9FilterConfig_QueryInterface),
    AddRef: Some(VMR9FilterConfig_AddRef),
    Release: Some(VMR9FilterConfig_Release),
    SetImageCompositor: Some(VMR9FilterConfig_SetImageCompositor),
    SetNumberOfStreams: Some(VMR9FilterConfig_SetNumberOfStreams),
    GetNumberOfStreams: Some(VMR9FilterConfig_GetNumberOfStreams),
    SetRenderingPrefs: Some(VMR9FilterConfig_SetRenderingPrefs),
    GetRenderingPrefs: Some(VMR9FilterConfig_GetRenderingPrefs),
    SetRenderingMode: Some(VMR9FilterConfig_SetRenderingMode),
    GetRenderingMode: Some(VMR9FilterConfig_GetRenderingMode),
};

/// vmr9.c:1383 `static const IVMRWindowlessControl9Vtbl VMR9_WindowlessControl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static VMR9_WindowlessControl_Vtbl: IVMRWindowlessControl9Vtbl = IVMRWindowlessControl9Vtbl {
    QueryInterface: Some(VMR9WindowlessControl_QueryInterface),
    AddRef: Some(VMR9WindowlessControl_AddRef),
    Release: Some(VMR9WindowlessControl_Release),
    GetNativeVideoSize: Some(VMR9WindowlessControl_GetNativeVideoSize),
    GetMinIdealVideoSize: Some(VMR9WindowlessControl_GetMinIdealVideoSize),
    GetMaxIdealVideoSize: Some(VMR9WindowlessControl_GetMaxIdealVideoSize),
    SetVideoPosition: Some(VMR9WindowlessControl_SetVideoPosition),
    GetVideoPosition: Some(VMR9WindowlessControl_GetVideoPosition),
    GetAspectRatioMode: Some(VMR9WindowlessControl_GetAspectRatioMode),
    SetAspectRatioMode: Some(VMR9WindowlessControl_SetAspectRatioMode),
    SetVideoClippingWindow: Some(VMR9WindowlessControl_SetVideoClippingWindow),
    RepaintVideo: Some(VMR9WindowlessControl_RepaintVideo),
    DisplayModeChanged: Some(VMR9WindowlessControl_DisplayModeChanged),
    GetCurrentImage: Some(VMR9WindowlessControl_GetCurrentImage),
    SetBorderColor: Some(VMR9WindowlessControl_SetBorderColor),
    GetBorderColor: Some(VMR9WindowlessControl_GetBorderColor),
};

/// vmr9.c:1625 `static const IVMRSurfaceAllocatorNotify9Vtbl VMR9_SurfaceAllocatorNotify_Vtbl`  (slot order: rust:types_amd64.rs)
pub static VMR9_SurfaceAllocatorNotify_Vtbl: IVMRSurfaceAllocatorNotify9Vtbl = IVMRSurfaceAllocatorNotify9Vtbl {
    QueryInterface: Some(VMR9SurfaceAllocatorNotify_QueryInterface),
    AddRef: Some(VMR9SurfaceAllocatorNotify_AddRef),
    Release: Some(VMR9SurfaceAllocatorNotify_Release),
    AdviseSurfaceAllocator: Some(VMR9SurfaceAllocatorNotify_AdviseSurfaceAllocator),
    SetD3DDevice: Some(VMR9SurfaceAllocatorNotify_SetD3DDevice),
    ChangeD3DDevice: Some(VMR9SurfaceAllocatorNotify_ChangeD3DDevice),
    AllocateSurfaceHelper: Some(VMR9SurfaceAllocatorNotify_AllocateSurfaceHelper),
    NotifyEvent: Some(VMR9SurfaceAllocatorNotify_NotifyEvent),
};

/// vmr9.c:1788 `static const IVMRMixerControl9Vtbl mixer_control9_vtbl`  (slot order: rust:types_amd64.rs)
pub static mixer_control9_vtbl: IVMRMixerControl9Vtbl = IVMRMixerControl9Vtbl {
    QueryInterface: Some(mixer_control9_QueryInterface),
    AddRef: Some(mixer_control9_AddRef),
    Release: Some(mixer_control9_Release),
    SetAlpha: Some(mixer_control9_SetAlpha),
    GetAlpha: Some(mixer_control9_GetAlpha),
    SetZOrder: Some(mixer_control9_SetZOrder),
    GetZOrder: Some(mixer_control9_GetZOrder),
    SetOutputRect: Some(mixer_control9_SetOutputRect),
    GetOutputRect: Some(mixer_control9_GetOutputRect),
    SetBackgroundClr: Some(mixer_control9_SetBackgroundClr),
    GetBackgroundClr: Some(mixer_control9_GetBackgroundClr),
    SetMixingPrefs: Some(mixer_control9_SetMixingPrefs),
    GetMixingPrefs: Some(mixer_control9_GetMixingPrefs),
    SetProcAmpControl: Some(mixer_control9_SetProcAmpControl),
    GetProcAmpControl: Some(mixer_control9_GetProcAmpControl),
    GetProcAmpControlRange: Some(mixer_control9_GetProcAmpControlRange),
};

/// vmr9.c:1855 `static const IVMRMixerBitmap9Vtbl mixer_bitmap9_vtbl`  (slot order: rust:types_amd64.rs)
pub static mixer_bitmap9_vtbl: IVMRMixerBitmap9Vtbl = IVMRMixerBitmap9Vtbl {
    QueryInterface: Some(mixer_bitmap9_QueryInterface),
    AddRef: Some(mixer_bitmap9_AddRef),
    Release: Some(mixer_bitmap9_Release),
    SetAlphaBitmap: Some(mixer_bitmap9_SetAlphaBitmap),
    UpdateAlphaBitmapParameters: Some(mixer_bitmap9_UpdateAlphaBitmapParameters),
    GetAlphaBitmapParameters: Some(mixer_bitmap9_GetAlphaBitmapParameters),
};

/// vmr9.c:1912 `static const IVMRAspectRatioControl9Vtbl aspect_ratio_control9_vtbl`  (slot order: rust:types_amd64.rs)
pub static aspect_ratio_control9_vtbl: IVMRAspectRatioControl9Vtbl = IVMRAspectRatioControl9Vtbl {
    QueryInterface: Some(aspect_ratio_control9_QueryInterface),
    AddRef: Some(aspect_ratio_control9_AddRef),
    Release: Some(aspect_ratio_control9_Release),
    GetAspectRatioMode: Some(aspect_ratio_control9_GetAspectRatioMode),
    SetAspectRatioMode: Some(aspect_ratio_control9_SetAspectRatioMode),
};

/// vmr9.c:2035 `static const IAMVideoAcceleratorVtbl video_accelerator_vtbl`  (slot order: rust:types_amd64.rs)
pub static video_accelerator_vtbl: IAMVideoAcceleratorVtbl = IAMVideoAcceleratorVtbl {
    QueryInterface: Some(video_accelerator_QueryInterface),
    AddRef: Some(video_accelerator_AddRef),
    Release: Some(video_accelerator_Release),
    GetVideoAcceleratorGUIDs: Some(video_accelerator_GetVideoAcceleratorGUIDs),
    GetUncompFormatsSupported: Some(video_accelerator_GetUncompFormatsSupported),
    GetInternalMemInfo: Some(video_accelerator_GetInternalMemInfo),
    GetCompBufferInfo: Some(video_accelerator_GetCompBufferInfo),
    GetInternalCompBufferInfo: Some(video_accelerator_GetInternalCompBufferInfo),
    BeginFrame: Some(video_accelerator_BeginFrame),
    EndFrame: Some(video_accelerator_EndFrame),
    GetBuffer: Some(video_accelerator_GetBuffer),
    ReleaseBuffer: Some(video_accelerator_ReleaseBuffer),
    Execute: Some(video_accelerator_Execute),
    QueryRenderStatus: Some(video_accelerator_QueryRenderStatus),
    DisplayFrame: Some(video_accelerator_DisplayFrame),
};

/// vmr9.c:2144 `static const IOverlayVtbl overlay_vtbl`  (slot order: rust:types_amd64.rs)
pub static overlay_vtbl: IOverlayVtbl = IOverlayVtbl {
    QueryInterface: Some(overlay_QueryInterface),
    AddRef: Some(overlay_AddRef),
    Release: Some(overlay_Release),
    GetPalette: Some(overlay_GetPalette),
    SetPalette: Some(overlay_SetPalette),
    GetDefaultColorKey: Some(overlay_GetDefaultColorKey),
    GetColorKey: Some(overlay_GetColorKey),
    SetColorKey: Some(overlay_SetColorKey),
    GetWindowHandle: Some(overlay_GetWindowHandle),
    GetClipList: Some(overlay_GetClipList),
    GetVideoPosition: Some(overlay_GetVideoPosition),
    Advise: Some(overlay_Advise),
    Unadvise: Some(overlay_Unadvise),
};

/// vmr9.c:2362 `static const IVMRImagePresenter9Vtbl VMR9_ImagePresenter`  (slot order: rust:types_amd64.rs)
pub static VMR9_ImagePresenter: IVMRImagePresenter9Vtbl = IVMRImagePresenter9Vtbl {
    QueryInterface: Some(VMR9_ImagePresenter_QueryInterface),
    AddRef: Some(VMR9_ImagePresenter_AddRef),
    Release: Some(VMR9_ImagePresenter_Release),
    StartPresenting: Some(VMR9_ImagePresenter_StartPresenting),
    StopPresenting: Some(VMR9_ImagePresenter_StopPresenting),
    PresentImage: Some(VMR9_ImagePresenter_PresentImage),
};

/// vmr9.c:2561 `static const IVMRSurfaceAllocator9Vtbl VMR9_SurfaceAllocator`  (slot order: rust:types_amd64.rs)
pub static VMR9_SurfaceAllocator: IVMRSurfaceAllocator9Vtbl = IVMRSurfaceAllocator9Vtbl {
    QueryInterface: Some(VMR9_SurfaceAllocator_QueryInterface),
    AddRef: Some(VMR9_SurfaceAllocator_AddRef),
    Release: Some(VMR9_SurfaceAllocator_Release),
    InitializeDevice: Some(VMR9_SurfaceAllocator_InitializeDevice),
    TerminateDevice: Some(VMR9_SurfaceAllocator_TerminateDevice),
    GetSurface: Some(VMR9_SurfaceAllocator_GetSurface),
    AdviseNotify: Some(VMR9_SurfaceAllocator_AdviseNotify),
};
