/*
 * PROJECT:     ReactOS kernel mode tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     The cancelable IRP queue of ks.sys
 *
 * The requests belong to the test: their completion routine keeps the IRP, so it can count how
 * often each one is completed. The last part queues, takes and cancels requests from several
 * threads for a few seconds; run it with two processors or more.
 */

#include <kmt_test.h>
#include <windef.h>
#include <ks.h>

#define NDEBUG
#include <debug.h>

#define DEPTH           8
#define TAKERS          2
#define STORM_SECONDS   8
#define WAIT_SECONDS    60

typedef struct _REQUEST
{
    PIRP Irp;
    KEVENT Done;
    volatile LONG Completions;
} REQUEST, *PREQUEST;

static LIST_ENTRY Queue;
static KSPIN_LOCK QueueLock;
static REQUEST Requests[DEPTH];
static volatile LONG Stop, Live;
static volatile LONG Taken;
static KDPC LockDpc;
static volatile LONG DpcRuns, OwnCancels;

static ULONG Next(_Inout_ PULONG Seed)
{
    *Seed = *Seed * 1103515245 + 12345;
    return *Seed >> 8;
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
    return STATUS_MORE_PROCESSING_REQUIRED;     /* the IRP stays ours */
}

/* The request as a driver finds it in its dispatch routine. */
static
VOID
Prepare(
    _Inout_ PREQUEST Request)
{
    Request->Completions = 0;
    KeClearEvent(&Request->Done);
    IoReuseIrp(Request->Irp, STATUS_SUCCESS);
    IoSetCompletionRoutine(Request->Irp, RequestDone, Request, TRUE, TRUE, TRUE);
    IoSetNextIrpStackLocation(Request->Irp);
    IoGetCurrentIrpStackLocation(Request->Irp)->MajorFunction = IRP_MJ_DEVICE_CONTROL;
}

static
VOID
Add(
    _Inout_ PREQUEST Request,
    _In_opt_ PDRIVER_CANCEL Cancel)
{
    KsAddIrpToCancelableQueue(&Queue, &QueueLock, Request->Irp, KsListEntryTail, Cancel);
}

static
VOID
Fill(
    _In_ ULONG Count,
    _In_opt_ PDRIVER_CANCEL Cancel)
{
    ULONG i;

    for (i = 0; i < Count; i++)
    {
        Prepare(&Requests[i]);
        Add(&Requests[i], Cancel);
    }
}

static
VOID
Complete(
    _In_ PIRP Irp)
{
    Irp->IoStatus.Status = STATUS_SUCCESS;
    IoCompleteRequest(Irp, IO_NO_INCREMENT);
}

#define ok_completed(Request, ExpectedStatus) do                                \
{                                                                               \
    ok_eq_long((Request)->Completions, 1L);                                     \
    ok_eq_hex((Request)->Irp->IoStatus.Status, ExpectedStatus);                 \
} while (0)

#define ok_waiting(Request) ok_eq_long((Request)->Completions, 0L)

static
VOID
TestTake(
    _In_ KSIRP_REMOVAL_OPERATION Operation)
{
    BOOLEAN Removes = (Operation == KsAcquireAndRemove || Operation == KsAcquireAndRemoveOnlySingleItem);
    PIRP First, Last;
    ULONG i;

    trace("Operation %d\n", Operation);
    ok_eq_pointer(KsRemoveIrpFromCancelableQueue(&Queue, &QueueLock, KsListEntryHead, Operation), NULL);

    Fill(4, NULL);
    First = KsRemoveIrpFromCancelableQueue(&Queue, &QueueLock, KsListEntryHead, Operation);
    Last = KsRemoveIrpFromCancelableQueue(&Queue, &QueueLock, KsListEntryTail, Operation);
    ok_eq_pointer(First, Requests[0].Irp);
    ok_eq_pointer(Last, Requests[3].Irp);
    if (First != Requests[0].Irp || Last != Requests[3].Irp)
    {
        KsCancelIo(&Queue, &QueueLock);
        InitializeListHead(&Queue);
        return;
    }
    ok(Queue.Flink == &Requests[Removes ? 1 : 0].Irp->Tail.Overlay.ListEntry, "Wrong first entry\n");

    /* An acquired request is not cancelled, only marked. */
    ok_eq_bool(IoCancelIrp(First), FALSE);
    ok_waiting(&Requests[0]);
    if (Removes)
        Add(&Requests[0], NULL);
    else
        KsReleaseIrpOnCancelableQueue(First, NULL);
    ok_completed(&Requests[0], STATUS_CANCELLED);
    ok_irql(PASSIVE_LEVEL);

    if (!Removes)
        KsRemoveSpecificIrpFromCancelableQueue(Last);
    Complete(Last);
    ok_completed(&Requests[3], STATUS_SUCCESS);

    ok_eq_bool(IoCancelIrp(Requests[1].Irp), TRUE);
    ok_completed(&Requests[1], STATUS_CANCELLED);
    ok_irql(PASSIVE_LEVEL);
    ok_waiting(&Requests[2]);
    KsCancelIo(&Queue, &QueueLock);
    ok_completed(&Requests[2], STATUS_CANCELLED);
    ok_irql(PASSIVE_LEVEL);
    ok(IsListEmpty(&Queue), "The queue is not empty\n");
    for (i = 0; i < 4; i++)
        ok_eq_long(Requests[i].Completions, 1L);
    InitializeListHead(&Queue);
}

