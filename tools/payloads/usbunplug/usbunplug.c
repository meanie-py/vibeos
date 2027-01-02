/* usbunplug: reads two USB disks with eight threads while the host unplugs the 256 MiB one (device_del)
 * and plugs it in again, CYCLES times. Passes if, every time, the disk goes away and comes back and can
 * be read. usbport's USBPORT_RemoveDevice waits for the device handle's reference count: a count that
 * never drops keeps the hub's worker thread, so the disk would not come back.
 * A service of its own, which needs Plug and Play to run, is told each time that a disk has come
 * (SERVICE_CONTROL_DEVICEEVENT), also while a window of this program answers no messages.
 * The host side is unplug.py, which acts on the "reading" and "gone" lines. */
#include <windows.h>
#include <winioctl.h>
#include <dbt.h>
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[UNPLUG] " __VA_ARGS__)
#define CYCLES 8
#define LIMIT_MS 180000 /* a starved thread may need tens of seconds; a removal that hangs never ends */
#define BYTES 0x10000
#define SMALL (256ull << 20)

static volatile LONG live, good[2], bad[2];
static WCHAR paths[2][32];
static ULONGLONG sizes[2];

static ULONGLONG usb_size(const WCHAR *path) /* 0: absent, or not a readable USB disk */
{
    STORAGE_PROPERTY_QUERY q = {StorageDeviceProperty, PropertyStandardQuery};
    DECLSPEC_ALIGN(16) BYTE out[512] = {0};
    GET_LENGTH_INFORMATION len = {0};
    DWORD ret;
    ULONGLONG size = 0;
    HANDLE h = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    if (DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q, sizeof q, out, sizeof out, &ret, NULL) &&
        ((STORAGE_DEVICE_DESCRIPTOR *)out)->BusType == BusTypeUsb &&
        DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret, NULL))
        size = (ULONGLONG)len.Length.QuadPart;
    CloseHandle(h);
    return size;
}

static int find(int small) /* fills paths[small]; 1 if found */
{
    for (int i = 0; i < 16; i++) {
        WCHAR p[32];
        wsprintfW(p, L"\\\\.\\PhysicalDrive%d", i);
        ULONGLONG s = usb_size(p);
        if (s && (s == SMALL) == small) { lstrcpyW(paths[small], p); sizes[small] = s; return 1; }
    }
    return 0;
}

