use crate::mpr::wnet::wnetFree;
use crate::mpr::wnet::wnetInit;
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn MPR_Alloc(dwSize: DWORD) -> LPVOID {
    return HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (dwSize) as SIZE_T) as LPVOID;
}
#[no_mangle]
pub unsafe extern "system" fn MPR_ReAlloc(lpSrc: LPVOID, dwSize: DWORD) -> LPVOID {
    if !lpSrc.is_null() {
        return HeapReAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, lpSrc, (dwSize) as SIZE_T);
    } else {
        return HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (dwSize) as SIZE_T);
    }
}

#[no_mangle]
pub unsafe extern "system" fn MPR_Free(lpMem: LPVOID) -> BOOL {
    if !lpMem.is_null() {
        return HeapFree(GetProcessHeap(), 0, lpMem);
    } else {
        return (FALSE) as BOOL;
    }
}

#[no_mangle]
pub unsafe extern "system" fn _MPR_25(lpMem: LPBYTE, len: INT) -> BOOL {
    // FIXME( "(%p, %d): stub\n", lpMem, len );
    (FALSE as i32)
}
#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    fdwReason: DWORD,
    lpvReserved: LPVOID,
) -> BOOL {
    match fdwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDLL as HMODULE);
            wnetInit(hinstDLL);
        }
        DLL_PROCESS_DETACH => {
            if lpvReserved.is_null() {
                wnetFree();
            }
        }
        _ => {}
    }
    (TRUE as i32)
}
