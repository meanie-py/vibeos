use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs)
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &[u8] = b"wincodecs\0";

#[repr(C)]
pub struct FlipRotator {
    pub IWICBitmapFlipRotator_iface: IWICBitmapFlipRotator,
    pub ref_: LONG,
    pub source: *mut IWICBitmapSource,
    pub flip_x: i32,
    pub flip_y: i32,
    pub swap_xy: i32,
    pub lock: CRITICAL_SECTION, // must be held when initialized
}

unsafe extern "C" fn impl_from_IWICBitmapFlipRotator(
    mut iface: *mut IWICBitmapFlipRotator,
) -> *mut FlipRotator {
    return (iface as *mut u8).sub(core::mem::offset_of!(FlipRotator, IWICBitmapFlipRotator_iface))
        as *mut FlipRotator;
}

unsafe extern "system" fn FlipRotator_QueryInterface(iface: *mut IWICBitmapFlipRotator, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapFlipRotator), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapFlipRotator_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn FlipRotator_AddRef(mut iface: *mut IWICBitmapFlipRotator) -> ULONG {
    let mut This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn FlipRotator_Release(iface: *mut IWICBitmapFlipRotator) -> ULONG {
    let mut This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    if ref_0 == 0 as ULONG {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
            0 as DWORD_PTR;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        if !(*This).source.is_null() {
            IWICBitmapSource_Release((*This).source);
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn FlipRotator_GetSize(
    iface: *mut IWICBitmapFlipRotator,
    puiWidth: *mut UINT,
    puiHeight: *mut UINT,
) -> HRESULT {
    let mut This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);
    TRACE!("(%p,%p,%p)\n", iface, puiWidth, puiHeight);

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    } else if (*This).swap_xy != 0 {
        return IWICBitmapSource_GetSize((*This).source, puiHeight, puiWidth);
    } else {
        return IWICBitmapSource_GetSize((*This).source, puiWidth, puiHeight);
    }
}

unsafe extern "system" fn FlipRotator_GetPixelFormat(
    iface: *mut IWICBitmapFlipRotator,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);
    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    } else {
        return IWICBitmapSource_GetPixelFormat((*This).source, pPixelFormat);
    }
}

unsafe extern "system" fn FlipRotator_GetResolution(
    iface: *mut IWICBitmapFlipRotator,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    let This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);

    TRACE!("(%p,%p,%p)\n", iface, pDpiX, pDpiY);

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    } else if (*This).swap_xy != 0 {
        return IWICBitmapSource_GetResolution((*This).source, pDpiY, pDpiX);
    } else {
        return IWICBitmapSource_GetResolution((*This).source, pDpiX, pDpiY);
    }
}

unsafe extern "system" fn FlipRotator_CopyPalette(
    iface: *mut IWICBitmapFlipRotator,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    let This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    } else {
        return IWICBitmapSource_CopyPalette((*This).source, pIPalette);
    }
}

unsafe extern "system" fn FlipRotator_CopyPixels(
    iface: *mut IWICBitmapFlipRotator,
    mut prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    mut pbBuffer: *mut BYTE,
) -> HRESULT {
    let This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);
    let mut hr: HRESULT;
    let mut y: UINT;
    let mut srcy: UINT;
    let mut srcwidth: UINT = 0;
    let mut srcheight: UINT = 0;
    let mut rc: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };
    let mut rect: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };

    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    if (*This).swap_xy != 0 || (*This).flip_x != 0 {
        WINE_FIXME!("flipping x and rotating are not implemented\n");
        return E_NOTIMPL;
    }

    hr = IWICBitmapSource_GetSize(
        (*This).source,
        core::ptr::addr_of_mut!(srcwidth),
        core::ptr::addr_of_mut!(srcheight),
    );
    if hr < 0 {
        return hr;
    }

    if prc.is_null() {
        let mut width: UINT = 0;
        let mut height: UINT = 0;
        hr = IWICBitmapFlipRotator_GetSize(
            iface,
            core::ptr::addr_of_mut!(width),
            core::ptr::addr_of_mut!(height),
        );
        if hr < 0 {
            return hr;
        }
        rect.X = 0;
        rect.Y = 0;
        rect.Width = width as INT;
        rect.Height = height as INT;
        prc = core::ptr::addr_of!(rect);
    }

    y = (*prc).Y as UINT;
    while y.wrapping_sub((*prc).Y as UINT) < (*prc).Height as UINT {
        if (*This).flip_y != 0 {
            srcy = srcheight.wrapping_sub(1).wrapping_sub(y);
        } else {
            srcy = y;
        }

        rc.X = (*prc).X;
        rc.Y = srcy as INT;
        rc.Width = (*prc).Width;
        rc.Height = 1;

        hr = IWICBitmapSource_CopyPixels(
            (*This).source,
            core::ptr::addr_of_mut!(rc),
            cbStride,
            cbStride,
            pbBuffer,
        );

        if hr < 0 {
            break;
        }

        pbBuffer = pbBuffer.offset(cbStride as isize);
        y = y.wrapping_add(1);
    }

    return hr;
}