static DWORD WINAPI reader(LPVOID arg)
{
    int d = (int)(ULONG_PTR)arg & 1;
    ULONG seed = 0x9E3779B9u * ((ULONG)(ULONG_PTR)arg + 3);
    BYTE *buf = VirtualAlloc(NULL, BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    HANDLE h = CreateFileW(paths[d], GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING,
                           FILE_FLAG_NO_BUFFERING, NULL);
    while (buf && h != INVALID_HANDLE_VALUE) {
        LARGE_INTEGER off;
        DWORD got;
        seed = seed * 1664525u + 1013904223u;
        off.QuadPart = (LONGLONG)((seed >> 4) % (ULONG)(sizes[d] / 512 - BYTES / 512)) * 512;
        if (!SetFilePointerEx(h, off, NULL, FILE_BEGIN) || !ReadFile(h, buf, BYTES, &got, NULL)) {
            InterlockedIncrement(&bad[d]);
            if (d) break; /* the disk was unplugged: close the handle, so that it can be removed */
            continue;
        }
        InterlockedIncrement(&good[d]);
    }
    if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    if (buf) VirtualFree(buf, 0, MEM_RELEASE);
    if (d) InterlockedDecrement(&live);
    return 0;
}

static int wait_for(int back, DWORD *ms) /* until the small disk is there (back=1) or gone (back=0) */
{
    DWORD t0 = GetTickCount();
    for (;;) {
        *ms = GetTickCount() - t0;
        if (back ? find(1) : (!live && !usb_size(paths[1]))) return 1;
        if (*ms > LIMIT_MS) return 0;
        Sleep(100);
    }
}

/* The service: counts the disks that it is told of, in memory that both processes see. */
#define SERVICE L"usbunplug"
static struct events { volatile LONG ready, error, came, went, other_ready, other[6]; ULONG64 handle; } *events;
static HANDLE stop;
/* The service's argument: the message that starts it is longer than the first buffer it is read into. */
#define LONG_ARGUMENT 1500
static SERVICE_STATUS status = {SERVICE_WIN32_SHARE_PROCESS, SERVICE_RUNNING, SERVICE_ACCEPT_STOP};

static int map_events(void)
{
    /* Everybody may write: the other service may run as LocalService. */
    SECURITY_DESCRIPTOR open;
    SECURITY_ATTRIBUTES everybody = {sizeof everybody, &open, FALSE};
    InitializeSecurityDescriptor(&open, SECURITY_DESCRIPTOR_REVISION);
    SetSecurityDescriptorDacl(&open, TRUE, NULL, FALSE);
    HANDLE h = CreateFileMappingW(INVALID_HANDLE_VALUE, &everybody, PAGE_READWRITE, 0, sizeof *events, L"Global\\usbunplug");
    events = h ? MapViewOfFile(h, FILE_MAP_ALL_ACCESS, 0, 0, 0) : NULL;
    return events != NULL;
}

static DWORD WINAPI control(DWORD code, DWORD type, LPVOID data, LPVOID context)
{
    if (code == SERVICE_CONTROL_DEVICEEVENT && type == DBT_DEVICEARRIVAL) InterlockedIncrement(&events->came);
    if (code == SERVICE_CONTROL_DEVICEEVENT && type == DBT_DEVICEREMOVECOMPLETE) InterlockedIncrement(&events->went);
    if (code == SERVICE_CONTROL_STOP) SetEvent(stop);
    return NO_ERROR;
}

static void WINAPI service(DWORD argc, WCHAR **argv)
{
    /* GUID_DEVINTERFACE_DISK */
    DEV_BROADCAST_DEVICEINTERFACE_W disks = {sizeof disks, DBT_DEVTYP_DEVICEINTERFACE, 0,
        {0x53f56307, 0xb6bf, 0x11d0, {0x94, 0xf2, 0x00, 0xa0, 0xc9, 0x1e, 0xfb, 0x8b}}};
    SERVICE_STATUS_HANDLE handle = RegisterServiceCtrlHandlerExW(SERVICE, control, NULL);
    events->handle = (ULONG_PTR)handle;
    int whole = argc == 2 && lstrlenW(argv[1]) == LONG_ARGUMENT;
    for (int i = 0; whole && i < LONG_ARGUMENT; i++) whole = argv[1][i] == L'a' + i % 26;
    stop = CreateEventW(NULL, TRUE, FALSE, NULL);
    SetServiceStatus(handle, &status);
    if (!RegisterDeviceNotificationW(handle, &disks, DEVICE_NOTIFY_SERVICE_HANDLE)) events->error = (LONG)GetLastError();
    if (!whole) events->error = ERROR_INVALID_DATA;
    events->ready = 1;
    WaitForSingleObject(stop, INFINITE);
    status.dwCurrentState = SERVICE_STOPPED;
    SetServiceStatus(handle, &status);
}

/* Another service: what it may do with its own status handle and with that of the first one. The
 * answers are Windows 11's (20261227-112811-sQjUD1), except the last: Windows gave 87 there, for its own handle too.
 * That call is made as LocalService: on the live CD every service runs as LocalSystem, whatever account it names. */
#define OTHER L"usbother"
static const LONG other_wanted[6] = {0, ERROR_INVALID_HANDLE, ERROR_INVALID_HANDLE, 0, ERROR_INVALID_HANDLE, ERROR_ACCESS_DENIED};

static DWORD WINAPI other_control(DWORD code, DWORD type, LPVOID data, LPVOID context)
{
    if (code == SERVICE_CONTROL_STOP) SetEvent(stop);
    return NO_ERROR;
}

static void WINAPI other(DWORD argc, WCHAR **argv)
{
    HMODULE advapi = GetModuleHandleW(L"advapi32.dll");
    DWORD (WINAPI *send)(SERVICE_STATUS_HANDLE, DWORD, DWORD, void *) = (void *)GetProcAddress(advapi, "I_ScSendPnPMessage");
    BOOL (WINAPI *bits)(SERVICE_STATUS_HANDLE, DWORD, BOOL, BOOL, WCHAR *) = (void *)GetProcAddress(advapi, "I_ScSetServiceBitsW");
    SERVICE_STATUS_HANDLE own = RegisterServiceCtrlHandlerExW(OTHER, other_control, NULL);
    SERVICE_STATUS_HANDLE first = (SERVICE_STATUS_HANDLE)(ULONG_PTR)events->handle;
    DEV_BROADCAST_HDR event = {sizeof event, DBT_DEVTYP_DEVICEINTERFACE};
    LONG got[6];
    stop = CreateEventW(NULL, TRUE, FALSE, NULL);
    got[0] = SetServiceStatus(own, &status) ? 0 : GetLastError();
    got[1] = SetServiceStatus((SERVICE_STATUS_HANDLE)(ULONG_PTR)0x12340, &status) ? 0 : GetLastError();
    got[2] = SetServiceStatus(first, &status) ? 0 : GetLastError();
    got[3] = !bits ? -1 : bits(own, 0x400000, TRUE, FALSE, NULL) ? 0 : GetLastError();
    got[4] = !bits ? -1 : bits(first, 0x400000, TRUE, FALSE, NULL) ? 0 : GetLastError();
    HANDLE account;
    if (!LogonUserW(L"LocalService", L"NT AUTHORITY", L"", LOGON32_LOGON_SERVICE, LOGON32_PROVIDER_DEFAULT, &account) ||
        !ImpersonateLoggedOnUser(account)) {
        got[5] = -(LONG)GetLastError();
    } else {
        got[5] = send ? send(first, SERVICE_CONTROL_DEVICEEVENT, DBT_DEVICEARRIVAL, &event) : -1;
        RevertToSelf();
    }
    for (int i = 0; i < 6; i++) events->other[i] = got[i];
    events->other_ready = 1;
    WaitForSingleObject(stop, INFINITE);
    status.dwCurrentState = SERVICE_STOPPED;
    SetServiceStatus(own, &status);
}

static int other_service(void) /* does it get the answers above? */
{
    static const char *const what[6] = {"its own status", "the status of nobody's handle", "the first service's status",
                                        "its own service bits", "the first service's bits", "a device event for the first service"};
    WCHAR self[MAX_PATH], command[MAX_PATH + 16];
    SERVICE_STATUS stopped;
    int good = 1;
    SC_HANDLE manager = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS), h;
    GetModuleFileNameW(NULL, self, MAX_PATH);
    wsprintfW(command, L"\"%s\" other", self);
    h = manager ? CreateServiceW(manager, OTHER, OTHER, SERVICE_ALL_ACCESS, SERVICE_WIN32_SHARE_PROCESS, SERVICE_DEMAND_START,
                                 SERVICE_ERROR_NORMAL, command, NULL, NULL, NULL, L"NT AUTHORITY\\LocalService", NULL) : NULL;
    if (!h || !StartServiceW(h, 0, NULL)) { SAY("the other service: error %lu\n", GetLastError()); return 0; }
    for (int i = 0; i < 600 && !events->other_ready; i++) Sleep(100);
    if (!events->other_ready) { SAY("the other service didn't answer\n"); return 0; }
    for (int i = 0; i < 6; i++) {
        SAY("the other service, %s: error %ld, want %ld\n", what[i], events->other[i], other_wanted[i]);
        if (events->other[i] != other_wanted[i]) good = 0;
    }
    ControlService(h, SERVICE_CONTROL_STOP, &stopped);
    DeleteService(h);
    return good;
}

