/* Values a program gets from the system that were once the wrong number: each check compares with the
 * one the Windows headers name.
 *
 * With no arguments this runs the checks. "console <event> <0|1>" is the copy that sends itself one
 * console event, with its own handler or without. "parts" runs only between_parts,
 * the checks that need no driver. "resources" lines are for comparing two builds. */
#include <winsock2.h>
#include <windows.h>
#include <winioctl.h>
#include <tlhelp32.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *format, ...);
LONG WINAPI NtQueryInformationThread(HANDLE, ULONG, void *, ULONG, ULONG *);
LONG WINAPI NtApphelpCacheControl(ULONG, void *);
typedef struct { union { LONG Status; void *Pointer; }; ULONG_PTR Information; } IOSB;
LONG WINAPI NtQueryVolumeInformationFile(HANDLE, IOSB *, void *, ULONG, ULONG);

#define TAG "[WINVALUES] "
#ifdef _WIN64
#define BITS "64"
#else
#define BITS "32"
#endif

static int failures;

static void check(const char *what, unsigned long long got, unsigned long long want)
{
    DbgPrint(TAG "%s %s: 0x%I64x, want 0x%I64x: %s\n", BITS, what, got, want, got == want ? "ok" : "FAIL");
    printf("%s %s: 0x%I64x, want 0x%I64x: %s\n", BITS, what, got, want, got == want ? "ok" : "FAIL"); /* Windows 11 */
    fflush(stdout);
    if (got != want) failures++;
}

/* ---- memory queries ---- */

static void memory(void)
{
    MEMORY_BASIC_INFORMATION info;
    SYSTEM_INFO system;
    char *at = VirtualAlloc(NULL, 0x30000, MEM_RESERVE, PAGE_READWRITE);

    VirtualQuery(at, &info, sizeof(info));
    check("reserved memory, state", info.State, MEM_RESERVE);
    check("reserved memory, protection", info.Protect, 0);
    VirtualAlloc(at, 0x1000, MEM_COMMIT, PAGE_READONLY);
    VirtualQuery(at, &info, sizeof(info));
    check("committed memory, protection", info.Protect, PAGE_READONLY);
    VirtualFree(at, 0, MEM_RELEASE);
    VirtualQuery(at, &info, sizeof(info));
    check("free memory, state", info.State, MEM_FREE);
    check("free memory, protection", info.Protect, PAGE_NOACCESS);

    /* The last 64 KiB of user space, above what a program can allocate. */
    GetSystemInfo(&system);
    at = (char *)system.lpMaximumApplicationAddress + 1;
    if (VirtualQuery(at, &info, sizeof(info))) check("above the program's space, protection", info.Protect, PAGE_NOACCESS);
    else DbgPrint(TAG "%s above the program's space (%p): no answer, error %lu\n", BITS, at, GetLastError());
}

/* ---- console events ---- */

static HANDLE told;
static volatile LONG event_seen = -1;
static void *dispatcher;

static BOOL WINAPI on_event(DWORD event)
{
    /* This thread was started at the routine that hands out the events: how the test reaches it. */
    if (!dispatcher) NtQueryInformationThread(GetCurrentThread(), 9, &dispatcher, sizeof(dispatcher), NULL);
    event_seen = event;
    SetEvent(told);
    return TRUE;
}

/* Exit code: 100 + the event the handler saw, or 99 for none, + 1000 * the routine's own result. */
static int console_copy(DWORD event, int own_handler)
{
    HANDLE thread;
    DWORD result = 77;

    told = CreateEventA(NULL, TRUE, FALSE, NULL);
    FreeConsole();
    if (!AllocConsole()) return 1;
    SetConsoleCtrlHandler(on_event, TRUE);
    GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, 0);
    if (WaitForSingleObject(told, 10000) || !dispatcher) return 2;
    Sleep(500);
    if (!own_handler) SetConsoleCtrlHandler(on_event, FALSE);
    event_seen = -1;
    thread = CreateThread(NULL, 0, (LPTHREAD_START_ROUTINE)dispatcher, ULongToPtr(event), 0, NULL);
    if (WaitForSingleObject(thread, 10000)) return 3;
    GetExitCodeThread(thread, &result);
    return 100 + event_seen + 1000 * (result & 0xff);
}

