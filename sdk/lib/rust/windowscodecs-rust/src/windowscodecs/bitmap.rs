use crate::windowscodecs::palette::PaletteImpl_Create;
use crate::windowscodecs::main::get_pixelformat_bpp;
use crate::windowscodecs::converter::pixelformat;
use crate::prelude::*;
use core::ffi::c_void;


// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_21 {
    pub WIC_format: *const GUID,
    pub enum_format: ::core::ffi::c_int,
}

#[no_mangle]
pub static mut IID_CMetaBitmapRenderTarget: GUID = _GUID {
    Data1: 0xccd7824 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xdc16 as ::core::ffi::c_ushort,
    Data3: 0x4d09 as ::core::ffi::c_ushort,
    Data4: [
        0xbc as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    ],
};

static mut pixel_fmt_map: [C2RustUnnamed_21; 21] = unsafe {
    [
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormatDontCare,
            enum_format: 0 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat1bppIndexed,
            enum_format: 1 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat2bppIndexed,
            enum_format: 2 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat4bppIndexed,
            enum_format: 3 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat8bppIndexed,
            enum_format: 4 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormatBlackWhite,
            enum_format: 5 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat2bppGray,
            enum_format: 6 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat4bppGray,
            enum_format: 7 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat8bppGray,
            enum_format: 8 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat16bppBGR555,
            enum_format: 9 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat16bppBGR565,
            enum_format: 0xa as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat16bppGray,
            enum_format: 0xb as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat24bppBGR,
            enum_format: 0xc as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat24bppRGB,
            enum_format: 0xd as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat32bppBGR,
            enum_format: 0xe as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat32bppBGRA,
            enum_format: 0xf as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat32bppPBGRA,
            enum_format: 0x10 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat48bppRGB,
            enum_format: 0x15 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat64bppRGBA,
            enum_format: 0x16 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat64bppPRGBA,
            enum_format: 0x17 as ::core::ffi::c_int,
        },
        C2RustUnnamed_21 {
            WIC_format: &raw const GUID_WICPixelFormat32bppCMYK,
            enum_format: 0x1c as ::core::ffi::c_int,
        },
    ]
};

// #define COBJMACROS: flag-only macro, no declaration emitted.

// WINE_DEFAULT_DEBUG_CHANNEL(wincodecs): debug channel is provided by the crate's
// logging macros (ERR!/WARN!/DPRINT1!); no C-level channel object is emitted here.

#[repr(C)]
pub struct BitmapImpl {
    pub IMILUnknown1_iface: IMILUnknown1,
    pub ref_: LONG,
    pub IMILBitmap_iface: IMILBitmap,
    pub IWICBitmap_iface: IWICBitmap,
    pub IMILUnknown2_iface: IMILUnknown2,
    pub palette: *mut IWICPalette,
    pub palette_set: i32,
    /// 0 if not locked, -1 if locked for writing, count if locked for reading
    pub lock: LONG,
    pub data: *mut BYTE,
    /// used if data is a section created by an application
    pub view: *mut core::ffi::c_void,
    /// offset into view
    pub offset: UINT,
    pub width: UINT,
    pub height: UINT,
    pub stride: UINT,
    pub bpp: UINT,
    pub pixelformat: WICPixelFormatGUID,
    pub dpix: f64,
    pub dpiy: f64,
    pub cs: CRITICAL_SECTION,
}

#[repr(C)]
pub struct BitmapLockImpl {
    pub IWICBitmapLock_iface: IWICBitmapLock,
    pub ref_: LONG,
    pub parent: *mut BitmapImpl,
    pub width: UINT,
    pub height: UINT,
    pub data: *mut BYTE,
}

#[repr(C)]
pub struct pixel_fmt_map_entry {
    pub WIC_format: *const GUID,
    pub enum_format: i32,
}

unsafe impl Sync for pixel_fmt_map_entry {}

// static const IWICBitmapLockVtbl BitmapLockImpl_Vtbl: skipped (vtbl_gen.py)
// static const IWICBitmapVtbl BitmapImpl_Vtbl: skipped (vtbl_gen.py)
// static const IMILBitmapVtbl IMILBitmapImpl_Vtbl: skipped (vtbl_gen.py)
// static const IMILUnknown1Vtbl IMILUnknown1Impl_Vtbl: skipped (vtbl_gen.py)
// static const IMILUnknown2Vtbl IMILUnknown2Impl_Vtbl: skipped (vtbl_gen.py)

// DEFINE_THISCALL_WRAPPER(...) (x3): function-like macros that generate thiscall
// trampolines; they are not declarations and are skipped.

