/* reclaimtlb: when memory runs low the kernel takes pages of mapped files back and reuses them. A
 * processor that is running the program must stop using such a page before it is reused.
 *
 * One process on processor 1 keeps reading a mapped file and running code from another; both have
 * known contents in every page. This process, on processor 0, fills memory with a pattern of its own,
 * page by page. The kernel spares pages in recent use until less than 1 MB is free, so this has to
 * stay below that: it waits only when almost nothing is left, and goes on as soon as the kernel has
 * taken pages from somewhere. It doesn't free memory in between, because that would make every
 * processor forget its old pages and hide the bug. A wrong value, or a fault, is a page used after it
 * was taken away; c0000006 only means that no page was free for the process's own memory or a page
 * table. That can hit either process, so both try again. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

#define PAGE 4096u
#define PAGES 1024u             /* of each file */
#define SECONDS 180
#define FLOOR (96u * PAGE)      /* wait below this */
#define FILL 0xA5A5A5A5A5A5A5A5ull

static void say(const char *f, ...)
{
    char b[400]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a); OutputDebugStringA(b);
}

static const char *what = "start"; static volatile LONG at_page, retries; static int filling;

static LONG CALLBACK fault(EXCEPTION_POINTERS *e)
{
    DWORD c = e->ExceptionRecord->ExceptionCode;
    if (c < 0xC0000000) return EXCEPTION_CONTINUE_SEARCH;
    if (c == EXCEPTION_IN_PAGE_ERROR && ++retries < 200000) { Sleep(1); return EXCEPTION_CONTINUE_EXECUTION; }
    say("[RECLAIMTLB] FAIL exception %08lx at %p, %s, page %ld\n", c, e->ExceptionRecord->ExceptionAddress, what, at_page);
    if (filling) say("[RECLAIMTLB] done FAIL\n");       /* the reader's exit code says it for the reader */
    ExitProcess(2);
}

static ULONGLONG word(unsigned page, unsigned i) { return ((ULONGLONG)(page + 1) << 32) | (i * 2654435761u); }

/* Code: every page starts with a function that returns the page's number. */
static void code(BYTE *p, unsigned page)
{
#ifdef _M_ARM64
    DWORD *w = (DWORD *)p; w[0] = 0x52800000 | (page << 5); w[1] = 0xD65F03C0;   /* mov w0, #page; ret */
#else
    p[0] = 0xB8; *(DWORD UNALIGNED *)(p + 1) = page; p[5] = 0xC3;                 /* mov eax, page; ret */
#endif
}

static BYTE *map(int is_code)
{
    static BYTE buf[PAGE]; char name[MAX_PATH], dir[MAX_PATH]; unsigned p, i; DWORD n; HANDLE f, s; void *v;
    /* x86 boots have %TEMP% on the read-only live CD, and a scratch disk as C:. */
    if (!GetTempFileNameA("C:\\TEMP", "rcl", 0, name)) { GetTempPathA(sizeof dir, dir); GetTempFileNameA(dir, "rcl", 0, name); }
    f = CreateFileA(name, GENERIC_READ | GENERIC_WRITE | GENERIC_EXECUTE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) { say("[RECLAIMTLB] FAIL no file %s, error %lu\n", name, GetLastError()); ExitProcess(3); }
    for (p = 0; p < PAGES; p++) {
        for (i = 0; i < PAGE / 8; i++) ((ULONGLONG *)buf)[i] = word(p, i);
        if (is_code) code(buf, p);
        if (!WriteFile(f, buf, PAGE, &n, NULL) || n != PAGE) { say("[RECLAIMTLB] FAIL write, error %lu\n", GetLastError()); ExitProcess(3); }
    }
    FlushFileBuffers(f);
    s = CreateFileMappingA(f, NULL, is_code ? PAGE_EXECUTE_READ : PAGE_READONLY, 0, 0, NULL);
    v = s ? MapViewOfFile(s, is_code ? FILE_MAP_READ | FILE_MAP_EXECUTE : FILE_MAP_READ, 0, 0, 0) : NULL;
    if (!v) { say("[RECLAIMTLB] FAIL map, error %lu\n", GetLastError()); ExitProcess(3); }
    return v;
}

