use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// `#define WIN32_NO_STATUS`: valueless object-like macro, no Rust constant emitted.
// `NTSYSAPI NTSTATUS NTAPI RtlWaitOnAddress(volatile VOID *Address, PVOID CompareAddress, SIZE_T AddressSize, const LARGE_INTEGER *Timeout);`
//   External prototype, not a definition. Not in the available imports, so the caller must supply the
//   `extern "system"` declaration: fn RtlWaitOnAddress(Address: *mut core::ffi::c_void, CompareAddress: *mut core::ffi::c_void, AddressSize: usize, Timeout: *const LARGE_INTEGER) -> NTSTATUS;

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    mut hDll: HINSTANCE,
    mut dwReason: DWORD,
    mut lpReserved: LPVOID,
) -> BOOL {
    UNREFERENCED_PARAMETER!(lpReserved);

    if dwReason == DLL_PROCESS_ATTACH as DWORD {
        /* Pure synchronization shim — no per-thread work. ntdll, not kernel32's
         * DisableThreadLibraryCalls: kernelbase must not import kernel32 (kernel32 loads it). */
        LdrDisableThreadCalloutsForDll(hDll as PVOID);
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn WaitOnAddress(
    Address: *mut ::core::ffi::c_void,
    CompareAddress: PVOID,
    AddressSize: SIZE_T,
    dwMilliseconds: DWORD,
) -> BOOL {
    let mut Timeout: LARGE_INTEGER = core::mem::zeroed();
    let mut pTimeout: PLARGE_INTEGER = core::ptr::null_mut();
    let mut Status: NTSTATUS = 0;

    if dwMilliseconds != INFINITE {
        /* Relative timeout: negative 100ns units. */
        Timeout.QuadPart = (dwMilliseconds as LONGLONG) * -(10000 as LONGLONG);
        pTimeout = core::ptr::addr_of_mut!(Timeout) as PLARGE_INTEGER;
    }

    Status = RtlWaitOnAddress(Address, CompareAddress, AddressSize, pTimeout as *const LARGE_INTEGER);
    if !NT_SUCCESS!(Status) || Status == STATUS_TIMEOUT {
        RtlSetLastWin32Error(RtlNtStatusToDosError(Status));
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}
