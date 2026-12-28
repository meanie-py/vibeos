/* What the system still holds after threads and processes have ended.
 *
 * csrss opens a handle to every thread and process that registers with it. The kernel tells it when
 * a thread ends, and it closes the handle; until then the thread object stays. The kernel once sent
 * the wrong message type, and every ended thread stayed until its process ended.
 *
 * It also checks what a thread does that got an APC, a second suspend or its end before it first ran.
 *
 * With no arguments this counts. "threads <how>" and "process <how>" are the copies it starts. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *format, ...);
LONG WINAPI NtQuerySystemInformation(ULONG, void *, ULONG, ULONG *);

#define THREADS 500
#define BATCH 50
#define PROCESSES 200
#define SLACK 60 /* what the rest of the system may start or end meanwhile */

/* ---- the copies ---- */

static HANDLE go;

static DWORD WINAPI returns(void *unused) { MSG msg; PeekMessageA(&msg, NULL, 0, 0, PM_NOREMOVE); return 0; }
static DWORD WINAPI waits(void *unused) { WaitForSingleObject(go, INFINITE); return 0; }

static int make_threads(const char *how)
{
    HANDLE ready = OpenEventA(EVENT_ALL_ACCESS, FALSE, "threadend_ready");
    HANDLE next = OpenEventA(EVENT_ALL_ACCESS, FALSE, "threadend_next");
    HANDLE threads[BATCH];
    int i, j, round, kill = !strcmp(how, "killed"), unborn = !strcmp(how, "unstarted"), failed = 0;

    go = CreateEventA(NULL, TRUE, FALSE, NULL);
    /* The first round fills caches; the two after it are the ones compared. */
    for (round = 0; round < 3; round++)
    {
        for (i = 0; i < THREADS; i += BATCH)
        {
            for (j = 0; j < BATCH; j++)
            {
                threads[j] = CreateThread(NULL, 0x10000, kill ? waits : returns, NULL,
                                          STACK_SIZE_PARAM_IS_A_RESERVATION | (unborn ? CREATE_SUSPENDED : 0), NULL);
                if (!threads[j]) { failed++; continue; }
                if (unborn) TerminateThread(threads[j], 1);
            }
            if (kill)
            {
                Sleep(200);
                for (j = 0; j < BATCH; j++) TerminateThread(threads[j], 1);
            }
            for (j = 0; j < BATCH; j++)
                if (threads[j])
                {
                    if (WaitForSingleObject(threads[j], 30000)) failed++;
                    CloseHandle(threads[j]);
                }
        }
        SetEvent(ready);
        WaitForSingleObject(next, INFINITE);
    }
    return failed;
}

static int be_process(const char *how)
{
    int i;

    if (!strcmp(how, "returns")) return 0;
    go = CreateEventA(NULL, TRUE, FALSE, NULL);
    for (i = 0; i < 4; i++) CloseHandle(CreateThread(NULL, 0, waits, NULL, 0, NULL));
    SetEvent(OpenEventA(EVENT_ALL_ACCESS, FALSE, "threadend_ready"));
    Sleep(INFINITE);
    return 0;
}

/* ---- before the first run ---- */

/* What one thread did, in order: L the loader's thread attach, A and B its two APCs, S its start. */
static char did[8];
static volatile LONG steps;
static int early_bad;

static void step(char what) { LONG i = InterlockedIncrement(&steps) - 1; if (i < 7) did[i] = what; }
static void NTAPI attach(void *module, DWORD reason, void *unused) { if (reason == DLL_THREAD_ATTACH) step('L'); }
#ifdef __i386__
__attribute__((section(".CRT$XLF"), used)) static PIMAGE_TLS_CALLBACK on_attach = attach;
#else
__attribute__((section(".CRT$XLF"), used)) static const PIMAGE_TLS_CALLBACK on_attach = attach;
#endif
static void CALLBACK apc(ULONG_PTR what) { step((char)what); }
static DWORD WINAPI starts(void *unused) { step('S'); return 7; }

