use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// #define COBJMACROS: flag only, no Rust declaration needed.
// WINE_DEFAULT_DEBUG_CHANNEL(dwmapi): debug channel name for this file.
pub const WINE_DEFAULT_DEBUG_CHANNEL_NAME: &str = "dwmapi";

#[no_mangle]
pub unsafe extern "system" fn DwmIsCompositionEnabled(enabled: *mut BOOL) -> HRESULT {
    let mut version: RTL_OSVERSIONINFOW = core::mem::zeroed();

    TRACE!("%p\n", enabled);

    if enabled.is_null() {
        return E_INVALIDARG;
    }

    *enabled = (FALSE as i32);
    version.dwOSVersionInfoSize = core::mem::size_of::<RTL_OSVERSIONINFOW>() as DWORD;
    if RtlGetVersion(core::ptr::addr_of_mut!(version)) == 0 {
        *enabled = (version.dwMajorVersion > 6
            || (version.dwMajorVersion == 6
                && version.dwMinorVersion >= 3)) as BOOL;
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DwmEnableComposition(uCompositionAction: UINT) -> HRESULT {
    FIXME!("(%d) stub\n", uCompositionAction);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DwmExtendFrameIntoClientArea(
    hwnd: HWND,
    margins: *const MARGINS,
) -> HRESULT {
    FIXME!("(%p, %p) stub\n", hwnd, margins);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DwmGetColorizationColor(
    colorization: *mut DWORD,
    opaque_blend: *mut BOOL,
) -> HRESULT {
    FIXME!("(%p, %p) stub\n", colorization, opaque_blend);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmFlush() -> HRESULT {
    static mut once: i32 = 0;

    let fresh = once;
    once += 1;
    if fresh == 0 {
        FIXME!("() stub\n");
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DwmInvalidateIconicBitmaps(hwnd: HWND) -> HRESULT {
    static mut once: BOOL = 0;

    let fresh = once;
    once += 1;
    if fresh == 0 {
        FIXME!("(%p) stub\n", hwnd);
    }

    return E_NOTIMPL;
}

#[no_mangle]
pub unsafe extern "system" fn DwmSetWindowAttribute(
    hwnd: HWND,
    attributenum: DWORD,
    attribute: LPCVOID,
    size: DWORD,
) -> HRESULT {
    static mut once: BOOL = 0;

    let fresh = once;
    once += 1;
    if fresh == 0 {
        FIXME!("(%p, %lx, %p, %lx) stub\n", hwnd, attributenum, attribute, size);
    }

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DwmGetGraphicsStreamClient(
    uIndex: UINT,
    pClientUuid: *mut UUID,
) -> HRESULT {
    FIXME!("(%d, %p) stub\n", uIndex, pClientUuid);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmGetTransportAttributes(
    pfIsRemoting: *mut BOOL,
    pfIsConnected: *mut BOOL,
    pDwGeneration: *mut DWORD,
) -> HRESULT {
    FIXME!("(%p, %p, %p) stub\n", pfIsRemoting, pfIsConnected, pDwGeneration);
    DWM_E_COMPOSITIONDISABLED
}

#[no_mangle]
pub unsafe extern "system" fn DwmUnregisterThumbnail(thumbnail: HTHUMBNAIL) -> HRESULT {
    FIXME!("(%p) stub\n", thumbnail);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmEnableMMCSS(enableMMCSS: BOOL) -> HRESULT {
    FIXME!("(%d) stub\n", enableMMCSS);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DwmGetGraphicsStreamTransformHint(
    uIndex: UINT,
    pTransform: *mut MilMatrix3x2D,
) -> HRESULT {
    FIXME!("(%d, %p) stub\n", uIndex, pTransform);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmEnableBlurBehindWindow(
    hWnd: HWND,
    pBlurBuf: *const DWM_BLURBEHIND,
) -> HRESULT {
    FIXME!("%p %p\n", hWnd, pBlurBuf);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmDefWindowProc(hWnd: HWND, Msg: UINT, wParam: WPARAM, lParam: LPARAM, plResult: *mut LRESULT) -> BOOL {
    static mut i: i32 = 0;

    let fresh0 = i;
    i = i + 1;
    if fresh0 == 0 {
        FIXME!("stub\n");
    }

    return (FALSE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn DwmGetWindowAttribute(
    hwnd: HWND,
    attribute: DWORD,
    pv_attribute: PVOID,
    size: DWORD,
) -> HRESULT {
    FIXME!("(%p %ld %p %ld) stub\n", hwnd, attribute, pv_attribute, size);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmRegisterThumbnail(
    dest: HWND,
    src: HWND,
    thumbnail_id: PHTHUMBNAIL,
) -> HRESULT {
    FIXME!("(%p %p %p) stub\n", dest, src, thumbnail_id);
    E_NOTIMPL
}

unsafe extern "C" fn get_display_frequency() -> ::core::ffi::c_int {
    let mut mode: DEVMODEW = core::mem::zeroed();
    let mut ret: BOOL = 0;
    memset(
        core::ptr::addr_of_mut!(mode) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        core::mem::size_of::<DEVMODEW>() as usize,
    );
    mode.dmSize = core::mem::size_of::<DEVMODEW>() as WORD;
    ret = EnumDisplaySettingsExW(
        core::ptr::null::<WCHAR>(),
        ENUM_CURRENT_SETTINGS as DWORD,
        core::ptr::addr_of_mut!(mode),
        0 as DWORD,
    );
    if ret != 0
        && (mode.dmFields & (DM_DISPLAYFREQUENCY as DWORD)) != 0
        && mode.dmDisplayFrequency != 0
    {
        return mode.dmDisplayFrequency as ::core::ffi::c_int;
    } else {
        WARN!("Failed to query display frequency, returning a fallback value.\n");
        return 60 as ::core::ffi::c_int;
    }
}

#[no_mangle]
pub unsafe extern "system" fn DwmGetCompositionTimingInfo(hwnd: HWND, info: *mut DWM_TIMING_INFO) -> HRESULT {
    let mut performance_frequency: LARGE_INTEGER = core::mem::zeroed();
    let mut qpc: LARGE_INTEGER = core::mem::zeroed();
    static mut i: ::core::ffi::c_int = 0;
    static mut display_frequency: ::core::ffi::c_int = 0;

    if info.is_null() {
        return E_INVALIDARG;
    }

    if (*info).cbSize as usize != core::mem::size_of::<DWM_TIMING_INFO>() {
        return MILERR_MISMATCHED_SIZE;
    }

    let fresh = i;
    i = i + 1;
    if fresh == 0 {
        FIXME!("(%p %p)\n", hwnd, info);
    }

    memset(info as *mut core::ffi::c_void, 0 as core::ffi::c_int, (*info).cbSize as usize);
    (*info).cbSize = core::mem::size_of::<DWM_TIMING_INFO>() as UINT32;

    display_frequency = get_display_frequency();
    (*info).rateRefresh.uiNumerator = display_frequency as UINT32;
    (*info).rateRefresh.uiDenominator = 1 as UINT32;
    (*info).rateCompose.uiNumerator = display_frequency as UINT32;
    (*info).rateCompose.uiDenominator = 1 as UINT32;

    QueryPerformanceFrequency(core::ptr::addr_of_mut!(performance_frequency));
    (*info).qpcRefreshPeriod = (performance_frequency.QuadPart / display_frequency as LONGLONG) as QPC_TIME;

    QueryPerformanceCounter(core::ptr::addr_of_mut!(qpc));
    (*info).qpcVBlank = (qpc.QuadPart as QPC_TIME)
        .wrapping_div((*info).qpcRefreshPeriod)
        .wrapping_mul((*info).qpcRefreshPeriod);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn DwmAttachMilContent(hwnd: HWND) -> HRESULT {
    FIXME!("(%p) stub\n", hwnd);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmDetachMilContent(hwnd: HWND) -> HRESULT {
    FIXME!("(%p) stub\n", hwnd);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmUpdateThumbnailProperties(
    thumbnail: HTHUMBNAIL,
    props: *const DWM_THUMBNAIL_PROPERTIES,
) -> HRESULT {
    FIXME!("(%p, %p) stub\n", thumbnail, props);
    E_NOTIMPL
}

#[no_mangle]
pub unsafe extern "system" fn DwmSetPresentParameters(
    hwnd: HWND,
    params: *mut DWM_PRESENT_PARAMETERS,
) -> HRESULT {
    FIXME!("(%p %p) stub\n", hwnd, params);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DwmSetIconicLivePreviewBitmap(
    hwnd: HWND,
    hbmp: HBITMAP,
    pos: *mut POINT,
    flags: DWORD,
) -> HRESULT {
    FIXME!("(%p %p %p %lx) stub\n", hwnd, hbmp, pos, flags);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DwmSetIconicThumbnail(
    hwnd: HWND,
    hbmp: HBITMAP,
    flags: DWORD,
) -> HRESULT {
    FIXME!("(%p %p %lx) stub\n", hwnd, hbmp, flags);
    S_OK
}

#[no_mangle]
pub unsafe extern "system" fn DwmpGetColorizationParameters(
    params: *mut core::ffi::c_void,
) -> HRESULT {
    FIXME!("(%p) stub\n", params);
    E_NOTIMPL
}
