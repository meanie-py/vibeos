use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// COBJMACROS: no declaration to emit (preprocessor switch only).

// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs)

#[repr(C)]
pub struct ColorTransform {
    pub IWICColorTransform_iface: IWICColorTransform,
    pub ref_: LONG,
    pub dst: *mut IWICBitmapSource,
}
pub type PColorTransform = *mut ColorTransform;


unsafe extern "C" fn impl_from_IWICColorTransform(iface: *mut IWICColorTransform) -> *mut ColorTransform {
    return (iface as usize).wrapping_sub(
        core::mem::offset_of!(ColorTransform, IWICColorTransform_iface) as usize,
    ) as *mut ColorTransform;
}
unsafe extern "system" fn ColorTransform_QueryInterface(iface: *mut IWICColorTransform, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let This: *mut ColorTransform = impl_from_IWICColorTransform(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICColorTransform), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICColorTransform_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn ColorTransform_AddRef(iface: *mut IWICColorTransform) -> ULONG {
    let mut This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    let mut ref_0: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut i32) as ULONG;
    TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn ColorTransform_Release(mut iface: *mut IWICColorTransform) -> ULONG {
    let mut This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    if ref_0 == 0 {
        if !(*This).dst.is_null() {
            IWICBitmapSource_Release((*This).dst);
        }
        free(This as *mut ::core::ffi::c_void);
    }
    return ref_0;
}

unsafe extern "system" fn ColorTransform_GetSize(
    iface: *mut IWICColorTransform,
    puiWidth: *mut UINT,
    puiHeight: *mut UINT,
) -> HRESULT {
    let mut This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    TRACE!("(%p,%p,%p)\n", iface, puiWidth, puiHeight);

    return IWICBitmapSource_GetSize((*This).dst, puiWidth, puiHeight);
}

unsafe extern "system" fn ColorTransform_GetPixelFormat(
    mut iface: *mut IWICColorTransform,
    mut pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    WINE_TRACE!("(%p,%p)\n", iface, pPixelFormat);
    return IWICBitmapSource_GetPixelFormat((*This).dst, pPixelFormat);
}

unsafe extern "system" fn ColorTransform_GetResolution(
    iface: *mut IWICColorTransform,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    let This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    WINE_TRACE!("(%p,%p,%p)\n", iface, pDpiX, pDpiY);
    return IWICBitmapSource_GetResolution((*This).dst, pDpiX, pDpiY);
}

unsafe extern "system" fn ColorTransform_CopyPalette(
    iface: *mut IWICColorTransform,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    let mut This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    if (*(*core::ptr::addr_of!(__wine_dbch___default))).flags as i32
        & (1i32 << __WINE_DBCL_TRACE as i32)
        != 0
    {
        let __dbch = core::ptr::addr_of_mut!(__wine_dbch___default) as *mut core::ffi::c_void;
        let __dbcl: u32 = __WINE_DBCL_TRACE;
        ros_dbg_log(
            (__dbcl) as __wine_debug_class,
            (__dbch).cast(),
            b"dll/win32/windowscodecs/colortransform.c\0"
                as *const u8 as *const core::ffi::c_char,
            b"ColorTransform_CopyPalette\0" as *const u8 as *const core::ffi::c_char,
            125 as core::ffi::c_int,
            b"(%p,%p)\n\0" as *const u8 as *const core::ffi::c_char,
            iface,
            pIPalette,
        );
    }
    return IWICBitmapSource_CopyPalette((*This).dst, pIPalette);
}

unsafe extern "system" fn ColorTransform_CopyPixels(
    iface: *mut IWICColorTransform,
    prc: *const WICRect,
    cbStride: UINT,
    cbBufferSize: UINT,
    pbBuffer: *mut BYTE,
) -> HRESULT {
    let This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    WINE_TRACE!("(%p,%s,%u,%u,%p)\n", iface, debug_wic_rect(prc), cbStride, cbBufferSize, pbBuffer);
    return IWICBitmapSource_CopyPixels((*This).dst, prc, cbStride, cbBufferSize, pbBuffer);
}

unsafe extern "system" fn ColorTransform_Initialize(
    mut iface: *mut IWICColorTransform,
    mut pIBitmapSource: *mut IWICBitmapSource,
    mut pIContextSource: *mut IWICColorContext,
    mut pIContextDest: *mut IWICColorContext,
    pixelFmtDest: REFWICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut ColorTransform = impl_from_IWICColorTransform(iface);
    let mut dst: *mut IWICBitmapSource = core::ptr::null_mut::<IWICBitmapSource>();
    let mut hr: HRESULT = 0;

    hr = WICConvertBitmapSource(pixelFmtDest, pIBitmapSource, core::ptr::addr_of_mut!(dst));
    if hr < 0 {
        return hr;
    }

    if !(*This).dst.is_null() {
        IWICBitmapSource_Release((*This).dst);
    }
    (*This).dst = dst;
    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ColorTransform_Create(mut colortransform: *mut *mut IWICColorTransform) -> HRESULT {
    let mut This: *mut ColorTransform = core::ptr::null_mut::<ColorTransform>();

    if colortransform.is_null() {
        return E_INVALIDARG;
    }

    This = malloc(core::mem::size_of::<ColorTransform>() as size_t) as *mut ColorTransform;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }

    (*This).IWICColorTransform_iface.lpVtbl = core::ptr::addr_of!(ColorTransform_Vtbl);
    (*This).ref_ = 1 as LONG;
    (*This).dst = core::ptr::null_mut::<IWICBitmapSource>();

    *colortransform = core::ptr::addr_of_mut!((*This).IWICColorTransform_iface);

    return S_OK;
}

// COM vtable tables — generated from colortransform.c by vtbl_gen.py
/// colortransform.c:160 `static const IWICColorTransformVtbl ColorTransform_Vtbl`  (slot order: rust:types_amd64.rs)
pub static ColorTransform_Vtbl: IWICColorTransformVtbl = IWICColorTransformVtbl {
    QueryInterface: Some(ColorTransform_QueryInterface),
    AddRef: Some(ColorTransform_AddRef),
    Release: Some(ColorTransform_Release),
    GetSize: Some(ColorTransform_GetSize),
    GetPixelFormat: Some(ColorTransform_GetPixelFormat),
    GetResolution: Some(ColorTransform_GetResolution),
    CopyPalette: Some(ColorTransform_CopyPalette),
    CopyPixels: Some(ColorTransform_CopyPixels),
    Initialize: Some(ColorTransform_Initialize),
};
