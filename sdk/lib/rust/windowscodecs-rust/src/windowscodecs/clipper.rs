use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
#[repr(C)]
pub struct BitmapClipper {
    pub IWICBitmapClipper_iface: IWICBitmapClipper,
    pub ref_: LONG,
    pub source: *mut IWICBitmapSource,
    pub rect: WICRect,
    pub lock: CRITICAL_SECTION, // must be held when initialized
}
pub type PBitmapClipper = *mut BitmapClipper;

// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs) -- debug channel declaration, no Rust equivalent emitted

unsafe extern "C" fn impl_from_IWICBitmapClipper(mut iface: *mut IWICBitmapClipper) -> *mut BitmapClipper {
    return (iface as *mut u8).wrapping_sub(
        core::mem::offset_of!(BitmapClipper, IWICBitmapClipper_iface),
    ) as *mut BitmapClipper;
}

unsafe extern "system" fn BitmapClipper_QueryInterface(iface: *mut IWICBitmapClipper, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapClipper), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapClipper_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}
unsafe extern "system" fn BitmapClipper_AddRef(mut iface: *mut IWICBitmapClipper) -> ULONG {
    let mut This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn BitmapClipper_Release(iface: *mut IWICBitmapClipper) -> ULONG {
    let This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);
    let mut ref_0: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long) as ULONG;

    if ref_0 == 0 {
        (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).lock));
        if !(*This).source.is_null() {
            IWICBitmapSource_Release((*This).source);
        }
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn BitmapClipper_GetSize(
    iface: *mut IWICBitmapClipper,
    width: *mut UINT,
    height: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);

    if width.is_null() || height.is_null() {
        return E_INVALIDARG;
    }

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    *width = (*This).rect.Width as UINT;
    *height = (*This).rect.Height as UINT;

    return S_OK;
}

unsafe extern "system" fn BitmapClipper_GetPixelFormat(
    iface: *mut IWICBitmapClipper,
    format: *mut WICPixelFormatGUID,
) -> HRESULT {
    let This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);

    if format.is_null() {
        return E_INVALIDARG;
    }

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    return IWICBitmapSource_GetPixelFormat((*This).source, format);
}

unsafe extern "system" fn BitmapClipper_GetResolution(iface: *mut IWICBitmapClipper, dpiX: *mut f64, dpiY: *mut f64) -> HRESULT {
    let This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);

    if dpiX.is_null() || dpiY.is_null() {
        return E_INVALIDARG;
    }

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    return IWICBitmapSource_GetResolution((*This).source, dpiX, dpiY);
}
unsafe extern "system" fn BitmapClipper_CopyPalette(
    iface: *mut IWICBitmapClipper,
    palette: *mut IWICPalette,
) -> HRESULT {
    let This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);
    TRACE!("(%p,%p)\n", iface, palette);
    if palette.is_null() {
        return E_INVALIDARG;
    }
    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }
    return IWICBitmapSource_CopyPalette((*This).source, palette);
}

unsafe extern "system" fn BitmapClipper_CopyPixels(
    mut iface: *mut IWICBitmapClipper,
    mut rc: *const WICRect,
    mut stride: UINT,
    mut buffer_size: UINT,
    mut buffer: *mut BYTE,
) -> HRESULT {
    let mut This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);
    let mut rect: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };

    TRACE!(
        "(%p,%s,%u,%u,%p)\n",
        iface,
        debug_wic_rect(rc),
        stride,
        buffer_size,
        buffer
    );

    if (*This).source.is_null() {
        return WINCODEC_ERR_WRONGSTATE;
    }

    if !rc.is_null() {
        rect = *rc;

        /* transform to source coordinates */
        rect.X += (*This).rect.X;
        rect.Y += (*This).rect.Y;

        if (rect.X + rect.Width > (*This).rect.X + (*This).rect.Width)
            || (rect.Y + rect.Height > (*This).rect.Y + (*This).rect.Height)
        {
            return E_INVALIDARG;
        }

        rc = core::ptr::addr_of!(rect);
    } else {
        rc = core::ptr::addr_of!((*This).rect);
    }

    return IWICBitmapSource_CopyPixels((*This).source, rc, stride, buffer_size, buffer);
}

unsafe extern "system" fn BitmapClipper_Initialize(
    iface: *mut IWICBitmapClipper,
    source: *mut IWICBitmapSource,
    rc: *const WICRect,
) -> HRESULT {
    let mut This: *mut BitmapClipper = impl_from_IWICBitmapClipper(iface);
    let mut width: UINT = 0;
    let mut height: UINT = 0;
    let mut hr: HRESULT = S_OK;
    WINE_TRACE!("(%p,%p,%s)\n", iface, source, debug_wic_rect(rc));

    EnterCriticalSection(&raw mut (*This).lock);

    'end: {
        if !(*This).source.is_null() {
            hr = WINCODEC_ERR_WRONGSTATE;
            break 'end;
        }

        hr = IWICBitmapSource_GetSize(source, &raw mut width, &raw mut height);
        if hr < 0 {
            break 'end;
        }

        if ((*rc).X + (*rc).Width) as UINT > width || ((*rc).Y + (*rc).Height) as UINT > height {
            hr = E_INVALIDARG;
            break 'end;
        }

        (*This).rect = *rc;
        (*This).source = source;
        IWICBitmapSource_AddRef((*This).source);
    }

    LeaveCriticalSection(&raw mut (*This).lock);

    return hr;
}
#[no_mangle]
pub unsafe extern "C" fn BitmapClipper_Create(clipper: *mut *mut IWICBitmapClipper) -> HRESULT {
    let mut This: *mut BitmapClipper;

    This = malloc(core::mem::size_of::<BitmapClipper>() as size_t) as *mut BitmapClipper;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICBitmapClipper_iface.lpVtbl = core::ptr::addr_of!(BitmapClipper_Vtbl);
    (*This).ref_ = 1;
    (*This).source = core::ptr::null_mut();
    InitializeCriticalSection(core::ptr::addr_of_mut!((*This).lock));
    #[cfg(any())] // clipper.c: the `#else` (non-__REACTOS__) arm; the body had run BOTH inits
    InitializeCriticalSectionEx(core::ptr::addr_of_mut!((*This).lock), 0, RTL_CRITICAL_SECTION_FLAG_FORCE_DEBUG_INFO);
    (*(*This).lock.DebugInfo).__bindgen_anon_1.Spare[0] =
        concat!(file!(), ": BitmapClipper.lock\0").as_ptr() as *const ::core::ffi::c_char as DWORD_PTR;

    *clipper = core::ptr::addr_of_mut!((*This).IWICBitmapClipper_iface);

    return S_OK;
}

// COM vtable tables — generated from clipper.c by vtbl_gen.py
/// clipper.c:231 `static const IWICBitmapClipperVtbl BitmapClipper_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BitmapClipper_Vtbl: IWICBitmapClipperVtbl = IWICBitmapClipperVtbl {
    QueryInterface: Some(BitmapClipper_QueryInterface),
    AddRef: Some(BitmapClipper_AddRef),
    Release: Some(BitmapClipper_Release),
    GetSize: Some(BitmapClipper_GetSize),
    GetPixelFormat: Some(BitmapClipper_GetPixelFormat),
    GetResolution: Some(BitmapClipper_GetResolution),
    CopyPalette: Some(BitmapClipper_CopyPalette),
    CopyPixels: Some(BitmapClipper_CopyPixels),
    Initialize: Some(BitmapClipper_Initialize),
};
