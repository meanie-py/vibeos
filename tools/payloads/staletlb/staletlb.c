/* A page taken away on one processor must be gone on the others too. One thread writes to a page
 * without pause on processor 1; the main thread, on processor 0, protects, unmaps or decommits it.
 * Once that call has returned, the writer must fault on its next write. A writer that carries on
 * is using a stale address translation, and writes into a page that may have a new owner.
 *
 * Copy-on-write takes a page away as well: the first write to a private view of a file puts a copy in
 * its place. There a thread reads on processor 1, and must see what processor 0 has written. The same
 * goes for a program's own global variables, whose pages come from its file.
 *
 * Free releases many pages at once, the writer's first. A page beside them in the same page table stays,
 * so that the table stays too: taking away a table is a flush of its own. New pages must then be zero.
 *
 * Each kind runs in several new processes: what the kernel knows about where a process runs is kept
 * per process, and can be right by accident in one of them (a kernel with the bug passed one boot in
 * three when all of this ran in one process). */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>

#define ROUNDS 25               /* in a process */
#define PROCESSES 6             /* for each kind */

static volatile LONG *page;     /* what the writer writes to */
static volatile LONG written;   /* the writer's count, in a page that stays */
static volatile LONG faulted, stop;
static HANDLE resume;
static int failed;

static void say(const char *fmt, ...)
{
    char b[300]; va_list ap;
    va_start(ap, fmt); vsnprintf(b, sizeof b, fmt, ap); va_end(ap); b[sizeof b - 1] = 0;
    OutputDebugStringA(b);
    fputs(b, stdout); fflush(stdout);
}

static LONG CALLBACK fault(EXCEPTION_POINTERS *e)
{
    EXCEPTION_RECORD *r = e->ExceptionRecord;
    if (r->ExceptionCode != EXCEPTION_ACCESS_VIOLATION || (r->ExceptionInformation[1] & ~(ULONG_PTR)4095) != (ULONG_PTR)page)
        return EXCEPTION_CONTINUE_SEARCH;
    faulted = 1;
    WaitForSingleObject(resume, INFINITE);  /* the page is back: write again */
    return EXCEPTION_CONTINUE_EXECUTION;
}

static DWORD WINAPI writer(void *unused)
{
    LONG n = 0;
    while (!stop) { page[0] = ++n; written = n; }
    return 0;
}

static double ms(void)
{
    LARGE_INTEGER t, f; QueryPerformanceCounter(&t); QueryPerformanceFrequency(&f);
    return t.QuadPart * 1000.0 / f.QuadPart;
}

/* The writer is at work again. */
static int busy(void)
{
    LONG n = written; double t = ms();
    while (written - n < 1000) if (ms() - t > 10000) return 0;
    return 1;
}

enum { PROTECT, UNMAP, UNMAPFILE, DECOMMIT, FREE, COPY, GLOBAL };
static const char *const names[] = { "protect", "unmap", "unmap a file", "decommit", "free", "copy on write", "global variable" };

static volatile LONG reads, oldreads, wrote;     /* the reader's counts; the first write is done */

static DWORD WINAPI reader(void *unused)
{
    while (!stop) {
        volatile LONG *p = page; LONG after, v;
        if (!p) { InterlockedIncrement(&reads); continue; }
        after = wrote; MemoryBarrier();
        v = *p;
        if (after && v != 2) oldreads++;
        reads++;
    }
    return 0;
}

/* The reader has started and finished at least one more loop, so it has seen the last change. */
static int reader_on(LONG more)
{
    LONG n = reads; double t = ms();
    while (reads - n < more) if (ms() - t > 10000) return 0;
    return 1;
}

#define FREED 256               /* pages; with the one that stays, all in one page table */
#define TABLE 0x200000          /* what a page table maps */

/* Addresses for new pages, reserved early: the ones just freed must stay empty for the writer to fault. */
static void *fresh;

/* New pages while the writer may still be writing: how many of them aren't zero. */
static int dirty(void)
{
    volatile LONG *p = VirtualAlloc(fresh, FREED * 4096, MEM_COMMIT, PAGE_READWRITE); int i, bad = 0;
    if (!p) return -1;
    for (i = 0; i < FREED; i++) if (p[i * 1024]) bad++;
    VirtualFree(fresh, FREED * 4096, MEM_DECOMMIT);
    return bad;
}

/* All of them again, each written once so that it's there. */
static void *many(void *at)
{
    volatile char *p = VirtualAlloc(at, FREED * 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE); int i;
    if (p) for (i = 0; i < FREED; i++) p[i * 4096 + 8] = 1;
    return (void *)p;
}

