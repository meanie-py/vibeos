//! dll/win32/kernel32/client/dep.c: Data Execution Prevention policy (GetSystemDEPPolicy,
//! GetProcessDEPPolicy, SetProcessDEPPolicy). Translated with all three seals (Haiku).
use crate::prelude::*;
use ntdll_sys::nt::*;
use core::ffi::c_void;
#[no_mangle]
pub unsafe extern "system" fn GetSystemDEPPolicy() -> DEP_SYSTEM_POLICY_TYPE {
    // NXSupportPolicy is a 2-bit field of KUSER_SHARED_DATA (ndk/ketypes.h): bindgen's accessor.
    return (*SharedUserData).__bindgen_anon_1.__bindgen_anon_1.NXSupportPolicy() as DEP_SYSTEM_POLICY_TYPE;
}

#[no_mangle]
pub unsafe extern "system" fn GetProcessDEPPolicy(
    hProcess: HANDLE,
    lpFlags: LPDWORD,
    lpPermanent: PBOOL,
) -> BOOL {
    let mut ExecuteFlags: ULONG = 0;
    let mut Status: NTSTATUS = 0;

    // UNREFERENCED_PARAMETER(hProcess): a no-op cast in C (and hProcess is in fact used below).
    let _ = hProcess;

    Status = NtQueryInformationProcess(
        hProcess,
        ProcessExecuteFlags,
        &raw mut ExecuteFlags as PVOID,
        core::mem::size_of::<ULONG>() as ULONG,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        BaseSetLastNTError(Status);
        return FALSE as BOOL;
    }

    if !lpFlags.is_null() {
        *lpFlags = 0;
        if (ExecuteFlags & (MEM_EXECUTE_OPTION_DISABLE as ULONG)) != 0 {
            *lpFlags |= PROCESS_DEP_ENABLE;
        }
        if (ExecuteFlags & (MEM_EXECUTE_OPTION_DISABLE_THUNK_EMULATION as ULONG)) != 0 {
            *lpFlags |= PROCESS_DEP_DISABLE_ATL_THUNK_EMULATION;
        }
    }

    if !lpPermanent.is_null() {
        *lpPermanent = ((ExecuteFlags & (MEM_EXECUTE_OPTION_PERMANENT as ULONG)) != 0 as ULONG) as BOOL;
    }

    TRUE as BOOL
}

#[no_mangle]
pub unsafe extern "system" fn SetProcessDEPPolicy(dwFlags: DWORD) -> BOOL {
    let mut ExecuteFlags: ULONG = 0 as ULONG;
    let Status: NTSTATUS;

    if (dwFlags & (PROCESS_DEP_ENABLE as DWORD)) != 0 {
        ExecuteFlags |= (MEM_EXECUTE_OPTION_DISABLE | MEM_EXECUTE_OPTION_PERMANENT) as ULONG;
    }
    if (dwFlags & (PROCESS_DEP_DISABLE_ATL_THUNK_EMULATION as DWORD)) != 0 {
        ExecuteFlags |= MEM_EXECUTE_OPTION_DISABLE_THUNK_EMULATION as ULONG;
    }

    Status = NtSetInformationProcess(
        NtCurrentProcess(),
        ProcessExecuteFlags,
        &mut ExecuteFlags as *mut ULONG as PVOID,
        core::mem::size_of::<ULONG>() as ULONG,
    );
    if !NT_SUCCESS(Status) {
        BaseSetLastNTError(Status);
        return FALSE as BOOL;
    }

    TRUE as BOOL
}