unsafe extern "C" fn impl_from_IWICBitmap(iface: *mut IWICBitmap) -> *mut BitmapImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BitmapImpl, IWICBitmap_iface)) as *mut BitmapImpl;
}

unsafe extern "C" fn impl_from_IMILBitmap(mut iface: *mut IMILBitmap) -> *mut BitmapImpl {
    return (iface as *mut u8).wrapping_sub(core::mem::offset_of!(BitmapImpl, IMILBitmap_iface))
        as *mut BitmapImpl;
}

unsafe extern "C" fn impl_from_IMILUnknown1(iface: *mut IMILUnknown1) -> *mut BitmapImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BitmapImpl, IMILUnknown1_iface)) as *mut BitmapImpl;
}

unsafe extern "C" fn impl_from_IWICBitmapLock(iface: *mut IWICBitmapLock) -> *mut BitmapLockImpl {
    return (iface as usize).wrapping_sub(core::mem::offset_of!(BitmapLockImpl, IWICBitmapLock_iface)) as *mut BitmapLockImpl;
}

unsafe extern "C" fn BitmapImpl_AcquireLock(This: *mut BitmapImpl, write: ::core::ffi::c_int) -> BOOL {
    if write != 0 {
        return ((0 == InterlockedCompareExchange(
            core::ptr::addr_of_mut!((*This).lock),
            -1,
            0,
        )) as BOOL);
    } else {
        loop {
            let prev_val: LONG = (*This).lock;
            if prev_val == -1 {
                return (FALSE) as BOOL;
            }
            if prev_val
                == InterlockedCompareExchange(
                    core::ptr::addr_of_mut!((*This).lock),
                    prev_val + 1,
                    prev_val,
                )
            {
                return (TRUE) as BOOL;
            }
        }
    }
}

unsafe extern "C" fn BitmapImpl_ReleaseLock(This: *mut BitmapImpl) {
    while 1 != 0 {
        let mut prev_val: LONG = (*This).lock;
        let mut new_val: LONG = 0;
        if prev_val == -1 {
            new_val = 0;
        } else {
            new_val = prev_val - 1;
        }
        if prev_val
            == InterlockedCompareExchange(
                core::ptr::addr_of_mut!((*This).lock) as *mut ::core::ffi::c_long,
                new_val as ::core::ffi::c_long,
                prev_val as ::core::ffi::c_long,
            )
        {
            break;
        }
    }
}

unsafe extern "system" fn BitmapLockImpl_QueryInterface(iface: *mut IWICBitmapLock, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);

    if ppv.is_null() { return E_INVALIDARG; }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0 ||
        IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapLock), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmapLock_iface) as *mut core::ffi::c_void;
    }
    else
    {
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BitmapLockImpl_AddRef(iface: *mut IWICBitmapLock) -> ULONG {
    let mut This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);
    let mut ref_0: ULONG =
        InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut ::core::ffi::c_long)
            as ULONG;
    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}
unsafe extern "system" fn BitmapLockImpl_Release(iface: *mut IWICBitmapLock) -> ULONG {
    let This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);
    let mut ref_0: ULONG =
        InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut core::ffi::c_long)
            as ULONG;

    WINE_TRACE!("(%p) refcount=%lu\n", iface, ref_0);

    if ref_0 == 0 {
        BitmapImpl_ReleaseLock((*This).parent);
        IWICBitmap_Release(core::ptr::addr_of_mut!((*(*This).parent).IWICBitmap_iface));
        free(This as *mut core::ffi::c_void);
    }

    return ref_0;
}

unsafe extern "system" fn BitmapLockImpl_GetSize(
    iface: *mut IWICBitmapLock,
    puiWidth: *mut UINT,
    puiHeight: *mut UINT,
) -> HRESULT {
    let This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);

    if puiWidth.is_null() || puiHeight.is_null() {
        return E_INVALIDARG;
    }

    *puiWidth = (*This).width;
    *puiHeight = (*This).height;

    return S_OK;
}

