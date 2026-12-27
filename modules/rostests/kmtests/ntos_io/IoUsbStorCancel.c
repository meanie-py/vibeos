/*
 * PROJECT:     ReactOS kernel mode tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     Cancelling requests that wait in usbstor's queue
 *
 * classpnp sends requests of its own to the port driver and does not pass a cancel on, so no
 * program reaches usbstor's cancel routines. This test sends READ(10) requests to the usb-storage
 * disk's PDO itself, from two threads, and cancels some of them from a third at any moment. Each
 * request has to be completed exactly once, with its data or as cancelled, and the disk has to
 * answer afterwards. It reads only. The kmtest-usbcancel payload runs it.
 */

#include <kmt_test.h>
#include <ntddstor.h>
#include <srb.h>
#include <scsi.h>

#define NDEBUG
#include <debug.h>

#define CANCEL_SECONDS  30
#define WAIT_SECONDS    120     /* a request that is lost never comes back */
#define SENDERS         2
#define DEPTH           8
#define SECTORS         8
#define BYTES           (SECTORS * 512)
#define TAG             'CsUK'

typedef struct _REQUEST
{
    PIRP Irp;
    PMDL Mdl;
    PUCHAR Buffer;
    SCSI_REQUEST_BLOCK Srb;
    KEVENT Done;
    volatile LONG Completions;
} REQUEST, *PREQUEST;

typedef struct _SENDER
{
    PDEVICE_OBJECT Pdo;
    ULONG Seed;
    ULONGLONG Deadline;
    REQUEST Requests[DEPTH];
    volatile LONG Live;         /* the requests may be cancelled */
    LONG Good, Cancelled, Failed, Twice, Lost;
    NTSTATUS LastFailure;
} SENDER, *PSENDER;

static SENDER Senders[SENDERS];
static volatile LONG Stop;

static ULONG Next(_Inout_ PULONG Seed)
{
    *Seed = *Seed * 1103515245 + 12345;
    return *Seed >> 8;
}

/* The base (usbstor's PDO) of the first USB disk, referenced. */
static
PDEVICE_OBJECT
FindUsbDisk(VOID)
{
    ULONG i;

    for (i = 0; i < 16; i++)
    {
        STORAGE_PROPERTY_QUERY Query = { StorageDeviceProperty, PropertyStandardQuery };
        static ULONGLONG Out[64];
        WCHAR Buffer[48];
        UNICODE_STRING Name;
        PFILE_OBJECT FileObject;
        PDEVICE_OBJECT Top, Pdo = NULL;
        IO_STATUS_BLOCK IoStatus;
        KEVENT Event;
        PIRP Irp;
        NTSTATUS Status;

        RtlStringCbPrintfW(Buffer, sizeof(Buffer), L"\\Device\\Harddisk%lu\\Partition0", i);
        RtlInitUnicodeString(&Name, Buffer);
        Status = IoGetDeviceObjectPointer(&Name, FILE_READ_ATTRIBUTES, &FileObject, &Top);
        if (!NT_SUCCESS(Status))
            continue;

        KeInitializeEvent(&Event, NotificationEvent, FALSE);
        Irp = IoBuildDeviceIoControlRequest(IOCTL_STORAGE_QUERY_PROPERTY, Top, &Query, sizeof(Query),
                                            Out, sizeof(Out), FALSE, &Event, &IoStatus);
        if (Irp != NULL)
        {
            Status = IoCallDriver(Top, Irp);
            if (Status == STATUS_PENDING)
            {
                KeWaitForSingleObject(&Event, Executive, KernelMode, FALSE, NULL);
                Status = IoStatus.Status;
            }
            if (NT_SUCCESS(Status) && ((PSTORAGE_DEVICE_DESCRIPTOR)Out)->BusType == BusTypeUsb)
                Pdo = IoGetDeviceAttachmentBaseRef(Top);
        }
        ObDereferenceObject(FileObject);
        if (Pdo != NULL)
        {
            trace("%wZ is a USB disk\n", &Name);
            return Pdo;
        }
    }
    return NULL;
}

static IO_COMPLETION_ROUTINE RequestDone;
static
NTSTATUS
NTAPI
RequestDone(
    _In_ PDEVICE_OBJECT DeviceObject,
    _In_ PIRP Irp,
    _In_opt_ PVOID Context)
{
    PREQUEST Request = Context;

    UNREFERENCED_PARAMETER(DeviceObject);
    UNREFERENCED_PARAMETER(Irp);
    InterlockedIncrement(&Request->Completions);
    KeSetEvent(&Request->Done, IO_NO_INCREMENT, FALSE);
    return STATUS_MORE_PROCESSING_REQUIRED;     /* the IRP stays ours: a late cancel finds it */
}

