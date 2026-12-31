//! Rust translation of `dll/ntdll/dispatch/dispatch.c` — User-Mode NT
//! Dispatchers.
//!
//! ARM64-ONLY. On i386/amd64 the entire dispatcher set lives in the
//! per-arch `dispatch/<arch>/dispatch.S` (this `.c` is not compiled there).
//! On arm64 the `.S` provides `LdrInitializeThunk` / `KiUserApcDispatcher` /
//! `KiUserExceptionDispatcher` (the last is `#ifndef _M_ARM64` in the C), so
//! `dispatch.c` contributes only the remaining two — translated here:
//!   * `KiRaiseUserExceptionDispatcher`
//!   * `KiUserCallbackRoutine`, which finds the function for `KiUserCallbackDispatcher` (the win32k
//!     user-mode callback entry). The entry is in the `.S`: the unwinder has to know the frame it finds
//!
//! Hence this module is `#[cfg(target_arch = "aarch64")]`-gated in lib.rs:
//! defining these `#[no_mangle]` symbols on x86 would collide with the `.S`.
//!
//! Both are `NTAPI` (`extern "system"`); on arm64 that is the standard AAPCS
//! with no name decoration, matching the symbols the `.S`/kernel expect.

use core::ffi::c_void;
use core::mem::zeroed;
use core::ptr::{addr_of_mut, null_mut};
use ntdll_sys::nt::*;

/// `USER_CALL` (dispatch.c): a kernel-callback-table entry —
/// `NTSTATUS (NTAPI *)(PVOID Argument, ULONG ArgumentLength)`, and
/// here the index as well: a function that doesn't know of a third argument doesn't see it.
type USER_CALL = unsafe extern "system" fn(
    Argument: *mut c_void,
    ArgumentLength: ULONG,
    Index: ULONG,
) -> NTSTATUS;
const USER32_CALLBACK_COUNT: ULONG = 20;

/// `KiRaiseUserExceptionDispatcher` — re-raises the pending exception code the
/// kernel stashed in `TEB->ExceptionCode` as a user-mode exception. The kernel enters it in place
/// of a system call stub's `ret` (KeRaiseUserException), so if a handler continues the exception,
/// what it returns is the call's status: the code, as on amd64. The C returns nothing.
#[no_mangle]
pub unsafe extern "system" fn KiRaiseUserExceptionDispatcher() -> NTSTATUS {
    // C leaves ExceptionAddress / ExceptionInformation uninitialized; zero-init
    // here is behaviorally equivalent and avoids reading uninit stack.
    let mut ExceptionRecord: EXCEPTION_RECORD = zeroed();

    ExceptionRecord.ExceptionCode = (*NtCurrentTeb()).ExceptionCode as DWORD;
    ExceptionRecord.ExceptionFlags = 0;
    ExceptionRecord.ExceptionRecord = null_mut();
    ExceptionRecord.NumberParameters = 0;

    // Raise the exception.
    RtlRaiseException(addr_of_mut!(ExceptionRecord));
    ExceptionRecord.ExceptionCode as NTSTATUS
}

/// Set by wowx64.dll in an x86-64 guest process (and nowhere else): every
/// win32k callback is then the GUEST's, because PEB->KernelCallbackTable is
/// the guest user32's table of x86-64 code, which must not be called natively.
/// The hook runs it in the guest and returns its status. Exported as data
/// (ntdll.spec) so wowx64.dll can fill it without a private interface.
#[no_mangle]
pub static mut WowX64UserCallbackHook: Option<USER_CALL> = None;

/// The user-APC hook slot, read by `KiUserApcDispatcher` (dispatch.S) before it
/// calls the APC routine: `Hook(NormalContext, SystemArgument1,
/// SystemArgument2, NormalRoutine, Context)`. Same owner and reason as the
/// callback slot above — in an x86-64 guest process an APC routine may be the
/// guest's x86-64 code (a `QueueUserAPC` target, a `ReadFileEx` completion
/// routine). The hook runs those itself and never returns from them; it
/// returns only for a native routine, which the dispatcher then calls as
/// always. Exported as data (ntdll.spec).
#[no_mangle]
pub static mut WowX64UserApcHook: Option<
    unsafe extern "system" fn(NormalContext: u64, SystemArgument1: u64, SystemArgument2: u64, NormalRoutine: u64, Context: PCONTEXT),
> = None;

/// For `KiUserCallbackDispatcher` (dispatch.S), which the kernel enters to invoke a win32k user-mode
/// callback by table index: the function to call. It gets the index as a third argument, which only
/// `WowX64UserCallbackHook` looks at. The dispatcher makes the call itself, so that the function finds the registers
/// as the kernel set them.
#[no_mangle]
pub unsafe extern "system" fn KiUserCallbackRoutine(Index: ULONG) -> USER_CALL {
    if Index >= USER32_CALLBACK_COUNT {
        return no_such_callback;
    }
    if let Some(Hook) = *core::ptr::addr_of!(WowX64UserCallbackHook) {
        return Hook;
    }
    // PEB->KernelCallbackTable is an array of USER_CALL function pointers.
    let peb = (*NtCurrentTeb()).ProcessEnvironmentBlock as *const PEB;
    let KernelCallbackTable = (*peb).KernelCallbackTable as *const USER_CALL;
    *KernelCallbackTable.add(Index as usize)
}

extern "system" fn no_such_callback(_: *mut c_void, _: ULONG, _: ULONG) -> NTSTATUS {
    STATUS_INVALID_PARAMETER
}