unsafe extern "system" fn BitmapLockImpl_GetStride(
    iface: *mut IWICBitmapLock,
    pcbStride: *mut UINT,
) -> HRESULT {
    let mut This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);

    if pcbStride.is_null() {
        return E_INVALIDARG;
    }

    *pcbStride = (*(*This).parent).stride;

    return S_OK;
}
unsafe extern "system" fn BitmapLockImpl_GetDataPointer(iface: *mut IWICBitmapLock, pcbBufferSize: *mut UINT, ppbData: *mut *mut BYTE) -> HRESULT {
    let mut This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);
    TRACE!("(%p,%p,%p)\n", iface, pcbBufferSize, ppbData);

    if pcbBufferSize.is_null() || ppbData.is_null() {
        return E_INVALIDARG;
    }

    *pcbBufferSize = (*(*This).parent)
        .stride
        .wrapping_mul((*This).height.wrapping_sub(1))
        .wrapping_add(
            (*(*This).parent)
                .bpp
                .wrapping_mul((*This).width)
                .wrapping_add(7)
                .wrapping_div(8),
        );
    *ppbData = (*This).data;

    return S_OK;
}

unsafe extern "system" fn BitmapLockImpl_GetPixelFormat(
    iface: *mut IWICBitmapLock,
    pPixelFormat: *mut WICPixelFormatGUID,
) -> HRESULT {
    let mut This: *mut BitmapLockImpl = impl_from_IWICBitmapLock(iface);

    return IWICBitmap_GetPixelFormat(core::ptr::addr_of_mut!((*(*This).parent).IWICBitmap_iface), pPixelFormat);
}

unsafe extern "system" fn BitmapImpl_QueryInterface(iface: *mut IWICBitmap, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    if ppv.is_null() {
        return E_INVALIDARG;
    }

    if IsEqualIID!(core::ptr::addr_of!(IID_IUnknown), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmapSource), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IWICBitmap), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IWICBitmap_iface) as *mut core::ffi::c_void;
    } else if IsEqualIID!(core::ptr::addr_of!(IID_IMILBitmap), iid) != 0
        || IsEqualIID!(core::ptr::addr_of!(IID_IMILBitmapSource), iid) != 0
    {
        *ppv = core::ptr::addr_of_mut!((*This).IMILBitmap_iface) as *mut core::ffi::c_void;
    } else {
        if IsEqualIID!(core::ptr::addr_of!(IID_CMetaBitmapRenderTarget), iid) != 0 {
            WARN!("Ignoring interface %s\n", debugstr_guid(iid));
        } else {
            FIXME!("unknown interface %s\n", debugstr_guid(iid));
        }
        *ppv = core::ptr::null_mut();
        return E_NOINTERFACE;
    }

    IUnknown_AddRef(*ppv as *mut IUnknown);
    return S_OK;
}

unsafe extern "system" fn BitmapImpl_AddRef(iface: *mut IWICBitmap) -> ULONG {
    let mut This: *mut BitmapImpl = impl_from_IWICBitmap(iface);
    let mut ref_0: ULONG = InterlockedIncrement(&raw mut (*This).ref_ as *mut LONG) as ULONG;
    TRACE!("(%p) refcount=%lu\n", iface, ref_0);
    return ref_0;
}

unsafe extern "system" fn BitmapImpl_Release(iface: *mut IWICBitmap) -> ULONG {
    let This: *mut BitmapImpl = impl_from_IWICBitmap(iface);
    let ref_: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;

    if ref_ == 0 {
        if !(*This).palette.is_null() {
            IWICPalette_Release((*This).palette);
        }
        (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] = 0;
        DeleteCriticalSection(core::ptr::addr_of_mut!((*This).cs));
        if !(*This).view.is_null() {
            UnmapViewOfFile((*This).view as LPCVOID);
        } else {
            free((*This).data as *mut core::ffi::c_void);
        }
        free(This as *mut core::ffi::c_void);
    }

    ref_
}

unsafe extern "system" fn BitmapImpl_GetSize(iface: *mut IWICBitmap, puiWidth: *mut UINT, puiHeight: *mut UINT) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    if puiWidth.is_null() || puiHeight.is_null() {
        return E_INVALIDARG;
    }

    *puiWidth = (*This).width;
    *puiHeight = (*This).height;

    return S_OK;
}

unsafe extern "system" fn BitmapImpl_GetPixelFormat(iface: *mut IWICBitmap, pPixelFormat: *mut WICPixelFormatGUID) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    if pPixelFormat.is_null() {
        return E_INVALIDARG;
    }

    memcpy(
        pPixelFormat as *mut core::ffi::c_void,
        core::ptr::addr_of_mut!((*This).pixelformat) as *const core::ffi::c_void,
        core::mem::size_of::<GUID>(),
    );

    return S_OK;
}

unsafe extern "system" fn BitmapImpl_GetResolution(
    iface: *mut IWICBitmap,
    pDpiX: *mut f64,
    pDpiY: *mut f64,
) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    if pDpiX.is_null() || pDpiY.is_null() {
        return E_INVALIDARG;
    }

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    *pDpiX = (*This).dpix;
    *pDpiY = (*This).dpiy;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return S_OK;
}

