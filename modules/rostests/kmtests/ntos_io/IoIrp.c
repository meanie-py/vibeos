/*
 * PROJECT:         ReactOS kernel-mode tests
 * LICENSE:         LGPLv2+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Kernel-Mode Test Suite Io Regressions KM-Test (Irp)
 * PROGRAMMER:      Aleksey Bragin <aleksey@reactos.org>
 */
/* Based on code Copyright 2008 Etersoft (Alexander Morozov) */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

/* Two real NT frames with a private lower dispatch. No device is published.
 * The outer stop routine retains the allocation for inspection and release. */
static NTSTATUS NTAPI
StopAtTop(PDEVICE_OBJECT Device, PIRP Irp, PVOID Context)
{
    PULONG Calls = Context;
    ok_eq_pointer(Device, NULL);
    ok_eq_long(Irp->CurrentLocation, 3);
    ++*Calls;
    return STATUS_MORE_PROCESSING_REQUIRED;
}

static NTSTATUS NTAPI
CompleteLower(PDEVICE_OBJECT Device, PIRP Irp)
{
    PIO_STACK_LOCATION Frame = IoGetCurrentIrpStackLocation(Irp);
    BOOLEAN Pending = Frame->MinorFunction == 1;
    NTSTATUS Status = Pending ? STATUS_PENDING : STATUS_UNSUCCESSFUL;

    ok_eq_long(Irp->CurrentLocation, 1);
    ok_eq_pointer(Frame->DeviceObject, Device);
    ok_eq_hex(Frame->Flags, 0x40);
    ok_eq_hex(Frame->Control, SL_INVOKE_ON_SUCCESS | SL_INVOKE_ON_ERROR | SL_INVOKE_ON_CANCEL);
    ok(Frame->CompletionRoutine && Frame->CompletionRoutine != StopAtTop,
       "Expected a private completion routine\n");
    if (Pending)
        IoMarkIrpPending(Irp);

    /* Completion can win the race with a pending return. */
    Irp->IoStatus.Status = Pending ? STATUS_SUCCESS : Status;
    IoCompleteRequest(Irp, IO_NO_INCREMENT);
    return Status;
}

static VOID
TestSynchronousForward(BOOLEAN Pending)
{
    static DRIVER_OBJECT Driver;
    static DEVICE_OBJECT Device;
    PIO_STACK_LOCATION Top;
    ULONG Calls = 0;
    PIRP Irp = IoAllocateIrp(2, FALSE);

    ok(Irp != NULL, "Expected a two-frame IRP\n");
    if (!Irp)
        return;
    Driver.MajorFunction[IRP_MJ_FLUSH_BUFFERS] = CompleteLower;
    Device.DriverObject = &Driver;
    Device.StackSize = 1;
    IoSetNextIrpStackLocation(Irp);
    Top = IoGetCurrentIrpStackLocation(Irp);
    Top->MajorFunction = IRP_MJ_FLUSH_BUFFERS;
    Top->MinorFunction = Pending;
    Top->Flags = 0x40;
    Top->Control = SL_INVOKE_ON_SUCCESS | SL_INVOKE_ON_ERROR;
    Top->CompletionRoutine = StopAtTop;
    Top->Context = &Calls;

    ok(IoForwardIrpSynchronously(&Device, Irp), "Expected a lower call\n");
    ok_eq_long(Irp->CurrentLocation, 2);
    ok_eq_pointer(IoGetCurrentIrpStackLocation(Irp), Top);
    ok_eq_hex(Irp->IoStatus.Status, Pending ? STATUS_SUCCESS : STATUS_UNSUCCESSFUL);
    ok_eq_ulong(Calls, 0);
    ok_eq_pointer(Top->Context, &Calls);
    ok(Top->CompletionRoutine == StopAtTop, "Upper callback was lost\n");

    /* Resume exactly once, even after lower failure. */
    IoCompleteRequest(Irp, IO_NO_INCREMENT);
    ok_eq_ulong(Calls, 1);
    IoFreeIrp(Irp);
}

