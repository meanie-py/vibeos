/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Test driver: the TEB pointer of a process's last thread once its TEB is freed
 */

#include <kmt_test.h>

#include "PsExitTeb.h"

static KMT_MESSAGE_HANDLER TestMessageHandler;

static HANDLE WatchedProcess;
static LONG Exits;
static PVOID TebAtExit;

/* A process's exit is reported on its last thread. The kernel has freed that thread's TEB by then,
 * but still has the process's handles to close, whose delete routines may use NtCurrentTeb(). */
static
VOID
NTAPI
ProcessNotifyRoutine(
    IN HANDLE ParentId,
    IN HANDLE ProcessId,
    IN BOOLEAN Create)
{
    UNREFERENCED_PARAMETER(ParentId);

    if (Create || ProcessId != WatchedProcess)
        return;

    TebAtExit = NtCurrentTeb();
    InterlockedIncrement(&Exits);
}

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

    *DeviceName = L"PsExitTeb";
    KmtRegisterMessageHandler(0, NULL, TestMessageHandler);

    return PsSetCreateProcessNotifyRoutine(ProcessNotifyRoutine, FALSE);
}

VOID
TestUnload(
    IN PDRIVER_OBJECT DriverObject)
{
    PAGED_CODE();

    UNREFERENCED_PARAMETER(DriverObject);

    PsSetCreateProcessNotifyRoutine(ProcessNotifyRoutine, TRUE);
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
    PAGED_CODE();

    UNREFERENCED_PARAMETER(DeviceObject);
    UNREFERENCED_PARAMETER(OutLength);

    switch (ControlCode)
    {
        case IOCTL_WATCH_PROCESS:
            if (InLength != sizeof(ULONG))
                return STATUS_INVALID_PARAMETER;

            Exits = 0;
            TebAtExit = (PVOID)(ULONG_PTR)1;
            WatchedProcess = UlongToHandle(*(PULONG)Buffer);
            /* The caller still has its own TEB, so the pointer can be read here */
            ok(NtCurrentTeb() != NULL, "No TEB in a live thread\n");
            return STATUS_SUCCESS;

        case IOCTL_CHECK_EXIT:
            ok_eq_long(Exits, 1L);
            ok_eq_pointer(TebAtExit, NULL);
            WatchedProcess = NULL;
            return STATUS_SUCCESS;

        default:
            return STATUS_NOT_SUPPORTED;
    }
}
