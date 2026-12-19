use crate::prelude::*;
use core::ffi::c_void;

#[allow(non_upper_case_globals)]


#[no_mangle]
pub unsafe extern "system" fn NetApiBufferAllocate(ByteCount: DWORD, Buffer: *mut LPVOID) -> DWORD {
    if Buffer.is_null() {
        return ERROR_INVALID_PARAMETER;
    }
    *Buffer = HeapAlloc(GetProcessHeap(), 0, ByteCount as SIZE_T) as LPVOID;
    if !(*Buffer).is_null() {
        return NERR_Success as DWORD;
    } else {
        return GetLastError();
    }
}

#[no_mangle]
pub unsafe extern "system" fn NetApiBufferFree(Buffer: LPVOID) -> NET_API_STATUS {
    HeapFree(GetProcessHeap(), 0, Buffer);
    return 0; // NERR_Success
}

#[no_mangle]
pub unsafe extern "system" fn NetApiBufferReallocate(
    OldBuffer: LPVOID,
    NewByteCount: DWORD,
    NewBuffer: *mut LPVOID,
) -> DWORD {
    if NewByteCount != 0 {
        if !OldBuffer.is_null() {
            *NewBuffer = HeapReAlloc(
                GetProcessHeap(),
                0,
                OldBuffer,
                NewByteCount as SIZE_T,
            );
        } else {
            *NewBuffer = HeapAlloc(
                GetProcessHeap(),
                0,
                NewByteCount as SIZE_T,
            );
        }
        return if !(*NewBuffer).is_null() {
            NERR_Success
        } else {
            GetLastError()
        };
    } else {
        if HeapFree(
            GetProcessHeap(),
            0,
            OldBuffer,
        ) == 0
        {
            return GetLastError();
        }
        *NewBuffer = core::ptr::null_mut();
        return NERR_Success;
    }
}

#[no_mangle]
pub unsafe extern "system" fn NetApiBufferSize(Buffer: LPVOID, ByteCount: LPDWORD) -> DWORD {
    let mut dw: DWORD;
    if Buffer.is_null() {
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    dw = HeapSize(GetProcessHeap(), 0 as DWORD, Buffer) as DWORD;
    if dw != 0xFFFFFFFF as DWORD {
        *ByteCount = dw;
    } else {
        *ByteCount = 0 as DWORD;
    }
    return 0; // NERR_Success
}
