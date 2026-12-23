/* ptrcheck: load ptrcheck.sys, whose DriverEntry runs the tests, and report whether it loaded.
 * Then run this program again as "ptrcheck panic" and check how a user-mode Rust panic ends it. */
#include <windows.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(const char *fmt, ...);

void ptrcheck_panic(unsigned n); /* usr/src/lib.rs */

#define RUST_PANIC 0xE0525354u

static DWORD run_panic_child(void)
{
    WCHAR cmd[MAX_PATH + 16] = L"\"";
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    DWORD code = 0;

    GetModuleFileNameW(NULL, cmd + 1, MAX_PATH);
    lstrcatW(cmd, L"\" panic");
    if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
        return GetLastError();
    if (WaitForSingleObject(pi.hProcess, 60000) == WAIT_OBJECT_0)
        GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    return code;
}

int main(int argc, char **argv)
{
    DWORD err = 0, code;
    SC_HANDLE scm, svc = NULL;

    if (argc > 1) {
        ptrcheck_panic(argc);
        return 0;
    }
    scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    if (scm)
        svc = CreateServiceW(scm, L"ptrcheck", L"ptrcheck", SERVICE_ALL_ACCESS, SERVICE_KERNEL_DRIVER,
                             SERVICE_DEMAND_START, SERVICE_ERROR_IGNORE,
                             L"system32\\drivers\\ptrcheck.sys", NULL, NULL, NULL, NULL, NULL);
    if (!svc || !StartServiceW(svc, 0, NULL))
        err = GetLastError();
    if (svc)
        DeleteService(svc);
    code = run_panic_child();
    DbgPrint("[PTRCHECK] done VERDICT=%s driver error=%lu, user panic exit=0x%lx\n",
             err || code != RUST_PANIC ? "FAIL" : "PASS", err, code);
    return err || code != RUST_PANIC;
}