static VOID
TestNoSpareFrame(VOID)
{
    static DEVICE_OBJECT Device;
    PIRP Irp = IoAllocateIrp(1, FALSE);
    PIO_STACK_LOCATION Top;

    ok(Irp != NULL, "Expected a one-frame IRP\n");
    if (!Irp)
        return;
    IoSetNextIrpStackLocation(Irp);
    Top = IoGetCurrentIrpStackLocation(Irp);
    ok(!IoForwardIrpSynchronously(&Device, Irp), "No room for a lower frame\n");
    ok_eq_long(Irp->CurrentLocation, 1);
    ok_eq_pointer(IoGetCurrentIrpStackLocation(Irp), Top);
    IoFreeIrp(Irp);
}

START_TEST(IoIrp)
{
    USHORT size;
    IRP *iorp;

    // 1st test
    size = sizeof(IRP) + 5 * sizeof(IO_STACK_LOCATION);
    iorp = ExAllocatePool(NonPagedPool, size);

    if (NULL != iorp)
    {
        IoInitializeIrp(iorp, size, 5);

        ok(6 == iorp->Type, "Irp type should be 6, but got %d\n", iorp->Type);
        ok(iorp->Size == size, "Irp size should be %d, but got %d\n",
            iorp->Size, size);
        ok(5 == iorp->StackCount, "Irp StackCount should be 5, but got %d\n",
            iorp->StackCount);
        ok(6 == iorp->CurrentLocation, "Irp CurrentLocation should be 6, but got %d\n",
            iorp->CurrentLocation);
        ok(IsListEmpty(&iorp->ThreadListEntry), "IRP thread list is not empty\n");
        ok ((PIO_STACK_LOCATION)(iorp + 1) + 5 ==
            iorp->Tail.Overlay.CurrentStackLocation,
            "CurrentStackLocation mismatch\n");

        ExFreePool(iorp);
    }

    // 2nd test
    size = sizeof(IRP) + 2 * sizeof(IO_STACK_LOCATION);
    iorp = IoAllocateIrp(2, FALSE);

    if (NULL != iorp)
    {
        ok(6 == iorp->Type, "Irp type should be 6, but got %d\n", iorp->Type);
        ok(iorp->Size >= size,
            "Irp size should be more or equal to %d, but got %d\n",
            iorp->Size, size);
        ok(2 == iorp->StackCount, "Irp StackCount should be 2, but got %d\n",
            iorp->StackCount);
        ok(3 == iorp->CurrentLocation, "Irp CurrentLocation should be 3, but got %d\n",
            iorp->CurrentLocation);
        ok(IsListEmpty(&iorp->ThreadListEntry), "IRP thread list is not empty\n");
        ok ((PIO_STACK_LOCATION)(iorp + 1) + 2 ==
            iorp->Tail.Overlay.CurrentStackLocation,
            "CurrentStackLocation mismatch\n");
        ok((IRP_ALLOCATED_FIXED_SIZE & iorp->AllocationFlags),
            "IRP Allocation flags lack fixed size attribute\n");
        ok(!(IRP_LOOKASIDE_ALLOCATION & iorp->AllocationFlags),
            "IRP Allocation flags should not have lookaside allocation\n");

        IoFreeIrp(iorp);
    }

    // 3rd test
    size = sizeof(IRP) + 2 * sizeof(IO_STACK_LOCATION);
    iorp = IoAllocateIrp(2, TRUE);

    if (NULL != iorp)
    {
        ok(6 == iorp->Type, "Irp type should be 6, but got %d\n", iorp->Type);
        ok(iorp->Size >= size,
            "Irp size should be more or equal to %d, but got %d\n",
            iorp->Size, size);
        ok(2 == iorp->StackCount, "Irp StackCount should be 2, but got %d\n",
            iorp->StackCount);
        ok(3 == iorp->CurrentLocation, "Irp CurrentLocation should be 3, but got %d\n",
            iorp->CurrentLocation);
        ok(IsListEmpty(&iorp->ThreadListEntry), "IRP thread list is not empty\n");
        ok ((PIO_STACK_LOCATION)(iorp + 1) + 2 ==
            iorp->Tail.Overlay.CurrentStackLocation,
            "CurrentStackLocation mismatch\n");
        ok((IRP_ALLOCATED_FIXED_SIZE & iorp->AllocationFlags),
            "IRP Allocation flags lack fixed size attribute\n");
        ok((IRP_LOOKASIDE_ALLOCATION & iorp->AllocationFlags),
            "IRP Allocation flags lack lookaside allocation\n");

        IoFreeIrp(iorp);
    }
    TestNoSpareFrame();
    TestSynchronousForward(FALSE);
    TestSynchronousForward(TRUE);
}