static
VOID
Prepare(
    _In_ PDEVICE_OBJECT Pdo,
    _Inout_ PREQUEST Request,
    _In_ ULONG Sector)
{
    PIO_STACK_LOCATION Stack;
    PCDB Cdb = (PCDB)Request->Srb.Cdb;

    RtlFillMemory(Request->Buffer, BYTES, 0xA5);
    Request->Completions = 0;
    KeClearEvent(&Request->Done);

    RtlZeroMemory(&Request->Srb, sizeof(Request->Srb));
    Request->Srb.Length = sizeof(Request->Srb);
    Request->Srb.Function = SRB_FUNCTION_EXECUTE_SCSI;
    Request->Srb.SrbFlags = SRB_FLAGS_DATA_IN | SRB_FLAGS_DISABLE_AUTOSENSE;
    Request->Srb.CdbLength = 10;
    Request->Srb.TimeOutValue = 60;
    Request->Srb.QueueSortKey = Sector;
    Request->Srb.DataTransferLength = BYTES;
    Request->Srb.DataBuffer = MmGetMdlVirtualAddress(Request->Mdl);
    Request->Srb.OriginalRequest = Request->Irp;
    Cdb->CDB10.OperationCode = SCSIOP_READ;
    Cdb->CDB10.LogicalBlockByte0 = (UCHAR)(Sector >> 24);
    Cdb->CDB10.LogicalBlockByte1 = (UCHAR)(Sector >> 16);
    Cdb->CDB10.LogicalBlockByte2 = (UCHAR)(Sector >> 8);
    Cdb->CDB10.LogicalBlockByte3 = (UCHAR)Sector;
    Cdb->CDB10.TransferBlocksLsb = SECTORS;

    IoReuseIrp(Request->Irp, STATUS_NOT_SUPPORTED);
    Request->Irp->MdlAddress = Request->Mdl;
    Stack = IoGetNextIrpStackLocation(Request->Irp);
    Stack->MajorFunction = IRP_MJ_SCSI;
    Stack->Parameters.Scsi.Srb = &Request->Srb;
    IoSetCompletionRoutine(Request->Irp, RequestDone, Request, TRUE, TRUE, TRUE);
    UNREFERENCED_PARAMETER(Pdo);
}

static
BOOLEAN
WaitDone(
    _In_ PREQUEST Request)
{
    LARGE_INTEGER Timeout;

    Timeout.QuadPart = -(LONGLONG)WAIT_SECONDS * 10 * 1000 * 1000;
    return KeWaitForSingleObject(&Request->Done, Executive, KernelMode, FALSE, &Timeout) == STATUS_SUCCESS;
}

static
VOID
NTAPI
SendThread(
    _In_ PVOID Context)
{
    PSENDER Sender = Context;
    ULONG i;

    while (KeQueryInterruptTime() < Sender->Deadline && Sender->Lost == 0)
    {
        for (i = 0; i < DEPTH; i++)
            Prepare(Sender->Pdo, &Sender->Requests[i], Next(&Sender->Seed) % 60000);
        InterlockedExchange(&Sender->Live, 1);
        for (i = 0; i < DEPTH; i++)
            IoCallDriver(Sender->Pdo, Sender->Requests[i].Irp);
        for (i = 0; i < DEPTH; i++)
        {
            if (!WaitDone(&Sender->Requests[i]))
                Sender->Lost++;
        }
        /* The canceller takes Live to 2 while it uses the IRPs. */
        while (InterlockedCompareExchange(&Sender->Live, 0, 1) != 1)
            YieldProcessor();

        for (i = 0; i < DEPTH && Sender->Lost == 0; i++)
        {
            PREQUEST Request = &Sender->Requests[i];
            NTSTATUS Status = Request->Irp->IoStatus.Status;

            if (Request->Completions != 1)
                Sender->Twice++;
            if (Status == STATUS_CANCELLED)
                Sender->Cancelled++;
            else if (NT_SUCCESS(Status) && Request->Irp->IoStatus.Information == BYTES)
                Sender->Good++;
            else
            {
                Sender->Failed++;
                Sender->LastFailure = Status;
            }
        }
    }
    PsTerminateSystemThread(STATUS_SUCCESS);
}

static
VOID
NTAPI
CancelThread(
    _In_ PVOID Context)
{
    ULONG Seed = 4711;

    UNREFERENCED_PARAMETER(Context);
    while (!Stop)
    {
        PSENDER Sender = &Senders[Next(&Seed) % SENDERS];

        if (InterlockedCompareExchange(&Sender->Live, 2, 1) == 1)
        {
            IoCancelIrp(Sender->Requests[Next(&Seed) % DEPTH].Irp);
            InterlockedExchange(&Sender->Live, 1);
        }
        KeStallExecutionProcessor(Next(&Seed) % 200);
        if (Next(&Seed) % 64 == 0)
        {
            LARGE_INTEGER Gap;
            Gap.QuadPart = -10000;
            KeDelayExecutionThread(KernelMode, FALSE, &Gap);
        }
    }
    PsTerminateSystemThread(STATUS_SUCCESS);
}

