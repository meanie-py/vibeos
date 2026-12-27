/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     A timer's DPC runs on its target processor, and not after cancel and flush
 */

#include <kmt_test.h>

typedef struct _TARGETED
{
    KTIMER Timer;
    KDPC Dpc;
    volatile LONG Runs;
    volatile LONG WrongProcessor;
    ULONG Processor;
} TARGETED, *PTARGETED;

static KDEFERRED_ROUTINE TargetedDpc;
static
VOID
NTAPI
TargetedDpc(
    _In_ PRKDPC Dpc,
    _In_opt_ PVOID DeferredContext,
    _In_opt_ PVOID SystemArgument1,
    _In_opt_ PVOID SystemArgument2)
{
    PTARGETED Targeted = DeferredContext;

    UNREFERENCED_PARAMETER(Dpc);
    UNREFERENCED_PARAMETER(SystemArgument1);
    UNREFERENCED_PARAMETER(SystemArgument2);

    if (KeGetCurrentProcessorNumber() != Targeted->Processor)
        InterlockedIncrement(&Targeted->WrongProcessor);
    /* Long enough for the flush below to meet it */
    KeStallExecutionProcessor(200);
    InterlockedIncrement(&Targeted->Runs);
}

/*
 * A timer's DPC runs on the processor it was given, whichever one handles the timer. And once the
 * timer is cancelled and the DPCs are flushed, the DPC has either finished or never runs.
 */
static
VOID
TestTimerDpcProcessor(
    _In_ ULONG Processor)
{
    PTARGETED Targeted;
    LARGE_INTEGER DueTime;
    ULONG i, Expired = 0, Late = 0;
    LONG Before;

    Targeted = ExAllocatePoolWithTag(NonPagedPool, sizeof(*Targeted), 'TcpD');
    if (skip(Targeted != NULL, "No memory\n"))
        return;
    RtlZeroMemory(Targeted, sizeof(*Targeted));
    Targeted->Processor = Processor;
    KeInitializeTimer(&Targeted->Timer);
    KeInitializeDpc(&Targeted->Dpc, TargetedDpc, Targeted);
    KeSetTargetProcessorDpc(&Targeted->Dpc, (CCHAR)Processor);

    for (i = 0; i < 100; i++)
    {
        Before = Targeted->Runs;
        DueTime.QuadPart = -10000LL;
        KeSetTimer(&Targeted->Timer, DueTime, &Targeted->Dpc);
        KeWaitForSingleObject(&Targeted->Timer, Executive, KernelMode, FALSE, NULL);
        if (!KeCancelTimer(&Targeted->Timer))
        {
            Expired++;
            KeFlushQueuedDpcs();
            if (Targeted->Runs != Before + 1)
            {
                Late++;
                /* The object is used again and freed below, so it has to be done first */
                DueTime.QuadPart = -10000LL * 100;
                KeDelayExecutionThread(KernelMode, FALSE, &DueTime);
            }
        }
    }

    trace("timer DPC for processor %lu: %lu expired, %ld ran, %ld on another processor, %lu after the flush\n",
          Processor, Expired, Targeted->Runs, Targeted->WrongProcessor, Late);
    ok(Expired == 100, "%lu of 100 timers expired\n", Expired);
    ok(Targeted->Runs == (LONG)Expired, "%ld runs for %lu timers\n", Targeted->Runs, Expired);
    ok(Targeted->WrongProcessor == 0, "%ld DPCs for processor %lu ran on another one\n",
       Targeted->WrongProcessor, Processor);
    ok(Late == 0, "%lu DPCs for processor %lu weren't done after KeFlushQueuedDpcs\n", Late, Processor);
    ExFreePoolWithTag(Targeted, 'TcpD');
}

START_TEST(KeTimerDpc)
{
    ULONG i;

    for (i = 0; i < (ULONG)KeNumberProcessors; i++)
        TestTimerDpcProcessor(i);
}