unsafe extern "system" fn BitmapImpl_CopyPalette(
    iface: *mut IWICBitmap,
    pIPalette: *mut IWICPalette,
) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    if (*This).palette_set == 0 {
        return WINCODEC_ERR_PALETTEUNAVAILABLE;
    }

    return IWICPalette_InitializeFromPalette(pIPalette, (*This).palette);
}

unsafe extern "system" fn BitmapImpl_CopyPixels(iface: *mut IWICBitmap, prc: *const WICRect, cbStride: UINT, cbBufferSize: UINT, pbBuffer: *mut BYTE) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    return copy_pixels((*This).bpp, (*This).data, (*This).width, (*This).height,
        ((*This).stride) as INT, prc, cbStride, cbBufferSize, pbBuffer);
}

unsafe extern "system" fn BitmapImpl_Lock(
    iface: *mut IWICBitmap,
    mut prcLock: *const WICRect,
    flags: DWORD,
    ppILock: *mut *mut IWICBitmapLock,
) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IWICBitmap(iface);
    let mut result: *mut BitmapLockImpl = core::ptr::null_mut();
    let mut rc: WICRect = WICRect {
        X: 0,
        Y: 0,
        Width: 0,
        Height: 0,
    };

    if (flags & (WICBitmapLockRead as DWORD | WICBitmapLockWrite as DWORD)) == 0 || ppILock.is_null() {
        return E_INVALIDARG;
    }

    if prcLock.is_null() {
        rc.Y = 0;
        rc.X = rc.Y;
        rc.Width = (*This).width as INT;
        rc.Height = (*This).height as INT;
        prcLock = &raw mut rc;
    } else if (*prcLock).X as UINT >= (*This).width
        || (*prcLock).Y as UINT >= (*This).height
        || ((*prcLock).X + (*prcLock).Width) as UINT > (*This).width
        || ((*prcLock).Y + (*prcLock).Height) as UINT > (*This).height
        || (*prcLock).Width <= 0
        || (*prcLock).Height <= 0
    {
        return E_INVALIDARG;
    } else if ((*prcLock).X as UINT)
        .wrapping_mul((*This).bpp)
        .wrapping_rem(8 as UINT)
        != 0
    {
        return E_FAIL;
    }

    result = malloc(core::mem::size_of::<BitmapLockImpl>() as size_t) as *mut BitmapLockImpl;
    if result.is_null() {
        return E_OUTOFMEMORY;
    }

    if BitmapImpl_AcquireLock(This, (flags & WICBitmapLockWrite as DWORD) as ::core::ffi::c_int) == 0 {
        free(result as *mut ::core::ffi::c_void);
        return WINCODEC_ERR_ALREADYLOCKED;
    }

    (*result).IWICBitmapLock_iface.lpVtbl = &raw const BitmapLockImpl_Vtbl;
    (*result).ref_ = 1;
    (*result).parent = This;
    (*result).width = (*prcLock).Width as UINT;
    (*result).height = (*prcLock).Height as UINT;
    (*result).data = (*This)
        .data
        .offset(((*This).stride.wrapping_mul((*prcLock).Y as UINT)) as isize)
        .offset(
            ((*This)
                .bpp
                .wrapping_mul((*prcLock).X as UINT)
                .wrapping_div(8 as UINT)) as isize,
        );

    IWICBitmap_AddRef(&raw mut (*This).IWICBitmap_iface);
    *ppILock = &raw mut (*result).IWICBitmapLock_iface;

    return S_OK;
}

unsafe extern "system" fn BitmapImpl_SetPalette(iface: *mut IWICBitmap, pIPalette: *mut IWICPalette) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IWICBitmap(iface);
    let mut hr: HRESULT;

    if (*This).palette.is_null() {
        let mut new_palette: *mut IWICPalette = core::ptr::null_mut();
        hr = PaletteImpl_Create(core::ptr::addr_of_mut!(new_palette));

        if hr < 0 {
            return hr;
        }

        if !InterlockedCompareExchangePointer(
            core::ptr::addr_of_mut!((*This).palette) as *mut *mut core::ffi::c_void,
            new_palette as *mut core::ffi::c_void,
            core::ptr::null_mut(),
        )
        .is_null()
        {
            /* someone beat us to it */
            IWICPalette_Release(new_palette);
        }
    }

    hr = IWICPalette_InitializeFromPalette((*This).palette, pIPalette);

    if hr >= 0 {
        (*This).palette_set = 1;
    }

    return S_OK;
}

