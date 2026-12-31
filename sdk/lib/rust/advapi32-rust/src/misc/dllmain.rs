use crate::prelude::*;
use core::ffi::c_void;

extern "system" {
    fn DisableThreadLibraryCalls(hLibModule: HINSTANCE) -> i32;
}
// CloseLogonLsaHandle (logon.c, Wave 3) is plain C (cdecl), NOT WINAPI →
// extern "C" (i386: `_CloseLogonLsaHandle`, no @N stdcall decoration).
extern "C" {
    fn CloseLogonLsaHandle() -> NTSTATUS;
}

// ---- file-scope preamble (translated) ----
// No file-scope type, constant, or table declarations to translate.

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinstDll: HINSTANCE,
    dwReason: u32,
    reserved: LPVOID,
) -> i32 {

    match dwReason {
        DLL_PROCESS_ATTACH => {
            DisableThreadLibraryCalls(hinstDll);
            RegInitialize();
            // Seeds RtlGenRandom now: its first call may come from a thread acting as a user who may
            // not open the source. If this fails, that call tries again.
            crate::misc_sysfunc::SystemFunction036([0u8].as_mut_ptr().cast(), 1);
            // A 32-bit advapi32 under WoW64 talks to the 64-bit services.exe,
            // whose byte-buffer replies need narrowing (service/wow64.rs).
            #[cfg(target_pointer_width = "32")]
            {
                let mut Wow64Info: ULONG_PTR = 0;
                let Status = NtQueryInformationProcess(
                    -1isize as HANDLE,
                    ProcessWow64Information,
                    core::ptr::addr_of_mut!(Wow64Info) as PVOID,
                    core::mem::size_of::<ULONG_PTR>() as ULONG,
                    core::ptr::null_mut(),
                );
                crate::service_wow64::set_scm_wow64(NT_SUCCESS(Status) && Wow64Info != 0);
            }
        }
        DLL_PROCESS_DETACH => {
            CloseLogonLsaHandle();
            RegCleanup();
            UnloadNtMarta();
            CloseKsecDdHandle();
        }
        _ => {}
    }

    1
}


// ============================================================================
// ORIGINAL C SOURCE
// ============================================================================
//
// /*
//  * COPYRIGHT:       See COPYING in the top level directory
//  * PROJECT:         ReactOS system libraries
//  * FILE:            lib/advapi32/misc/dllmain.c
//  * PURPOSE:         Library main function
//  * PROGRAMMER:      ???
//  * UPDATE HISTORY:
//  *                  Created ???
//  */
//
// #include <advapi32.h>
//
// extern BOOL RegInitialize(VOID);
// extern BOOL RegCleanup(VOID);
// extern VOID UnloadNtMarta(VOID);
// extern VOID CloseKsecDdHandle(VOID);
//
// BOOL
// WINAPI
// DllMain(
//     HINSTANCE hinstDll,
//     DWORD dwReason,
//     LPVOID reserved)
// {
//     switch (dwReason)
//     {
//         case DLL_PROCESS_ATTACH:
//             DisableThreadLibraryCalls(hinstDll);
//             RegInitialize();
//             break;
//
//         case DLL_PROCESS_DETACH:
//             CloseLogonLsaHandle();
//             RegCleanup();
//             UnloadNtMarta();
//             CloseKsecDdHandle();
//             break;
//     }
//
//     return TRUE;
// }
//
// /* EOF */
//
// ============================================================================
// END ORIGINAL C SOURCE
// ============================================================================