static DWORD console_run(DWORD event, int own_handler)
{
    char self[MAX_PATH], line[MAX_PATH + 40];
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    DWORD code = 0;

    GetModuleFileNameA(NULL, self, sizeof(self));
    sprintf(line, "\"%s\" console %lu %d", self, event, own_handler);
    if (!CreateProcessA(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) return 5;
    if (WaitForSingleObject(pi.hProcess, 60000)) { TerminateProcess(pi.hProcess, 4); WaitForSingleObject(pi.hProcess, 5000); }
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
    return code;
}

#define SERVICE 0x80000000u
#define CTRL_LAST_CLOSE 3
#define KILLED 0xC000013A /* STATUS_CONTROL_C_EXIT */

static void console(void)
{
    check("console, Ctrl+C to a handler", console_run(CTRL_C_EVENT, 1), 100);
    check("console, Ctrl+Break to a handler", console_run(CTRL_BREAK_EVENT, 1), 101);
    check("console, close to a handler", console_run(CTRL_CLOSE_EVENT, 1), 2102);
    check("console, last close to a program that did not ask", console_run(CTRL_LAST_CLOSE, 1), 99);
    check("console, logoff to a handler", console_run(CTRL_LOGOFF_EVENT, 1), 5105);
    check("console, shutdown to a handler", console_run(CTRL_SHUTDOWN_EVENT, 1), 6106);
    check("console, logoff with no handler", console_run(CTRL_LOGOFF_EVENT, 0), KILLED);
    check("console, shutdown with no handler", console_run(CTRL_SHUTDOWN_EVENT, 0), KILLED);
    check("console, last close with no handler", console_run(CTRL_LAST_CLOSE, 0), 99);
    check("console, logoff of a service with no handler", console_run(SERVICE | CTRL_LOGOFF_EVENT, 0), 99);
    check("console, shutdown of a service with no handler", console_run(SERVICE | CTRL_SHUTDOWN_EVENT, 0), 99);
    check("console, close of a service with no handler", console_run(SERVICE | CTRL_CLOSE_EVENT, 0), KILLED);
}

#ifdef _WIN64
/* ---- a socket's device type ---- */

static void sockets(void)
{
    WSADATA data;
    struct { ULONG DeviceType, Characteristics; } device = { 0, 0 };
    IOSB io;
    SOCKET s;

    WSAStartup(MAKEWORD(2, 2), &data);
    s = socket(AF_INET, SOCK_STREAM, 0);
    check("a socket's device type, status", (ULONG)NtQueryVolumeInformationFile((HANDLE)s, &io, &device, sizeof(device), 4), 0);
    check("a socket's device type", device.DeviceType, FILE_DEVICE_NAMED_PIPE);
    check("a socket's file type", GetFileType((HANDLE)s), FILE_TYPE_PIPE);
    closesocket(s);
}

/* ---- the program compatibility cache, saved to the registry and read back ---- */

#define CACHE_LOOKUP 0
#define CACHE_REMOVE 1
#define CACHE_UPDATE 2
#define CACHE_FLUSH  3
#define CACHE_READ   0x100
#define CACHE_SAVE   0x101
#define CACHE_MAX    0x200

LONG WINAPI RtlAdjustPrivilege(ULONG, BOOLEAN, BOOLEAN, BOOLEAN *);

/* Asks the cache about program number `n`; no file handle, so only the name counts. */
static ULONG cached(ULONG service, int n)
{
    struct { USHORT length, maximum; WCHAR *name; HANDLE file; } ask;
    WCHAR name[64];

    ask.length = (USHORT)(wsprintfW(name, L"\\??\\C:\\winvalues\\%d.exe", n) * sizeof(WCHAR));
    ask.maximum = ask.length + sizeof(WCHAR);
    ask.name = name;
    ask.file = INVALID_HANDLE_VALUE;
    return (ULONG)NtApphelpCacheControl(service, &ask);
}

static int cached_count(int from, int to)
{
    int n, count = 0;
    for (n = from; n < to; n++) count += cached(CACHE_LOOKUP, n) == 0;
    return count;
}

static volatile LONG cache_stop;
static HANDLE borrowed; /* winlogon's token, where the user has no SeTcbPrivilege */

static DWORD WINAPI cache_user(void *arg)
{
    int n = 0;
    if (borrowed) SetThreadToken(NULL, borrowed);
    while (!cache_stop)
    {
        if (arg) NtApphelpCacheControl(CACHE_READ, NULL);
        else { cached(CACHE_UPDATE, n % 40); cached(CACHE_REMOVE, (n + 20) % 40); n++; }
    }
    return 0;
}

/* An administrator does not hold SeTcbPrivilege, but may act with winlogon's token, which does. The
 * token goes to this thread and to cache_user's. NULL if any step is refused. */
static HANDLE system_token(void)
{
    PROCESSENTRY32 entry = { sizeof(entry) };
    HANDLE list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0), process = NULL, token, copy = NULL;
    BOOL more;

    for (more = Process32First(list, &entry); more && !process; more = Process32Next(list, &entry))
        if (!lstrcmpiA(entry.szExeFile, "winlogon.exe"))
            process = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, entry.th32ProcessID);
    CloseHandle(list);
    if (!process) return NULL;
    if (OpenProcessToken(process, TOKEN_DUPLICATE | TOKEN_QUERY, &token))
    {
        DuplicateTokenEx(token, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenImpersonation, &copy);
        CloseHandle(token);
    }
    CloseHandle(process);
    return copy;
}