unsafe extern "system" fn BitmapImpl_SetResolution(iface: *mut IWICBitmap, dpiX: f64, dpiY: f64) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IWICBitmap(iface);

    EnterCriticalSection(core::ptr::addr_of_mut!((*This).cs));
    (*This).dpix = dpiX;
    (*This).dpiy = dpiY;
    LeaveCriticalSection(core::ptr::addr_of_mut!((*This).cs));

    return S_OK;
}

unsafe extern "system" fn IMILBitmapImpl_QueryInterface(iface: *mut IMILBitmap, iid: *const IID, ppv: *mut *mut ::core::ffi::c_void) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    return IWICBitmap_QueryInterface(core::ptr::addr_of_mut!((*This).IWICBitmap_iface), iid, ppv);
}
unsafe extern "system" fn IMILBitmapImpl_AddRef(iface: *mut IMILBitmap) -> ULONG {
    let This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    return IWICBitmap_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmap_iface));
}
unsafe extern "system" fn IMILBitmapImpl_Release(iface: *mut IMILBitmap) -> ULONG {
    let This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    return IWICBitmap_Release(core::ptr::addr_of_mut!((*This).IWICBitmap_iface));
}

unsafe extern "system" fn IMILBitmapImpl_GetSize(
    iface: *mut IMILBitmap,
    width: *mut UINT,
    height: *mut UINT,
) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    WINE_TRACE!("(%p,%p,%p)\n", iface, width, height);
    return IWICBitmap_GetSize(
        core::ptr::addr_of_mut!((*This).IWICBitmap_iface),
        width,
        height,
    );
}

unsafe extern "system" fn IMILBitmapImpl_GetPixelFormat(iface: *mut IMILBitmap, format: *mut i32) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    let mut i: i32;

    if format.is_null() {
        return E_INVALIDARG;
    }

    *format = 0;

    i = 0;
    while (i as usize) < ARRAY_SIZE!(pixel_fmt_map) as usize {
        if IsEqualGUID!(pixel_fmt_map[i as usize].WIC_format, core::ptr::addr_of_mut!((*This).pixelformat)) != false {
            *format = pixel_fmt_map[i as usize].enum_format;
            break;
        }
        i += 1;
    }

    return S_OK;
}
unsafe extern "system" fn IMILBitmapImpl_GetResolution(
    iface: *mut IMILBitmap,
    dpix: *mut f64,
    dpiy: *mut f64,
) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    WINE_TRACE!("(%p,%p,%p)\n", iface, dpix, dpiy);
    return IWICBitmap_GetResolution(
        core::ptr::addr_of_mut!((*This).IWICBitmap_iface),
        dpix,
        dpiy,
    );
}

unsafe extern "system" fn IMILBitmapImpl_CopyPalette(iface: *mut IMILBitmap, palette: *mut IWICPalette) -> HRESULT {
    let This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    return IWICBitmap_CopyPalette(core::ptr::addr_of_mut!((*This).IWICBitmap_iface), palette);
}

unsafe extern "system" fn IMILBitmapImpl_CopyPixels(
    iface: *mut IMILBitmap,
    rc: *const WICRect,
    stride: UINT,
    size: UINT,
    buffer: *mut BYTE,
) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    WINE_TRACE!("(%p,%p,%u,%u,%p)\n", iface, rc, stride, size, buffer);
    return IWICBitmap_CopyPixels(&raw mut (*This).IWICBitmap_iface, rc, stride, size, buffer);
}

unsafe extern "system" fn IMILBitmapImpl_unknown1(iface: *mut IMILBitmap, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    if ppv.is_null() {
        return E_INVALIDARG;
    }
    *ppv = core::ptr::addr_of_mut!((*This).IMILUnknown1_iface) as *mut core::ffi::c_void;
    return S_OK;
}

unsafe extern "system" fn IMILBitmapImpl_Lock(iface: *mut IMILBitmap, rc: *const WICRect, flags: DWORD, lock: *mut *mut IWICBitmapLock) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    WINE_TRACE!("(%p,%p,%08lx,%p)\n", iface, rc, flags, lock);
    return IWICBitmap_Lock(core::ptr::addr_of_mut!((*This).IWICBitmap_iface), rc, flags, lock);
}

unsafe extern "system" fn IMILBitmapImpl_Unlock(iface: *mut IMILBitmap, lock: *mut IWICBitmapLock) -> HRESULT {
    IWICBitmapLock_Release(lock);
    return S_OK;
}

