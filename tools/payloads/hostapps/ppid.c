/* ppid.c: CreateProcess with PROC_THREAD_ATTRIBUTE_PARENT_PROCESS, to diff against winref.
 * The probe (P) starts a host process (H) that makes two named events, one inheritable (Hi)
 * and one not (Hn); P makes its own inheritable event (Pi). P then starts children with H as
 * the attribute's parent and reports, for each child: which process the kernel recorded as
 * its parent (InheritedFromUniqueProcessId), and for each of Hi, Hn and Pi whether that
 * handle VALUE is open in the child and whether it is the same object (by name). Children
 * write their report to a file the probe prints, as in inhlist.c.
 * Usage: ppid.exe (probe). Internal: `ppid.exe host <ready file>`,
 * `ppid.exe child <report> <P pid> <H pid> <Hi> <Hn> <Pi>`.
 */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <stdlib.h>

typedef LONG (NTAPI *NtQueryObject_t)(HANDLE, int, PVOID, ULONG, PULONG);
typedef LONG (NTAPI *NtQueryInformationProcess_t)(HANDLE, int, PVOID, ULONG, PULONG);

/* Whether `h` names an object whose name ends in `want` (the full name carries a
 * session-dependent BaseNamedObjects prefix). */
static int same_object(HANDLE h, const wchar_t *want)
{
    static NtQueryObject_t query;
    union { UNICODE_STRING name; BYTE raw[1024]; } info;
    if (!query)
        query = (NtQueryObject_t)GetProcAddress(GetModuleHandleW(L"ntdll.dll"), "NtQueryObject");
    if (!query || query(h, 1 /* ObjectNameInformation */, &info, sizeof(info), NULL) < 0 ||
        !info.name.Buffer)
        return 0;
    size_t len = info.name.Length / sizeof(WCHAR), wlen = wcslen(want);
    return len > wlen && info.name.Buffer[len - wlen - 1] == L'\\' &&
           !wcsncmp(info.name.Buffer + len - wlen, want, wlen);
}

static void event_name(wchar_t *buf, size_t cch, DWORD pid, const wchar_t *tag)
{
    _snwprintf(buf, cch, L"ppid-%lu-%ls", (unsigned long)pid, tag);
    buf[cch - 1] = 0;
}

static void child(int argc, wchar_t **argv)
{
    if (argc < 8)
        return;
    DWORD ppid = wcstoul(argv[3], NULL, 10), hpid = wcstoul(argv[4], NULL, 10);
    const wchar_t *tag[3] = { L"Hi", L"Hn", L"Pi" };
    DWORD owner[3] = { hpid, hpid, ppid };
    char lines[4][96];
    /* Every handle is checked BEFORE the report file is opened: its handle takes the lowest
     * free slot, which can be a value under test. */
    ULONG_PTR info[6] = { 0 };
    NtQueryInformationProcess_t qip = (NtQueryInformationProcess_t)GetProcAddress(
        GetModuleHandleW(L"ntdll.dll"), "NtQueryInformationProcess");
    DWORD parent = 0;
    if (qip && qip(GetCurrentProcess(), 0 /* ProcessBasicInformation */, info, sizeof(info),
                   NULL) >= 0)
        parent = (DWORD)info[5]; /* InheritedFromUniqueProcessId */
    _snprintf(lines[0], sizeof(lines[0]), "  child parent=%s\n",
              parent == hpid ? "H" : parent == ppid ? "P" : "other");
    for (int i = 0; i < 3; i++) {
        HANDLE h = (HANDLE)(ULONG_PTR)wcstoul(argv[5 + i], NULL, 16);
        DWORD flags = 0;
        wchar_t want[64];
        event_name(want, 64, owner[i], tag[i]);
        BOOL open = GetHandleInformation(h, &flags);
        _snprintf(lines[i + 1], sizeof(lines[i + 1]), "  child %ls open=%d same=%d\n", tag[i],
                  open, open && same_object(h, want));
    }
    FILE *out = _wfopen(argv[2], L"w");
    if (!out)
        return;
    for (int i = 0; i < 4; i++)
        fputs(lines[i], out);
    fclose(out);
}

/* The host: its two events, their values written to `ready`, then wait to be killed. */
static void host(wchar_t **argv)
{
    SECURITY_ATTRIBUTES sa = { sizeof(sa), NULL, TRUE };
    wchar_t ni[64], nn[64];
    event_name(ni, 64, GetCurrentProcessId(), L"Hi");
    event_name(nn, 64, GetCurrentProcessId(), L"Hn");
    HANDLE hi = CreateEventW(&sa, TRUE, TRUE, ni);
    HANDLE hn = CreateEventW(NULL, TRUE, TRUE, nn);
    wchar_t tmp[MAX_PATH];
    lstrcpyW(tmp, argv[2]);
    lstrcatW(tmp, L".tmp");
    FILE *f = _wfopen(tmp, L"w");
    if (!f)
        return;
    fprintf(f, "%lx %lx\n", (unsigned long)(ULONG_PTR)hi, (unsigned long)(ULONG_PTR)hn);
    fclose(f);
    MoveFileW(tmp, argv[2]); /* appears whole */
    Sleep(120000);
}

