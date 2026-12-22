/*
 * PROJECT:     ReactOS kernel-mode tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     Test for the TEB pointer of a process's last thread once its TEB is freed
 */

#include <kmt_test.h>

#include "PsExitTeb.h"

START_TEST(PsExitTeb)
{
    STARTUPINFOW Startup = { sizeof(Startup) };
    PROCESS_INFORMATION Child;
    WCHAR Path[MAX_PATH];
    DWORD Error;
    BOOL Ret;

    Error = KmtLoadAndOpenDriver(L"PsExitTeb", FALSE);
    ok_eq_int(Error, ERROR_SUCCESS);
    if (Error)
        return;

    /* Any program will do. This one is there, and is ended before it runs. */
    GetModuleFileNameW(NULL, Path, MAX_PATH);
    Ret = CreateProcessW(Path, NULL, NULL, NULL, FALSE, CREATE_SUSPENDED | CREATE_NO_WINDOW,
                         NULL, NULL, &Startup, &Child);
    ok(Ret, "CreateProcessW failed, error %lu\n", GetLastError());
    if (Ret)
    {
        Error = KmtSendUlongToDriver(IOCTL_WATCH_PROCESS, Child.dwProcessId);
        ok_eq_int(Error, ERROR_SUCCESS);

        ok(TerminateProcess(Child.hProcess, 0), "TerminateProcess failed, error %lu\n", GetLastError());
        ok_eq_ulong(WaitForSingleObject(Child.hProcess, 10000), WAIT_OBJECT_0);

        Error = KmtSendToDriver(IOCTL_CHECK_EXIT);
        ok_eq_int(Error, ERROR_SUCCESS);

        CloseHandle(Child.hThread);
        CloseHandle(Child.hProcess);
    }

    KmtCloseDriver();
    KmtUnloadDriver();
}
