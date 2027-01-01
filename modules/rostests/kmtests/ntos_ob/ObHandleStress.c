/*
 * PROJECT:     VibeOS kernel-mode tests
 * LICENSE:     LGPL-2.1-or-later (https://spdx.org/licenses/LGPL-2.1-or-later)
 * PURPOSE:     Many threads open and close handles in one handle table
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

#define THREAD_COUNT 12
#define HANDLE_COUNT 24
#define RUN_TIME (4 * 1000 * 10000LL)

typedef struct
{
    PKTHREAD Thread;
    ULONG Seed;
    ULONG Opened;
    ULONG OpenFailed;
    ULONG WrongObject;
    ULONG CloseFailed;
    ULONG Processors;
    LARGE_INTEGER FirstRun;
} WORKER;

static volatile LONG Stop;

static
ULONG
NextRandom(
    IN OUT PULONG Seed)
{
    *Seed = *Seed * 1103515245 + 12345;
    return *Seed >> 16;
}

/* Every handle has to lead to this thread's own event for as long as it is open. A handle that
 * the table gave out twice leads to another thread's event, or to nothing once that one closes it. */
static
VOID
NTAPI
OpenAndClose(
    IN PVOID Context)
{
    WORKER *Worker = Context;
    HANDLE Handles[HANDLE_COUNT] = { NULL };
    OBJECT_ATTRIBUTES Attributes;
    PVOID Own = NULL, Object;
    HANDLE First;
    NTSTATUS Status;
    ULONG i;

    KeQuerySystemTime(&Worker->FirstRun);
    InitializeObjectAttributes(&Attributes, NULL, OBJ_KERNEL_HANDLE, NULL, NULL);
    Status = ZwCreateEvent(&First, EVENT_ALL_ACCESS, &Attributes, NotificationEvent, FALSE);
    if (!NT_SUCCESS(Status))
    {
        Worker->OpenFailed++;
        return;
    }
    Status = ObReferenceObjectByHandle(First, 0, *ExEventObjectType, KernelMode, &Own, NULL);
    if (!NT_SUCCESS(Status))
    {
        Worker->WrongObject++;
        ZwClose(First);
        return;
    }

    while (!Stop)
    {
        Worker->Processors |= 1UL << KeGetCurrentProcessorNumber();
        i = NextRandom(&Worker->Seed) % HANDLE_COUNT;
        if (Handles[i] == NULL)
        {
            Status = ObOpenObjectByPointer(Own, OBJ_KERNEL_HANDLE, NULL, EVENT_ALL_ACCESS,
                                           *ExEventObjectType, KernelMode, &Handles[i]);
            if (NT_SUCCESS(Status))
            {
                Worker->Opened++;
            }
            else
            {
                Handles[i] = NULL;
                Worker->OpenFailed++;
            }
            continue;
        }

        Status = ObReferenceObjectByHandle(Handles[i], 0, NULL, KernelMode, &Object, NULL);
        if (NT_SUCCESS(Status))
            ObDereferenceObject(Object);
        if (!NT_SUCCESS(Status) || Object != Own)
        {
            /* It isn't ours to close */
            Worker->WrongObject++;
        }
        else if (!NT_SUCCESS(ZwClose(Handles[i])))
        {
            Worker->CloseFailed++;
        }
        Handles[i] = NULL;
    }

    for (i = 0; i < HANDLE_COUNT; i++)
    {
        if (Handles[i] != NULL && !NT_SUCCESS(ZwClose(Handles[i])))
            Worker->CloseFailed++;
    }
    ObDereferenceObject(Own);
    ZwClose(First);
}

START_TEST(ObHandleStress)
{
    static WORKER Workers[THREAD_COUNT];
    LARGE_INTEGER Delay, Start;
    ULONG Opened = 0, i;

    Stop = FALSE;
    RtlZeroMemory(Workers, sizeof(Workers));
    KeQuerySystemTime(&Start);
    for (i = 0; i < THREAD_COUNT; i++)
    {
        Workers[i].Seed = i * 7919 + 1;
        Workers[i].Thread = KmtStartThread(OpenAndClose, &Workers[i]);
    }

    Delay.QuadPart = -RUN_TIME;
    KeDelayExecutionThread(KernelMode, FALSE, &Delay);
    InterlockedExchange(&Stop, TRUE);

    for (i = 0; i < THREAD_COUNT; i++)
    {
        KmtFinishThread(Workers[i].Thread, NULL);
        ok_eq_ulong(Workers[i].OpenFailed, 0UL);
        ok_eq_ulong(Workers[i].WrongObject, 0UL);
        ok_eq_ulong(Workers[i].CloseFailed, 0UL);
        ok(Workers[i].Opened != 0, "Thread %lu opened nothing\n", i);
        trace("Thread %lu: %lu handles on processors %lx, first ran after %lu ms\n", i, Workers[i].Opened,
              Workers[i].Processors, (ULONG)((Workers[i].FirstRun.QuadPart - Start.QuadPart) / 10000));
        Opened += Workers[i].Opened;
    }
    trace("%lu handles opened by %d threads on %d processors\n", Opened, THREAD_COUNT,
          (INT)KeNumberProcessors);
}
