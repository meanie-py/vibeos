/* The services of one svchost share its RPC server: while one of them is stopped, the others answer.
 * svcshared run: stops and starts each service in turn and asks the others each time. Browser depends on
 * lanmanserver and lanmanworkstation, which can't be stopped while it runs: it stops first and starts last. */
#include <windows.h>
#include <winsvc.h>
#include <lm.h>
#include <lmat.h>
#include <stdio.h>

/* Each returns what the service's RPC server answered; 0 is a real answer. */
static DWORD ask_schedule(void)
{
    AT_ENUM *list = NULL;
    DWORD read, total, resume = 0, r = NetScheduleJobEnum(NULL, (BYTE **)&list, MAX_PREFERRED_LENGTH, &read, &total, &resume);
    if (list) NetApiBufferFree(list);
    return r;
}

static DWORD ask_server(void)
{
    SERVER_INFO_101 *info = NULL;
    DWORD r = NetServerGetInfo(NULL, 101, (BYTE **)&info);
    if (info) NetApiBufferFree(info);
    return r;
}

static DWORD ask_workstation(void)
{
    WKSTA_INFO_100 *info = NULL;
    DWORD r = NetWkstaGetInfo(NULL, 100, (BYTE **)&info);
    if (info) NetApiBufferFree(info);
    return r;
}

/* A wrong password is an answer from the service. */
static DWORD ask_seclogon(void)
{
    STARTUPINFOW si = {sizeof(si)};
    PROCESS_INFORMATION pi;
    WCHAR cmd[] = L"cmd.exe /c exit";
    if (CreateProcessWithLogonW(L"no-such-user", NULL, L"x", 0, NULL, cmd, 0, NULL, NULL, &si, &pi)) return 1;
    return GetLastError() == ERROR_LOGON_FAILURE ? 0 : GetLastError();
}

/* Dhcp has no question of its own here: only what its stop does to the others counts. */
static DWORD ask_nothing(void) { return 0; }

static const struct { const char *name; DWORD (*ask)(void); } services[] = {
    {"Schedule", ask_schedule},
    {"lanmanserver", ask_server},
    {"lanmanworkstation", ask_workstation},
    {"Seclogon", ask_seclogon},
    {"Dhcp", ask_nothing},
};
#define COUNT (sizeof(services) / sizeof(services[0]))

static DWORD process_of(SC_HANDLE service, DWORD *state)
{
    SERVICE_STATUS_PROCESS p = {0};
    DWORD size;
    QueryServiceStatusEx(service, SC_STATUS_PROCESS_INFO, (BYTE *)&p, sizeof(p), &size);
    *state = p.dwCurrentState;
    return p.dwProcessId;
}

static BOOL reach(SC_HANDLE service, DWORD wanted)
{
    DWORD state = 0;
    for (int i = 0; i < 100; i++, Sleep(100))
    {
        process_of(service, &state);
        if (state == wanted) return TRUE;
    }
    return FALSE;
}

static void stop(SC_HANDLE service, const char *name)
{
    SERVICE_STATUS status;
    if (!ControlService(service, SERVICE_CONTROL_STOP, &status)) printf("%s stops: error %lu\n", name, GetLastError());
    else printf("%s stops: %s\n", name, reach(service, SERVICE_STOPPED) ? "ok" : "no");
}

static void start(SC_HANDLE service, const char *name)
{
    StartServiceW(service, 0, NULL);
    printf("%s starts: %s\n", name, reach(service, SERVICE_RUNNING) ? "ok" : "no");
}

/* Asks every service but `without`; COUNT asks all. */
static void ask_all(const char *when, const char *who, DWORD without)
{
    char bad[256] = "";
    int n = 0;
    for (DWORD i = 0; i < COUNT; i++)
    {
        DWORD r = i == without ? 0 : services[i].ask();
        if (r) n += snprintf(bad + n, sizeof(bad) - n, " %s=%lu", services[i].name, r);
    }
    printf("%s %s:%s\n", who, when, n ? bad : " ok");
}

int main(void)
{
    SC_HANDLE manager = OpenSCManagerW(NULL, NULL, SC_MANAGER_CONNECT), handles[COUNT];
    SC_HANDLE browser = OpenServiceA(manager, "Browser", SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS);
    DWORD state, first = 0;
    BOOL shared = TRUE;

    setvbuf(stdout, NULL, _IONBF, 0);
    for (DWORD i = 0; i < COUNT; i++)
    {
        handles[i] = OpenServiceA(manager, services[i].name, SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS);
        StartServiceW(handles[i], 0, NULL);
        if (!reach(handles[i], SERVICE_RUNNING)) printf("%s doesn't run: %lu\n", services[i].name, GetLastError());
        DWORD pid = process_of(handles[i], &state);
        if (!i) first = pid;
        shared &= pid == first;
    }
    StartServiceW(browser, 0, NULL);
    if (!reach(browser, SERVICE_RUNNING)) printf("Browser doesn't run: %lu\n", GetLastError());
    shared &= process_of(browser, &state) == first;
    printf("one process: %s\n", shared ? "ok" : "no");
    ask_all("before", "all", COUNT);
    stop(browser, "Browser");
    ask_all("stopped", "Browser", COUNT);
    for (DWORD i = 0; i < COUNT; i++)
    {
        stop(handles[i], services[i].name);
        ask_all("stopped", services[i].name, i);
        start(handles[i], services[i].name);
        ask_all("back", services[i].name, COUNT);
    }
    start(browser, "Browser");
    ask_all("back", "Browser", COUNT);
    printf("probe done\n");
    return 0;
}
