/*
 * PROJECT:     ReactOS kernel mode tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     SMP stress for the PnP event queue: kernel inserts racing umpnpmgr's removes
 *
 * Every IoSetDevicePropertyData on a started devnode queues a DevicePropertyChangeEvent
 * (IopQueueDevicePropertyChangeEvent), and umpnpmgr's event thread removes each one through
 * NtPlugPlayControl(PlugPlayControlUserResponse). Before the queue had a lock, an insert racing
 * the removal of the last entry could leave head.Flink at the new entry and head.Blink at the
 * head, so the next removal freed the list head itself: arm64 --smp 2 BUGCHECK 0x19
 * BAD_POOL_HEADER P1=8, with P4 in the page of ntoskrnl .data that holds the head (the reading;
 * never reproduced). This test drives inserts from every CPU at once for a fixed time.
 * MEASURED 2026-12-04: with the lock compiled out it did NOT crash, in ~2.8M events over 8 arm64
 * boots at --smp 2 and 4 (MTTCG). So it is a soak for the queue, not yet a reproducer. A
 * likely reason: the producers outrun umpnpmgr, so the queue never runs empty and the
 * empty-queue window stays closed. The paced variant (IoPnpEventStormPaced: one insert per
 * producer per jittered gap, which the timer floors to ~10 ms, so the queue drains between
 * inserts) was null as well: ~96K paced events over 8 rounds. Both are soaks, not
 * reproducers. They are not in the conformance sweep lists. Run them with the
 * kmtest-pnpstorm payload.
 */

#include <kmt_test.h>
#include <devpkey.h>

#define NDEBUG
#include <debug.h>

/* Seconds of storm per run. The kmtest sweep caps one test at 180 s. */
#define STORM_SECONDS 60

static const DEVPROPKEY StormKey =
    { { 0x5F1E3C8A, 0x7D2B, 0x4E61, { 0x9A, 0x0C, 0x3B, 0x8D, 0x4F, 0x2E, 0x6A, 0x18 } }, 2 };

static const GUID StormDiskInterface   = { 0x53F56307, 0xB6BF, 0x11D0, { 0x94, 0xF2, 0x00, 0xA0, 0xC9, 0x1E, 0xFB, 0x8B } };
static const GUID StormCdromInterface  = { 0x53F56308, 0xB6BF, 0x11D0, { 0x94, 0xF2, 0x00, 0xA0, 0xC9, 0x1E, 0xFB, 0x8B } };
static const GUID StormVolumeInterface = { 0x53F5630D, 0xB6BF, 0x11D0, { 0x94, 0xF2, 0x00, 0xA0, 0xC9, 0x1E, 0xFB, 0x8B } };

static const GUID* StormClasses[] =
{
    &StormDiskInterface,
    &StormCdromInterface,
    &StormVolumeInterface,
};

#define STORM_MAX_THREADS 64

typedef struct _STORM_WORKER
{
    PDEVICE_OBJECT Pdo;
    ULONG Cpu;
    ULONGLONG Deadline;
    volatile LONG Sets;
    volatile LONG Failures;
    NTSTATUS LastFailure;
    BOOLEAN Paced;
} STORM_WORKER, *PSTORM_WORKER;

/* The base (PDO) of the first openable disk, cdrom or volume interface, referenced. */
static
PDEVICE_OBJECT
StormFindPdo(VOID)
{
    PZZWSTR SymbolicLinkList;
    PWSTR SymbolicLink;
    UNICODE_STRING Link;
    PDEVICE_OBJECT TopDevice, Pdo;
    PFILE_OBJECT FileObject;
    ULONG i;
    NTSTATUS Status;

    for (i = 0; i < RTL_NUMBER_OF(StormClasses); i++)
    {
        Status = IoGetDeviceInterfaces(StormClasses[i], NULL, 0, &SymbolicLinkList);
        if (!NT_SUCCESS(Status))
            continue;

        for (SymbolicLink = SymbolicLinkList;
             *SymbolicLink != UNICODE_NULL;
             SymbolicLink += wcslen(SymbolicLink) + 1)
        {
            RtlInitUnicodeString(&Link, SymbolicLink);
            Status = IoGetDeviceObjectPointer(&Link, FILE_READ_ATTRIBUTES, &FileObject, &TopDevice);
            if (!NT_SUCCESS(Status))
                continue;

            Pdo = IoGetDeviceAttachmentBaseRef(TopDevice);
            ObDereferenceObject(FileObject);
            ExFreePool(SymbolicLinkList);
            return Pdo;
        }

        ExFreePool(SymbolicLinkList);
    }

    return NULL;
}

