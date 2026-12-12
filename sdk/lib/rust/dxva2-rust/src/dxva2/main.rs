use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[no_mangle]
pub static mut DXVA2_VideoProcProgressiveDevice: GUID = _GUID {
    Data1: 0x5a54a0c9 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc7ec as ::core::ffi::c_ushort,
    Data3: 0x4bd9 as ::core::ffi::c_ushort,
    Data4: [
        0x8e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x39 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x3b as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut DXVA2_VideoProcSoftwareDevice: GUID = _GUID {
    Data1: 0x4553d47f as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xee7e as ::core::ffi::c_ushort,
    Data3: 0x4e3f as ::core::ffi::c_ushort,
    Data4: [
        0x94 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDirect3DDeviceManager9: GUID = _GUID {
    Data1: 0xa0cade0f as ::core::ffi::c_uint,
    Data2: 0x6d5 as ::core::ffi::c_ushort,
    Data3: 0x4cf4 as ::core::ffi::c_ushort,
    Data4: [
        0xa1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xcd as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDirectXVideoAccelerationService: GUID = _GUID {
    Data1: 0xfc51a550 as ::core::ffi::c_uint,
    Data2: 0xd5e7 as ::core::ffi::c_ushort,
    Data3: 0x11d9 as ::core::ffi::c_ushort,
    Data4: [
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDirectXVideoDecoderService: GUID = _GUID {
    Data1: 0xfc51a551 as ::core::ffi::c_uint,
    Data2: 0xd5e7 as ::core::ffi::c_ushort,
    Data3: 0x11d9 as ::core::ffi::c_ushort,
    Data4: [
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDirectXVideoProcessorService: GUID = _GUID {
    Data1: 0xfc51a552 as ::core::ffi::c_uint,
    Data2: 0xd5e7 as ::core::ffi::c_ushort,
    Data3: 0x11d9 as ::core::ffi::c_ushort,
    Data4: [
        0xaf as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

#[no_mangle]
pub static mut IID_IDirectXVideoProcessor: GUID = _GUID {
    Data1: 0x8c3a39f0 as ::core::ffi::c_uint,
    Data2: 0x916e as ::core::ffi::c_ushort,
    Data3: 0x4690 as ::core::ffi::c_ushort,
    Data4: [
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut software_processor_caps: DXVA2_VideoProcessorCaps = _DXVA2_VideoProcessorCaps {
    DeviceCaps: DXVA2_VPDev_SoftwareDevice as ::core::ffi::c_int as UINT,
    InputPool: D3DPOOL_SYSTEMMEM,
    NumForwardRefSamples: 0,
    NumBackwardRefSamples: 0,
    Reserved: 0,
    DeinterlaceTechnology: 0,
    ProcAmpControlCaps: 0,
    VideoProcessorOperations: (DXVA2_VideoProcess_PlanarAlpha as ::core::ffi::c_int
        | DXVA2_VideoProcess_YUV2RGB as ::core::ffi::c_int
        | DXVA2_VideoProcess_StretchX as ::core::ffi::c_int
        | DXVA2_VideoProcess_StretchY as ::core::ffi::c_int
        | DXVA2_VideoProcess_SubRects as ::core::ffi::c_int
        | DXVA2_VideoProcess_SubStreams as ::core::ffi::c_int
        | DXVA2_VideoProcess_SubStreamsExtended as ::core::ffi::c_int
        | DXVA2_VideoProcess_YUV2RGBExtended as ::core::ffi::c_int)
        as UINT,
    NoiseFilterTechnology: 0,
    DetailFilterTechnology: 0,
};

static mut progressive_processor_caps: DXVA2_VideoProcessorCaps = _DXVA2_VideoProcessorCaps {
    DeviceCaps: DXVA2_VPDev_HardwareDevice as ::core::ffi::c_int as UINT,
    InputPool: D3DPOOL_DEFAULT,
    NumForwardRefSamples: 0,
    NumBackwardRefSamples: 0,
    Reserved: 0,
    DeinterlaceTechnology: 0,
    ProcAmpControlCaps: 0,
    VideoProcessorOperations: (DXVA2_VideoProcess_YUV2RGB as ::core::ffi::c_int
        | DXVA2_VideoProcess_StretchX as ::core::ffi::c_int
        | DXVA2_VideoProcess_StretchY as ::core::ffi::c_int) as UINT,
    NoiseFilterTechnology: 0,
    DetailFilterTechnology: 0,
};

static mut software_processor_input_formats: [D3DFORMAT; 4] = [
    D3DFMT_A8R8G8B8,
    D3DFMT_X8R8G8B8,
    D3DFMT_YUY2,
    D3DFMT_UNKNOWN,
];

static mut progressive_processor_input_formats: [D3DFORMAT; 5] = [
    D3DFMT_A8R8G8B8,
    D3DFMT_X8R8G8B8,
    D3DFMT_YUY2,
    D3DFMT_NV12 as D3DFORMAT,
    D3DFMT_UNKNOWN,
];

static mut processor_devices: [dxva_processor_device_desc; 2] = unsafe {
    [
        dxva_processor_device_desc {
            guid: &raw const DXVA2_VideoProcProgressiveDevice,
            input_formats: &raw const progressive_processor_input_formats as *const D3DFORMAT,
        },
        dxva_processor_device_desc {
            guid: &raw const DXVA2_VideoProcSoftwareDevice,
            input_formats: &raw const software_processor_input_formats as *const D3DFORMAT,
        },
    ]
};

pub const D3DFMT_NV12: D3DFORMAT = 0x3231564E;

pub const HANDLE_FLAG_OPEN: u32 = 0x1;
pub const HANDLE_FLAG_INVALID: u32 = 0x2;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_handle {
    pub flags: u32,
    pub state_block: *mut IDirect3DStateBlock9,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_manager {
    pub IDirect3DDeviceManager9_iface: IDirect3DDeviceManager9,
    pub IDirectXVideoProcessorService_iface: IDirectXVideoProcessorService,
    pub IDirectXVideoDecoderService_iface: IDirectXVideoDecoderService,
    pub refcount: LONG,

    pub device: *mut IDirect3DDevice9,
    pub token: UINT,

    pub handles: *mut device_handle,
    pub count: usize,
    pub capacity: usize,

    pub locking_handle: HANDLE,

    pub cs: CRITICAL_SECTION,
    pub lock: CONDITION_VARIABLE,
}

#[repr(C)]
pub struct video_processor {
    pub IDirectXVideoProcessor_iface: IDirectXVideoProcessor,
    pub refcount: LONG,

    pub service: *mut IDirectXVideoProcessorService,
    pub device: GUID,
    pub video_desc: DXVA2_VideoDesc,
    pub rt_format: D3DFORMAT,
    pub max_substreams: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct dxva_processor_device_desc {
    pub guid: *const GUID,
    pub input_formats: *const D3DFORMAT,
}

unsafe extern "C" fn dxva_array_reserve(
    elements: *mut *mut ::core::ffi::c_void,
    capacity: *mut size_t,
    count: size_t,
    size: size_t,
) -> BOOL {
    let mut new_capacity: size_t;
    let mut max_capacity: size_t;
    let mut new_elements: *mut ::core::ffi::c_void;

    if count <= *capacity {
        return (TRUE) as BOOL;
    }

    max_capacity = (!(0 as size_t)).wrapping_div(size);
    if count > max_capacity {
        return (FALSE) as BOOL;
    }

    new_capacity = max!(4 as size_t, *capacity);
    while new_capacity < count && new_capacity <= max_capacity.wrapping_div(2 as size_t) {
        new_capacity = new_capacity.wrapping_mul(2 as size_t);
    }
    if new_capacity < count {
        new_capacity = max_capacity;
    }

    new_elements = realloc(*elements, new_capacity.wrapping_mul(size));
    if new_elements.is_null() {
        return (FALSE) as BOOL;
    }

    *elements = new_elements;
    *capacity = new_capacity;

    return (TRUE) as BOOL;
}

unsafe extern "C" fn impl_from_IDirect3DDeviceManager9(iface: *mut IDirect3DDeviceManager9) -> *mut device_manager {
    return CONTAINING_RECORD!(iface, device_manager, IDirect3DDeviceManager9_iface);
}

unsafe extern "C" fn impl_from_IDirectXVideoProcessorService(
    mut iface: *mut IDirectXVideoProcessorService,
) -> *mut device_manager {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(device_manager, IDirectXVideoProcessorService_iface),
    ) as *mut device_manager;
}

unsafe extern "C" fn impl_from_IDirectXVideoDecoderService(iface: *mut IDirectXVideoDecoderService) -> *mut device_manager {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(device_manager, IDirectXVideoDecoderService_iface)) as *mut device_manager;
}

unsafe extern "C" fn impl_from_IDirectXVideoProcessor(iface: *mut IDirectXVideoProcessor) -> *mut video_processor {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(video_processor, IDirectXVideoProcessor_iface)) as *mut video_processor;
}

unsafe extern "system" fn video_processor_QueryInterface(iface: *mut IDirectXVideoProcessor, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectXVideoProcessor)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDirectXVideoProcessor_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn video_processor_AddRef(iface: *mut IDirectXVideoProcessor) -> ULONG {
    let processor: *mut video_processor = impl_from_IDirectXVideoProcessor(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*processor).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn video_processor_Release(iface: *mut IDirectXVideoProcessor) -> ULONG {
    let processor: *mut video_processor = impl_from_IDirectXVideoProcessor(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*processor).refcount)) as ULONG;

    if refcount == 0 {
        IDirectXVideoProcessorService_Release((*processor).service);
        free(processor as *mut core::ffi::c_void);
    }

    return refcount;
}

unsafe extern "system" fn video_processor_GetVideoProcessorService(
    mut iface: *mut IDirectXVideoProcessor,
    mut service: *mut *mut IDirectXVideoProcessorService,
) -> HRESULT {
    let mut processor: *mut video_processor = impl_from_IDirectXVideoProcessor(iface);

    *service = (*processor).service;
    IDirectXVideoProcessorService_AddRef(*service);

    return S_OK;
}

unsafe extern "system" fn video_processor_GetCreationParameters(
    iface: *mut IDirectXVideoProcessor,
    device: *mut GUID,
    video_desc: *mut DXVA2_VideoDesc,
    rt_format: *mut D3DFORMAT,
    max_substreams: *mut UINT,
) -> HRESULT {
    let processor: *mut video_processor = impl_from_IDirectXVideoProcessor(iface);
    TRACE!(
        "%p, %p, %p, %p, %p.\n",
        iface,
        device,
        video_desc,
        rt_format,
        max_substreams
    );
    if device.is_null() && video_desc.is_null() && rt_format.is_null() && max_substreams.is_null() {
        return E_INVALIDARG;
    }
    if !device.is_null() {
        *device = (*processor).device;
    }
    if !video_desc.is_null() {
        *video_desc = (*processor).video_desc;
    }
    if !rt_format.is_null() {
        *rt_format = (*processor).rt_format;
    }
    if !max_substreams.is_null() {
        *max_substreams = (*processor).max_substreams as UINT;
    }
    return S_OK;
}

unsafe extern "system" fn video_processor_GetVideoProcessorCaps(iface: *mut IDirectXVideoProcessor, caps: *mut DXVA2_VideoProcessorCaps) -> HRESULT {
    let processor: *mut video_processor = impl_from_IDirectXVideoProcessor(iface);

    if IsEqualGUID!(core::ptr::addr_of_mut!((*processor).device), core::ptr::addr_of!(DXVA2_VideoProcSoftwareDevice)) != false
    {
        *caps = software_processor_caps;
    }
    else if IsEqualGUID!(core::ptr::addr_of_mut!((*processor).device), core::ptr::addr_of!(DXVA2_VideoProcProgressiveDevice)) != false
    {
        *caps = progressive_processor_caps;
    }
    else
    {
        return E_FAIL;
    }

    return S_OK;
}
unsafe extern "system" fn video_processor_GetProcAmpRange(
    iface: *mut IDirectXVideoProcessor,
    cap: UINT,
    range: *mut DXVA2_ValueRange,
) -> HRESULT {
    // FIXME("%p, %u, %p.\n", iface, cap, range);
    E_NOTIMPL
}
unsafe extern "system" fn video_processor_GetFilterPropertyRange(
    iface: *mut IDirectXVideoProcessor,
    setting: UINT,
    range: *mut DXVA2_ValueRange,
) -> HRESULT {
    // FIXME("%p, %u, %p.\n", iface, setting, range);
    E_NOTIMPL
}

unsafe extern "C" fn intersect_rect(dest: *mut RECT, src1: *const RECT, src2: *const RECT) -> BOOL {
    if IsRectEmpty(src1 as LPCRECT) != 0
        || IsRectEmpty(src2 as LPCRECT) != 0
        || (*src1).left >= (*src2).right
        || (*src2).left >= (*src1).right
        || (*src1).top >= (*src2).bottom
        || (*src2).top >= (*src1).bottom
    {
        SetRectEmpty(dest as LPRECT);
        return (FALSE) as BOOL;
    }
    (*dest).left = max!((*src1).left, (*src2).left);
    (*dest).right = min!((*src1).right, (*src2).right);
    (*dest).top = max!((*src1).top, (*src2).top);
    (*dest).bottom = min!((*src1).bottom, (*src2).bottom);

    return (TRUE) as BOOL;
}

unsafe extern "C" fn video_processor_get_background_color(
    ayuv: *const DXVA2_AYUVSample16,
) -> D3DCOLOR {
    let mut y: f32;
    let mut cb: f32;
    let mut cr: f32;
    let mut r: BYTE;
    let mut g: BYTE;
    let mut b: BYTE;

    y = (((*ayuv).Y as ::core::ffi::c_int >> 8) - 16) as f32;
    cb = (((*ayuv).Cb as ::core::ffi::c_int >> 8) - 128) as f32;
    cr = (((*ayuv).Cr as ::core::ffi::c_int >> 8) - 128) as f32;

    y = 255.0f32 * y / 219.0f32;
    cb = 255.0f32 * cb / 224.0f32;
    cr = 255.0f32 * cr / 224.0f32;

    // Diverges from the C: `r = y + 1.402 * cr` assigns a double to a BYTE, and a value outside
    // 0..=255 (any saturated colour: Y=235 Cr=240 gives 433) is undefined behaviour in C
    // (C11 6.3.1.4p1); x86 compilers wrap it modulo 256 and turn bright red into dark green.
    // Rust's float-to-int `as` saturates, which is the clamp the colour maths means.
    r = (y as f64 + 1.402f64 * cr as f64) as BYTE;
    g = (y as f64 - 0.344f64 * cb as f64 - 0.714f64 * cr as f64) as BYTE;
    b = (y as f64 + 1.772f64 * cb as f64) as BYTE;

    return D3DCOLOR_XRGB!(r, g, b);
}

unsafe extern "system" fn video_processor_VideoProcessBlt(
    iface: *mut IDirectXVideoProcessor,
    rt: *mut IDirect3DSurface9,
    params: *const DXVA2_VideoProcessBltParams,
    samples: *const DXVA2_VideoSample,
    sample_count: UINT,
    complete_handle: *mut HANDLE,
) -> HRESULT {
    let mut device: *mut IDirect3DDevice9 = core::ptr::null_mut();
    let mut i: u32;
    let mut dst_rect: RECT = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    let mut hr: HRESULT;

    if (*params).BackgroundColor.Alpha != 0xffff {
        WARN!("Unexpected background alpha %#x.\n", (*params).BackgroundColor.Alpha as core::ffi::c_uint);
        return E_INVALIDARG;
    }

    hr = IDirect3DSurface9_GetDevice(rt, core::ptr::addr_of_mut!(device));
    if hr < 0 {
        WARN!("Failed to get surface device, hr %#lx.\n", hr);
        return hr;
    }

    IDirect3DDevice9_ColorFill(
        device,
        rt,
        core::ptr::addr_of!((*params).TargetRect),
        video_processor_get_background_color(core::ptr::addr_of!((*params).BackgroundColor)),
    );

    i = 0;
    while i < sample_count {
        'body: {
            dst_rect = (*params).TargetRect;

            if intersect_rect(
                core::ptr::addr_of_mut!(dst_rect),
                core::ptr::addr_of_mut!(dst_rect),
                core::ptr::addr_of!((*samples.add(i as usize)).DstRect),
            ) == 0
            {
                break 'body;
            }

            hr = IDirect3DDevice9_StretchRect(
                device,
                (*samples.add(i as usize)).SrcSurface,
                core::ptr::addr_of!((*samples.add(i as usize)).SrcRect),
                rt,
                core::ptr::addr_of_mut!(dst_rect),
                D3DTEXF_POINT,
            );
            if hr < 0 {
                WARN!("Failed to copy sample %u, hr %#lx.\n", i, hr);
            }
        }
        i = i.wrapping_add(1);
    }

    IDirect3DDevice9_Release(device);

    return S_OK;
}

unsafe extern "system" fn device_manager_processor_service_QueryInterface(
    iface: *mut IDirectXVideoProcessorService,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let manager: *mut device_manager = impl_from_IDirectXVideoProcessorService(iface);

    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectXVideoProcessorService)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectXVideoAccelerationService)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
    } else if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectXVideoDecoderService)) != 0 {
        *obj = core::ptr::addr_of_mut!((*manager).IDirectXVideoDecoderService_iface) as *mut core::ffi::c_void;
    } else {
        WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
        *obj = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*obj as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn device_manager_processor_service_AddRef(iface: *mut IDirectXVideoProcessorService) -> ULONG {
    let manager: *mut device_manager = impl_from_IDirectXVideoProcessorService(iface);
    return IDirect3DDeviceManager9_AddRef(core::ptr::addr_of_mut!((*manager).IDirect3DDeviceManager9_iface));
}

unsafe extern "system" fn device_manager_processor_service_Release(iface: *mut IDirectXVideoProcessorService) -> ULONG {
    let manager: *mut device_manager = impl_from_IDirectXVideoProcessorService(iface);
    return IDirect3DDeviceManager9_Release(core::ptr::addr_of_mut!((*manager).IDirect3DDeviceManager9_iface));
}

unsafe extern "system" fn device_manager_processor_service_CreateSurface(
    iface: *mut IDirectXVideoProcessorService,
    width: UINT,
    height: UINT,
    backbuffers: UINT,
    format: D3DFORMAT,
    pool: D3DPOOL,
    usage: DWORD,
    dxvaType: DWORD,
    surfaces: *mut *mut IDirect3DSurface9,
    shared_handle: *mut HANDLE,
) -> HRESULT {
    let manager: *mut device_manager = impl_from_IDirectXVideoProcessorService(iface);
    let mut i: UINT = 0;
    let mut j: UINT = 0;
    let mut hr: HRESULT = 0;
    WINE_TRACE!("%p, %u, %u, %u, %u, %u, %lu, %lu, %p, %p.\n", iface, width, height, backbuffers, format as ::core::ffi::c_uint, pool as ::core::ffi::c_uint, usage, dxvaType, surfaces, shared_handle);

    if backbuffers >= UINT_MAX {
        return E_INVALIDARG;
    }

    memset(
        surfaces as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (backbuffers.wrapping_add(1) as size_t)
            .wrapping_mul(::core::mem::size_of::<*mut IDirect3DSurface9>() as size_t),
    );

    i = 0;
    while i < backbuffers.wrapping_add(1) {
        hr = IDirect3DDevice9_CreateOffscreenPlainSurface(
            (*manager).device,
            width,
            height,
            format,
            pool,
            surfaces.offset(i as isize) as *mut *mut IDirect3DSurface9,
            ::core::ptr::null_mut::<HANDLE>(),
        );
        if hr < 0 {
            break;
        }
        i = i.wrapping_add(1);
    }

    if hr < 0 {
        j = 0;
        while j < i {
            if !(*surfaces.offset(j as isize)).is_null() {
                IDirect3DSurface9_Release(*surfaces.offset(j as isize));
                let ref mut fresh15 = *surfaces.offset(j as isize);
                *fresh15 = ::core::ptr::null_mut::<IDirect3DSurface9>();
            }
            j = j.wrapping_add(1);
        }
    }

    return hr;
}
unsafe extern "system" fn device_manager_processor_service_RegisterVideoProcessorSoftwareDevice(
    iface: *mut IDirectXVideoProcessorService,
    callbacks: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("%p, %p.\n", iface, callbacks);
    E_NOTIMPL
}

unsafe extern "C" fn dxva_is_supported_stream_format(mut video_desc: *const DXVA2_VideoDesc, mut formats: *const D3DFORMAT) -> BOOL {
    while *formats != 0 {
        if *formats == (*video_desc).Format {
            return (TRUE) as BOOL;
        }
        formats = formats.offset(1);
    }

    return (FALSE) as BOOL;
}

unsafe extern "system" fn device_manager_processor_service_GetVideoProcessorDeviceGuids(
    iface: *mut IDirectXVideoProcessorService,
    video_desc: *const DXVA2_VideoDesc,
    count: *mut UINT,
    guids: *mut *mut GUID,
) -> HRESULT {
    let mut i: UINT;

    *count = 0;

    *guids = CoTaskMemAlloc((ARRAY_SIZE!(processor_devices) * (core::mem::size_of::<GUID>()) as u32) as SIZE_T) as *mut GUID;
    if (*guids).is_null() {
        return E_OUTOFMEMORY;
    }

    i = 0;
    while (i as usize) < ARRAY_SIZE!(processor_devices) as usize {
        if dxva_is_supported_stream_format(video_desc, processor_devices[i as usize].input_formats) != 0 {
            *(*guids).offset(*count as isize) = *processor_devices[i as usize].guid;
            *count += 1;
        }
        i += 1;
    }

    if *count == 0 {
        CoTaskMemFree(*guids as LPVOID);
        *guids = core::ptr::null_mut();
        return E_FAIL;
    }

    return S_OK;
}

unsafe extern "system" fn device_manager_processor_service_GetVideoProcessorRenderTargets(
    iface: *mut IDirectXVideoProcessorService,
    deviceguid: REFGUID,
    video_desc: *const DXVA2_VideoDesc,
    count: *mut UINT,
    formats: *mut *mut D3DFORMAT,
) -> HRESULT {
    if IsEqualGUID!(deviceguid, core::ptr::addr_of!(DXVA2_VideoProcSoftwareDevice)) {
        if dxva_is_supported_stream_format(video_desc, core::ptr::addr_of!(software_processor_input_formats) as *const D3DFORMAT) == 0 {
            WARN!("Unsupported content format %#x.\n", (*video_desc).Format);
            return E_FAIL;
        }

        *formats = CoTaskMemAlloc(
            (2 as SIZE_T).wrapping_mul(core::mem::size_of::<D3DFORMAT>() as SIZE_T),
        ) as *mut D3DFORMAT;
        if (*formats).is_null() {
            return E_OUTOFMEMORY;
        }

        *count = 2 as UINT;
        *(*formats).add(0 as usize) = D3DFMT_X8R8G8B8;
        *(*formats).add(1 as usize) = D3DFMT_A8R8G8B8;

        return S_OK;
    } else if IsEqualGUID!(deviceguid, core::ptr::addr_of!(DXVA2_VideoProcProgressiveDevice)) {
        if dxva_is_supported_stream_format(video_desc, core::ptr::addr_of!(progressive_processor_input_formats) as *const D3DFORMAT) == 0 {
            WARN!("Unsupported content format %#x.\n", (*video_desc).Format);
            return E_FAIL;
        }

        *formats = CoTaskMemAlloc(
            (2 as SIZE_T).wrapping_mul(core::mem::size_of::<D3DFORMAT>() as SIZE_T),
        ) as *mut D3DFORMAT;
        if (*formats).is_null() {
            return E_OUTOFMEMORY;
        }

        *count = 2 as UINT;
        *(*formats).add(0 as usize) = D3DFMT_X8R8G8B8;
        *(*formats).add(1 as usize) = D3DFMT_NV12;

        return S_OK;
    } else {
        FIXME!("Unsupported device %s.\n", debugstr_guid(deviceguid));
    }

    return E_NOTIMPL;
}
unsafe extern "system" fn device_manager_processor_service_GetVideoProcessorSubStreamFormats(
    iface: *mut IDirectXVideoProcessorService,
    deviceguid: REFGUID,
    video_desc: *const DXVA2_VideoDesc,
    rt_format: D3DFORMAT,
    count: *mut UINT,
    formats: *mut *mut D3DFORMAT,
) -> HRESULT {
    // FIXME("%p, %s, %p, %u, %p, %p.\n", iface, debugstr_guid(deviceguid), video_desc, rt_format, count, formats);
    E_NOTIMPL
}

unsafe extern "system" fn device_manager_processor_service_GetVideoProcessorCaps(
    iface: *mut IDirectXVideoProcessorService,
    device: *const GUID,
    video_desc: *const DXVA2_VideoDesc,
    rt_format: D3DFORMAT,
    caps: *mut DXVA2_VideoProcessorCaps,
) -> HRESULT {
    if IsEqualGUID!(device, core::ptr::addr_of!(DXVA2_VideoProcSoftwareDevice)) != false {
        *caps = software_processor_caps;
    } else if IsEqualGUID!(device, core::ptr::addr_of!(DXVA2_VideoProcProgressiveDevice)) != false {
        *caps = progressive_processor_caps;
    } else {
        return E_NOTIMPL;
    }

    return S_OK;
}
unsafe extern "system" fn device_manager_processor_service_GetProcAmpRange(
    iface: *mut IDirectXVideoProcessorService,
    deviceguid: REFGUID,
    video_desc: *const DXVA2_VideoDesc,
    rt_format: D3DFORMAT,
    ProcAmpCap: UINT,
    range: *mut DXVA2_ValueRange,
) -> HRESULT {
    // FIXME("%p, %s, %p, %u, %u, %p.\n", iface, debugstr_guid(deviceguid), video_desc, rt_format, ProcAmpCap, range);
    E_NOTIMPL
}
unsafe extern "system" fn device_manager_processor_service_GetFilterPropertyRange(
    iface: *mut IDirectXVideoProcessorService,
    deviceguid: REFGUID,
    video_desc: *const DXVA2_VideoDesc,
    rt_format: D3DFORMAT,
    filter_setting: UINT,
    range: *mut DXVA2_ValueRange,
) -> HRESULT {
    // FIXME("%p, %s, %p, %d, %d, %p.\n", iface, debugstr_guid(deviceguid), video_desc, rt_format, filter_setting, range);
    E_NOTIMPL
}

unsafe extern "system" fn device_manager_processor_service_CreateVideoProcessor(
    iface: *mut IDirectXVideoProcessorService,
    device: *const GUID,
    video_desc: *const DXVA2_VideoDesc,
    rt_format: D3DFORMAT,
    max_substreams: UINT,
    processor: *mut *mut IDirectXVideoProcessor,
) -> HRESULT {
    let mut object: *mut video_processor = core::ptr::null_mut();

    /* FIXME: validate render target format */

    if max_substreams >= 16 {
        WARN!("Invalid substreams count %u.\n", max_substreams);
        return E_INVALIDARG;
    }

    object = calloc(1, core::mem::size_of::<video_processor>()) as *mut video_processor;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirectXVideoProcessor_iface.lpVtbl = core::ptr::addr_of!(video_processor_vtbl);
    (*object).refcount = 1;
    (*object).service = iface;
    IDirectXVideoProcessorService_AddRef((*object).service);
    (*object).device = *device;
    (*object).video_desc = *video_desc;
    (*object).rt_format = rt_format;
    (*object).max_substreams = max_substreams;

    *processor = core::ptr::addr_of_mut!((*object).IDirectXVideoProcessor_iface);

    return S_OK;
}

unsafe extern "system" fn device_manager_decoder_service_QueryInterface(
    iface: *mut IDirectXVideoDecoderService,
    riid: REFIID,
    obj: *mut *mut core::ffi::c_void,
) -> HRESULT {
    if IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectXVideoDecoderService)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IDirectXVideoAccelerationService)) != 0
        || IsEqualIID!(riid, core::ptr::addr_of!(IID_IUnknown)) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDirectXVideoDecoderService_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn device_manager_decoder_service_AddRef(iface: *mut IDirectXVideoDecoderService) -> ULONG {
    let manager: *mut device_manager = impl_from_IDirectXVideoDecoderService(iface);
    return IDirect3DDeviceManager9_AddRef(core::ptr::addr_of_mut!((*manager).IDirect3DDeviceManager9_iface));
}

unsafe extern "system" fn device_manager_decoder_service_Release(iface: *mut IDirectXVideoDecoderService) -> ULONG {
    let manager: *mut device_manager = impl_from_IDirectXVideoDecoderService(iface);
    return IDirect3DDeviceManager9_Release(core::ptr::addr_of_mut!((*manager).IDirect3DDeviceManager9_iface));
}
unsafe extern "system" fn device_manager_decoder_service_CreateSurface(
    iface: *mut IDirectXVideoDecoderService,
    width: UINT,
    height: UINT,
    backbuffers: UINT,
    format: D3DFORMAT,
    pool: D3DPOOL,
    usage: DWORD,
    dxvaType: DWORD,
    surfaces: *mut *mut IDirect3DSurface9,
    shared_handle: *mut HANDLE,
) -> HRESULT {
    // FIXME("%p, %u, %u, %u, %#x, %d, %ld, %ld, %p, %p.\n", iface, width, height, backbuffers, format, pool, usage, dxvaType, surfaces, shared_handle);
    E_NOTIMPL
}
unsafe extern "system" fn device_manager_decoder_service_GetDecoderDeviceGuids(
    iface: *mut IDirectXVideoDecoderService,
    count: *mut UINT,
    guids: *mut *mut GUID,
) -> HRESULT {
    // FIXME("%p, %p, %p.\n", iface, count, guids);
    E_NOTIMPL
}
unsafe extern "system" fn device_manager_decoder_service_GetDecoderRenderTargets(
    iface: *mut IDirectXVideoDecoderService,
    guid: REFGUID,
    count: *mut UINT,
    formats: *mut *mut D3DFORMAT,
) -> HRESULT {
    // FIXME("%p, %s, %p, %p.\n", iface, debugstr_guid(guid), count, formats);
    E_NOTIMPL
}
unsafe extern "system" fn device_manager_decoder_service_GetDecoderConfigurations(
    iface: *mut IDirectXVideoDecoderService,
    guid: REFGUID,
    video_desc: *const DXVA2_VideoDesc,
    reserved: *mut core::ffi::c_void,
    count: *mut UINT,
    configs: *mut *mut DXVA2_ConfigPictureDecode,
) -> HRESULT {
    // FIXME("%p, %s, %p, %p, %p, %p.\n", iface, debugstr_guid(guid), video_desc, reserved, count, configs);
    E_NOTIMPL
}
unsafe extern "system" fn device_manager_decoder_service_CreateVideoDecoder(
    iface: *mut IDirectXVideoDecoderService,
    guid: REFGUID,
    video_desc: *const DXVA2_VideoDesc,
    config: *const DXVA2_ConfigPictureDecode,
    rts: *mut *mut IDirect3DSurface9,
    num_surfaces: UINT,
    decoder: *mut *mut IDirectXVideoDecoder,
) -> HRESULT {
    // FIXME("%p, %s, %p, %p, %p, %u, %p.\n", iface, debugstr_guid(guid), video_desc, config, rts, num_surfaces, decoder);
    E_NOTIMPL
}

unsafe extern "system" fn device_manager_QueryInterface(iface: *mut IDirect3DDeviceManager9, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    if IsEqualIID!(core::ptr::addr_of!(IID_IDirect3DDeviceManager9), riid) != 0 ||
            IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), riid) != 0
    {
        *obj = iface as *mut core::ffi::c_void;
        IDirect3DDeviceManager9_AddRef(iface);
        return S_OK;
    }

    WARN!("Unsupported interface %s.\n", debugstr_guid(riid));
    *obj = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn device_manager_AddRef(iface: *mut IDirect3DDeviceManager9) -> ULONG {
    let manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let refcount: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*manager).refcount)) as ULONG;

    return refcount;
}

unsafe extern "system" fn device_manager_Release(iface: *mut IDirect3DDeviceManager9) -> ULONG {
    let manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let refcount: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*manager).refcount)) as ULONG;
    let mut i: size_t = 0;
    WINE_TRACE!("%p, refcount %lu.\n", iface, refcount);
    if refcount == 0 {
        if !(*manager).device.is_null() {
            IDirect3DDevice9_Release((*manager).device);
        }
        DeleteCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
        while i < (*manager).count {
            if !(*(*manager).handles.offset(i as isize)).state_block.is_null() {
                IDirect3DStateBlock9_Release((*(*manager).handles.offset(i as isize)).state_block);
            }
            i = i.wrapping_add(1);
        }
        free((*manager).handles as *mut ::core::ffi::c_void);
        free(manager as *mut ::core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "system" fn device_manager_ResetDevice(iface: *mut IDirect3DDeviceManager9, device: *mut IDirect3DDevice9, token: UINT) -> HRESULT {
    let manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut i: usize;

    TRACE!("%p, %p, %#x.\n", iface, device, token);

    if token != (*manager).token {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    if !(*manager).device.is_null() {
        i = 0;
        while i < (*manager).count {
            if !(*(*manager).handles.offset(i as isize)).state_block.is_null() {
                IDirect3DStateBlock9_Release((*(*manager).handles.offset(i as isize)).state_block);
            }
            (*(*manager).handles.offset(i as isize)).state_block = core::ptr::null_mut();
            (*(*manager).handles.offset(i as isize)).flags |= HANDLE_FLAG_INVALID;
            i = i.wrapping_add(1);
        }
        (*manager).locking_handle = core::ptr::null_mut();
        IDirect3DDevice9_Release((*manager).device);
    }
    (*manager).device = device;
    IDirect3DDevice9_AddRef((*manager).device);
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));

    WakeAllConditionVariable(core::ptr::addr_of_mut!((*manager).lock));

    return S_OK;
}

unsafe extern "system" fn device_manager_OpenDeviceHandle(iface: *mut IDirect3DDeviceManager9, hdevice: *mut HANDLE) -> HRESULT {
    let manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut hr: HRESULT = S_OK;
    let mut i: size_t = 0;

    *hdevice = core::ptr::null_mut();

    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    if (*manager).device.is_null() {
        hr = DXVA2_E_NOT_INITIALIZED;
    } else {
        i = 0;
        while i < (*manager).count {
            if ((*(*manager).handles.add(i)).flags & (HANDLE_FLAG_OPEN as u32)) == 0 {
                // A reused slot is a NEW handle, as an appended one is (`flags = OPEN`): a
                // ResetDevice marks every slot INVALID, closed ones too, and OR-ing OPEN in
                // left a fresh handle reporting DXVA2_E_NEW_VIDEO_DEVICE.
                (*(*manager).handles.add(i)).flags = HANDLE_FLAG_OPEN as u32;
                (*(*manager).handles.add(i)).state_block = core::ptr::null_mut();
                *hdevice = ULongToHandle!((i + 1) as ULONG) as HANDLE;
                break;
            }
            i += 1;
        }

        // Diverges from the C: its scan for a closed slot `break`s and then falls through to
        // the append anyway, so the reused slot is left marked OPEN with no handle naming it
        // (it can never be closed) and the caller gets a fresh handle past the end instead. A
        // slot found by the scan IS the handle; append only when there was none.
        if !(*hdevice).is_null() {
        } else if dxva_array_reserve(
            core::ptr::addr_of_mut!((*manager).handles) as *mut *mut core::ffi::c_void,
            core::ptr::addr_of_mut!((*manager).capacity),
            (*manager).count + 1,
            core::mem::size_of::<device_handle>() as size_t,
        ) != 0
        {
            *hdevice = ULongToHandle!(((*manager).count + 1) as ULONG) as HANDLE;
            (*(*manager).handles.add((*manager).count)).flags = HANDLE_FLAG_OPEN as u32;
            (*(*manager).handles.add((*manager).count)).state_block = core::ptr::null_mut();
            (*manager).count += 1;
        } else {
            hr = E_OUTOFMEMORY;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));

    return hr;
}

unsafe extern "C" fn device_manager_get_handle_index(manager: *mut device_manager, hdevice: HANDLE, idx: *mut size_t) -> HRESULT {
    if hdevice.is_null() || hdevice > ULongToHandle!((*manager).count as ULONG) {
        return E_HANDLE;
    }
    *idx = (hdevice as ULONG_PTR).wrapping_sub(1 as ULONG_PTR) as size_t;
    return S_OK;
}

unsafe extern "system" fn device_manager_CloseDeviceHandle(iface: *mut IDirect3DDeviceManager9, hdevice: HANDLE) -> HRESULT {
    let manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut hr: HRESULT;
    let mut idx: size_t = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    hr = device_manager_get_handle_index(manager, hdevice, core::ptr::addr_of_mut!(idx));
    if hr >= 0 {
        if (*(*manager).handles.offset(idx as isize)).flags & HANDLE_FLAG_OPEN != 0 {
            if (*manager).locking_handle == hdevice {
                (*manager).locking_handle = core::ptr::null_mut();
            }
            (*(*manager).handles.offset(idx as isize)).flags = 0;
            if idx == (*manager).count.wrapping_sub(1) {
                (*manager).count = (*manager).count.wrapping_sub(1);
            }
            if !(*(*manager).handles.offset(idx as isize)).state_block.is_null() {
                IDirect3DStateBlock9_Release((*(*manager).handles.offset(idx as isize)).state_block);
            }
            (*(*manager).handles.offset(idx as isize)).state_block = core::ptr::null_mut();
        } else {
            hr = E_HANDLE;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));

    WakeAllConditionVariable(core::ptr::addr_of_mut!((*manager).lock));

    return hr;
}
unsafe extern "system" fn device_manager_TestDevice(iface: *mut IDirect3DDeviceManager9, hdevice: HANDLE) -> HRESULT {
    let manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut hr: HRESULT = 0;
    let mut idx: usize = 0;

    TRACE!("%p, %p.\n", iface, hdevice);

    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    hr = device_manager_get_handle_index(manager, hdevice, core::ptr::addr_of_mut!(idx));
    if hr >= 0 {
        let flags: u32 = (*(*manager).handles.add(idx)).flags;

        if (flags & HANDLE_FLAG_INVALID) != 0 {
            hr = DXVA2_E_NEW_VIDEO_DEVICE;
        } else if (flags & HANDLE_FLAG_OPEN) == 0 {
            hr = E_HANDLE;
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));

    return hr;
}

unsafe extern "system" fn device_manager_LockDevice(iface: *mut IDirect3DDeviceManager9, hdevice: HANDLE, device: *mut *mut IDirect3DDevice9, block: BOOL) -> HRESULT {
    let mut manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut hr: HRESULT = 0;
    let mut idx: usize = 0;

    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    if (*manager).device.is_null() {
        hr = DXVA2_E_NOT_INITIALIZED;
    } else if {
        hr = device_manager_get_handle_index(manager, hdevice, core::ptr::addr_of_mut!(idx));
        hr >= 0
    } {
        if !(*manager).locking_handle.is_null() && block == 0 {
            hr = DXVA2_E_VIDEO_DEVICE_LOCKED;
        } else {
            while !(*manager).locking_handle.is_null() && block != 0 {
                SleepConditionVariableCS(
                    core::ptr::addr_of_mut!((*manager).lock),
                    core::ptr::addr_of_mut!((*manager).cs),
                    INFINITE,
                );
            }

            if {
                hr = device_manager_get_handle_index(manager, hdevice, core::ptr::addr_of_mut!(idx));
                hr >= 0
            } {
                if ((*(*manager).handles.add(idx)).flags & HANDLE_FLAG_INVALID) != 0 {
                    hr = DXVA2_E_NEW_VIDEO_DEVICE;
                } else {
                    if !(*(*manager).handles.add(idx)).state_block.is_null() {
                        if (IDirect3DStateBlock9_Apply((*(*manager).handles.add(idx)).state_block)) < 0 {
                            WARN!("Failed to apply state.\n");
                        }
                        IDirect3DStateBlock9_Release((*(*manager).handles.add(idx)).state_block);
                        (*(*manager).handles.add(idx)).state_block = core::ptr::null_mut();
                    }
                    *device = (*manager).device;
                    IDirect3DDevice9_AddRef(*device);
                    (*manager).locking_handle = hdevice;
                }
            }
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));

    return hr;
}

unsafe extern "system" fn device_manager_UnlockDevice(iface: *mut IDirect3DDeviceManager9, hdevice: HANDLE, savestate: BOOL) -> HRESULT {
    let mut manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut hr: HRESULT = 0;
    let mut idx: size_t = 0;
    WINE_TRACE!("%p, %p, %d.\n", iface, hdevice, savestate);
    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    if hdevice != (*manager).locking_handle {
        hr = E_INVALIDARG;
    } else {
        hr = device_manager_get_handle_index(manager, hdevice, core::ptr::addr_of_mut!(idx));
        if hr >= 0 {
            (*manager).locking_handle = core::ptr::null_mut();
            if savestate != 0 {
                IDirect3DDevice9_CreateStateBlock(
                    (*manager).device,
                    D3DSBT_ALL,
                    core::ptr::addr_of_mut!((*(*manager).handles.add(idx)).state_block),
                );
            }
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    WakeAllConditionVariable(core::ptr::addr_of_mut!((*manager).lock));
    return hr;
}

unsafe extern "system" fn device_manager_GetVideoService(iface: *mut IDirect3DDeviceManager9, hdevice: HANDLE, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut manager: *mut device_manager = impl_from_IDirect3DDeviceManager9(iface);
    let mut hr: HRESULT;
    let mut idx: usize = core::mem::zeroed();

    EnterCriticalSection(core::ptr::addr_of_mut!((*manager).cs));
    hr = device_manager_get_handle_index(manager, hdevice, core::ptr::addr_of_mut!(idx));
    if hr >= 0 {
        let mut flags: u32 = (*(*manager).handles.add(idx as usize)).flags;

        if flags & HANDLE_FLAG_INVALID != 0 {
            hr = DXVA2_E_NEW_VIDEO_DEVICE;
        } else if flags & HANDLE_FLAG_OPEN == 0 {
            hr = E_HANDLE;
        } else {
            hr = IDirectXVideoProcessorService_QueryInterface(
                core::ptr::addr_of_mut!((*manager).IDirectXVideoProcessorService_iface),
                riid,
                obj,
            );
        }
    }
    LeaveCriticalSection(core::ptr::addr_of_mut!((*manager).cs));

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn CapabilitiesRequestAndCapabilitiesReply(
    mut monitor: HMONITOR,
    mut buffer: LPSTR,
    mut length: DWORD,
) -> BOOL {
    WINE_FIXME!("%p, %p, %ld: stub.\n", monitor, buffer, length);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DXVA2CreateDirect3DDeviceManager9(token: *mut UINT, manager: *mut *mut IDirect3DDeviceManager9) -> HRESULT {
    let mut object: *mut device_manager = core::ptr::null_mut();

    *manager = core::ptr::null_mut();

    object = calloc(1, core::mem::size_of::<device_manager>() as size_t) as *mut device_manager;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }

    (*object).IDirect3DDeviceManager9_iface.lpVtbl = &raw const device_manager_vtbl;
    (*object).IDirectXVideoProcessorService_iface.lpVtbl = &raw const device_manager_processor_service_vtbl;
    (*object).IDirectXVideoDecoderService_iface.lpVtbl = &raw const device_manager_decoder_service_vtbl;
    (*object).refcount = 1;
    (*object).token = GetTickCount() as UINT;
    InitializeCriticalSection(&raw mut (*object).cs);
    InitializeConditionVariable(&raw mut (*object).lock);

    *token = (*object).token;
    *manager = &raw mut (*object).IDirect3DDeviceManager9_iface;

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DXVA2CreateVideoService(device: *mut IDirect3DDevice9, riid: REFIID, obj: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut manager: *mut IDirect3DDeviceManager9 = core::ptr::null_mut();
    let mut handle: HANDLE = core::ptr::null_mut();
    let mut hr: HRESULT = 0;
    let mut token: UINT = 0;

    TRACE!("%p, %s, %p.\n", device, debugstr_guid(riid), obj);

    hr = DXVA2CreateDirect3DDeviceManager9(core::ptr::addr_of_mut!(token), core::ptr::addr_of_mut!(manager));
    if hr < 0 {
        return hr;
    }

    'done: {
        hr = IDirect3DDeviceManager9_ResetDevice(manager, device, token);
        if hr < 0 {
            break 'done;
        }

        hr = IDirect3DDeviceManager9_OpenDeviceHandle(manager, core::ptr::addr_of_mut!(handle));
        if hr < 0 {
            break 'done;
        }

        hr = IDirect3DDeviceManager9_GetVideoService(manager, handle, riid, obj);
        IDirect3DDeviceManager9_CloseDeviceHandle(manager, handle);
    }

    IDirect3DDeviceManager9_Release(manager);

    return hr;
}

#[no_mangle]
pub unsafe extern "system" fn DegaussMonitor(monitor: HMONITOR) -> BOOL {
    let _ = monitor;
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DestroyPhysicalMonitor(monitor: HMONITOR) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DestroyPhysicalMonitors(arraySize: DWORD, array: LPPHYSICAL_MONITOR) -> BOOL {
    WINE_FIXME!("%lu, %p: stub.\n", arraySize, array);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetCapabilitiesStringLength(monitor: HMONITOR, length: LPDWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorBrightness(
    monitor: HMONITOR,
    minimum: LPDWORD,
    current: LPDWORD,
    maximum: LPDWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorCapabilities(monitor: HMONITOR, capabilities: LPDWORD, temperatures: LPDWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorColorTemperature(monitor: HMONITOR, temperature: LPMC_COLOR_TEMPERATURE) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorContrast(
    monitor: HMONITOR,
    minimum: LPDWORD,
    current: LPDWORD,
    maximum: LPDWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorDisplayAreaPosition(monitor: HMONITOR, type_0: MC_POSITION_TYPE, minimum: LPDWORD, current: LPDWORD, maximum: LPDWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorDisplayAreaSize(
    monitor: HMONITOR,
    type_: MC_SIZE_TYPE,
    minimum: LPDWORD,
    current: LPDWORD,
    maximum: LPDWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorRedGreenOrBlueDrive(
    monitor: HMONITOR,
    type_: MC_DRIVE_TYPE,
    minimum: LPDWORD,
    current: LPDWORD,
    maximum: LPDWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorRedGreenOrBlueGain(
    monitor: HMONITOR,
    type_: MC_GAIN_TYPE,
    minimum: LPDWORD,
    current: LPDWORD,
    maximum: LPDWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetMonitorTechnologyType(monitor: HMONITOR, type_: LPMC_DISPLAY_TECHNOLOGY_TYPE) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetNumberOfPhysicalMonitorsFromHMONITOR(monitor: HMONITOR, number: LPDWORD) -> i32 {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE as i32);
}

#[no_mangle]
pub unsafe extern "system" fn GetNumberOfPhysicalMonitorsFromIDirect3DDevice9(
    device: *mut IDirect3DDevice9,
    number: LPDWORD,
) -> HRESULT {
    // FIXME("(%p, %p): stub\n", device, number);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn GetPhysicalMonitorsFromHMONITOR(monitor: HMONITOR, arraySize: DWORD, array: LPPHYSICAL_MONITOR) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetPhysicalMonitorsFromIDirect3DDevice9(
    device: *mut IDirect3DDevice9,
    arraySize: DWORD,
    array: LPPHYSICAL_MONITOR,
) -> HRESULT {
    // FIXME("%p, %lu, %p: stub.\n", device, arraySize, array);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn GetTimingReport(monitor: HMONITOR, timingReport: LPMC_TIMING_REPORT) -> BOOL {
    WINE_FIXME!("(%p, %p): stub\n", monitor, timingReport);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn GetVCPFeatureAndVCPFeatureReply(
    monitor: HMONITOR,
    vcpCode: BYTE,
    pvct: LPMC_VCP_CODE_TYPE,
    current: LPDWORD,
    maximum: LPDWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn OPMGetVideoOutputsFromHMONITOR(
    monitor: HMONITOR,
    vos: i32,
    numVideoOutputs: *mut ULONG,
    videoOutputs: *mut *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p, 0x%x, %p, %p): stub\n", monitor, vos, numVideoOutputs, videoOutputs);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn OPMGetVideoOutputsFromIDirect3DDevice9Object(
    device: *mut IDirect3DDevice9,
    vos: i32,
    numVideoOutputs: *mut ULONG,
    videoOutputs: *mut *mut *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p, 0x%x, %p, %p): stub\n", device, vos, numVideoOutputs, videoOutputs);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn RestoreMonitorFactoryColorDefaults(mut monitor: HMONITOR) -> BOOL {
    WINE_FIXME!("(%p): stub\n", monitor);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn RestoreMonitorFactoryDefaults(monitor: HMONITOR) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SaveCurrentMonitorSettings(monitor: HMONITOR) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SaveCurrentSettings(monitor: HMONITOR) -> BOOL {
    FIXME!("(%p): stub\n", monitor);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetMonitorBrightness(monitor: HMONITOR, brightness: DWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetMonitorColorTemperature(monitor: HMONITOR, temperature: MC_COLOR_TEMPERATURE) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetMonitorContrast(mut monitor: HMONITOR, mut contrast: DWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetMonitorDisplayAreaPosition(
    monitor: HMONITOR,
    type_0: MC_POSITION_TYPE,
    position: DWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}
#[no_mangle]
pub unsafe extern "system" fn SetMonitorDisplayAreaSize(monitor: HMONITOR, type_: MC_SIZE_TYPE, size: DWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetMonitorRedGreenOrBlueDrive(
    monitor: HMONITOR,
    type_: MC_DRIVE_TYPE,
    drive: DWORD,
) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetMonitorRedGreenOrBlueGain(
    monitor: HMONITOR,
    type_: MC_GAIN_TYPE,
    gain: DWORD,
) -> BOOL {
    WINE_FIXME!("%p, 0x%x, %#lx: stub.\n", monitor, type_ as core::ffi::c_uint, gain);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn SetVCPFeature(monitor: HMONITOR, vcpCode: BYTE, value: DWORD) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DXVAHD_CreateDevice(
    d3d9_device: *mut IDirect3DDevice9Ex,
    desc: *const DXVAHD_CONTENT_DESC,
    usage: DXVAHD_DEVICE_USAGE,
    plugin: PDXVAHDSW_Plugin,
    device: *mut *mut IDXVAHD_Device,
) -> HRESULT {
    // FIXME("d3d9_device %p, desc %p, usage %u, plugin %p, device %p, stub!\n", d3d9_device, desc, usage, plugin, device);
    E_NOTIMPL
}

// COM vtable tables — generated from main.c by vtbl_gen.py
/// main.c:342 `static const IDirectXVideoProcessorVtbl video_processor_vtbl`  (slot order: rust:types_amd64.rs)
pub static video_processor_vtbl: IDirectXVideoProcessorVtbl = IDirectXVideoProcessorVtbl {
    QueryInterface: Some(video_processor_QueryInterface),
    AddRef: Some(video_processor_AddRef),
    Release: Some(video_processor_Release),
    GetVideoProcessorService: Some(video_processor_GetVideoProcessorService),
    GetCreationParameters: Some(video_processor_GetCreationParameters),
    GetVideoProcessorCaps: Some(video_processor_GetVideoProcessorCaps),
    GetProcAmpRange: Some(video_processor_GetProcAmpRange),
    GetFilterPropertyRange: Some(video_processor_GetFilterPropertyRange),
    VideoProcessBlt: Some(video_processor_VideoProcessBlt),
};

/// main.c:633 `static const IDirectXVideoProcessorServiceVtbl device_manager_processor_service_vtbl`  (slot order: rust:types_amd64.rs)
pub static device_manager_processor_service_vtbl: IDirectXVideoProcessorServiceVtbl = IDirectXVideoProcessorServiceVtbl {
    QueryInterface: Some(device_manager_processor_service_QueryInterface),
    AddRef: Some(device_manager_processor_service_AddRef),
    Release: Some(device_manager_processor_service_Release),
    CreateSurface: Some(device_manager_processor_service_CreateSurface),
    RegisterVideoProcessorSoftwareDevice: Some(device_manager_processor_service_RegisterVideoProcessorSoftwareDevice),
    GetVideoProcessorDeviceGuids: Some(device_manager_processor_service_GetVideoProcessorDeviceGuids),
    GetVideoProcessorRenderTargets: Some(device_manager_processor_service_GetVideoProcessorRenderTargets),
    GetVideoProcessorSubStreamFormats: Some(device_manager_processor_service_GetVideoProcessorSubStreamFormats),
    GetVideoProcessorCaps: Some(device_manager_processor_service_GetVideoProcessorCaps),
    GetProcAmpRange: Some(device_manager_processor_service_GetProcAmpRange),
    GetFilterPropertyRange: Some(device_manager_processor_service_GetFilterPropertyRange),
    CreateVideoProcessor: Some(device_manager_processor_service_CreateVideoProcessor),
};

/// main.c:722 `static const IDirectXVideoDecoderServiceVtbl device_manager_decoder_service_vtbl`  (slot order: rust:types_amd64.rs)
pub static device_manager_decoder_service_vtbl: IDirectXVideoDecoderServiceVtbl = IDirectXVideoDecoderServiceVtbl {
    QueryInterface: Some(device_manager_decoder_service_QueryInterface),
    AddRef: Some(device_manager_decoder_service_AddRef),
    Release: Some(device_manager_decoder_service_Release),
    CreateSurface: Some(device_manager_decoder_service_CreateSurface),
    GetDecoderDeviceGuids: Some(device_manager_decoder_service_GetDecoderDeviceGuids),
    GetDecoderRenderTargets: Some(device_manager_decoder_service_GetDecoderRenderTargets),
    GetDecoderConfigurations: Some(device_manager_decoder_service_GetDecoderConfigurations),
    CreateVideoDecoder: Some(device_manager_decoder_service_CreateVideoDecoder),
};

/// main.c:1024 `static const IDirect3DDeviceManager9Vtbl device_manager_vtbl`  (slot order: rust:types_amd64.rs)
pub static device_manager_vtbl: IDirect3DDeviceManager9Vtbl = IDirect3DDeviceManager9Vtbl {
    QueryInterface: Some(device_manager_QueryInterface),
    AddRef: Some(device_manager_AddRef),
    Release: Some(device_manager_Release),
    ResetDevice: Some(device_manager_ResetDevice),
    OpenDeviceHandle: Some(device_manager_OpenDeviceHandle),
    CloseDeviceHandle: Some(device_manager_CloseDeviceHandle),
    TestDevice: Some(device_manager_TestDevice),
    LockDevice: Some(device_manager_LockDevice),
    UnlockDevice: Some(device_manager_UnlockDevice),
    GetVideoService: Some(device_manager_GetVideoService),
};