static void early(const char *what, int apcs, int suspends, int end, const char *expected, DWORD expected_code)
{
    int i, j, wrong = 0;
    char seen[8] = "";
    DWORD code = 0;

    for (i = 0; i < 100; i++)
    {
        HANDLE thread;

        memset(did, 0, sizeof(did));
        steps = 0;
        thread = CreateThread(NULL, 0, starts, NULL, CREATE_SUSPENDED, NULL);
        for (j = 0; j < apcs; j++) if (!QueueUserAPC(apc, thread, 'A' + j)) wrong++;
        for (j = 0; j < suspends; j++) if (SuspendThread(thread) != j + 1) wrong++;
        if (end) TerminateThread(thread, 1);
        else for (j = suspends + 1; j > 0; j--)
        {
            /* Nothing may run until the last resume. */
            if (suspends) Sleep(1);
            if (steps || ResumeThread(thread) != j) wrong++;
        }
        if (WaitForSingleObject(thread, 30000)) { wrong++; strcpy(did, "stuck"); }
        GetExitCodeThread(thread, &code);
        CloseHandle(thread);
        if (code != expected_code || strcmp(did, expected)) { wrong++; memcpy(seen, did, sizeof(seen)); }
        if (!strcmp(did, "stuck")) break;
    }
    if (wrong) early_bad = 1;
    DbgPrint("[THREADEND] %s %d-bit, %s: \"%s\" expected, %d wrong%s%s\n", wrong ? "FAIL" : "PASS",
             (int)sizeof(void *) * 8, what, expected, wrong, wrong ? ", last " : "", seen);
    printf("%s %d-bit, %s: \"%s\" expected, %d wrong, last seen \"%s\" code %lu\n", wrong ? "FAIL" : "PASS",
           (int)sizeof(void *) * 8, what, expected, wrong, wrong ? seen : did, code);
}

static int all_early(void)
{
    early("started suspended", 0, 0, 0, "LS", 7);
    early("one APC before the first run", 1, 0, 0, "LAS", 7);
    early("two APCs before the first run", 2, 0, 0, "LABS", 7);
    early("two APCs and two more suspends", 2, 2, 0, "LABS", 7);
    early("ended before the first run", 0, 0, 1, "", 1);
    early("ended with an APC and a second suspend", 1, 1, 1, "", 1);
    return early_bad;
}

/* ---- the count ---- */
#ifdef _WIN64

static struct count { LONG threads, processes, csrss, pages; } now;
static HANDLE ready, next;
static int bad;

/* SYSTEM_POOLTAG */
struct tag { char name[4]; ULONG paged_allocs, paged_frees; SIZE_T paged_used; ULONG allocs, frees; SIZE_T used; };

static struct count count(void)
{
    static ULONG_PTR space[1 << 18];
    ULONG *buffer = (ULONG *)space, i;
    char *at = (char *)space;
    struct count c = {-1, -1, -1, -1};

    if (NtQuerySystemInformation(22 /* SystemPoolTagInformation */, space, sizeof(space), NULL) >= 0)
        for (i = 0; i < buffer[0]; i++)
        {
            struct tag *tag = (struct tag *)&space[1] + i;
            if (!memcmp(tag->name, "Thre", 4)) c.threads = tag->allocs - tag->frees;
            if (!memcmp(tag->name, "Proc", 4)) c.processes = tag->allocs - tag->frees;
        }
    if (NtQuerySystemInformation(2 /* SystemPerformanceInformation */, space, sizeof(space), NULL) >= 0)
        c.pages = buffer[44 / 4]; /* AvailablePages */
    if (NtQuerySystemInformation(5 /* SystemProcessInformation */, space, sizeof(space), NULL) >= 0)
        for (;;)
        {
            WCHAR *name = *(WCHAR **)(at + 64); /* ImageName.Buffer */
            if (name && !lstrcmpiW(name, L"csrss.exe")) c.csrss = *(ULONG *)(at + 96); /* HandleCount */
            if (!*(ULONG *)at) break;
            at += *(ULONG *)at;
        }
    return c;
}

/* The counts once they stop falling: the last references go a moment after the wait ends. */
static struct count settled(void)
{
    struct count a, b = count();
    int i;

    for (i = 0; i < 10; i++)
    {
        a = b;
        Sleep(1000);
        b = count();
        if (i && b.threads >= a.threads && b.processes >= a.processes && b.csrss >= a.csrss) break;
    }
    return b;
}

static void compare(const char *what, struct count a, struct count b)
{
    int known = a.threads >= 0 && a.processes >= 0 && a.csrss >= 0;
    int ok = known && b.threads - a.threads < SLACK && b.processes - a.processes < SLACK && b.csrss - a.csrss < SLACK;

    if (!ok) bad++;
    DbgPrint("[THREADEND] %s %s: thread objects %ld -> %ld, process objects %ld -> %ld, csrss handles %ld -> %ld, "
             "free pages %ld -> %ld\n", ok ? "PASS" : "FAIL", what, a.threads, b.threads, a.processes, b.processes,
             a.csrss, b.csrss, a.pages, b.pages);
}