static
PVOID
StartThread(
    _In_ PKSTART_ROUTINE Routine,
    _In_ PVOID Context)
{
    HANDLE Handle;
    PVOID Thread = NULL;
    NTSTATUS Status;

    Status = PsCreateSystemThread(&Handle, THREAD_ALL_ACCESS, NULL, NULL, NULL, Routine, Context);
    ok_eq_hex(Status, STATUS_SUCCESS);
    if (!NT_SUCCESS(Status))
        return NULL;
    Status = ObReferenceObjectByHandle(Handle, SYNCHRONIZE, *PsThreadType, KernelMode, &Thread, NULL);
    ok_eq_hex(Status, STATUS_SUCCESS);
    ZwClose(Handle);
    return Thread;
}

static
VOID
JoinThread(
    _In_opt_ PVOID Thread)
{
    if (Thread == NULL)
        return;
    KeWaitForSingleObject(Thread, Executive, KernelMode, FALSE, NULL);
    ObDereferenceObject(Thread);
}

START_TEST(IoUsbStorCancel)
{
    PDEVICE_OBJECT Pdo = FindUsbDisk();
    PVOID Threads[SENDERS + 1] = { NULL };
    BOOLEAN Ready = TRUE, Lost = FALSE;
    LONG Cancelled = 0;
    ULONG s, i;

    if (skip(Pdo != NULL, "No USB disk\n"))
        return;

    RtlZeroMemory(Senders, sizeof(Senders));
    Stop = 0;
    for (s = 0; s < SENDERS; s++)
    {
        Senders[s].Pdo = Pdo;
        Senders[s].Seed = 0x9E3779B9u * (s + 1);
        for (i = 0; i < DEPTH; i++)
        {
            PREQUEST Request = &Senders[s].Requests[i];

            KeInitializeEvent(&Request->Done, NotificationEvent, FALSE);
            Request->Irp = IoAllocateIrp(Pdo->StackSize, FALSE);
            Request->Buffer = ExAllocatePoolWithTag(NonPagedPool, BYTES, TAG);
            if (Request->Buffer != NULL)
                Request->Mdl = IoAllocateMdl(Request->Buffer, BYTES, FALSE, FALSE, NULL);
            if (Request->Mdl != NULL)
                MmBuildMdlForNonPagedPool(Request->Mdl);
            if (Request->Irp == NULL || Request->Mdl == NULL)
                Ready = FALSE;
        }
    }

    if (!skip(Ready, "Out of memory\n"))
    {
        for (s = 0; s < SENDERS; s++)
        {
            Senders[s].Deadline = KeQueryInterruptTime() + (ULONGLONG)CANCEL_SECONDS * 10 * 1000 * 1000;
            Threads[s] = StartThread(SendThread, &Senders[s]);
        }
        Threads[SENDERS] = StartThread(CancelThread, NULL);
        for (s = 0; s < SENDERS; s++)
            JoinThread(Threads[s]);
        InterlockedExchange(&Stop, 1);
        JoinThread(Threads[SENDERS]);

        for (s = 0; s < SENDERS; s++)
        {
            trace("sender %lu: %ld read, %ld cancelled, %ld failed (0x%lx), %ld completed more or less than once, %ld lost\n",
                  s, Senders[s].Good, Senders[s].Cancelled, Senders[s].Failed, Senders[s].LastFailure,
                  Senders[s].Twice, Senders[s].Lost);
            ok(Senders[s].Good > 0, "No request was read\n");
            ok_eq_long(Senders[s].Failed, 0L);
            ok_eq_long(Senders[s].Twice, 0L);
            ok_eq_long(Senders[s].Lost, 0L);
            Cancelled += Senders[s].Cancelled;
            if (Senders[s].Lost != 0)
                Lost = TRUE;
        }
        ok(Cancelled > 0, "No request was cancelled, so the cancel routines did not run\n");

        /* The queue still works: one request, not cancelled. */
        if (!Lost)
        {
            PREQUEST Request = &Senders[0].Requests[0];

            Prepare(Pdo, Request, 0);
            IoCallDriver(Pdo, Request->Irp);
            Lost = !WaitDone(Request);
            ok(!Lost, "The disk does not answer after the cancels\n");
            if (!Lost)
                ok_eq_hex(Request->Irp->IoStatus.Status, STATUS_SUCCESS);
        }
    }

    /* A lost request may still be written to: then everything stays allocated. */
    if (!Lost)
    {
        for (s = 0; s < SENDERS; s++)
        {
            for (i = 0; i < DEPTH; i++)
            {
                PREQUEST Request = &Senders[s].Requests[i];

                if (Request->Mdl != NULL)
                    IoFreeMdl(Request->Mdl);
                if (Request->Buffer != NULL)
                    ExFreePoolWithTag(Request->Buffer, TAG);
                if (Request->Irp != NULL)
                    IoFreeIrp(Request->Irp);
            }
        }
        ObDereferenceObject(Pdo);
    }
}