/* Takes the queue lock on the processor that runs the cancel routine. */
static KDEFERRED_ROUTINE LockDpcRoutine;
static
VOID
NTAPI
LockDpcRoutine(
    _In_ PKDPC Dpc,
    _In_opt_ PVOID Context,
    _In_opt_ PVOID Argument1,
    _In_opt_ PVOID Argument2)
{
    KeAcquireSpinLockAtDpcLevel(&QueueLock);
    DpcRuns++;
    KeReleaseSpinLockFromDpcLevel(&QueueLock);
}

static DRIVER_CANCEL CancelWithDpc;
static
VOID
NTAPI
CancelWithDpc(
    _Inout_ PDEVICE_OBJECT DeviceObject,
    _Inout_ PIRP Irp)
{
    KeSetTargetProcessorDpc(&LockDpc, (CCHAR)KeGetCurrentProcessorNumber());
    KeInsertQueueDpc(&LockDpc, NULL, NULL);
    KsCancelRoutine(DeviceObject, Irp);
}

/* With STATUS_CANCELLED set beforehand KsCancelRoutine leaves the completion to its caller. */
static DRIVER_CANCEL CancelAndComplete;
static
VOID
NTAPI
CancelAndComplete(
    _Inout_ PDEVICE_OBJECT DeviceObject,
    _Inout_ PIRP Irp)
{
    Irp->IoStatus.Status = STATUS_CANCELLED;
    KsCancelRoutine(DeviceObject, Irp);
    OwnCancels++;
    IoCompleteRequest(Irp, IO_NO_INCREMENT);
}

static
VOID
TestCancelRoutines(VOID)
{
    ULONG i;

    KeInitializeDpc(&LockDpc, LockDpcRoutine, NULL);
    DpcRuns = 0;
    for (i = 0; i < 100; i++)
    {
        Fill(1, CancelWithDpc);
        IoCancelIrp(Requests[0].Irp);
        KeFlushQueuedDpcs();
        if (Requests[0].Completions != 1)
            break;
    }
    ok_eq_ulong(i, 100UL);
    ok_eq_long(DpcRuns, 100L);

    OwnCancels = 0;
    Fill(4, CancelAndComplete);
    KsCancelIo(&Queue, &QueueLock);
    for (i = 0; i < 4; i++)
        ok_completed(&Requests[i], STATUS_CANCELLED);
    ok_eq_long(OwnCancels, 4L);
    ok_irql(PASSIVE_LEVEL);
    ok(IsListEmpty(&Queue), "The queue is not empty\n");
}

static
VOID
Pause(VOID)
{
    LARGE_INTEGER Gap;

    Gap.QuadPart = -10000;
    KeDelayExecutionThread(KernelMode, FALSE, &Gap);
}

