use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// WINE_DEFAULT_DEBUG_CHANNEL(nddeapi) is a debug-channel registration macro; no Rust declaration is emitted for it.
pub const NDDE_NOT_IMPLEMENTED: i32 = 14;

#[no_mangle]
pub unsafe extern "system" fn NDdeShareAddA(
    lpszServer: LPSTR,
    nLevel: UINT,
    pSD: PSECURITY_DESCRIPTOR,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
) -> UINT {
    TRACE!("(%s, %u, %p, %p, %lu)\n", debugstr_a(lpszServer), nLevel, pSD, lpBuffer, cBufSize);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareDelA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    wReserved: UINT,
) -> UINT {
    TRACE!("(%s, %s, %u)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), wReserved);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareEnumA(
    lpszServer: LPSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    lpnEntriesRead: LPDWORD,
    lpcbTotalAvailable: LPDWORD,
) -> UINT {
    TRACE!("(%s, %u, %p, %lu, %p, %p)\n", debugstr_a(lpszServer), nLevel, lpBuffer, cBufSize, lpnEntriesRead, lpcbTotalAvailable);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareGetInfoA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    lpnTotalAvailable: LPDWORD,
    lpnItems: LPWORD,
) -> UINT {
    TRACE!("(%s, %s, %u, %p, %lu, %p, %p)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), nLevel, lpBuffer, cBufSize, lpnTotalAvailable, lpnItems);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareSetInfoA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    sParmNum: WORD,
) -> UINT {
    TRACE!("(%s, %s, %u, %p, %lu, %u)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), nLevel, lpBuffer, cBufSize, sParmNum);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeGetErrorStringA(
    uErrorCode: UINT,
    lpszErrorString: LPSTR,
    cBufSize: DWORD,
) -> UINT {
    TRACE!("(%u, %p, %ld)\n", uErrorCode, lpszErrorString, cBufSize);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeIsValidShareNameA(shareName: LPSTR) -> BOOL {
    TRACE!("(%s)\n", debugstr_a(shareName));
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeIsValidAppTopicListA(targetTopic: LPSTR) -> BOOL {
    TRACE!("(%s)\n", debugstr_a(targetTopic));
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeGetShareSecurityA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    si: SECURITY_INFORMATION,
    pSD: PSECURITY_DESCRIPTOR,
    cbSD: DWORD,
    lpcbsdRequired: LPDWORD,
) -> UINT {
    TRACE!("(%s, %s, %lu, %p, %lu, %p)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), si, pSD, cbSD, lpcbsdRequired);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeSetShareSecurityA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    si: SECURITY_INFORMATION,
    pSD: PSECURITY_DESCRIPTOR,
) -> UINT {
    TRACE!("(%s, %s, %lu, %p)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), si, pSD);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeGetTrustedShareA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    lpdwTrustOptions: LPDWORD,
    lpdwShareModId0: LPDWORD,
    lpdwShareModId1: LPDWORD,
) -> UINT {
    TRACE!("(%s, %s, %p, %p, %p)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), lpdwTrustOptions, lpdwShareModId0, lpdwShareModId1);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeSetTrustedShareA(
    lpszServer: LPSTR,
    lpszShareName: LPSTR,
    dwTrustOptions: DWORD,
) -> UINT {
    TRACE!("(%s, %s, 0x%08lx)\n", debugstr_a(lpszServer), debugstr_a(lpszShareName), dwTrustOptions);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeTrustedShareEnumA(
    lpszServer: LPSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    lpnEntriesRead: LPDWORD,
    lpcbTotalAvailable: LPDWORD,
) -> UINT {
    TRACE!("(%s, %u, %p, %lu, %p, %p)\n", debugstr_a(lpszServer), nLevel, lpBuffer, cBufSize, lpnEntriesRead, lpcbTotalAvailable);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareAddW(
    lpszServer: LPWSTR,
    nLevel: UINT,
    pSD: PSECURITY_DESCRIPTOR,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
) -> UINT {
    TRACE!("(%s, %u, %p, %p, %lu)\n", debugstr_w(lpszServer), nLevel, pSD, lpBuffer, cBufSize);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareDelW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    wReserved: UINT,
) -> UINT {
    TRACE!("(%s, %s, %u)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), wReserved);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareEnumW(
    lpszServer: LPWSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    lpnEntriesRead: LPDWORD,
    lpcbTotalAvailable: LPDWORD,
) -> UINT {
    TRACE!("(%s, %u, %p, %lu, %p, %p)\n", debugstr_w(lpszServer), nLevel, lpBuffer, cBufSize, lpnEntriesRead, lpcbTotalAvailable);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareGetInfoW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    lpnTotalAvailable: LPDWORD,
    lpnItems: LPWORD,
) -> UINT {
    TRACE!("(%s, %s, %u, %p, %lu, %p, %p)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), nLevel, lpBuffer, cBufSize, lpnTotalAvailable, lpnItems);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeShareSetInfoW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    sParmNum: WORD,
) -> UINT {
    TRACE!("(%s, %s, %u, %p, %lu, %u)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), nLevel, lpBuffer, cBufSize, sParmNum);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeGetErrorStringW(
    uErrorCode: UINT,
    lpszErrorString: LPWSTR,
    cBufSize: DWORD,
) -> UINT {
    FIXME!("(%u, %p, %ld): stub!\n", uErrorCode, lpszErrorString, cBufSize);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeIsValidShareNameW(shareName: LPWSTR) -> BOOL {
    TRACE!("(%s)\n", debugstr_w(shareName));
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeIsValidAppTopicListW(targetTopic: LPWSTR) -> BOOL {
    TRACE!("(%s)\n", debugstr_w(targetTopic));
    (FALSE as i32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeGetShareSecurityW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    si: SECURITY_INFORMATION,
    pSD: PSECURITY_DESCRIPTOR,
    cbSD: DWORD,
    lpcbsdRequired: LPDWORD,
) -> UINT {
    TRACE!("(%s, %s, %lu, %p, %lu, %p)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), si, pSD, cbSD, lpcbsdRequired);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeSetShareSecurityW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    si: SECURITY_INFORMATION,
    pSD: PSECURITY_DESCRIPTOR,
) -> UINT {
    TRACE!("(%s, %s, %lu, %p)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), si, pSD);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeGetTrustedShareW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    lpdwTrustOptions: LPDWORD,
    lpdwShareModId0: LPDWORD,
    lpdwShareModId1: LPDWORD,
) -> UINT {
    TRACE!("(%s, %s, %p, %p, %p)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), lpdwTrustOptions, lpdwShareModId0, lpdwShareModId1);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeSetTrustedShareW(
    lpszServer: LPWSTR,
    lpszShareName: LPWSTR,
    dwTrustOptions: DWORD,
) -> UINT {
    TRACE!("(%s, %s, 0x%08lx)\n", debugstr_w(lpszServer), debugstr_w(lpszShareName), dwTrustOptions);
    (NDDE_NOT_IMPLEMENTED as u32)
}

#[no_mangle]
pub unsafe extern "system" fn NDdeTrustedShareEnumW(
    lpszServer: LPWSTR,
    nLevel: UINT,
    lpBuffer: LPBYTE,
    cBufSize: DWORD,
    lpnEntriesRead: LPDWORD,
    lpcbTotalAvailable: LPDWORD,
) -> UINT {
    TRACE!("(%s, %u, %p, %lu, %p, %p)\n", debugstr_w(lpszServer), nLevel, lpBuffer, cBufSize, lpnEntriesRead, lpcbTotalAvailable);
    (NDDE_NOT_IMPLEMENTED as u32)
}
