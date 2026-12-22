/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Test for the TEB pointer of a process's last thread once its TEB is freed
 */

#include <kmt_test.h>

#include "PsExitTeb.h"

/* Starts a process, watches its exit, and either lets it run to its end or ends it unstarted */
static
void
TestExit(
    IN BOOL Run)
{
    STARTUPINFOW Startup = { sizeof(Startup) };
    PROCESS_INFORMATION Child;
    WCHAR Path[MAX_PATH];
    WCHAR CommandLine[] = L"cmd.exe /c exit";
    DWORD Error;
    BOOL Ret;

    GetSystemDirectoryW(Path, MAX_PATH);
    wcscat(Path, L"\\cmd.exe");
    Ret = CreateProcessW(Path, CommandLine, NULL, NULL, FALSE, CREATE_SUSPENDED | DETACHED_PROCESS,
                         NULL, NULL, &Startup, &Child);
    ok(Ret, "CreateProcessW failed, error %lu\n", GetLastError());
    if (!Ret)
        return;

    Error = KmtSendUlongToDriver(IOCTL_WATCH_PROCESS, Child.dwProcessId);
    ok_eq_int(Error, ERROR_SUCCESS);

    if (Run)
        ok_eq_ulong(ResumeThread(Child.hThread), 1LU);
    else
        ok(TerminateProcess(Child.hProcess, 0), "TerminateProcess failed, error %lu\n", GetLastError());
    ok_eq_ulong(WaitForSingleObject(Child.hProcess, 30000), WAIT_OBJECT_0);

    Error = KmtSendToDriver(IOCTL_CHECK_EXIT);
    ok_eq_int(Error, ERROR_SUCCESS);

    CloseHandle(Child.hThread);
    CloseHandle(Child.hProcess);
}

START_TEST(PsExitTeb)
{
    DWORD Error;

    Error = KmtLoadAndOpenDriver(L"PsExitTeb", FALSE);
    ok_eq_int(Error, ERROR_SUCCESS);
    if (Error)
        return;

    TestExit(TRUE);
    TestExit(FALSE);

    KmtCloseDriver();
    KmtUnloadDriver();
}
