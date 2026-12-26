//! win32ss/gdi/gdi32/objects/colorspace.c → Rust. Color-space / gamma-ramp client wrappers.
//
// NEEDS-IMPORT: SetLastError — kernel32 WINAPI; declared extern "system" below.

use crate::gdihelp::*;
use win32k_sys::win32k::*;

// win32k_sys's FALSE/TRUE are bindgen u32 (#define), but BOOL is i32 — shadow with a
// BOOL-typed local so `return FALSE` type-checks against the i32 BOOL returns.
const FALSE: BOOL = 0;

// ── Cross-file functions ──
//    kernel32   VOID WINAPI SetLastError(DWORD) → extern "system"
extern "system" {
    fn SetLastError(dwErrCode: DWORD);
    fn RtlUnicodeToMultiByteN(
        MultiByteString: *mut CHAR,
        MaxBytesInMultiByteString: ULONG,
        BytesInMultiByteString: *mut ULONG,
        UnicodeString: *const WCHAR,
        BytesInUnicodeString: ULONG,
    ) -> NTSTATUS;
}

/// The description of a colour space, or `None` with the last error set.
unsafe fn log_color_space(hcs: HCOLORSPACE) -> Option<LOGCOLORSPACEW> {
    let size = core::mem::size_of::<LOGCOLORSPACEW>() as INT;
    let mut lcs: LOGCOLORSPACEW = core::mem::zeroed();
    let is_color_space =
        GDI_HANDLE_GET_TYPE(hcs as HGDIOBJ) as u32 == GDI_OBJECT_TYPE_COLORSPACE as u32;
    if is_color_space
        && NtGdiExtGetObjectW(hcs as _, size, core::ptr::addr_of_mut!(lcs) as LPVOID) == size
    {
        return Some(lcs);
    }
    SetLastError(ERROR_INVALID_PARAMETER);
    None
}

/*
 * @implemented
 */
#[no_mangle]
pub unsafe extern "system" fn GetLogColorSpaceA(
    hColorSpace: HCOLORSPACE,
    lpBuffer: LPLOGCOLORSPACEA,
    nSize: DWORD,
) -> BOOL {
    if lpBuffer.is_null() || (nSize as usize) < core::mem::size_of::<LOGCOLORSPACEA>() {
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return FALSE;
    }
    let Some(lcs) = log_color_space(hColorSpace) else {
        return FALSE;
    };

    let mut lcsa: LOGCOLORSPACEA = core::mem::zeroed();
    lcsa.lcsSignature = lcs.lcsSignature;
    lcsa.lcsVersion = lcs.lcsVersion;
    lcsa.lcsSize = core::mem::size_of::<LOGCOLORSPACEA>() as DWORD;
    lcsa.lcsCSType = lcs.lcsCSType;
    lcsa.lcsIntent = lcs.lcsIntent;
    lcsa.lcsEndpoints = lcs.lcsEndpoints;
    lcsa.lcsGammaRed = lcs.lcsGammaRed;
    lcsa.lcsGammaGreen = lcs.lcsGammaGreen;
    lcsa.lcsGammaBlue = lcs.lcsGammaBlue;
    let len = lcs
        .lcsFilename
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(lcs.lcsFilename.len());
    // The last byte stays 0.
    RtlUnicodeToMultiByteN(
        lcsa.lcsFilename.as_mut_ptr(),
        lcsa.lcsFilename.len() as ULONG - 1,
        core::ptr::null_mut(),
        lcs.lcsFilename.as_ptr(),
        (len * core::mem::size_of::<WCHAR>()) as ULONG,
    );
    lpBuffer.write_unaligned(lcsa);
    1
}

/*
 * @implemented
 */
#[no_mangle]
pub unsafe extern "system" fn GetLogColorSpaceW(
    hColorSpace: HCOLORSPACE,
    lpBuffer: LPLOGCOLORSPACEW,
    nSize: DWORD,
) -> BOOL {
    if lpBuffer.is_null() || (nSize as usize) < core::mem::size_of::<LOGCOLORSPACEW>() {
        SetLastError(ERROR_INSUFFICIENT_BUFFER);
        return FALSE;
    }
    let Some(lcs) = log_color_space(hColorSpace) else {
        return FALSE;
    };
    lpBuffer.write_unaligned(lcs);
    1
}

/*
 * @unimplemented
 */
#[no_mangle]
pub unsafe extern "system" fn CheckColorsInGamut(
    _a0: HDC,
    _a1: LPVOID,
    _a2: LPVOID,
    _a3: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    FALSE
}

/*
 * @implemented
 */
#[no_mangle]
pub unsafe extern "system" fn GetDeviceGammaRamp(hdc: HDC, lpGammaRamp: LPVOID) -> BOOL {
    let mut retValue: BOOL = FALSE;
    if lpGammaRamp.is_null() {
        SetLastError(ERROR_INVALID_PARAMETER);
    } else {
        retValue = NtGdiGetDeviceGammaRamp(hdc, lpGammaRamp);
    }

    retValue
}

/*
 * @implemented
 */
#[no_mangle]
pub unsafe extern "system" fn SetDeviceGammaRamp(hdc: HDC, lpGammaRamp: LPVOID) -> BOOL {
    let mut retValue: BOOL = FALSE;

    if !lpGammaRamp.is_null() {
        retValue = NtGdiSetDeviceGammaRamp(hdc, lpGammaRamp);
    } else {
        SetLastError(ERROR_INVALID_PARAMETER);
    }

    retValue
}

/*
 * @unimplemented
 */
#[no_mangle]
pub unsafe extern "system" fn ColorMatchToTarget(
    _a0: HDC,
    _a1: HDC,
    _a2: DWORD,
) -> BOOL {
    // UNIMPLEMENTED;
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    FALSE
}

/*
 * @unimplemented
 */
#[no_mangle]
pub unsafe extern "system" fn SetColorAdjustment(
    _hdc: HDC,
    _a1: *const COLORADJUSTMENT,
) -> BOOL {
    // UNIMPLEMENTED;
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    FALSE
}