static
VOID
NTAPI
StormThread(
    _In_ PVOID Context)
{
    PSTORM_WORKER Worker = Context;
    ULONG Value = Worker->Cpu << 24;
    ULONG Seed = 0x9E3779B9u ^ (Worker->Cpu * 0x85EBCA6Bu) ^ (ULONG)KeQueryInterruptTime();
    NTSTATUS Status;

    KeSetSystemAffinityThread((KAFFINITY)1 << Worker->Cpu);

    while (KeQueryInterruptTime() < Worker->Deadline)
    {
        Value++;
        Status = IoSetDevicePropertyData(Worker->Pdo, &StormKey, 0, 0,
                                         DEVPROP_TYPE_UINT32, sizeof(Value), &Value);
        if (NT_SUCCESS(Status))
        {
            InterlockedIncrement(&Worker->Sets);
        }
        else
        {
            Worker->LastFailure = Status;
            InterlockedIncrement(&Worker->Failures);
        }

        if (Worker->Paced)
        {
            /* Let umpnpmgr drain the queue to empty, then land the next insert at a jittered
               point, so inserts keep meeting the removal of the LAST entry (the window). */
            LARGE_INTEGER Gap;
            Seed = Seed * 1103515245 + 12345;
            Gap.QuadPart = -(LONGLONG)(10000 * (1 + (Seed >> 16) % 3));
            KeDelayExecutionThread(KernelMode, FALSE, &Gap);
            KeStallExecutionProcessor((Seed >> 8) % 1000);
        }
    }

    KeRevertToUserAffinityThread();
    PsTerminateSystemThread(STATUS_SUCCESS);
}

static
VOID
StormRun(
    _In_ BOOLEAN Paced)
{
    static STORM_WORKER Workers[STORM_MAX_THREADS];
    PVOID Threads[STORM_MAX_THREADS];
    HANDLE ThreadHandle;
    PDEVICE_OBJECT Pdo;
    ULONG Cpus, i, Started = 0;
    ULONGLONG Deadline;
    LONG Sets = 0, Failures = 0;
    NTSTATUS Status;

    Pdo = StormFindPdo();
    if (skip(Pdo != NULL, "No disk, cdrom or volume interface to set properties on\n"))
        return;

    Cpus = (ULONG)KeNumberProcessors;
    if (Cpus > STORM_MAX_THREADS)
        Cpus = STORM_MAX_THREADS;
    trace("PnP event storm%s: %lu CPU(s), %u s\n", Paced ? " (paced)" : "", Cpus, STORM_SECONDS);
    if (Cpus < 2)
        trace("Only one CPU: the insert/remove race needs two, so this run proves nothing\n");

    Deadline = KeQueryInterruptTime() + (ULONGLONG)STORM_SECONDS * 10 * 1000 * 1000;
    for (i = 0; i < Cpus; i++)
    {
        Workers[i].Pdo = Pdo;
        Workers[i].Cpu = i;
        Workers[i].Deadline = Deadline;
        Workers[i].Sets = 0;
        Workers[i].Failures = 0;
        Workers[i].LastFailure = STATUS_SUCCESS;
        Workers[i].Paced = Paced;

        Status = PsCreateSystemThread(&ThreadHandle, THREAD_ALL_ACCESS, NULL, NULL, NULL,
                                      StormThread, &Workers[i]);
        ok_eq_hex(Status, STATUS_SUCCESS);
        if (!NT_SUCCESS(Status))
            break;

        Status = ObReferenceObjectByHandle(ThreadHandle, SYNCHRONIZE, *PsThreadType, KernelMode,
                                           &Threads[Started], NULL);
        ok_eq_hex(Status, STATUS_SUCCESS);
        ZwClose(ThreadHandle);
        if (!NT_SUCCESS(Status))
            break;
        Started++;
    }

    for (i = 0; i < Started; i++)
    {
        Status = KeWaitForSingleObject(Threads[i], Executive, KernelMode, FALSE, NULL);
        ok_eq_hex(Status, STATUS_SUCCESS);
        ObDereferenceObject(Threads[i]);
        Sets += Workers[i].Sets;
        Failures += Workers[i].Failures;
        trace("CPU %lu: %ld sets, %ld failures (last 0x%08lx)\n",
              i, Workers[i].Sets, Workers[i].Failures, Workers[i].LastFailure);
    }

    ok(Sets > 0, "No property set succeeded, so no event was queued\n");
    ok_eq_long(Failures, 0L);
    trace("PnP event storm: %ld events queued in %u s\n", Sets, STORM_SECONDS);

    ObDereferenceObject(Pdo);
}

START_TEST(IoPnpEventStorm)
{
    StormRun(FALSE);
}

/* One event per producer per jittered 1-3 ms gap: the queue drains to empty between inserts. */
START_TEST(IoPnpEventStormPaced)
{
    StormRun(TRUE);
}