static BOOL running_as_system(void)
{
    BYTE user[128], system[SECURITY_MAX_SID_SIZE];
    DWORD size = sizeof(system), got;
    HANDLE token;
    BOOL same;

    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)) return TRUE; /* then it must pass */
    same = !GetTokenInformation(token, TokenUser, user, sizeof(user), &got) ||
           !CreateWellKnownSid(WinLocalSystemSid, NULL, system, &size) ||
           EqualSid(((TOKEN_USER *)user)->User.Sid, system);
    CloseHandle(token);
    return same;
}

static void compatibility_cache(void)
{
    BOOLEAN was;
    HANDLE threads[4];
    int n;

    check("compatibility cache, save", (ULONG)NtApphelpCacheControl(CACHE_SAVE, NULL), 0);
    check("compatibility cache, read", (ULONG)NtApphelpCacheControl(CACHE_READ, NULL), 0);
    check("compatibility cache, no such service", (ULONG)NtApphelpCacheControl(6, NULL), 0xC000000D);
    if (sizeof(void *) == 4) return; /* the rest passes a structure: once, from the 64-bit program */

    /* Changing the cache takes SeTcbPrivilege, which SYSTEM has and an administrator does not. */
    ULONG status = RtlAdjustPrivilege(7 /* SeTcbPrivilege */, TRUE, FALSE, &was);
    if (status == 0xC0000061 && !running_as_system()) {
        check("compatibility cache, a change without the privilege", cached(CACHE_UPDATE, 1), 0xC0000022);
        borrowed = system_token();
        check("compatibility cache, winlogon's token for this thread", borrowed && SetThreadToken(NULL, borrowed), 1);
        status = RtlAdjustPrivilege(7, TRUE, TRUE, &was);
    }
    check("compatibility cache, SeTcbPrivilege", status, 0);
    if (status) { RevertToSelf(); return; }
    /* The shutdown before this boot saved number 9999, if this disk has run the program before. */
    DbgPrint(TAG "%s INFO compatibility cache, entry from an earlier boot: %s\n",
             BITS, cached(CACHE_LOOKUP, 9999) ? "none" : "found");

    NtApphelpCacheControl(CACHE_FLUSH, NULL);
    for (n = 0; n < CACHE_MAX + 10; n++) cached(CACHE_UPDATE, n);
    check("full cache, oldest 10 gone", cached_count(0, 10), 0);
    check("full cache, the rest there", cached_count(10, CACHE_MAX + 10), CACHE_MAX);
    check("one entry removed", cached(CACHE_REMOVE, 300), 0);
    check("one entry removed, gone", cached(CACHE_LOOKUP, 300), 0xC0000225);
    check("one entry removed, the rest there", cached_count(10, CACHE_MAX + 10), CACHE_MAX - 1);
    check("one entry removed twice", cached(CACHE_REMOVE, 300), 0xC0000225);
    cached(CACHE_UPDATE, 300);
    check("full cache, save", (ULONG)NtApphelpCacheControl(CACHE_SAVE, NULL), 0);
    NtApphelpCacheControl(CACHE_FLUSH, NULL);
    check("flushed cache", cached_count(0, CACHE_MAX + 10), 0);
    check("full cache, read", (ULONG)NtApphelpCacheControl(CACHE_READ, NULL), 0);
    check("read cache, the rest there", cached_count(10, CACHE_MAX + 10), CACHE_MAX);

    /* Two threads read it back while two others add and remove entries. */
    for (n = 0; n < 4; n++) threads[n] = CreateThread(NULL, 0, cache_user, (void *)(ULONG_PTR)(n & 1), 0, NULL);
    Sleep(3000);
    cache_stop = 1;
    check("cache used by four threads", WaitForMultipleObjects(4, threads, TRUE, 30000), WAIT_OBJECT_0);
    NtApphelpCacheControl(CACHE_FLUSH, NULL);
    check("flushed after that", cached_count(0, CACHE_MAX + 10), 0);
    check("one entry for the next boot", cached(CACHE_UPDATE, 9999), 0);
    RevertToSelf();
}

