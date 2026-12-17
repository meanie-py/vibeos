/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later
 * PURPOSE:     Check delivery through the I/O manager's periodic timer DPC.
 */

#include <kmt_test.h>

typedef struct _TIMER_OBSERVATION
{
    KEVENT Tick;
    PDEVICE_OBJECT SeenDevice;
    KIRQL Level;
} TIMER_OBSERVATION, *PTIMER_OBSERVATION;

static VOID NTAPI
ObserveTick(PDEVICE_OBJECT Device, PVOID Context)
{
    PTIMER_OBSERVATION Observation = Context;

    /* Keep the callout nonpageable and report from the waiting thread. */
    Observation->SeenDevice = Device;
    Observation->Level = KeGetCurrentIrql();
    KeSetEvent(&Observation->Tick, IO_NO_INCREMENT, FALSE);
}

START_TEST(IoTimer)
{
    NTSTATUS Status;
    PDEVICE_OBJECT Device;
    PTIMER_OBSERVATION Observation;
    LARGE_INTEGER Timeout;

    Status = IoCreateDevice(KmtDriverObject, sizeof(TIMER_OBSERVATION), NULL,
                            FILE_DEVICE_UNKNOWN, 0, FALSE, &Device);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (!NT_SUCCESS(Status))
        return;

    Observation = Device->DeviceExtension;
    KeInitializeEvent(&Observation->Tick, NotificationEvent, FALSE);
    Status = IoInitializeTimer(Device, ObserveTick, Observation);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (NT_SUCCESS(Status))
    {
        Device->Flags &= ~DO_DEVICE_INITIALIZING;
        IoStartTimer(Device);
        IoStartTimer(Device);
        Timeout.QuadPart = -5LL * 1000 * 1000 * 10;
        Status = KeWaitForSingleObject(&Observation->Tick, Executive, KernelMode, FALSE, &Timeout);
        IoStopTimer(Device);
        IoStopTimer(Device);
        ok_eq_hex(Status, STATUS_SUCCESS);
        ok_eq_pointer(Observation->SeenDevice, Device);
        ok_eq_ulong(Observation->Level, DISPATCH_LEVEL);

        /* A stopped timer must stay silent past the next one-second tick. */
        KeClearEvent(&Observation->Tick);
        Timeout.QuadPart = -1500LL * 10000;
        Status = KeWaitForSingleObject(&Observation->Tick, Executive, KernelMode, FALSE, &Timeout);
        ok_eq_hex(Status, STATUS_TIMEOUT);
    }
    IoDeleteDevice(Device);
}
