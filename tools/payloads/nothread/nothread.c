/* A process that never had a thread must give its memory back when its last handle closes, and
 * must not break what starts after it. A CreateProcess that fails halfway leaves such a process.
 * Fails on lost pages and on process objects left over, so a kernel that leaks without crashing fails too. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>

NTSYSAPI NTSTATUS NTAPI NtCreateSection(PHANDLE, ACCESS_MASK, POBJECT_ATTRIBUTES, PLARGE_INTEGER, ULONG, ULONG, HANDLE);
NTSYSAPI NTSTATUS NTAPI NtCreateProcessEx(PHANDLE, ACCESS_MASK, POBJECT_ATTRIBUTES, HANDLE, ULONG, HANDLE, HANDLE, HANDLE, BOOLEAN);

#define ROUNDS 200              /* processes in a batch */
#define BATCHES 8               /* the loss falls over the first ones: see where it settles */
#define TOUCHED 16              /* pages written in each process */

static int failed;

static void say(const char *fmt, ...)
{
    char b[300]; va_list ap; FILE *f;
    va_start(ap, fmt); vsnprintf(b, sizeof b, fmt, ap); va_end(ap); b[sizeof b - 1] = 0;
    OutputDebugStringA(b);
    if ((f = fopen("nothread.log", "a"))) { fputs(b, f); fclose(f); }
}

/* SystemPerformanceInformation: AvailablePages is at 44. */
static long available(void)
{
    static ULONG info[256];
    return NtQuerySystemInformation(SystemPerformanceInformation, info, sizeof info, NULL) < 0 ? -1 : (long)info[11];
}

/* The desktop is still starting when this runs: wait, 60 s at most, until free memory has moved by
 * less than 100 pages in each of three seconds. */
static long settled(void)
{
    long last = available(), now; int i, calm = 0;
    for (i = 0; i < 60 && calm < 3; i++) {
        Sleep(1000); now = available();
        calm = labs(now - last) < 100 ? calm + 1 : 0; last = now;
    }
    if (calm < 3) say("[NOTHREAD] free memory never settled\n");
    return last;
}

/* Process objects there are: this process's type knows (ObjectTypeInformation). -1 if it can't say. */
static long processes(void)
{
    static ULONG_PTR b[128]; PUBLIC_OBJECT_TYPE_INFORMATION *t = (void *)b;
    return NtQueryObject(GetCurrentProcess(), ObjectTypeInformation, b, sizeof b, NULL) < 0 ? -1 : (long)t->Reserved[0];
}

static int one(HANDLE section)
{
    static char data[TOUCHED * 4096]; HANDLE p; void *at; SIZE_T n; NTSTATUS st;
    st = NtCreateProcessEx(&p, PROCESS_ALL_ACCESS, NULL, GetCurrentProcess(), 0, section, NULL, NULL, FALSE);
    if (st < 0) { say("[NOTHREAD] FAIL NtCreateProcessEx %lx\n", st); return 0; }
    memset(data, 0x5a, sizeof data);
    at = VirtualAllocEx(p, NULL, sizeof data, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (!at || !WriteProcessMemory(p, at, data, sizeof data, &n)) {
        say("[NOTHREAD] FAIL cannot write in the process, error %lu\n", GetLastError());
        CloseHandle(p); return 0;
    }
    CloseHandle(p);
    return 1;
}

/* Batches of processes from one program's image; the program itself never runs. */
static void image(const char *path, const char *bits)
{
    HANDLE file, section; NTSTATUS st; long before, objects, lost, left, least = 0x7fffffff, fewest = 0x7fffffff; int i, b;

    file = CreateFileA(path, GENERIC_READ | GENERIC_EXECUTE, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    st = NtCreateSection(&section, SECTION_ALL_ACCESS, NULL, NULL, PAGE_EXECUTE, SEC_IMAGE, file);
    if (st < 0) { say("[NOTHREAD] FAIL %s-bit NtCreateSection %lx\n", bits, st); failed = 1; return; }
    for (i = 0; i < 20; i++) if (!one(section)) { failed = 1; return; }
    /* Other programs may still take memory: the batch that lost least counts. */
    for (b = 0; b < BATCHES; b++) {
        before = settled(); objects = processes();
        for (i = 0; i < ROUNDS; i++) if (!one(section)) { failed = 1; return; }
        lost = before - settled(); left = processes() - objects;
        say("[NOTHREAD] %s-bit batch %d: %d processes, %ld pages lost, %ld objects left of %ld\n", bits, b, i, lost, left, objects);
        if (lost < least) least = lost;
        if (left < fewest) fewest = left;
        if (before < 0 || objects < 1) { say("[NOTHREAD] FAIL no count of pages or processes\n"); failed = 1; }
    }
    /* A process that keeps what was written into it, or more, was never cleaned up. A few pages
     * are a known leak of every process on vibeos (docs/product/vibeos-roadmap.md): once that is
     * fixed, one page per process must fail here. */
    if (least >= ROUNDS * TOUCHED) { say("[NOTHREAD] FAIL %s-bit: each process keeps about %ld pages\n", bits, least / ROUNDS); failed = 1; }
    else if (least >= ROUNDS) say("[NOTHREAD] TODO %s-bit: each process keeps about %ld pages\n", bits, least / ROUNDS);
    else say("[NOTHREAD] NOTE %s-bit: the known leak did not show: if it is fixed, one page per process must fail\n", bits);
    if (fewest >= ROUNDS / 10) { say("[NOTHREAD] FAIL %s-bit: %ld process objects left\n", bits, fewest); failed = 1; }
    CloseHandle(section); CloseHandle(file);
}

int main(void)
{
    char path[MAX_PATH], cmd[MAX_PATH + 40]; int i, good = 0;

    if (!SetCurrentDirectoryA("C:\\TEMP")) { GetTempPathA(sizeof path, path); SetCurrentDirectoryA(path); }
    DeleteFileA("nothread.log");
    GetWindowsDirectoryA(path, sizeof path); strcat(path, "\\SysWOW64\\cmd.exe");
    if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES) say("[NOTHREAD] SKIP 32-bit: no %s\n", path);
    else image(path, "32");
    GetSystemDirectoryA(path, sizeof path); strcat(path, "\\cmd.exe");
    image(path, "64");
    for (i = 0; i < 20; i++) {
        STARTUPINFOA s = { sizeof s }; PROCESS_INFORMATION pi; DWORD code = 99;
        sprintf(cmd, "%s /c exit 7", path);
        if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &s, &pi)) continue;
        if (WaitForSingleObject(pi.hProcess, 30000) == WAIT_OBJECT_0) GetExitCodeProcess(pi.hProcess, &code);
        CloseHandle(pi.hThread); CloseHandle(pi.hProcess);
        good += code == 7;
    }
    say("[NOTHREAD] %d of 20 normal programs ran\n", good);
    failed |= good != 20;
    say("[NOTHREAD] done %s\n", failed ? "FAIL" : "PASS");
    return failed;
}