unsafe extern "system" fn FlipRotator_Initialize(iface: *mut IWICBitmapFlipRotator, pISource: *mut IWICBitmapSource, options: WICBitmapTransformOptions) -> HRESULT {
    let mut This: *mut FlipRotator = impl_from_IWICBitmapFlipRotator(iface);
    let mut hr: HRESULT = S_OK;

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    'end: {
        if !(*This).source.is_null() {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        if (options as u32 & WICBitmapTransformRotate90 as u32) != 0 {
            (*This).swap_xy = 1;
            (*This).flip_x = ((*This).flip_x == 0) as i32;
        }

        if (options as u32 & WICBitmapTransformRotate180 as u32) != 0 {
            (*This).flip_x = ((*This).flip_x == 0) as i32;
            (*This).flip_y = ((*This).flip_y == 0) as i32;
        }

        if (options as u32 & WICBitmapTransformFlipHorizontal as u32) != 0 {
            (*This).flip_x = ((*This).flip_x == 0) as i32;
        }

        if (options as u32 & WICBitmapTransformFlipVertical as u32) != 0 {
            (*This).flip_y = ((*This).flip_y == 0) as i32;
        }

        IWICBitmapSource_AddRef(pISource);
        (*This).source = pISource;
    }

    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).lock));

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn FlipRotator_Create(fliprotator: *mut *mut IWICBitmapFlipRotator) -> HRESULT {
    let mut This: *mut FlipRotator = core::ptr::null_mut();

    This = malloc(core::mem::size_of::<FlipRotator>()) as *mut FlipRotator;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapFlipRotator_iface.lpVtbl = &raw const FlipRotator_Vtbl;
    (*This).ref_ = 1;
    (*This).source = core::ptr::null_mut();
    (*This).flip_x = 0;
    (*This).flip_y = 0;
    (*This).swap_xy = 0;
    {
        InitializeCriticalSection(&raw mut (*This).lock);
    }
    #[cfg(any())] // C: #else of #ifdef __REACTOS__
    {
        InitializeCriticalSectionEx(&raw mut (*This).lock, 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    }
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = concat!(file!(), ": FlipRotator.lock", "\0").as_ptr() as *const u8 as DWORD_PTR;

    *fliprotator = &raw mut (*This).IWICBitmapFlipRotator_iface;

    return S_OK;
}

// COM vtable tables — generated from fliprotate.c by vtbl_gen.py
/// fliprotate.c:254 `static const IWICBitmapFlipRotatorVtbl FlipRotator_Vtbl`  (slot order: rust:types_amd64.rs)
pub static FlipRotator_Vtbl: IWICBitmapFlipRotatorVtbl = IWICBitmapFlipRotatorVtbl {
    QueryInterface: Some(FlipRotator_QueryInterface),
    AddRef: Some(FlipRotator_AddRef),
    Release: Some(FlipRotator_Release),
    GetSize: Some(FlipRotator_GetSize),
    GetPixelFormat: Some(FlipRotator_GetPixelFormat),
    GetResolution: Some(FlipRotator_GetResolution),
    CopyPalette: Some(FlipRotator_CopyPalette),
    CopyPixels: Some(FlipRotator_CopyPixels),
    Initialize: Some(FlipRotator_Initialize),
};
