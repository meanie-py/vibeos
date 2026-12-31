/* svc32: a 32-bit program as a service under the 64-bit services.exe, whose messages have the 64-bit layout.
 * Three services: one alone in its process (ANSI), two that share one (Unicode). Each is started with arguments,
 * one of them longer than the first buffer, gets a control code of its own and a device event with data, and stops. */
#include <windows.h>
#include <dbt.h>
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[SVC32] " __VA_ARGS__)
#define SERVICES 3
#define LONG_ARGUMENT 1500
#define OWN_CODE 200
#define EVENT_TEXT 700
typedef DWORD (WINAPI *SEND)(SERVICE_STATUS_HANDLE, DWORD, DWORD, void *);

static const WCHAR *const names[SERVICES] = {L"svc32own", L"svc32first", L"svc32second"};
static struct shared {
    volatile LONG started, arguments, codes, events, sent, too_long, stopped;
} *shared; /* one for each service */
static HANDLE stop[SERVICES];

static int map_shared(void)
{
    HANDLE h = CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, SERVICES * sizeof *shared, L"Global\\svc32");
    shared = h ? MapViewOfFile(h, FILE_MAP_ALL_ACCESS, 0, 0, 0) : NULL;
    return shared != NULL;
}

/* An event of a device interface with a long name. */
static DEV_BROADCAST_DEVICEINTERFACE_W *make_event(DWORD size)
{
    DEV_BROADCAST_DEVICEINTERFACE_W *event = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, size);
    if (!event) return NULL;
    event->dbcc_size = size;
    event->dbcc_devicetype = DBT_DEVTYP_DEVICEINTERFACE;
    event->dbcc_classguid.Data1 = 0x53f56307;
    for (int i = 0; i < EVENT_TEXT; i++) event->dbcc_name[i] = L'a' + i % 26;
    return event;
}

static DWORD WINAPI control(DWORD code, DWORD type, LPVOID data, LPVOID context)
{
    int n = (int)(ULONG_PTR)context;
    if (code == OWN_CODE) InterlockedIncrement(&shared[n].codes);
    if (code == SERVICE_CONTROL_DEVICEEVENT) {
        const DEV_BROADCAST_DEVICEINTERFACE_W *event = data;
        int good = type == DBT_DEVICEARRIVAL && event->dbcc_devicetype == DBT_DEVTYP_DEVICEINTERFACE &&
                   event->dbcc_classguid.Data1 == 0x53f56307 && lstrlenW(event->dbcc_name) == EVENT_TEXT;
        for (int i = 0; good && i < EVENT_TEXT; i++) good = event->dbcc_name[i] == L'a' + i % 26;
        InterlockedExchange(&shared[n].events, good ? 1 : -1);
    }
    if (code == SERVICE_CONTROL_STOP) SetEvent(stop[n]);
    return NO_ERROR;
}

static void run(int n, int arguments)
{
    SERVICE_STATUS status = {n ? SERVICE_WIN32_SHARE_PROCESS : SERVICE_WIN32_OWN_PROCESS, SERVICE_RUNNING, SERVICE_ACCEPT_STOP};
    SEND send = (SEND)(void *)GetProcAddress(GetModuleHandleW(L"advapi32.dll"), "I_ScSendPnPMessage");
    DWORD size = sizeof(DEV_BROADCAST_DEVICEINTERFACE_W) + EVENT_TEXT * sizeof(WCHAR);
    DEV_BROADCAST_DEVICEINTERFACE_W *event = make_event(size), *longer = make_event(0x10000);
    SERVICE_STATUS_HANDLE handle;
    stop[n] = CreateEventW(NULL, TRUE, FALSE, NULL);
    handle = RegisterServiceCtrlHandlerExW(names[n], control, (void *)(ULONG_PTR)n);
    shared[n].arguments = arguments;
    if (!SetServiceStatus(handle, &status)) { shared[n].started = -(LONG)GetLastError(); return; }
    shared[n].sent = send && event ? send(handle, SERVICE_CONTROL_DEVICEEVENT, DBT_DEVICEARRIVAL, event) : -1;
    /* With its header and the service's name this one is longer than the longest message. */
    shared[n].too_long = send && longer ? send(handle, SERVICE_CONTROL_DEVICEEVENT, DBT_DEVICEARRIVAL, longer) : -1;
    shared[n].started = 1;
    WaitForSingleObject(stop[n], INFINITE);
    shared[n].stopped = 1;
    status.dwCurrentState = SERVICE_STOPPED;
    SetServiceStatus(handle, &status);
}

