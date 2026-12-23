use crate::prelude::*;
use core::ffi::c_void;

// The rest of dpi.c is in user32-rust/src/misc/dpi.rs, which keeps the process's and the
// thread's awareness. user32_vista.dll reaches these through its user32 import.
extern "system" {
    fn GetThreadDpiAwarenessContext() -> DPI_AWARENESS_CONTEXT;
    fn GetWindowDpiAwarenessContext(hwnd: HWND) -> DPI_AWARENESS_CONTEXT;
    fn GetDpiFromDpiAwarenessContext(context: DPI_AWARENESS_CONTEXT) -> UINT;
}

/// The screen's DPI, whatever the caller is aware of.
#[no_mangle]
pub unsafe extern "C" fn User32Vista_GetSystemDpi() -> UINT {
    let hDC = NtUserGetDC(core::ptr::null_mut());
    let Dpi = GetDeviceCaps(hDC, (LOGPIXELSY as i32)) as UINT;
    ReleaseDC(core::ptr::null_mut(), hDC);
    Dpi
}

/// The DPI in a context; the only monitor's for a per-monitor one, which has none.
unsafe fn dpi_of(context: DPI_AWARENESS_CONTEXT) -> UINT {
    match GetDpiFromDpiAwarenessContext(context) {
        0 => User32Vista_GetSystemDpi(),
        dpi => dpi,
    }
}

#[no_mangle]
pub unsafe extern "system" fn GetDpiForSystem() -> UINT {
    dpi_of(GetThreadDpiAwarenessContext())
}

/// 0 for an invalid window, with GetWindowDpiAwarenessContext's error.
#[no_mangle]
pub unsafe extern "system" fn GetDpiForWindow(hWnd: HWND) -> UINT {
    let context = GetWindowDpiAwarenessContext(hWnd);
    if context.is_null() {
        return 0;
    }
    dpi_of(context)
}

#[no_mangle]
pub unsafe extern "system" fn LogicalToPhysicalPoint(hwnd: HWND, point: *mut POINT) -> BOOL {
    // UNIMPLEMENTED;
    (TRUE) as i32
}