static int start(const char *exe, const char *args, DWORD flags, PROCESS_INFORMATION *pi)
{
    char line[2 * MAX_PATH];
    STARTUPINFOA si = {sizeof(si)};

    wsprintfA(line, "\"%s\" %s", exe, args);
    if (CreateProcessA(exe, line, NULL, NULL, FALSE, flags, NULL, NULL, &si, pi)) return 1;
    DbgPrint("[THREADEND] FAIL cannot start %s: %lu\n", line, GetLastError());
    bad++;
    return 0;
}

static void finish(PROCESS_INFORMATION *pi)
{
    if (WaitForSingleObject(pi->hProcess, 60000)) { DbgPrint("[THREADEND] FAIL a process did not end\n"); bad++; }
    CloseHandle(pi->hThread);
    CloseHandle(pi->hProcess);
}

static void threads(const char *exe, const char *bits, const char *how)
{
    PROCESS_INFORMATION pi;
    struct count first, last;
    char text[80];
    DWORD code = 1;

    wsprintfA(text, "threads %s", how);
    if (!start(exe, text, 0, &pi)) return;
    if (WaitForSingleObject(ready, 180000)) { DbgPrint("[THREADEND] FAIL %s %s: stuck\n", bits, text); bad++; }
    first = settled();
    SetEvent(next);
    WaitForSingleObject(ready, 180000);
    SetEvent(next);
    WaitForSingleObject(ready, 180000);
    last = settled();
    SetEvent(next);
    WaitForSingleObject(pi.hProcess, 60000);
    GetExitCodeProcess(pi.hProcess, &code);
    if (code) { DbgPrint("[THREADEND] FAIL %s %s: exit code %lu\n", bits, text, code); bad++; }
    finish(&pi);
    wsprintfA(text, "%s, %d threads %s", bits, 2 * THREADS, how);
    compare(text, first, last);
}

static void processes(const char *exe, const char *bits, const char *how)
{
    PROCESS_INFORMATION pi;
    struct count first = {0}, last;
    char text[80];
    int i, unborn = !strcmp(how, "unstarted"), killed = !strcmp(how, "killed");

    wsprintfA(text, "process %s", how);
    for (i = 0; i < PROCESSES + 5; i++)
    {
        if (i == 5) first = settled();
        if (!start(exe, text, unborn ? CREATE_SUSPENDED : 0, &pi)) return;
        if (killed) WaitForSingleObject(ready, 60000);
        if (killed || unborn) TerminateProcess(pi.hProcess, 1);
        finish(&pi);
    }
    last = settled();
    wsprintfA(text, "%s, %d processes %s", bits, PROCESSES, how);
    compare(text, first, last);
}

static void all(const char *exe, const char *bits)
{
    PROCESS_INFORMATION pi;
    DWORD code = 1;

    if (start(exe, "early", 0, &pi))
    {
        if (WaitForSingleObject(pi.hProcess, 180000)) TerminateProcess(pi.hProcess, 2);
        WaitForSingleObject(pi.hProcess, 10000);
        GetExitCodeProcess(pi.hProcess, &code);
        if (code) { DbgPrint("[THREADEND] FAIL %s early: exit code %lu\n", bits, code); bad++; }
        finish(&pi);
    }
    threads(exe, bits, "returned");
    threads(exe, bits, "killed");
    threads(exe, bits, "unstarted");
    processes(exe, bits, "returns");
    processes(exe, bits, "killed");
    processes(exe, bits, "unstarted");
}

static int measure(void)
{
    char path[MAX_PATH];

    ready = CreateEventA(NULL, FALSE, FALSE, "threadend_ready");
    next = CreateEventA(NULL, FALSE, FALSE, "threadend_next");
    now = settled();
    GetModuleFileNameA(NULL, path, sizeof(path));
    all(path, "64-bit");
#ifdef __x86_64__
    GetSystemWindowsDirectoryA(path, sizeof(path));
    lstrcpyA(path + 2, "\\threadend\\threadend32.exe");
    all(path, "32-bit");
#endif
    DbgPrint("[THREADEND] start to end: free pages %ld -> %ld\n", now.pages, count().pages);
    DbgPrint("[THREADEND] done VERDICT=%s\n", bad ? "FAIL" : "PASS");
    return bad;
}
#else
static int measure(void) { return 1; }
#endif

int main(int argc, char **argv)
{
    if (argc == 2 && !strcmp(argv[1], "early")) return all_early();
    if (argc == 3 && !strcmp(argv[1], "threads")) return make_threads(argv[2]);
    if (argc == 3 && !strcmp(argv[1], "process")) return be_process(argv[2]);
    return measure();
}
