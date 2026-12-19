use crate::prelude::*;
use core::ffi::c_void;

// C: `#define LOADPERF_FUNCTION DWORD WINAPI` -- the return type DWORD, the ABI `extern "system"`.

#[no_mangle]
pub unsafe extern "system" fn BackupPerfRegistryToFileW(
    szFileName: LPCWSTR,
    szCommentString: LPCWSTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn LoadMofFromInstalledServiceA(
    szServiceName: LPCSTR,
    szMofFilename: LPCSTR,
    dwFlags: ULONG_PTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn LoadMofFromInstalledServiceW(
    szServiceName: LPCWSTR,
    szMofFilename: LPCWSTR,
    dwFlags: ULONG_PTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn RestorePerfRegistryFromFileW(
    szFileName: LPCWSTR,
    szLangId: LPCWSTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn SetServiceAsTrustedA(
    szReserved: LPCSTR,
    szServiceName: LPCSTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn SetServiceAsTrustedW(
    szReserved: LPCWSTR,
    szServiceName: LPCWSTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn UpdatePerfNameFilesA(
    szNewCtrFilePath: LPCSTR,
    szNewHlpFilePath: LPCSTR,
    szLanguageID: LPSTR,
    dwFlags: ULONG_PTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}

#[no_mangle]
pub unsafe extern "system" fn UpdatePerfNameFilesW(
    szNewCtrFilePath: LPCWSTR,
    szNewHlpFilePath: LPCWSTR,
    szLanguageID: LPWSTR,
    dwFlags: ULONG_PTR,
) -> DWORD {
    // UNIMPLEMENTED;
    ERROR_CALL_NOT_IMPLEMENTED
}