unsafe extern "system" fn IMILBitmapImpl_SetPalette(
    mut iface: *mut IMILBitmap,
    mut palette: *mut IWICPalette,
) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    WINE_TRACE!("(%p,%p)\n", iface, palette);
    return IWICBitmap_SetPalette(core::ptr::addr_of_mut!((*This).IWICBitmap_iface), palette);
}

unsafe extern "system" fn IMILBitmapImpl_SetResolution(iface: *mut IMILBitmap, dpix: f64, dpiy: f64) -> HRESULT {
    let mut This: *mut BitmapImpl = impl_from_IMILBitmap(iface);
    TRACE!("(%p,%f,%f)\n", iface, dpix, dpiy);
    return IWICBitmap_SetResolution(core::ptr::addr_of_mut!((*This).IWICBitmap_iface), dpix, dpiy);
}
unsafe extern "system" fn IMILBitmapImpl_AddDirtyRect(
    iface: *mut IMILBitmap,
    rc: *const WICRect,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, rc);
    E_NOTIMPL
}

unsafe extern "system" fn IMILUnknown1Impl_QueryInterface(iface: *mut IMILUnknown1, iid: *const GUID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    let _ = iface;
    let _ = iid;
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}

unsafe extern "system" fn IMILUnknown1Impl_AddRef(iface: *mut IMILUnknown1) -> ULONG {
    let mut This: *mut BitmapImpl = impl_from_IMILUnknown1(iface);
    return IWICBitmap_AddRef(core::ptr::addr_of_mut!((*This).IWICBitmap_iface));
}
unsafe extern "system" fn IMILUnknown1Impl_Release(mut iface: *mut IMILUnknown1) -> ULONG {
    let mut This: *mut BitmapImpl = impl_from_IMILUnknown1(iface);
    return IWICBitmap_Release(core::ptr::addr_of_mut!((*This).IWICBitmap_iface));
}

#[no_mangle]
pub unsafe extern "system" fn IMILUnknown1Impl_unknown1(
    iface: *mut IMILUnknown1,
    arg: *mut core::ffi::c_void,
) {
    // FIXME("(%p,%p): stub\n", iface, arg);
}
unsafe extern "system" fn IMILUnknown1Impl_unknown2(
    iface: *mut IMILUnknown1,
    arg1: *mut core::ffi::c_void,
    arg2: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub\n", iface, arg1, arg2);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn IMILUnknown1Impl_unknown3(
    iface: *mut IMILUnknown1,
    arg: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, arg);
    E_NOTIMPL
}
unsafe extern "system" fn IMILUnknown1Impl_unknown4(
    iface: *mut IMILUnknown1,
    arg: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, arg);
    E_NOTIMPL
}
unsafe extern "system" fn IMILUnknown1Impl_unknown5(
    iface: *mut IMILUnknown1,
    arg: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, arg);
    E_NOTIMPL
}
unsafe extern "system" fn IMILUnknown1Impl_unknown6(
    iface: *mut IMILUnknown1,
    arg: DWORD64,
) -> HRESULT {
    // FIXME("(%p,%s): stub\n", iface, wine_dbgstr_longlong(arg));
    E_NOTIMPL
}
unsafe extern "system" fn IMILUnknown1Impl_unknown7(
    iface: *mut IMILUnknown1,
    arg: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, arg);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn IMILUnknown1Impl_unknown8(iface: *mut IMILUnknown1) -> HRESULT {
    // FIXME("(%p): stub\n", iface);
    E_NOTIMPL
}