/* Takes requests; completes them, or puts them back first. */
static
VOID
NTAPI
TakeThread(
    _In_ PVOID Context)
{
    ULONG Seed = 0x9E3779B9u * ((ULONG)(ULONG_PTR)Context + 1);

    while (!Stop)
    {
        ULONG Choice = Next(&Seed);
        KSLIST_ENTRY_LOCATION Location = (Choice & 1) ? KsListEntryHead : KsListEntryTail;
        BOOLEAN Removes = (Choice & 2) != 0;
        PIRP Irp = KsRemoveIrpFromCancelableQueue(&Queue, &QueueLock, Location,
                                                  Removes ? KsAcquireAndRemoveOnlySingleItem
                                                          : KsAcquireOnlySingleItem);

        if (Irp == NULL)
        {
            if (Choice % 64 == 0)
                Pause();
            continue;
        }
        InterlockedIncrement(&Taken);
        KeStallExecutionProcessor((Choice >> 4) % 4);
        if (Choice & 4)
        {
            if (Removes)
                KsAddIrpToCancelableQueue(&Queue, &QueueLock, Irp, Location, NULL);
            else
                KsReleaseIrpOnCancelableQueue(Irp, NULL);
            continue;
        }
        if (!Removes)
            KsRemoveSpecificIrpFromCancelableQueue(Irp);
        Complete(Irp);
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
        ULONG Choice = Next(&Seed);

        /* Live is 2 while the IRPs are used here. */
        if (InterlockedCompareExchange(&Live, 2, 1) == 1)
        {
            if (Choice % 16 == 0)
                KsCancelIo(&Queue, &QueueLock);
            else
                IoCancelIrp(Requests[(Choice >> 4) % DEPTH].Irp);
            InterlockedExchange(&Live, 1);
        }
        KeStallExecutionProcessor((Choice >> 8) % 8);
        if (Choice % 256 == 0)
            Pause();
    }
    PsTerminateSystemThread(STATUS_SUCCESS);
}

/* FALSE when a request was lost; then the IRPs stay allocated. */
static
BOOLEAN
TestStorm(VOID)
{
    PKTHREAD Threads[TAKERS + 1];
    ULONGLONG Deadline = KeQueryInterruptTime() + (ULONGLONG)STORM_SECONDS * 10 * 1000 * 1000;
    LONG Rounds = 0, Good = 0, Cancelled = 0, Wrong = 0, Lost = 0;
    LARGE_INTEGER Timeout;
    ULONG i;

    Stop = Live = Taken = 0;
    for (i = 0; i < TAKERS; i++)
        Threads[i] = KmtStartThread(TakeThread, (PVOID)(ULONG_PTR)i);
    Threads[TAKERS] = KmtStartThread(CancelThread, NULL);

    Timeout.QuadPart = -(LONGLONG)WAIT_SECONDS * 10 * 1000 * 1000;
    while (KeQueryInterruptTime() < Deadline && Wrong == 0 && Lost == 0)
    {
        for (i = 0; i < DEPTH; i++)
            Prepare(&Requests[i]);
        InterlockedExchange(&Live, 1);
        for (i = 0; i < DEPTH; i++)
            Add(&Requests[i], NULL);
        for (i = 0; i < DEPTH; i++)
        {
            if (KeWaitForSingleObject(&Requests[i].Done, Executive, KernelMode, FALSE, &Timeout) != STATUS_SUCCESS)
                Lost++;
        }
        while (InterlockedCompareExchange(&Live, 0, 1) != 1)
            YieldProcessor();
        for (i = 0; i < DEPTH; i++)
        {
            if (Requests[i].Completions != 1)
                Wrong++;
            else if (Requests[i].Irp->IoStatus.Status == STATUS_CANCELLED)
                Cancelled++;
            else
                Good++;
        }
        if (!IsListEmpty(&Queue))
            Wrong++;
        Rounds++;
    }
    InterlockedExchange(&Stop, 1);
    for (i = 0; i <= TAKERS; i++)
        KmtFinishThread(Threads[i], NULL);

    trace("%ld rounds: %ld taken, %ld completed, %ld cancelled, %ld wrong, %ld lost\n",
          Rounds, Taken, Good, Cancelled, Wrong, Lost);
    ok(Good > 0, "No request was completed\n");
    ok(Cancelled > 0, "No request was cancelled\n");
    ok_eq_long(Wrong, 0L);
    ok_eq_long(Lost, 0L);
    return Lost == 0;
}

START_TEST(KsCancelQueue)
{
    BOOLEAN Ready = TRUE, Free = TRUE;
    ULONG i;

    InitializeListHead(&Queue);
    KeInitializeSpinLock(&QueueLock);
    for (i = 0; i < DEPTH; i++)
    {
        KeInitializeEvent(&Requests[i].Done, NotificationEvent, FALSE);
        Requests[i].Irp = IoAllocateIrp(1, FALSE);
        if (Requests[i].Irp == NULL)
            Ready = FALSE;
    }

    if (!skip(Ready, "Out of memory\n"))
    {
        TestTake(KsAcquireOnly);
        TestTake(KsAcquireAndRemove);
        TestTake(KsAcquireOnlySingleItem);
        TestTake(KsAcquireAndRemoveOnlySingleItem);
        TestCancelRoutines();
        Free = TestStorm();
    }

    for (i = 0; i < DEPTH && Free; i++)
    {
        if (Requests[i].Irp != NULL)
            IoFreeIrp(Requests[i].Irp);
    }
}
