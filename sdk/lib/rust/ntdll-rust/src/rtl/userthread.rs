//! `RtlUserThreadStart`: where a thread begins that was created from outside the process's own
//! kernel32. Its caller may be another process, so it relies only on ntdll being loaded; on
//! Windows, too, it hands over to kernel32. wow64.dll starts a 32-bit program's 64-bit child here.
//!
//! i386 has none: Windows' takes its arguments in eax and ebx.

use core::mem::{size_of, zeroed};
use core::ptr::{addr_of_mut, null_mut};
use ntdll_sys::nt::*;

type StartRoutine = unsafe extern "system" fn(PVOID) -> u32;
type Kernel32Start = unsafe extern "system" fn(StartRoutine, PVOID);

/// kernel32's BaseThreadStart, which runs a thread under UnhandledExceptionFilter. A native
/// program has no kernel32.
unsafe fn kernel32_start() -> Option<Kernel32Start> {
    let mut dll: _UNICODE_STRING = zeroed();
    let mut name: ANSI_STRING = zeroed();
    let mut base: PVOID = null_mut();
    let mut address: PVOID = null_mut();
    const KERNEL32: [u16; 13] = [
        0x6B, 0x65, 0x72, 0x6E, 0x65, 0x6C, 0x33, 0x32, 0x2E, 0x64, 0x6C, 0x6C, 0,
    ];
    RtlInitUnicodeString(&mut dll, KERNEL32.as_ptr());
    RtlInitAnsiString(&mut name, c"BaseThreadStart".as_ptr());
    let found = LdrGetDllHandle(null_mut(), null_mut(), &mut dll, &mut base) >= 0
        && LdrGetProcedureAddress(base, &mut name, 0, &mut address) >= 0
        && !address.is_null();
    found.then(|| core::mem::transmute::<PVOID, Kernel32Start>(address))
}

/// Runs `start(parameter)` and ends the thread with its result.
#[no_mangle]
pub unsafe extern "system" fn RtlUserThreadStart(start: StartRoutine, parameter: PVOID) {
    // The thread was created with this function as its start address.
    let mut address = start as PVOID;
    NtSetInformationThread(
        -2isize as HANDLE,
        _THREADINFOCLASS_ThreadQuerySetWin32StartAddress,
        addr_of_mut!(address) as PVOID,
        size_of::<PVOID>() as u32,
    );
    if let Some(run) = kernel32_start() {
        run(start, parameter);
    }
    RtlExitUserThread(start(parameter) as NTSTATUS);
}