unsafe extern "system" fn IMILUnknown2Impl_QueryInterface(iface: *mut IMILUnknown2, iid: REFIID, ppv: *mut *mut core::ffi::c_void) -> HRESULT {
    WINE_FIXME!("(%p,%s,%p): stub\n", iface, debugstr_guid(iid as *const GUID), ppv);
    *ppv = core::ptr::null_mut();
    return E_NOINTERFACE;
}
unsafe extern "system" fn IMILUnknown2Impl_AddRef(iface: *mut IMILUnknown2) -> ULONG {
    // FIXME("(%p): stub\n", iface);
    0
}
unsafe extern "system" fn IMILUnknown2Impl_Release(iface: *mut IMILUnknown2) -> ULONG {
    // FIXME("(%p): stub\n", iface);
    0
}
unsafe extern "system" fn IMILUnknown2Impl_unknown1(iface: *mut IMILUnknown2, arg1: *mut core::ffi::c_void, arg2: *mut *mut core::ffi::c_void) -> HRESULT {
    FIXME!("(%p,%p,%p): stub\n", iface, arg1, arg2);
    if !arg2.is_null() {
        *arg2 = core::ptr::null_mut();
    }
    return E_NOTIMPL;
}
unsafe extern "system" fn IMILUnknown2Impl_unknown2(
    iface: *mut IMILUnknown2,
    arg1: *mut core::ffi::c_void,
    arg2: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p,%p): stub\n", iface, arg1, arg2);
    E_NOTIMPL
}
unsafe extern "system" fn IMILUnknown2Impl_unknown3(
    iface: *mut IMILUnknown2,
    arg1: *mut core::ffi::c_void,
) -> HRESULT {
    // FIXME("(%p,%p): stub\n", iface, arg1);
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn BitmapImpl_Create(
    mut uiWidth: UINT,
    mut uiHeight: UINT,
    mut stride: UINT,
    mut datasize: UINT,
    mut view: *mut ::core::ffi::c_void,
    mut offset: UINT,
    pixelFormat: REFWICPixelFormatGUID,
    mut option: WICBitmapCreateCacheOption,
    mut ppIBitmap: *mut *mut IWICBitmap,
) -> HRESULT {
    let mut hr: HRESULT = 0;
    let mut This: *mut BitmapImpl = ::core::ptr::null_mut::<BitmapImpl>();
    let mut data: *mut BYTE = ::core::ptr::null_mut::<BYTE>();
    let mut bpp: UINT = 0;
    hr = get_pixelformat_bpp(pixelFormat as *const GUID, &raw mut bpp);
    if hr < 0 {
        return hr;
    }
    if stride == 0 {
        stride = bpp
            .wrapping_mul(uiWidth)
            .wrapping_add(31 as UINT)
            .wrapping_div(32 as UINT)
            .wrapping_mul(4 as UINT);
    }
    if datasize == 0 {
        datasize = stride.wrapping_mul(uiHeight);
    }
    if datasize < stride.wrapping_mul(uiHeight) {
        return WINCODEC_ERR_INSUFFICIENTBUFFER;
    }
    if stride
        < bpp
            .wrapping_mul(uiWidth)
            .wrapping_add(7 as UINT)
            .wrapping_div(8 as UINT)
    {
        return E_INVALIDARG;
    }
    This = malloc(::core::mem::size_of::<BitmapImpl>() as size_t) as *mut BitmapImpl;
    if This.is_null() {
        return E_OUTOFMEMORY;
    }
    if !view.is_null() {
        data = (view as *mut BYTE).offset(offset as isize);
    } else {
        data = calloc((1 as size_t) as _, (datasize as size_t) as _) as *mut BYTE;
        if data.is_null() {
            free(This as *mut ::core::ffi::c_void);
            return E_OUTOFMEMORY;
        }
    }
    (*This).IWICBitmap_iface.lpVtbl = &raw const BitmapImpl_Vtbl;
    (*This).IMILBitmap_iface.lpVtbl = &raw const IMILBitmapImpl_Vtbl as *const IMILBitmapVtbl;
    (*This).IMILUnknown1_iface.lpVtbl = &raw const IMILUnknown1Impl_Vtbl as *const IMILUnknown1Vtbl;
    (*This).IMILUnknown2_iface.lpVtbl = &raw const IMILUnknown2Impl_Vtbl as *const IMILUnknown2Vtbl;
    (*This).ref_ = 1 as LONG;
    (*This).palette = ::core::ptr::null_mut::<IWICPalette>();
    (*This).palette_set = 0 as ::core::ffi::c_int;
    (*This).lock = 0 as LONG;
    (*This).data = data;
    (*This).view = view;
    (*This).offset = offset;
    (*This).width = uiWidth;
    (*This).height = uiHeight;
    (*This).stride = stride;
    (*This).bpp = bpp;
    memcpy(
        &raw mut (*This).pixelformat as *mut ::core::ffi::c_void,
        pixelFormat as *const ::core::ffi::c_void,
        ::core::mem::size_of::<GUID>() as size_t,
    );
    (*This).dpiy = 0.0f64;
    (*This).dpix = (*This).dpiy;
    {
        InitializeCriticalSection(&raw mut (*This).cs);
    }
    (*(*This).cs.DebugInfo).__bindgen_anon_1.Spare[0 as usize] =
        concat!(file!(), ": BitmapImpl.lock\0").as_ptr() as DWORD_PTR;
    *ppIBitmap = &raw mut (*This).IWICBitmap_iface;
    return S_OK;
}

// COM vtable tables — generated from bitmap.c by vtbl_gen.py
/// bitmap.c:228 `static const IWICBitmapLockVtbl BitmapLockImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BitmapLockImpl_Vtbl: IWICBitmapLockVtbl = IWICBitmapLockVtbl {
    QueryInterface: Some(BitmapLockImpl_QueryInterface),
    AddRef: Some(BitmapLockImpl_AddRef),
    Release: Some(BitmapLockImpl_Release),
    GetSize: Some(BitmapLockImpl_GetSize),
    GetStride: Some(BitmapLockImpl_GetStride),
    GetDataPointer: Some(BitmapLockImpl_GetDataPointer),
    GetPixelFormat: Some(BitmapLockImpl_GetPixelFormat),
};

