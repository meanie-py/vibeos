//! A failed Rust pointer check, given to the exception handler that covers it.
//!
//! With `debug-assertions` rustc tests a pointer before `*p` and panics if it is NULL or
//! misaligned. The C faults on the access instead, and a `__try` around it handles that.
//! panic-common calls here first, so the check ends the same way.
use ntkrnl_sys::base::{DISPATCH_LEVEL, NTSTATUS};
use ntkrnl_sys::constants::STATUS_ACCESS_VIOLATION;
use ntkrnl_sys::ddk::{RtlDispatchException, CONTEXT, EXCEPTION_RECORD};

extern "system" {
    fn RtlCaptureContext(ContextRecord: *mut CONTEXT);
}
extern "C" {
    fn DbgPrint(fmt: *const u8, ...) -> u32;
}

const EXCEPTION_NONCONTINUABLE: u32 = 1;

/// Print `report` (NUL-terminated), then search the stack for a handler that takes `code`. If one
/// does, this never returns: the stack unwinds to it, running each `__finally` on the way. Returns
/// if none does, or at DISPATCH_LEVEL and above, where the C could not have caught it either; the
/// caller then bugchecks with the panic's own message.
///
/// The search is the real one, run once, so no filter runs twice. The report comes first because
/// a caught fault leaves nobody here to print it.
#[no_mangle]
#[inline(never)]
pub unsafe extern "C" fn RtlSehRaisePointerFault(code: NTSTATUS, report: *const u8) {
    if ntkrnl_sys::ke::KeGetCurrentIrql() >= DISPATCH_LEVEL {
        return;
    }
    DbgPrint(b"%s\0".as_ptr(), report);

    let mut context: CONTEXT = core::mem::zeroed();
    RtlCaptureContext(&mut context);
    let mut record: EXCEPTION_RECORD = core::mem::zeroed();
    record.ExceptionCode = code as _;
    // No handler may resume: there is no instruction to retry.
    record.ExceptionFlags = EXCEPTION_NONCONTINUABLE as _;
    #[cfg(target_arch = "x86_64")]
    {
        record.ExceptionAddress = context.Rip as _;
    }
    #[cfg(target_arch = "aarch64")]
    {
        record.ExceptionAddress = context.Pc as _;
    }
    if code == STATUS_ACCESS_VIOLATION {
        // A read of address 0. The check does not say whether the access was a write.
        record.NumberParameters = 2;
    }
    RtlDispatchException(&mut record, &mut context);
}