static HANDLE scratch(char *name)
{
    char dir[MAX_PATH] = "";
    /* x86 boots have %TEMP% on the read-only live CD, and a scratch disk as C:. */
    if (!GetTempFileNameA("C:\\TEMP", "tlb", 0, name)) { GetTempPathA(sizeof dir, dir); GetTempFileNameA(dir, "tlb", 0, name); }
    return CreateFileA(name, GENERIC_READ | GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
}

/* A page of initialised data for each round: only the first write to it copies it. */
#define P1 { 1 }
#define P5 P1, P1, P1, P1, P1
static __attribute__((aligned(4096))) volatile LONG globals[ROUNDS][1024] = { P5, P5, P5, P5, P5 };

static void copy(int k)
{
    static LONG first[1024] = { 1 }; char name[MAX_PATH] = ""; DWORD n; int i, bad = 0; LONG most = 0; HANDLE section, thread;
    HANDLE file = scratch(name);
    if (file == INVALID_HANDLE_VALUE || !WriteFile(file, first, sizeof first, &n, NULL)) { say("[STALETLB] FAIL copy on write: no file %s, error %lu\n", name, GetLastError()); failed = 1; return; }
    section = CreateFileMappingA(file, NULL, PAGE_WRITECOPY, 0, 0, NULL);
    thread = CreateThread(NULL, 0, reader, NULL, CREATE_SUSPENDED, NULL);
    if (!section || !thread || !SetThreadAffinityMask(thread, 2)) { say("[STALETLB] FAIL copy on write: no section or reader, error %lu\n", GetLastError()); failed = 1; return; }
    ResumeThread(thread);
    for (i = 0; i < ROUNDS; i++) {
        volatile LONG *p = k == GLOBAL ? globals[i] : MapViewOfFile(section, FILE_MAP_COPY, 0, 0, 0); double t;
        if (!p || *p != 1) { say("[STALETLB] FAIL copy on write: no fresh view, error %lu\n", GetLastError()); failed = 1; break; }
        oldreads = 0; wrote = 0; page = p;
        if (!reader_on(1000)) { say("[STALETLB] FAIL copy on write: the reader stopped\n"); failed = 1; break; }
        *p = 2; MemoryBarrier(); wrote = 1;
        for (t = ms(); ms() - t < 50; ) ;
        page = NULL;
        if (!reader_on(1000)) { say("[STALETLB] FAIL copy on write: the reader stopped\n"); failed = 1; break; }
        if (oldreads) { bad++; if (oldreads > most) most = oldreads; }
        if (k == COPY) UnmapViewOfFile((void *)p);
    }
    say("[STALETLB] %s %s: %d of %d rounds read the old page after the write, %ld reads at most\n", bad ? "FAIL" : "ok", names[k], bad, i, most);
    if (bad) failed = 1;
    stop = 1; WaitForSingleObject(thread, 10000);
}

static void kind(int k)
{
    HANDLE section = NULL, file = INVALID_HANDLE_VALUE, thread; void *at; DWORD old; int i, bad = 0, foreign = 0; LONG most = 0; BOOL ok = TRUE;

    if (k == COPY || k == GLOBAL) { copy(k); return; }
    if (k == UNMAP || k == UNMAPFILE) {
        char name[MAX_PATH] = "";
        if (k == UNMAPFILE) {
            file = scratch(name);
            if (file == INVALID_HANDLE_VALUE) { say("[STALETLB] FAIL %s: no file %s, error %lu\n", names[k], name, GetLastError()); failed = 1; return; }
        }
        section = CreateFileMappingA(file, NULL, PAGE_READWRITE, 0, 4096, NULL);
        at = MapViewOfFile(section, FILE_MAP_WRITE, 0, 0, 0);
    } else if (k == FREE) {
        /* Room for a whole table; its first page stays, the others come after it. */
        char *room = VirtualAlloc(NULL, 2 * TABLE, MEM_RESERVE, PAGE_READWRITE), *table = (char *)(((ULONG_PTR)room + TABLE - 1) & ~(ULONG_PTR)(TABLE - 1));
        volatile char *stays;
        fresh = VirtualAlloc(NULL, FREED * 4096, MEM_RESERVE, PAGE_READWRITE);
        VirtualFree(room, 0, MEM_RELEASE);
        stays = VirtualAlloc(table, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
        if (stays) *stays = 1;
        at = stays ? many(table + 0x10000) : NULL;
    } else at = VirtualAlloc(NULL, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!at) { say("[STALETLB] FAIL %s: no page, error %lu\n", names[k], GetLastError()); failed = 1; return; }
    page = at; stop = 0; faulted = 0;
    thread = CreateThread(NULL, 0, writer, NULL, CREATE_SUSPENDED, NULL);
    if (!thread || !SetThreadAffinityMask(thread, 2)) { say("[STALETLB] FAIL %s: no writer, error %lu\n", names[k], GetLastError()); failed = 1; return; }
    ResumeThread(thread);

    for (i = 0; i < ROUNDS; i++) {
        LONG n, more; double t;
        if (!busy()) { say("[STALETLB] FAIL %s: the writer stopped in round %d\n", names[k], i); failed = 1; break; }
        if (k == PROTECT) ok = VirtualProtect(at, 4096, PAGE_NOACCESS, &old);
        else if (section) ok = UnmapViewOfFile(at);
        else if (k == FREE) ok = VirtualFree(at, 0, MEM_RELEASE);
        else ok = VirtualFree(at, 4096, MEM_DECOMMIT);
        n = written;
        if (ok && k == FREE && dirty()) foreign++;
        if (!ok) { say("[STALETLB] FAIL %s: error %lu\n", names[k], GetLastError()); failed = 1; break; }
        for (t = ms(); !faulted && ms() - t < 200; ) ;
        more = written - n;
        /* A write from before the call may still be waiting to be counted. */
        if (more > 1) { bad++; if (more > most) most = more; }
        /* A thread switch on its processor ends the stale translation at the latest. */
        for (t = ms(); !faulted && ms() - t < 10000; ) Sleep(1);
        if (!faulted) { say("[STALETLB] FAIL %s: the writer never faulted\n", names[k]); failed = 1; break; }
        if (k == PROTECT) ok = VirtualProtect(at, 4096, PAGE_READWRITE, &old);
        else if (section) ok = MapViewOfFileEx(section, FILE_MAP_WRITE, 0, 0, 0, at) == at;
        else if (k == FREE) ok = many(at) == at;
        else ok = VirtualAlloc(at, 4096, MEM_COMMIT, PAGE_READWRITE) == at;
        if (!ok) { say("[STALETLB] FAIL %s: the page did not come back, error %lu\n", names[k], GetLastError()); failed = 1; break; }
        faulted = 0; SetEvent(resume);
    }
    say("[STALETLB] %s %s: %d of %d rounds wrote on after the page was gone, %ld writes at most\n",
        bad ? "FAIL" : "ok", names[k], bad, i, most);
    if (foreign) { say("[STALETLB] FAIL %s: new pages were missing or not zero in %d rounds\n", names[k], foreign); failed = 1; }
    if (bad) failed = 1;
    if (i < ROUNDS) return;     /* the writer may be stuck in its fault: leave it */
    stop = 1; WaitForSingleObject(thread, 10000); CloseHandle(thread);
    if (section) { UnmapViewOfFile(at); CloseHandle(section); }
    if (file != INVALID_HANDLE_VALUE) CloseHandle(file);
}

/* One kind in a new process of this program. */
static void child(const char *self, int k)
{
    char cmd[MAX_PATH + 20]; STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; DWORD code = 99;
    sprintf(cmd, "\"%s\" %d", self, k);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        say("[STALETLB] FAIL cannot start a process, error %lu\n", GetLastError()); failed = 1; return;
    }
    if (WaitForSingleObject(pi.hProcess, 120000) != WAIT_OBJECT_0) TerminateProcess(pi.hProcess, 98);
    else GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread); CloseHandle(pi.hProcess);
    if (code > 1) say("[STALETLB] FAIL %s: the process ended with %lu\n", names[k], code);
    if (code) failed = 1;
}

int main(int argc, char **argv)
{
    SYSTEM_INFO si; char self[MAX_PATH]; int k, i;
    GetSystemInfo(&si);
    if (si.dwNumberOfProcessors < 2) { say("[STALETLB] FAIL needs two processors (--smp 2)\n[STALETLB] done FAIL\n"); return 1; }
    SetThreadAffinityMask(GetCurrentThread(), 1);
    if (argc > 1) {
        resume = CreateEventA(NULL, FALSE, FALSE, NULL);
        AddVectoredExceptionHandler(1, fault);
        kind(atoi(argv[1]));
        ExitProcess(failed);
    }
    GetModuleFileNameA(NULL, self, sizeof self);
    for (k = PROTECT; k <= GLOBAL; k++) for (i = 0; i < PROCESSES; i++) child(self, k);
    say("[STALETLB] done %s\n", failed ? "FAIL" : "PASS");
    ExitProcess(failed);
}
