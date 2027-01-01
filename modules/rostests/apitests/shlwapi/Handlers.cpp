/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Checks that this build's exception handlers work: the other tests rely on them,
 *              in C++
 */

#include <apitest.h>
#include <pseh/pseh2.h>
#include <ndk/rtlfuncs.h>

static int Reached;

static DECLSPEC_NOINLINE void Store(volatile int *Address)
{
    *Address = 1;
}

static LONG Filter(EXCEPTION_POINTERS *Info, ULONG_PTR Address)
{
    ok_hex(Info->ExceptionRecord->ExceptionCode, STATUS_ACCESS_VIOLATION);
    ok_int((int)Info->ExceptionRecord->NumberParameters, 2);
    ok_int((int)Info->ExceptionRecord->ExceptionInformation[0], 1);
    ok(Info->ExceptionRecord->ExceptionInformation[1] == Address, "Wrong address\n");
    Reached++;
    return EXCEPTION_EXECUTE_HANDLER;
}

START_TEST(Handlers)
{
#if defined(_M_IX86) && defined(__clang__)
    skip("C++ has no handlers on i386 (apitests/CMakeLists.txt)\n");
#else
    volatile BOOL Finally = FALSE, Abnormal = FALSE;
    volatile int Value = 0;

    /* A fault in the block's own code ... */
    StartSeh()
        *(volatile int *)NULL = 1;
    EndSeh(STATUS_ACCESS_VIOLATION);
    StartSeh()
        Value = *(volatile int *)NULL;
    EndSeh(STATUS_ACCESS_VIOLATION);
    /* ... and in a function that it calls. */
    StartSeh()
        Store(NULL);
    EndSeh(STATUS_ACCESS_VIOLATION);
    /* No fault */
    StartSeh()
        Store(&Value);
    EndSeh(STATUS_SUCCESS);
    ok_int(Value, 1);

    /* The filter sees the fault, and a __finally on the way out runs. */
    _SEH2_TRY
    {
        _SEH2_TRY
        {
            *(volatile int *)16 = 1;
            ok(FALSE, "Went on after the fault\n");
        }
        _SEH2_FINALLY
        {
            Finally = TRUE;
            Abnormal = _SEH2_AbnormalTermination();
        }
        _SEH2_END;
    }
    _SEH2_EXCEPT(Filter(_SEH2_GetExceptionInformation(), 16))
    {
        Reached++;
    }
    _SEH2_END;
    ok_int(Finally, TRUE);
    ok_int(Abnormal != FALSE, TRUE);
    ok_int(Reached, 2);
#endif
}