/* The arguments: the service's name, "one", an empty one, a long one. */
static void WINAPI own_main(DWORD argc, char **argv)
{
    int good = argc == 4 && !lstrcmpA(argv[0], "svc32own") && !lstrcmpA(argv[1], "one") && !argv[2][0] &&
               lstrlenA(argv[3]) == LONG_ARGUMENT;
    for (int i = 0; good && i < LONG_ARGUMENT; i++) good = argv[3][i] == 'a' + i % 26;
    run(0, good);
}

static int arguments_are_good(int n, DWORD argc, WCHAR **argv)
{
    int good = argc == 4 && !lstrcmpW(argv[0], names[n]) && !lstrcmpW(argv[1], L"one") && !argv[2][0] &&
               lstrlenW(argv[3]) == LONG_ARGUMENT;
    for (int i = 0; good && i < LONG_ARGUMENT; i++) good = argv[3][i] == L'a' + i % 26;
    return good;
}
static void WINAPI first_main(DWORD argc, WCHAR **argv) { run(1, arguments_are_good(1, argc, argv)); }
static void WINAPI second_main(DWORD argc, WCHAR **argv) { run(2, arguments_are_good(2, argc, argv)); }

static int failures;
static void check(int n, const char *what, LONG got, LONG want)
{
    SAY("%ls, %s: %ld, want %ld%s\n", names[n], what, got, want, got == want ? "" : " <<<");
    if (got != want) failures++;
}

static LONG wait_for(volatile LONG *value)
{
    for (int i = 0; i < 600 && !*value; i++) Sleep(100);
    return *value;
}

int main(int argc, char **argv)
{
    WCHAR self[MAX_PATH], command[MAX_PATH + 16], text[LONG_ARGUMENT + 1];
    const WCHAR *arguments[3] = {L"one", L"", text};
    SC_HANDLE manager, h[SERVICES] = {0};
    SERVICE_STATUS status;
    BOOL wow = FALSE;
    if (!map_shared()) { SAY("done VERDICT=FAIL (no shared memory)\n"); return 1; }
    if (argc > 1) {
        SERVICE_TABLE_ENTRYA own[] = {{"svc32own", own_main}, {NULL, NULL}};
        SERVICE_TABLE_ENTRYW both[] = {{L"svc32first", first_main}, {L"svc32second", second_main}, {NULL, NULL}};
        return !(strcmp(argv[1], "own") ? StartServiceCtrlDispatcherW(both) : StartServiceCtrlDispatcherA(own));
    }
    IsWow64Process(GetCurrentProcess(), &wow);
    SAY("a %d-bit program%s\n", (int)sizeof(void *) * 8, wow ? " on a 64-bit system" : "");
    for (int i = 0; i < LONG_ARGUMENT; i++) text[i] = L'a' + i % 26;
    text[LONG_ARGUMENT] = 0;
    GetModuleFileNameW(NULL, self, MAX_PATH);
    manager = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    for (int n = 0; manager && n < SERVICES; n++) {
        wsprintfW(command, L"\"%s\" %s", self, n ? L"share" : L"own");
        h[n] = CreateServiceW(manager, names[n], names[n], SERVICE_ALL_ACCESS, n ? SERVICE_WIN32_SHARE_PROCESS : SERVICE_WIN32_OWN_PROCESS,
                              SERVICE_DEMAND_START, SERVICE_ERROR_NORMAL, command, NULL, NULL, NULL, NULL, NULL);
        check(n, "start, error", h[n] && StartServiceW(h[n], 3, arguments) ? 0 : (LONG)GetLastError(), 0);
        check(n, "runs", wait_for(&shared[n].started), 1);
    }
    for (int n = 0; n < SERVICES; n++) {
        if (!h[n]) continue;
        check(n, "has its arguments", shared[n].arguments, 1);
        check(n, "a device event, error", shared[n].sent, 0);
        check(n, "the event's data", shared[n].events, 1);
        check(n, "an event that is too long, error", shared[n].too_long, ERROR_INVALID_PARAMETER);
        check(n, "a control code, error", ControlService(h[n], OWN_CODE, &status) ? 0 : (LONG)GetLastError(), 0);
        check(n, "the control codes it got", shared[n].codes, 1);
    }
    for (int n = 0; n < SERVICES; n++) {
        if (!h[n]) continue;
        check(n, "stop, error", ControlService(h[n], SERVICE_CONTROL_STOP, &status) ? 0 : (LONG)GetLastError(), 0);
        check(n, "has stopped", wait_for(&shared[n].stopped), 1);
        DeleteService(h[n]);
    }
    if (!manager) failures++;
    SAY("done VERDICT=%s (%d failures)\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
