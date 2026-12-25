/*
 * PROJECT:         ReactOS kernel-mode tests
 * LICENSE:         LGPLv2+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Keep an export that Windows lacks out of kmtest_drv's import table
 */

#include <ntddk.h>

typedef VOID (__cdecl *PRTL_SEH_RAISE_POINTER_FAULT)(NTSTATUS Code, PCSTR Report);

/* The Rust support code linked into this driver calls this on a failed pointer check. Our kernel exports
 * it, Windows doesn't, and one missing import keeps the whole driver from loading there. So look the
 * kernel's own up. Returning means that no handler took the fault: the caller then reports the failed check
 * and bugchecks. */
VOID
__cdecl
RtlSehRaisePointerFault(
    _In_ NTSTATUS Code,
    _In_ PCSTR Report)
{
    UNICODE_STRING Name = RTL_CONSTANT_STRING(L"RtlSehRaisePointerFault");
    PRTL_SEH_RAISE_POINTER_FAULT Raise;

    /* The kernel's takes no fault up here either, and the lookup needs to wait. */
    if (KeGetCurrentIrql() >= DISPATCH_LEVEL)
        return;

    Raise = (PRTL_SEH_RAISE_POINTER_FAULT)MmGetSystemRoutineAddress(&Name);
    if (Raise)
        Raise(Code, Report);
    else
        DbgPrint("kmtest_drv: a pointer check failed, and this kernel has no RtlSehRaisePointerFault: %s\n", Report);
}
