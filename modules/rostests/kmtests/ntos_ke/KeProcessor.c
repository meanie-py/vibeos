/*
 * PROJECT:         ReactOS kernel-mode tests
 * LICENSE:         LGPLv2+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Kernel-Mode Test Suite Executive Regressions KM-Test
 * PROGRAMMER:      Aleksey Bragin <aleksey@reactos.org>
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

/* Stalls for a second on every processor, by the system time. Each processor has a scale of its own. An
 * interrupt or another thread can make a stall longer, never shorter. */
static VOID KeStallExecutionProcessorTest(VOID)
{
    KAFFINITY Active = KeQueryActiveProcessors();
    LARGE_INTEGER Start, Finish;
    ULONG Processor, i, Elapsed;

    for (Processor = 0; Processor < sizeof(Active) * 8; Processor++)
    {
        if (!(Active & ((KAFFINITY)1 << Processor)))
            continue;
        KeSetSystemAffinityThread((KAFFINITY)1 << Processor);
        ok_eq_ulong(KeGetCurrentProcessorNumber(), Processor);

        KeQuerySystemTime(&Start);
        for (i = 0; i < 20000; i++)
            KeStallExecutionProcessor(50);
        KeQuerySystemTime(&Finish);

        Elapsed = (ULONG)((Finish.QuadPart - Start.QuadPart) / 10000);
        trace("processor %lu: 20000 stalls of 50 us took %lu ms\n", Processor, Elapsed);
        /* The system time moves in ticks of 10 to 16 ms, and a busy virtual machine loses some of them. */
        ok(Elapsed >= 900, "processor %lu: 1000 ms of stalls took %lu ms\n", Processor, Elapsed);
    }
    KeRevertToUserAffinityThread();
}

START_TEST(KeProcessor)
{
    KeStallExecutionProcessorTest();
}