static SC_HANDLE start_service(void) /* NULL: it did not get as far as asking for the events */
{
    WCHAR self[MAX_PATH], command[MAX_PATH + 16];
    static WCHAR argument[LONG_ARGUMENT + 1];
    const WCHAR *arguments[] = {argument};
    SC_HANDLE manager = OpenSCManagerW(NULL, NULL, SC_MANAGER_ALL_ACCESS), h;
    for (int i = 0; i < LONG_ARGUMENT; i++) argument[i] = L'a' + i % 26;
    GetModuleFileNameW(NULL, self, MAX_PATH);
    wsprintfW(command, L"\"%s\" service", self);
    /* It asks Plug and Play for the events. Starting a service doesn't start those it depends on yet (roadmap). */
    SERVICE_STATUS plug = {0};
    h = manager ? OpenServiceW(manager, L"PlugPlay", SERVICE_QUERY_STATUS) : NULL;
    for (int i = 0; h && i < 1200 && QueryServiceStatus(h, &plug) && plug.dwCurrentState != SERVICE_RUNNING; i++) Sleep(100);
    if (plug.dwCurrentState != SERVICE_RUNNING) { SAY("Plug and Play isn't running, error %lu\n", GetLastError()); return NULL; }
    h = manager ? CreateServiceW(manager, SERVICE, SERVICE, SERVICE_ALL_ACCESS, SERVICE_WIN32_SHARE_PROCESS,
                                 SERVICE_DEMAND_START, SERVICE_ERROR_NORMAL, command, NULL, NULL,
                                 L"PlugPlay\0", NULL, NULL) : NULL;
    if (!h || !StartServiceW(h, 1, arguments)) { SAY("the service: error %lu\n", GetLastError()); return NULL; }
    for (int i = 0; i < 600 && !events->ready; i++) Sleep(100);
    if (!events->ready || events->error) { SAY("the service: ready %ld, error %ld\n", events->ready, events->error); return NULL; }
    return h;
}

