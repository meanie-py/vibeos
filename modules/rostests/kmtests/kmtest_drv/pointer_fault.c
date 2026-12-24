/*
 * PROJECT:         ReactOS kernel-mode tests
 * LICENSE:         LGPLv2+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Keep an export that Windows lacks out of kmtest_drv's import table
 */

#include <ntddk.h>

/* The Rust support code linked into this driver calls this on a failed pointer check. Our kernel exports
 * it, Windows doesn't, and one missing import keeps the whole driver from loading there. Returning means
 * that no handler took the fault: the caller then reports the failed check and bugchecks. */
VOID
__cdecl
RtlSehRaisePointerFault(
    _In_ NTSTATUS Code,
    _In_ PCSTR Report)
{
    UNREFERENCED_PARAMETER(Code);
    UNREFERENCED_PARAMETER(Report);
}
