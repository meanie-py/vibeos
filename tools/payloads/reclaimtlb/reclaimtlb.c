/* reclaimtlb: when memory runs low the kernel takes pages of mapped files back and reuses them. A
 * processor that is running the program must stop using such a page before it is reused.
 *
 * One process on processor 1 keeps reading a mapped file and running code from another; both have
 * known contents in every page. This process, on processor 0, uses up memory with a pattern of its
 * own and gives it back, again and again. A wrong value, or a fault, is a page used after it was
 * taken away. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

#define PAGE 4096u
#define PAGES 1024u             /* of each file */
#define SECONDS 180
#define CHUNK (1u << 20)
#define CHUNKS 4096
#define FILL 0xA5A5A5A5A5A5A5A5ull

static void say(const char *f, ...)
{
    char b[400]; va_list a; va_start(a, f); vsnprintf(b, sizeof b, f, a); va_end(a); OutputDebugStringA(b);
}

static const char *what = "start"; static volatile LONG at_page;

static LONG CALLBACK fault(EXCEPTION_POINTERS *e)
{
    DWORD c = e->ExceptionRecord->ExceptionCode;
    if (c < 0xC0000000) return EXCEPTION_CONTINUE_SEARCH;
    say("[RECLAIMTLB] FAIL exception %08lx at %p, %s, page %ld\n", c, e->ExceptionRecord->ExceptionAddress, what, at_page);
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
    ULONGLONG passes = 0, got; unsigned p, i, bad = 0; BYTE *data, *text;
    SetThreadAffinityMask(GetCurrentThread(), 2);
    AddVectoredExceptionHandler(1, fault);
    data = map(0); text = map(1);
    SetEvent(ready);
    while (WaitForSingleObject(stop, 0) != WAIT_OBJECT_0) {
        for (p = 0; p < PAGES; p++) {
            at_page = p; what = "reading"; i = (unsigned)(passes % (PAGE / 8));
            got = ((volatile ULONGLONG *)(data + p * PAGE))[i];
            if (got != word(p, i) && ++bad <= 8)
                say("[RECLAIMTLB] FAIL page %u of the data reads %016I64x, not %016I64x%s\n", p, got, word(p, i), got == FILL ? " (the other process's memory)" : "");
            what = "running"; got = ((DWORD (*)(void))(text + p * PAGE))();
            if (got != p && ++bad <= 8) say("[RECLAIMTLB] FAIL page %u of the code returns %I64u\n", p, got);
        }
        passes++;
    }
    say("[RECLAIMTLB] reader: %I64u passes over %u pages, %u wrong\n", passes, 2 * PAGES, bad);
    return bad != 0;
}

int main(int argc, char **argv)
{
    static BYTE *mem[CHUNKS]; SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE }; STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi; MEMORYSTATUSEX ms = { sizeof ms }; SYSTEM_INFO info; HANDLE ready, stop;
    char self[MAX_PATH], cmd[MAX_PATH + 60]; DWORD code = 99, t0; int n, rounds = 0; unsigned i; ULONGLONG low = ~0ull;

    if (argc > 2) ExitProcess(reader((HANDLE)(ULONG_PTR)_strtoui64(argv[1], 0, 16), (HANDLE)(ULONG_PTR)_strtoui64(argv[2], 0, 16)));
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
        for (n = 0; n < CHUNKS && (mem[n] = VirtualAlloc(NULL, CHUNK, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)); n++) {
            for (i = 0; i < CHUNK / 8; i++) ((volatile ULONGLONG *)mem[n])[i] = FILL;
            GlobalMemoryStatusEx(&ms); if (ms.ullAvailPhys < low) low = ms.ullAvailPhys;
            if (ms.ullAvailPhys < 2u << 20) { n++; break; }
        }
        Sleep(300);
        while (n--) VirtualFree(mem[n], 0, MEM_RELEASE);
    }
    SetEvent(stop);
    if (WaitForSingleObject(pi.hProcess, 60000) != WAIT_OBJECT_0) { say("[RECLAIMTLB] FAIL the reader hangs\n"); TerminateProcess(pi.hProcess, 98); }
    else GetExitCodeProcess(pi.hProcess, &code);
    say("[RECLAIMTLB] %d rounds, %I64u KB free at the lowest\n[RECLAIMTLB] done %s\n", rounds, low >> 10, code ? "FAIL" : "PASS");
    ExitProcess(code != 0);
}