static DWORD WINAPI silent_window(LPVOID shown) /* a top-level window whose thread never looks at its messages */
{
    HWND w = CreateWindowExW(0, L"Static", L"usbunplug", WS_POPUP, 0, 0, 1, 1, NULL, NULL, NULL, NULL);
    SAY("a window that doesn't answer: %s, error %lu\n", w ? "made" : "not made", w ? 0 : GetLastError());
    *(volatile LONG *)shown = w ? 1 : -1;
    Sleep(INFINITE);
    return 0;
}

/* Names each top-level window that lets half a second pass: a sender that waits for every window waits for these. */
static BOOL CALLBACK name_if_silent(HWND w, LPARAM count)
{
    WCHAR name[64] = L"?";
    DWORD_PTR answer;
    DWORD process = 0, thread = GetWindowThreadProcessId(w, &process);
    if (SendMessageTimeoutW(w, WM_NULL, 0, 0, SMTO_NORMAL, 500, &answer)) return TRUE;
    GetClassNameW(w, name, ARRAYSIZE(name));
    SAY("no answer from window %p, class %ls, process %lu, thread %lu%s\n", w, name, process, thread,
        process == GetCurrentProcessId() ? " (this program's own)" : "");
    ++*(int *)count;
    return TRUE;
}

int main(int argc, char **argv)
{
    volatile LONG silent = 0;
    DWORD ms;
    SC_HANDLE counter;
    SERVICE_STATUS stopped;
    if (!map_events()) { SAY("done VERDICT=FAIL (no shared memory, error %lu)\n", GetLastError()); return 1; }
    if (argc > 1) {
        SERVICE_TABLE_ENTRYW first[] = {{SERVICE, service}, {NULL, NULL}}, second[] = {{OTHER, other}, {NULL, NULL}};
        return !StartServiceCtrlDispatcherW(strcmp(argv[1], "other") ? first : second);
    }
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    if (!find(0) || !find(1)) { SAY("done VERDICT=FAIL (two USB disks are needed)\n"); return 1; }
    if (!(counter = start_service())) { SAY("done VERDICT=FAIL (no service for the events)\n"); return 1; }
    if (!other_service()) { SAY("done VERDICT=FAIL (the other service)\n"); return 1; }
    CloseHandle(CreateThread(NULL, 0, silent_window, (LPVOID)&silent, 0, NULL));
    for (int i = 0; i < 300 && !silent; i++) Sleep(100);
    if (silent != 1) { SAY("done VERDICT=FAIL (no window that doesn't answer)\n"); return 1; }
    for (int i = 0; i < 4; i++) CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i * 2), 0, NULL);
    for (int c = 1; c <= CYCLES; c++) {
        LONG before = good[1], first = good[0], came = events->came;
        live = 4;
        for (int i = 0; i < 4; i++) CloseHandle(CreateThread(NULL, 0, reader, (LPVOID)(ULONG_PTR)(i * 2 + 1), 0, NULL));
        DWORD t0 = GetTickCount();
        while (good[1] - before < 200 && GetTickCount() - t0 < LIMIT_MS) Sleep(100);
        if (good[1] - before < 200) { SAY("done VERDICT=FAIL (cycle %d: only %ld reads)\n", c, good[1] - before); return 1; }
        SAY("cycle %d reading %ls\n", c, paths[1]);
        if (!wait_for(0, &ms)) { SAY("done VERDICT=FAIL (cycle %d: not gone after %lu ms, %ld readers left)\n", c, ms, live); return 1; }
        SAY("cycle %d gone after %lu ms: %ld reads, other disk %ld reads, %ld errors\n", c, ms, good[1] - before,
            good[0] - first, bad[0]);
        if (!wait_for(1, &ms)) { SAY("done VERDICT=FAIL (cycle %d: not back after %lu ms)\n", c, ms); return 1; }
        SAY("cycle %d back after %lu ms as %ls\n", c, ms, paths[1]);
        for (int i = 0; i < 300 && events->came == came; i++) Sleep(100);
        SAY("cycle %d: the service was told of %ld disk(s) that came, %ld that went\n", c, events->came, events->went);
        if (events->came == came) {
            int windows = 0;
            EnumWindows(name_if_silent, (LPARAM)&windows);
            SAY("cycle %d: %d window(s) gave no answer\n", c, windows);
            SAY("done VERDICT=FAIL (cycle %d: the service was not told)\n", c);
            return 1;
        }
    }
    if (bad[0]) { SAY("done VERDICT=FAIL (%ld errors on the disk that stayed)\n", bad[0]); return 1; }
    ControlService(counter, SERVICE_CONTROL_STOP, &stopped);
    DeleteService(counter);
    SAY("done VERDICT=PASS (0 failure(s))\n");
    return 0;
}
