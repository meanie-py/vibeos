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

/* A callback needs 48 KB of stack below its caller. win32k's callbacks while it sets up a
 * window thread have grown the stack that far on amd64, so 24 KB further down it has to grow
 * again. On the others the whole stack is there from the start, and has no 24 KB to spare. */
#ifdef _M_AMD64
#define LEVELS 12
#else
#define LEVELS 0
#endif

/* Calls entry 0 of the caller's own callback table, Levels * 2 KB further down the stack */
static
DECLSPEC_NOINLINE
NTSTATUS
CallBack(
    _In_ ULONG Levels)
{
    volatile UCHAR Frame[2048];
    PVOID Output;
    ULONG OutputLength;
    NTSTATUS Status;

    Frame[0] = (UCHAR)Levels;
    if (Levels != 0)
        Status = CallBack(Levels - 1);
    else
        Status = KeUserModeCallback(0, NULL, 0, &Output, &OutputLength);
    /* Keeps the frame until the call is back */
    return Frame[0] == (UCHAR)Levels ? Status : STATUS_STACK_BUFFER_OVERRUN;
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

    Result->StatusWithoutPages = CallBack(LEVELS);
    Result->LimitWithoutPages = StackLimit();

    GiveBackPages(0, Count);

    Result->StatusWithPages = CallBack(LEVELS);
    Result->LimitWithPages = StackLimit();
    return STATUS_SUCCESS;
}
