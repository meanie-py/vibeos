/*
 * PROJECT:         ReactOS kernel-mode tests
 * LICENSE:         LGPLv2+ - See COPYING.LIB in the top level directory
 * PURPOSE:         Kernel-Mode Test Suite Executive Regressions KM-Test
 * PROGRAMMER:      Aleksey Bragin <aleksey@reactos.org>
 */

#include <kmt_test.h>

#define NDEBUG
#include <debug.h>

/* Exported by our kernel and by Windows since 7 */
NTKERNELAPI ULONG NTAPI KeGetCurrentProcessorNumberEx(PPROCESSOR_NUMBER ProcNumber);

/* Stalls for a second on every processor. Each processor has a scale of its own. An interrupt or another
 * thread can make a stall longer, never shorter. Not by the system time: a busy virtual machine loses
 * ticks (690 ms of 1000 on arm64), and the performance counter loses none.
 * On amd64 the stall and the counter share the TSC and its calibration: this finds a processor left at the
 * default scale, not a wrong calibration. The system time is printed for that, unchecked. */
static VOID KeStallExecutionProcessorTest(VOID)
{
    KAFFINITY Active = KeQueryActiveProcessors();
    LARGE_INTEGER Start, Finish, Frequency, SystemStart, SystemFinish;
    ULONG Processor, i, Elapsed;

    for (Processor = 0; Processor < sizeof(Active) * 8; Processor++)
    {
        if (!(Active & ((KAFFINITY)1 << Processor)))
            continue;
        KeSetSystemAffinityThread((KAFFINITY)1 << Processor);
        ok_eq_ulong(KeGetCurrentProcessorNumberEx(NULL), Processor);
        ok_eq_ulong(KeGetCurrentProcessorNumber(), Processor); /* the header's own way */

        KeQuerySystemTime(&SystemStart);
        Start = KeQueryPerformanceCounter(&Frequency);
        for (i = 0; i < 20000; i++)
            KeStallExecutionProcessor(50);
        Finish = KeQueryPerformanceCounter(NULL);
        KeQuerySystemTime(&SystemFinish);

        Elapsed = (ULONG)((Finish.QuadPart - Start.QuadPart) * 1000 / Frequency.QuadPart);
        trace("processor %lu: 20000 stalls of 50 us took %lu ms, %lu ms by the system time\n", Processor, Elapsed,
              (ULONG)((SystemFinish.QuadPart - SystemStart.QuadPart) / 10000));
        /* The stall and the counter may be calibrated separately. */
        ok(Elapsed >= 950, "processor %lu: 1000 ms of stalls took %lu ms\n", Processor, Elapsed);
    }
    KeRevertToUserAffinityThread();
}

START_TEST(KeProcessor)
{
    KeStallExecutionProcessorTest();
}
