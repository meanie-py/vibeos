/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Test for a kernel stack that has to grow while no page is free
 *
 * On amd64 the driver calls back into this thread from so far down that the stack has to grow.
 * With no page free the callback returns an error and the stack stays as it is; once pages
 * are back the same callback works. arm64 gives a window thread its whole stack at once.
 */

#include <kmt_test.h>
#include <ndk/exfuncs.h>
#include <ndk/kefuncs.h>
#include <ndk/pstypes.h>

#include "MmGrowStack.h"

static volatile LONG Calls;

static
VOID
NTAPI
CountCallback(
    PVOID Arguments,
    ULONG Length)
{
    UNREFERENCED_PARAMETER(Arguments);
    UNREFERENCED_PARAMETER(Length);

    InterlockedIncrement(&Calls);
    NtCallbackReturn(NULL, 0, STATUS_SUCCESS);
}

static
DWORD
WINAPI
WindowThread(
    PVOID Parameter)
{
    static PVOID Table[] = { CountCallback };
    BOOL (WINAPI *PeekMessageFn)(PVOID, HANDLE, UINT, UINT, UINT) = Parameter;
    volatile UCHAR Stack[4 * 4096];
    CALL_BACK_RESULT Result;
    DWORD Length = sizeof(Result), Error;
    PVOID OldTable;
    ULONG_PTR Msg[8]; /* room for a MSG, which these headers leave out */
    ULONG i;

    /* Makes this a window thread */
    PeekMessageFn(Msg, NULL, 0, 0, 0);

    /* The callback's frame goes on this stack, and must not need a page */
    for (i = 0; i < sizeof(Stack); i += 1024)
        Stack[i] = 1;

    RtlZeroMemory(&Result, sizeof(Result));
    OldTable = NtCurrentPeb()->KernelCallbackTable;
    NtCurrentPeb()->KernelCallbackTable = Table;
    Error = KmtSendBufferToDriver(IOCTL_CALL_BACK, &Result, sizeof(Result), &Length);
    NtCurrentPeb()->KernelCallbackTable = OldTable;

    if (Result.PagesCame)
        trace("A page came free in %lu tries\n", Result.PagesCame);
    ok_eq_int(Error, ERROR_SUCCESS);
    ok(Result.IsWindowThread, "Not a window thread\n");
    if (skip(!Error && Result.IsWindowThread, "No callback\n"))
        return 0;

    trace("Without free pages 0x%08lx, with them 0x%08lx; stack limit %I64x, %I64x, %I64x\n",
          Result.StatusWithoutPages, Result.StatusWithPages,
          Result.LimitBefore, Result.LimitWithoutPages, Result.LimitWithPages);
    ok_eq_hex(Result.StatusWithPages, STATUS_SUCCESS);
    ok(Result.LimitWithoutPages == Result.LimitBefore, "The stack limit moved without a page\n");
#ifdef _M_AMD64
    ok_eq_hex(Result.StatusWithoutPages, STATUS_NO_MEMORY);
    ok(Result.LimitWithPages < Result.LimitBefore, "The stack did not grow with pages\n");
    ok_eq_long(Calls, 1L + (LONG)Result.PagesCame);
#else
    ok_eq_hex(Result.StatusWithoutPages, STATUS_SUCCESS);
    ok_eq_long(Calls, 2L);
#endif
    return 0;
}

START_TEST(MmGrowStack)
{
    HMODULE User32;
    HANDLE Thread;
    PVOID PeekMessageFn;
    DWORD Error, i;

    User32 = LoadLibraryW(L"user32.dll");
    PeekMessageFn = User32 ? (PVOID)GetProcAddress(User32, "PeekMessageW") : NULL;
    ok(PeekMessageFn != NULL, "No PeekMessageW, error %lu\n", GetLastError());
    if (!PeekMessageFn)
        return;

    Error = KmtLoadAndOpenDriver(L"MmGrowStack", FALSE);
    ok_eq_int(Error, ERROR_SUCCESS);
    if (Error)
        return;

    /* A second thread may get the first one's stack back */
    for (i = 0; i < 2; i++)
    {
        Calls = 0;
        Thread = CreateThread(NULL, 0, WindowThread, PeekMessageFn, 0, NULL);
        ok(Thread != NULL, "CreateThread failed, error %lu\n", GetLastError());
        if (!Thread)
            break;
        ok_eq_ulong(WaitForSingleObject(Thread, 120 * 1000), WAIT_OBJECT_0);
        CloseHandle(Thread);
    }

    KmtCloseDriver();
    KmtUnloadDriver();
}
