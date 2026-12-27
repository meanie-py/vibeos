/* Loads rowrite.sys, which writes to a read-only page. The system stops before this returns. */
#include <windows.h>

ULONG __cdecl DbgPrint(const char *fmt, ...);

int main(void)
{
    SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS), svc = NULL;

    DbgPrint("[ROWRITE] start\n");
    if (scm)
        svc = CreateServiceW(scm, L"rowrite", L"rowrite", SERVICE_ALL_ACCESS, SERVICE_KERNEL_DRIVER, SERVICE_DEMAND_START,
                             SERVICE_ERROR_IGNORE, L"system32\\drivers\\rowrite.sys", NULL, NULL, NULL, NULL, NULL);
    if (svc)
        StartServiceW(svc, 0, NULL);
    DbgPrint("[ROWRITE] done FAIL: the system still runs, error %lu\n", GetLastError());
    return 1;
}