/// bitmap.c:468 `static const IWICBitmapVtbl BitmapImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static BitmapImpl_Vtbl: IWICBitmapVtbl = IWICBitmapVtbl {
    QueryInterface: Some(BitmapImpl_QueryInterface),
    AddRef: Some(BitmapImpl_AddRef),
    Release: Some(BitmapImpl_Release),
    GetSize: Some(BitmapImpl_GetSize),
    GetPixelFormat: Some(BitmapImpl_GetPixelFormat),
    GetResolution: Some(BitmapImpl_GetResolution),
    CopyPalette: Some(BitmapImpl_CopyPalette),
    CopyPixels: Some(BitmapImpl_CopyPixels),
    Lock: Some(BitmapImpl_Lock),
    SetPalette: Some(BitmapImpl_SetPalette),
    SetResolution: Some(BitmapImpl_SetResolution),
};

/// bitmap.c:636 `static const IMILBitmapVtbl IMILBitmapImpl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IMILBitmapImpl_Vtbl: IMILBitmapVtbl = IMILBitmapVtbl {
    QueryInterface: Some(IMILBitmapImpl_QueryInterface),
    AddRef: Some(IMILBitmapImpl_AddRef),
    Release: Some(IMILBitmapImpl_Release),
    GetSize: Some(IMILBitmapImpl_GetSize),
    GetPixelFormat: Some(IMILBitmapImpl_GetPixelFormat),
    GetResolution: Some(IMILBitmapImpl_GetResolution),
    CopyPalette: Some(IMILBitmapImpl_CopyPalette),
    CopyPixels: Some(IMILBitmapImpl_CopyPixels),
    unknown1: Some(IMILBitmapImpl_unknown1),
    Lock: Some(IMILBitmapImpl_Lock),
    Unlock: Some(IMILBitmapImpl_Unlock),
    SetPalette: Some(IMILBitmapImpl_SetPalette),
    SetResolution: Some(IMILBitmapImpl_SetResolution),
    AddDirtyRect: Some(IMILBitmapImpl_AddDirtyRect),
};

/// bitmap.c:726 `static const IMILUnknown1Vtbl IMILUnknown1Impl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IMILUnknown1Impl_Vtbl: IMILUnknown1Vtbl = IMILUnknown1Vtbl {
    QueryInterface: Some(IMILUnknown1Impl_QueryInterface),
    AddRef: Some(IMILUnknown1Impl_AddRef),
    Release: Some(IMILUnknown1Impl_Release),
    unknown1: Some(THISCALL!(IMILUnknown1Impl_unknown1)),
    unknown2: Some(IMILUnknown1Impl_unknown2),
    unknown3: Some(THISCALL!(IMILUnknown1Impl_unknown3)),
    unknown4: Some(IMILUnknown1Impl_unknown4),
    unknown5: Some(IMILUnknown1Impl_unknown5),
    unknown6: Some(IMILUnknown1Impl_unknown6),
    unknown7: Some(IMILUnknown1Impl_unknown7),
    unknown8: Some(THISCALL!(IMILUnknown1Impl_unknown8)),
};

/// bitmap.c:780 `static const IMILUnknown2Vtbl IMILUnknown2Impl_Vtbl`  (slot order: rust:types_amd64.rs)
pub static IMILUnknown2Impl_Vtbl: IMILUnknown2Vtbl = IMILUnknown2Vtbl {
    QueryInterface: Some(IMILUnknown2Impl_QueryInterface),
    AddRef: Some(IMILUnknown2Impl_AddRef),
    Release: Some(IMILUnknown2Impl_Release),
    unknown1: Some(IMILUnknown2Impl_unknown1),
    unknown2: Some(IMILUnknown2Impl_unknown2),
    unknown3: Some(IMILUnknown2Impl_unknown3),
};
