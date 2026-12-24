/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Test driver: a user-mode callback whose kernel stack has to grow with no page free
 */

#include <kmt_test.h>

#include "DrainPages.h"
#include "MmGrowStack.h"

static KMT_MESSAGE_HANDLER TestMessageHandler;

NTSTATUS
TestEntry(
    IN PDRIVER_OBJECT DriverObject,
    IN PCUNICODE_STRING RegistryPath,
    OUT PCWSTR *DeviceName,
    IN OUT INT *Flags)
{
    PAGED_CODE();

    UNREFERENCED_PARAMETER(DriverObject);
    UNREFERENCED_PARAMETER(RegistryPath);
    UNREFERENCED_PARAMETER(Flags);

    *DeviceName = L"MmGrowStack";
    KmtRegisterMessageHandler(0, NULL, TestMessageHandler);

    return STATUS_SUCCESS;
}

VOID
TestUnload(
    IN PDRIVER_OBJECT DriverObject)
{
    PAGED_CODE();

    UNREFERENCED_PARAMETER(DriverObject);
}

static
ULONG64
StackLimit(VOID)
{
    ULONG_PTR Low, High;

    IoGetStackLimits(&Low, &High);
    return Low;
}

/* Calls entry 0 of the caller's own callback table */
static
NTSTATUS
CallBack(VOID)
{
    PVOID Output;
    ULONG OutputLength;

    return KeUserModeCallback(0, NULL, 0, &Output, &OutputLength);
}

static
NTSTATUS
TestMessageHandler(
    IN PDEVICE_OBJECT DeviceObject,
    IN ULONG ControlCode,
    IN PVOID Buffer OPTIONAL,
    IN SIZE_T InLength,
    IN OUT PSIZE_T OutLength)
{
    PCALL_BACK_RESULT Result = Buffer;
    LARGE_INTEGER Timeout;
    ULONG Count = 0, Round;

    UNREFERENCED_PARAMETER(DeviceObject);

    if (ControlCode != IOCTL_CALL_BACK)
        return STATUS_NOT_SUPPORTED;
    if (InLength != sizeof(*Result) || *OutLength != sizeof(*Result))
        return STATUS_INVALID_PARAMETER;

    /* Only a window thread has a stack that can grow */
    Result->IsWindowThread = PsGetThreadWin32Thread(PsGetCurrentThread()) != NULL;
    if (!Result->IsWindowThread)
        return STATUS_SUCCESS;

    Result->LimitBefore = StackLimit();
    for (Round = 0; Round < OOM_DRAIN_ROUNDS; Round++)
    {
        Count = DrainPages(Count);
        Timeout.QuadPart = -50 * 10 * 1000; /* 50 ms */
        KeDelayExecutionThread(KernelMode, FALSE, &Timeout);
    }
    Count = DrainPages(Count);

    Result->StatusWithoutPages = CallBack();
    Result->LimitWithoutPages = StackLimit();

    GiveBackPages(0, Count);

    Result->StatusWithPages = CallBack();
    Result->LimitWithPages = StackLimit();
    return STATUS_SUCCESS;
}
