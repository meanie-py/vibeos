/* What thousands of ended threads leave in one program's address space, in 64 and 32 bit:
 *   normal   THREADS threads that return
 *   killed   KILLED threads the parent ends with TerminateThread, so nothing inside can clean up:
 *            every other one is running its own code, the rest are inside a system call
 *   fibers   threads terminated while they run on a second fiber, which is deleted afterwards
 *   middle   CUT processes that end while all their threads still run; there it's the free commit
 * No argument: the parent. "count": a child that does the first two. "live": a child for the third. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#define THREADS 5000
#define KILLED 500
#define BATCH 20
#define CUT 100
ULONG __cdecl DbgPrint(const char *f, ...);
#ifdef ON_WINDOWS
#define DbgPrint printf
#endif
#define BITS (int)(sizeof(void *) * 8)
typedef struct { volatile LONG tid[BATCH]; } SHARED;
static HANDLE ready, go; static SHARED *shared;
static DWORD WINAPI nothing(void *p) { return (DWORD)(ULONG_PTR)p; }
static DWORD WINAPI forever(void *p) { InterlockedIncrement((LONG *)p); Sleep(INFINITE); return 0; }

static DWORD WINAPI spin(void *p) { volatile LONG n = 0; InterlockedIncrement((LONG *)p); for (;;) n++; }

static void space(SIZE_T *reserve, SIZE_T *commit, int *blocks)
{
    MEMORY_BASIC_INFORMATION m; char *a = NULL; void *last = NULL;
    *reserve = *commit = 0; *blocks = 0;
    while (VirtualQuery(a, &m, sizeof m))
    {
        if (m.State != MEM_FREE)
        {
            *reserve += m.RegionSize; if (m.State == MEM_COMMIT) *commit += m.RegionSize;
            if (m.AllocationBase != last) { last = m.AllocationBase; ++*blocks; }
        }
        if (a + m.RegionSize <= a) break;
        a = (char *)m.BaseAddress + m.RegionSize;
    }
}
static BOOL there(void *p) { MEMORY_BASIC_INFORMATION m; return VirtualQuery(p, &m, sizeof m) && m.State != MEM_FREE; }
typedef struct { void *fiber[2]; char *stack[2]; volatile LONG up; } FIBERS;
static VOID CALLBACK second(void *p) { FIBERS *f = p; char here; f->stack[1] = &here; InterlockedIncrement(&f->up); Sleep(INFINITE); }
static DWORD WINAPI fibers(void *p)
{
    FIBERS *f = p; char here; f->stack[0] = &here;
    f->fiber[0] = ConvertThreadToFiber(p); f->fiber[1] = CreateFiber(0, second, p);
    if (!f->fiber[0] || !f->fiber[1]) { InterlockedDecrement(&f->up); return 1; }
    SwitchToFiber(f->fiber[1]); return 0;
}
static int fiber_case(void)
{
    int i, left = 0;
    for (i = 0; i < 20; i++)
    {
        FIBERS f = { 0 }; HANDLE t = CreateThread(NULL, 0, fibers, &f, 0, NULL); if (!t) return 1;
        while (!f.up) Sleep(1);
        if (f.up < 0) { DbgPrint("[THRSTORM] %d-bit fibers: can't be set up\n", BITS); return 1; }
        TerminateThread(t, 9); WaitForSingleObject(t, INFINITE); CloseHandle(t);
        DeleteFiber(f.fiber[1]); left += there(f.stack[1]); /* not fiber[0]: Windows 11 crashes on that */
    }
    DbgPrint("[THRSTORM] %d-bit fibers %d: %s, stacks still there: %d\n", BITS, i, left ? "STAY" : "ok", left);
    return left != 0;
}
#define PER(a, b) (ULONG)(n && a > b ? (a - b) / 1024 / n : 0), (ULONG)(n && a > b ? (a - b) * 100 / 1024 / n % 100 : 0)
static int compare(const char *what, int n, SIZE_T r, SIZE_T c, int b, SIZE_T limit)
{
    SIZE_T r2, c2; int b2, ok; space(&r2, &c2, &b2); ok = r2 <= r + limit;
    DbgPrint("[THRSTORM] %d-bit %s %d: %s, reserved %lu -> %lu KB, committed %lu -> %lu KB, blocks %d -> %d; per thread %lu.%02lu KB reserved, %lu.%02lu KB committed\n", BITS, what, n,
        ok ? "ok" : "GROWS", (ULONG)(r >> 10), (ULONG)(r2 >> 10), (ULONG)(c >> 10), (ULONG)(c2 >> 10), b, b2, PER(r2, r), PER(c2, c));
    return !ok;
}
static int count(void)
{
    SIZE_T r, c; int b, i, j, bad = 0; HANDLE t[BATCH]; volatile LONG up;
    for (i = 0; i < 20; i++) { t[0] = CreateThread(NULL, 0, nothing, NULL, 0, NULL); WaitForSingleObject(t[0], INFINITE); CloseHandle(t[0]); }
    space(&r, &c, &b);
    for (i = 0; i < THREADS; i++)
    {
        t[0] = CreateThread(NULL, 0, nothing, NULL, 0, NULL);
        if (!t[0]) { DbgPrint("[THRSTORM] %d-bit thread %d can't start: error %lu\n", BITS, i, GetLastError()); bad = 1; break; }
        WaitForSingleObject(t[0], INFINITE); CloseHandle(t[0]);
    }
    bad |= compare("normal", i, r, c, b, 4 << 20);
    space(&r, &c, &b);
    for (i = 0; i < KILLED; i += BATCH)
    {
        up = 0;
        for (j = 0; j < BATCH; j++)
        {
            DWORD id; t[j] = CreateThread(NULL, 0, j % 2 ? spin : forever, (void *)&up, 0, &id);
            if (!t[j]) { DbgPrint("[THRSTORM] %d-bit thread %d to be killed can't start: error %lu\n", BITS, i + j, GetLastError()); bad = 1; break; }
            shared->tid[j] = id;
        }
        while (up < j) Sleep(1);
        while (j < BATCH) shared->tid[j++] = 0;
        SetEvent(ready); WaitForSingleObject(go, INFINITE);
        for (j = 0; j < BATCH && t[j] && shared->tid[j]; j++) { WaitForSingleObject(t[j], INFINITE); CloseHandle(t[j]); }
        if (bad) break;
    }
    bad |= compare("killed", i, r, c, b, 8 << 20);
    bad |= fiber_case();
    return bad;
}
static int live(void)
{
    static volatile LONG up; int j;
    for (j = 0; j < BATCH; j++) CloseHandle(CreateThread(NULL, 0, forever, (void *)&up, 0, NULL));
    while (up < BATCH) Sleep(1);
    SetEvent(ready); Sleep(up ? 0 : 1); return 0;
}
static HANDLE start(const char *exe, const char *mode)
{
    STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; char line[MAX_PATH + 16];
    sprintf(line, "\"%s\" %s", exe, mode);
    if (!CreateProcessA(exe, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) { DbgPrint("[THRSTORM] %s: error %lu\n", exe, GetLastError()); return NULL; }
    CloseHandle(pi.hThread); return pi.hProcess;
}
static ULONG free_mb(void) { MEMORYSTATUSEX m = { sizeof m }; GlobalMemoryStatusEx(&m); return (ULONG)(m.ullAvailPageFile >> 20); }
static int run(const char *exe, const char *name)
{
    HANDLE p = start(exe, "count"), w[2]; DWORD code = 99, r; int i, bad = 0; ULONG before, after;
    if (!p) return 1;
    w[0] = ready; w[1] = p;
    while ((r = WaitForMultipleObjects(2, w, FALSE, 600000)) == WAIT_OBJECT_0)
    {
        for (i = 0; i < BATCH; i++) if (shared->tid[i])
        {
            HANDLE t = OpenThread(THREAD_TERMINATE, FALSE, shared->tid[i]);
            if (!t || !TerminateThread(t, 9)) { bad = 1; DbgPrint("[THRSTORM] %s: can't end a thread, error %lu\n", name, GetLastError()); }
            if (t) CloseHandle(t);
        }
        SetEvent(go);
    }
    if (r != WAIT_OBJECT_0 + 1) { DbgPrint("[THRSTORM] %s: no answer for 600 s\n", name); TerminateProcess(p, 1); return 1; }
    GetExitCodeProcess(p, &code); CloseHandle(p); bad |= code != 0;
    before = free_mb();
    for (i = 0; i < CUT; i++)
    {
        if (!(p = start(exe, "live"))) return 1;
        WaitForSingleObject(ready, 60000);
        if (i % 2) TerminateProcess(p, 1); /* the others return from main with all their threads running */
        if (WaitForSingleObject(p, 60000) != WAIT_OBJECT_0) { bad = 1; DbgPrint("[THRSTORM] %s: process %d doesn't end\n", name, i); }
        CloseHandle(p);
    }
    Sleep(1000); after = free_mb();
    DbgPrint("[THRSTORM] %s middle %d: free commit %lu -> %lu MB\n", name, CUT, before, after);
    DbgPrint("[THRSTORM] %s: %s (child's code %lu)\n", name, bad ? "FAIL" : "ok", code);
    return bad;
}
int main(int argc, char **argv)
{
    char dir[MAX_PATH], exe[MAX_PATH]; int bad; HANDLE map;
    ready = CreateEventA(NULL, FALSE, FALSE, "thrstorm-ready"); go = CreateEventA(NULL, FALSE, FALSE, "thrstorm-go");
    map = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, sizeof(SHARED), "thrstorm-tids");
    shared = MapViewOfFile(map, FILE_MAP_ALL_ACCESS, 0, 0, 0);
    if (!ready || !go || !shared) return 3;
    if (argc > 1) return !strcmp(argv[1], "count") ? count() : live();
    setvbuf(stdout, NULL, _IONBF, 0);
#ifdef ON_WINDOWS
    GetModuleFileNameA(NULL, dir, sizeof dir); *strrchr(dir, '\\') = 0;
#else
    GetWindowsDirectoryA(dir, sizeof dir); dir[2] = 0; strcat(dir, "\\thrstorm");
#endif
    DbgPrint("[THRSTORM] start\n");
    sprintf(exe, "%s\\storm64.exe", dir); bad = run(exe, "64-bit");
    sprintf(exe, "%s\\storm32.exe", dir); bad |= run(exe, "32-bit");
    DbgPrint("[THRSTORM] %s\n[THRSTORM] done\n", bad ? "FAIL" : "PASS");
    return bad;
}
