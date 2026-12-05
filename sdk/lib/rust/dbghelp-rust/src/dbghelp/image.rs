use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn GetTimestampForLoadedLibrary(Module: HMODULE) -> DWORD {
    let mut nth: *mut IMAGE_NT_HEADERS = RtlImageNtHeader(Module as *mut c_void) as *mut IMAGE_NT_HEADERS;
    return if !nth.is_null() {
        (*nth).FileHeader.TimeDateStamp
    } else {
        0
    };
}

#[no_mangle]
pub unsafe extern "system" fn MapDebugInformation(
    FileHandle: HANDLE,
    FileName: PCSTR,
    SymbolPath: PCSTR,
    ImageBase: ULONG,
) -> PIMAGE_DEBUG_INFORMATION {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED);
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return core::ptr::null_mut();
}

#[no_mangle]
pub unsafe extern "system" fn UnmapDebugInformation(DebugInfo: PIMAGE_DEBUG_INFORMATION) -> BOOL {
    SetLastError(ERROR_CALL_NOT_IMPLEMENTED as DWORD);
    return FALSE;
}