/* ---- partition tables, on the empty disk the harness adds ---- */

#define DISK_SIZE (48ull << 20)

static void partitions(void)
{
    static union { DRIVE_LAYOUT_INFORMATION_EX l; char room[4096]; } set, got;
    char path[40];
    HANDLE disk = INVALID_HANDLE_VALUE;
    GET_LENGTH_INFORMATION length;
    CREATE_DISK create = { PARTITION_STYLE_MBR };
    DWORD size, i;
    PARTITION_INFORMATION_EX *p = set.l.PartitionEntry;

    for (i = 0; i < 8; i++)
    {
        sprintf(path, "\\\\.\\PhysicalDrive%lu", i);
        disk = CreateFileA(path, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
        if (disk == INVALID_HANDLE_VALUE) continue;
        if (DeviceIoControl(disk, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &length, sizeof(length), &size, NULL) &&
            length.Length.QuadPart == DISK_SIZE) break;
        CloseHandle(disk);
        disk = INVALID_HANDLE_VALUE;
    }
    check("the empty disk is there", disk != INVALID_HANDLE_VALUE, 1);
    if (disk == INVALID_HANDLE_VALUE) return;

    create.Mbr.Signature = 0x12345678;
    check("empty disk, prepare", DeviceIoControl(disk, IOCTL_DISK_CREATE_DISK, &create, sizeof(create), NULL, 0, &size, NULL), 1);
    DeviceIoControl(disk, IOCTL_DISK_UPDATE_PROPERTIES, NULL, 0, NULL, 0, &size, NULL);

    set.l.PartitionStyle = PARTITION_STYLE_MBR;
    set.l.PartitionCount = 4;
    set.l.Mbr.Signature = 0x12345678;
    for (i = 0; i < 4; i++) p[i].RewritePartition = TRUE;
    for (i = 0; i < 2; i++)
    {
        p[i].StartingOffset.QuadPart = (1 + 16 * i) << 20;
        p[i].PartitionLength.QuadPart = 16 << 20;
        p[i].PartitionNumber = i + 1;
        p[i].Mbr.PartitionType = i ? PARTITION_FAT_16 : PARTITION_IFS;
        p[i].Mbr.HiddenSectors = (DWORD)(p[i].StartingOffset.QuadPart / 512);
        p[i].Mbr.RecognizedPartition = TRUE;
    }
    size = FIELD_OFFSET(DRIVE_LAYOUT_INFORMATION_EX, PartitionEntry[4]);
    check("two partitions, write", DeviceIoControl(disk, IOCTL_DISK_SET_DRIVE_LAYOUT_EX, &set, size, &set, size, &i, NULL) ? 0 : GetLastError(), 0);
    check("two partitions, read", DeviceIoControl(disk, IOCTL_DISK_GET_DRIVE_LAYOUT_EX, NULL, 0, &got, sizeof(got), &size, NULL) ? 0 : GetLastError(), 0);
    for (i = 0; i < 2; i++)
    {
        check("two partitions, start", got.l.PartitionEntry[i].StartingOffset.QuadPart, (1 + 16 * i) << 20);
        check("two partitions, length", got.l.PartitionEntry[i].PartitionLength.QuadPart, 16 << 20);
        check("two partitions, type", got.l.PartitionEntry[i].Mbr.PartitionType, i ? PARTITION_FAT_16 : PARTITION_IFS);
    }
    CloseHandle(disk);
}

/* ---- writes through ks.sys: ksdrv.c checks them as it loads and prints why it failed ---- */

static void ks_writes(void)
{
    SC_HANDLE manager = OpenSCManagerA(NULL, NULL, SC_MANAGER_ALL_ACCESS);
    SC_HANDLE service = CreateServiceA(manager, "winvalues", "winvalues", SERVICE_ALL_ACCESS, SERVICE_KERNEL_DRIVER,
                                       SERVICE_DEMAND_START, SERVICE_ERROR_NORMAL, "system32\\drivers\\winvalues.sys",
                                       NULL, NULL, NULL, NULL, NULL);
    SERVICE_STATUS status;

    check("writes through ks.sys", StartServiceA(service, 0, NULL) ? 0 : GetLastError(), 0);
    ControlService(service, SERVICE_CONTROL_STOP, &status);
    DeleteService(service);
    CloseServiceHandle(service);
    CloseServiceHandle(manager);
}

/* ---- every hardware resource list in the registry ---- */

static void resources(HKEY key, const char *path, int depth)
{
    static unsigned char data[16384];
    char name[300], line[420], below[600];
    DWORD i, k, name_size, size, type;
    HKEY child;

    for (i = 0;; i++)
    {
        name_size = sizeof(name); size = sizeof(data);
        LONG error = RegEnumValueA(key, i, name, &name_size, NULL, &type, data, &size);
        if (error == ERROR_NO_MORE_ITEMS) break;
        if (error || type < REG_RESOURCE_LIST || type > REG_RESOURCE_REQUIREMENTS_LIST) continue;
        for (k = 0; k < size; k += 64)
        {
            DWORD j, end = min(size, k + 64);
            for (j = k; j < end; j++) sprintf(line + 2 * (j - k), "%02x", data[j]);
            DbgPrint("[RES] %s|%s|%03lx|%s\n", path, name, k, line);
        }
    }
    for (i = 0; depth < 12; i++)
    {
        name_size = sizeof(name);
        if (RegEnumKeyExA(key, i, name, &name_size, NULL, NULL, NULL, NULL)) break;
        if (RegOpenKeyExA(key, name, 0, KEY_READ, &child)) continue;
        _snprintf(below, sizeof(below), "%s\\%s", path, name);
        below[299] = 0;
        resources(child, below, depth + 1);
        RegCloseKey(child);
    }
}

static void all_resources(void)
{
    HKEY key;

    if (!RegOpenKeyExA(HKEY_LOCAL_MACHINE, "HARDWARE", 0, KEY_READ, &key)) { resources(key, "HARDWARE", 0); RegCloseKey(key); }
    if (!RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Enum", 0, KEY_READ, &key)) { resources(key, "Enum", 0); RegCloseKey(key); }
}

#endif

/* ---- values one part of the system gives another ---- */

typedef struct { ULONG Next, Threads; LARGE_INTEGER Spare[6]; USHORT NameLength, NameMax; WCHAR *Name; LONG BasePriority; } PROCESS_ROW;
LONG WINAPI NtQuerySystemInformation(ULONG, void *, ULONG, ULONG *);

static LONG base_priority(const WCHAR *name)
{
    static char rows[1 << 20];
    PROCESS_ROW *row = (PROCESS_ROW *)rows;

    if (NtQuerySystemInformation(5, rows, sizeof(rows), NULL)) return -1;
    for (;; row = (PROCESS_ROW *)((char *)row + row->Next))
    {
        if (row->NameLength == lstrlenW(name) * 2 && !_wcsnicmp(row->Name, name, row->NameLength / 2)) return row->BasePriority;
        if (!row->Next) return -1;
    }
}

/* What a command prints, up to the buffer's size. */
static void output_of(char *command, char *text, DWORD size)
{
    SECURITY_ATTRIBUTES inherit = { sizeof(inherit), NULL, TRUE };
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    HANDLE from, to;
    DWORD got, all = 0;

    CreatePipe(&from, &to, &inherit, 0);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdOutput = si.hStdError = to;
    if (CreateProcessA(NULL, command, NULL, NULL, TRUE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi))
    { CloseHandle(pi.hProcess); CloseHandle(pi.hThread); }
    CloseHandle(to);
    while (all < size - 1 && ReadFile(from, text + all, size - 1 - all, &got, NULL) && got) all += got;
    text[all] = 0;
    CloseHandle(from);
}

static LONG machine_guid(DWORD view)
{
    HKEY key;
    LONG error = RegOpenKeyExA(HKEY_LOCAL_MACHINE, "Software\\Microsoft\\Cryptography", 0, KEY_READ | view, &key);
    if (error) return error;
    error = RegQueryValueExA(key, "MachineGuid", NULL, NULL, NULL, NULL);
    RegCloseKey(key);
    return error;
}

static void between_parts(void)
{
    static const char manifest[] = "<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">"
        "<assemblyIdentity type=\"win32\" name=\"winvalues\" version=\"1.0.0.0\"/></assembly>";
    char text[4096], path[MAX_PATH], *c;
    ACTCTXA context = { sizeof(context) };
    char scratch[] = "C:\\TEMP\\";
    HCRYPTPROV provider;
    HANDLE file, made;
    HKEY key;
    DWORD n;
    int odd = 0;

    check("csrss base priority", base_priority(L"csrss.exe"), 13);

    /* The first program to ask for a provider makes the machine's GUID, in the 64-bit registry.
     * The live CD has no Cryptography key in either registry, so make both first: the 32-bit view
     * shows the 64-bit key where it has none of its own. */
    for (n = 0; n < 2; n++)
    {
        LONG error = RegCreateKeyExA(HKEY_LOCAL_MACHINE, "Software\\Microsoft\\Cryptography", 0, NULL, 0,
                                     KEY_READ | (n ? KEY_WOW64_32KEY : KEY_WOW64_64KEY), NULL, &key, NULL);
        check(n ? "a nested key, 32-bit registry" : "a nested key, 64-bit registry", error, ERROR_SUCCESS);
        if (!error) RegCloseKey(key);
    }
    n = CryptAcquireContextA(&provider, NULL, NULL, PROV_RSA_FULL, CRYPT_VERIFYCONTEXT) ? 0 : GetLastError();
    if (!n) CryptReleaseContext(provider, 0);
    DbgPrint(TAG "%s INFO a cryptographic provider: error 0x%lx\n", BITS, n);
    check("MachineGuid, 64-bit registry", machine_guid(KEY_WOW64_64KEY), ERROR_SUCCESS);
    check("MachineGuid, 32-bit registry", machine_guid(KEY_WOW64_32KEY), ERROR_FILE_NOT_FOUND);

    /* A manifest another handle may delete. The live CD's %TEMP% is read-only; the harness's
     * scratch disk has an empty \TEMP. */
    GetTempPathA(sizeof(path) - 20, path);
    for (; scratch[0] <= 'H'; scratch[0]++)
        if (GetFileAttributesA(scratch) != INVALID_FILE_ATTRIBUTES) { strcpy(path, scratch); break; }
    strcat(path, "winvalues.manifest");
    file = CreateFileA(path, GENERIC_WRITE | DELETE, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, CREATE_ALWAYS, 0, NULL);
    check("manifest written, error", file == INVALID_HANDLE_VALUE ? GetLastError() : 0, 0);
    if (file != INVALID_HANDLE_VALUE)
    {
        WriteFile(file, manifest, sizeof(manifest) - 1, &n, NULL);
        CloseHandle(file);
        file = CreateFileA(path, DELETE, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, 0, NULL);
        context.lpSource = path;
        made = CreateActCtxA(&context);
        check("manifest open for deletion elsewhere, error", made == INVALID_HANDLE_VALUE ? GetLastError() : 0, 0);
        if (made != INVALID_HANDLE_VALUE) ReleaseActCtx(made);
        CloseHandle(file);
        DeleteFileA(path);
    }

    output_of(strcpy(path, "cmd.exe /c ver"), text, sizeof(text));
    for (c = text; *c; c++) if (*c == '?' || *c < 0) odd++;
    check("cmd's version, characters that aren't text", odd, 0);
    check("cmd's version, has a number", strpbrk(text, "0123456789") != NULL, 1);
}

int main(int argc, char **argv)
{
    if (argc == 4 && !strcmp(argv[1], "console")) return console_copy(strtoul(argv[2], NULL, 10), atoi(argv[3]));

    DbgPrint(TAG "%s start\n", BITS);
    between_parts();
    if (argc == 2 && !strcmp(argv[1], "parts")) { DbgPrint(TAG "%s parts: %d failed\n", BITS, failures); return failures; }
    memory();
#ifdef _WIN64
    all_resources();
    sockets();
    partitions();
#endif
    console();
#ifdef _WIN64
    {
        STARTUPINFOA si = { sizeof(si) };
        PROCESS_INFORMATION pi;
        DWORD code = 1;
        char path[MAX_PATH];
        GetWindowsDirectoryA(path, sizeof(path));
        strcpy(path + 2, "\\winvalues\\winvalues32.exe");
        if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES)
            DbgPrint(TAG "no 32-bit copy on this image\n");
        else
        {
            if (CreateProcessA(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
            { WaitForSingleObject(pi.hProcess, 600000); GetExitCodeProcess(pi.hProcess, &code); }
            check("the 32-bit copy's failures", code, 0);
        }
    }
    ks_writes();
    compatibility_cache(); /* last: nothing above depends on it */
    DbgPrint(TAG "done VERDICT=%s (%d failed)\n", failures ? "FAIL" : "PASS", failures);
#endif
    return failures;
}