static void run(const char *tag, HANDLE parent, BOOL inherit, HANDLE *list, int n, DWORD hpid,
                HANDLE hi, HANDLE hn, HANDLE pi)
{
    wchar_t self[MAX_PATH], report[MAX_PATH], cmd[3 * MAX_PATH];
    STARTUPINFOEXW si = { { sizeof(si) } };
    PROCESS_INFORMATION proc;
    SIZE_T size = 0;
    DWORD flags = 0, count = (parent ? 1 : 0) + (list ? 1 : 0);
    GetModuleFileNameW(NULL, self, MAX_PATH);
    GetTempPathW(MAX_PATH, report);
    lstrcatW(report, L"ppid.out");
    DeleteFileW(report);
    _snwprintf(cmd, 3 * MAX_PATH, L"\"%ls\" child \"%ls\" %lu %lu %lx %lx %lx", self, report,
               (unsigned long)GetCurrentProcessId(), (unsigned long)hpid,
               (unsigned long)(ULONG_PTR)hi, (unsigned long)(ULONG_PTR)hn,
               (unsigned long)(ULONG_PTR)pi);
    if (count) {
        InitializeProcThreadAttributeList(NULL, count, 0, &size);
        si.lpAttributeList = HeapAlloc(GetProcessHeap(), 0, size);
        if (!InitializeProcThreadAttributeList(si.lpAttributeList, count, 0, &size) ||
            (parent && !UpdateProcThreadAttribute(si.lpAttributeList, 0,
                                                  PROC_THREAD_ATTRIBUTE_PARENT_PROCESS, &parent,
                                                  sizeof(parent), NULL, NULL)) ||
            (list && !UpdateProcThreadAttribute(si.lpAttributeList, 0,
                                                PROC_THREAD_ATTRIBUTE_HANDLE_LIST, list,
                                                n * sizeof(HANDLE), NULL, NULL))) {
            printf("%s: attribute setup err=%lu\n", tag, GetLastError());
            return;
        }
        flags = EXTENDED_STARTUPINFO_PRESENT;
    }
    fflush(stdout);
    if (!CreateProcessW(NULL, cmd, NULL, NULL, inherit, flags, NULL, NULL, &si.StartupInfo,
                        &proc)) {
        printf("%s: CreateProcess err=%lu\n", tag, GetLastError());
    } else {
        printf("%s:\n", tag);
        fflush(stdout);
        WaitForSingleObject(proc.hProcess, 30000);
        FILE *in = _wfopen(report, L"r");
        char line[128];
        if (!in)
            printf("  child wrote no report\n");
        while (in && fgets(line, sizeof(line), in))
            fputs(line, stdout);
        if (in)
            fclose(in);
        DeleteFileW(report);
        CloseHandle(proc.hThread);
        CloseHandle(proc.hProcess);
    }
    if (count) {
        DeleteProcThreadAttributeList(si.lpAttributeList);
        HeapFree(GetProcessHeap(), 0, si.lpAttributeList);
    }
}

int wmain(int argc, wchar_t **argv)
{
    if (argc > 1 && !wcscmp(argv[1], L"child")) {
        child(argc, argv);
        return 0;
    }
    if (argc > 2 && !wcscmp(argv[1], L"host")) {
        host(argv);
        return 0;
    }
    SECURITY_ATTRIBUTES sa = { sizeof(sa), NULL, TRUE };
    wchar_t name[64], self[MAX_PATH], ready[MAX_PATH], cmd[3 * MAX_PATH];
    event_name(name, 64, GetCurrentProcessId(), L"Pi");
    HANDLE pi = CreateEventW(&sa, TRUE, TRUE, name);

    GetModuleFileNameW(NULL, self, MAX_PATH);
    GetTempPathW(MAX_PATH, ready);
    lstrcatW(ready, L"ppid.ready");
    DeleteFileW(ready);
    _snwprintf(cmd, 3 * MAX_PATH, L"\"%ls\" host \"%ls\"", self, ready);
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION host_pi;
    if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &host_pi)) {
        printf("host: CreateProcess err=%lu\n", GetLastError());
        return 1;
    }
    unsigned long hi = 0, hn = 0;
    FILE *f = NULL;
    for (int i = 0; i < 300 && !(f = _wfopen(ready, L"r")); i++)
        Sleep(100);
    if (!f || fscanf(f, "%lx %lx", &hi, &hn) != 2) {
        printf("host: no handles reported\n");
        TerminateProcess(host_pi.hProcess, 1);
        return 1;
    }
    fclose(f);
    DeleteFileW(ready);
    DWORD hpid = host_pi.dwProcessId;
    HANDLE weak = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, hpid);
    HANDLE H = host_pi.hProcess; /* PROCESS_ALL_ACCESS */
    HANDLE Hi = (HANDLE)(ULONG_PTR)hi, Hn = (HANDLE)(ULONG_PTR)hn;
    HANDLE listHi[1] = { Hi }, listPi[1] = { pi };

    run("no attribute, inherit", NULL, TRUE, NULL, 0, hpid, Hi, Hn, pi);
    run("parent H, inherit", H, TRUE, NULL, 0, hpid, Hi, Hn, pi);
    run("parent H, no inherit", H, FALSE, NULL, 0, hpid, Hi, Hn, pi);
    run("parent H (query-limited handle), inherit", weak, TRUE, NULL, 0, hpid, Hi, Hn, pi);
    run("parent H, inherit, list {Hi}", H, TRUE, listHi, 1, hpid, Hi, Hn, pi);
    run("parent H, inherit, list {Pi}", H, TRUE, listPi, 1, hpid, Hi, Hn, pi);

    TerminateProcess(H, 0);
    CloseHandle(host_pi.hThread);
    CloseHandle(H);
    if (weak)
        CloseHandle(weak);
    printf("ppid done\n");
    return 0;
}