static int reader(HANDLE ready, HANDLE stop)
{
    ULONGLONG passes = 0, got, slow = 0; unsigned p, i, bad = 0; BYTE *data, *text; LARGE_INTEGER hz, a, b;
    QueryPerformanceFrequency(&hz);
    SetThreadAffinityMask(GetCurrentThread(), 2);
    AddVectoredExceptionHandler(1, fault);
    data = map(0); text = map(1);
    SetEvent(ready);
    while (WaitForSingleObject(stop, 0) != WAIT_OBJECT_0) {
        for (p = 0; p < PAGES; p++) {
            at_page = p; what = "reading"; i = (unsigned)(passes % (PAGE / 8));
            QueryPerformanceCounter(&a); got = ((volatile ULONGLONG *)(data + p * PAGE))[i]; QueryPerformanceCounter(&b);
            if ((b.QuadPart - a.QuadPart) * 20000 > hz.QuadPart) slow++;     /* over 50 us: probably a page fault */
            if (got != word(p, i) && ++bad <= 8)
                say("[RECLAIMTLB] FAIL page %u of the data reads %016I64x, not %016I64x%s\n", p, got, word(p, i), got == FILL ? " (the other process's memory)" : "");
            what = "running"; got = ((DWORD (*)(void))(text + p * PAGE))();
            if (got != p && ++bad <= 8) say("[RECLAIMTLB] FAIL page %u of the code returns %I64u\n", p, got);
        }
        passes++;
    }
    say("[RECLAIMTLB] reader: %I64u passes over %u pages, %I64u slow reads, %ld without a free page, %u wrong\n", passes, 2 * PAGES, slow, retries, bad);
    return bad != 0;
}

int main(int argc, char **argv)
{
    BYTE *mem; SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE }; STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi; MEMORYSTATUSEX ms = { sizeof ms }; SYSTEM_INFO info; HANDLE ready, stop;
    char self[MAX_PATH], cmd[MAX_PATH + 60]; DWORD code = 99, t0, wait; int rounds = 0; unsigned i; SIZE_T size, n; ULONGLONG low = ~0ull, below = 0;

    if (argc > 2) ExitProcess(reader((HANDLE)(ULONG_PTR)_strtoui64(argv[1], 0, 16), (HANDLE)(ULONG_PTR)_strtoui64(argv[2], 0, 16)));
    filling = 1; what = "filling memory"; AddVectoredExceptionHandler(1, fault);
    GetSystemInfo(&info);
    if (info.dwNumberOfProcessors < 2) { say("[RECLAIMTLB] FAIL needs two processors (--smp 2)\n[RECLAIMTLB] done FAIL\n"); return 1; }
    SetThreadAffinityMask(GetCurrentThread(), 1);
    ready = CreateEventA(&sa, TRUE, FALSE, NULL); stop = CreateEventA(&sa, TRUE, FALSE, NULL);
    GetModuleFileNameA(NULL, self, sizeof self);
    sprintf(cmd, "\"%s\" %I64x %I64x", self, (ULONGLONG)(ULONG_PTR)ready, (ULONGLONG)(ULONG_PTR)stop);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, TRUE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        say("[RECLAIMTLB] FAIL cannot start the reader, error %lu\n[RECLAIMTLB] done FAIL\n", GetLastError()); return 1;
    }
    { HANDLE h[2] = { ready, pi.hProcess }; WaitForMultipleObjects(2, h, FALSE, 120000); }
    for (t0 = GetTickCount(); GetTickCount() - t0 < SECONDS * 1000 && WaitForSingleObject(pi.hProcess, 0) != WAIT_OBJECT_0; rounds++) {
        GlobalMemoryStatusEx(&ms);
        for (size = (SIZE_T)ms.ullAvailPhys + (64u << 20), mem = NULL; !mem && size > 32u << 20; size -= 8u << 20)
            mem = VirtualAlloc(NULL, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if (!mem) { say("[RECLAIMTLB] cannot commit, error %lu\n", GetLastError()); Sleep(1000); continue; }
        size += 8u << 20;
        /* The time counts inside a round too: its last pages can each take seconds to come. */
        for (n = 0, wait = 0; n < size && wait < 3000 && GetTickCount() - t0 < SECONDS * 1000; ) {
            GlobalMemoryStatusEx(&ms); if (ms.ullAvailPhys < low) low = ms.ullAvailPhys;
            if (ms.ullAvailPhys < FLOOR) { Sleep(1); wait++; continue; }
            if (ms.ullAvailPhys < 1u << 20) below++;
            for (wait = 0, i = 0; i < 16 && n < size; i++, n += PAGE) {
                ULONGLONG *w = (ULONGLONG *)(mem + n); unsigned k;
                for (k = 0; k < PAGE / 8; k++) w[k] = FILL;
            }
        }
        VirtualFree(mem, 0, MEM_RELEASE);
    }
    SetEvent(stop);
    if (WaitForSingleObject(pi.hProcess, 60000) != WAIT_OBJECT_0) { say("[RECLAIMTLB] FAIL the reader hangs\n"); TerminateProcess(pi.hProcess, 98); }
    else GetExitCodeProcess(pi.hProcess, &code);
    if (!below) { say("[RECLAIMTLB] FAIL never below 1 MB free, so this proves nothing\n"); code = 1; }
    say("[RECLAIMTLB] %d rounds, %I64u KB free at the lowest, %I64u pages written below 1 MB, %ld without a free page\n[RECLAIMTLB] done %s\n", rounds, low >> 10, below * 16, retries, code ? "FAIL" : "PASS");
    ExitProcess(code != 0);
}
