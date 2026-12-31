// A thread's stack has to grow while no more memory can be committed. The program gets its stack
// overflow and the system goes on. Where in its page the stack ends decides how much is left for the
// handler, so this tries 16 places. On Windows 11, where a job's memory limit stands in for the full
// commit, the handler runs in all of them.
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void say(const char *f, ...)
{
    char b[300]; va_list a; va_start(a, f); int n = vsnprintf(b, sizeof b, f, a); va_end(a);
    OutputDebugStringA(b); DWORD w; WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), b, n, &w, NULL);
}

static volatile LONG depth;
static volatile DWORD first;

// No output here: there is hardly any stack left.
static LONG CALLBACK caught(EXCEPTION_POINTERS *e)
{
    first = e->ExceptionRecord->ExceptionCode;
    TerminateProcess(GetCurrentProcess(), first == EXCEPTION_STACK_OVERFLOW ? 101 : first);
    return EXCEPTION_CONTINUE_SEARCH;
}

static __declspec(noinline) int deeper(int n)
{
    volatile char page[3000]; page[n % 3000] = (char)n; depth = n;
    return n > 100000 ? 0 : deeper(n + 1) + page[n % 3000];
}

static HANDLE go;
static int shift;
static volatile char *keep;

static DWORD WINAPI recurse(void *p)
{
    (void)p; WaitForSingleObject(go, INFINITE);
    keep = __builtin_alloca(shift + 16); keep[0] = 1; return deeper(1);
}

static int child(int fill)
{
    AddVectoredExceptionHandler(1, caught); go = CreateEventA(NULL, TRUE, FALSE, NULL);
    HANDLE t = CreateThread(NULL, 16 << 20, recurse, NULL, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
    if (!t) return 1;
    Sleep(200);
    SIZE_T got = 0;
    if (fill) for (SIZE_T step = 16 << 20; step >= 4096; step /= 2)
        while (got < (SIZE_T)16 << 30 && VirtualAlloc(NULL, step, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE)) got += step;
    // Full means full: other programs may give some back meanwhile.
    for (int refused = 0, k = 0; fill && refused < 20; k++) {
        if (k > 10000) return 2;
        if (VirtualAlloc(NULL, 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE)) refused = 0; else refused++;
    }
    SetEvent(go); WaitForSingleObject(t, 60000);
    return 3;
}

static DWORD run(const char *arg)
{
    char me[MAX_PATH], line[MAX_PATH + 20]; GetModuleFileNameA(NULL, me, MAX_PATH); sprintf(line, "\"%s\" %s", me, arg);
    STARTUPINFOA s = { sizeof s }; PROCESS_INFORMATION p; DWORD code = 0;
    if (!CreateProcessA(me, line, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &s, &p)) return GetLastError();
    HANDLE job = CreateJobObjectA(NULL, NULL); JOBOBJECT_EXTENDED_LIMIT_INFORMATION l; memset(&l, 0, sizeof l);
    l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY; l.ProcessMemoryLimit = 256 << 20;
    BOOL set = SetInformationJobObject(job, JobObjectExtendedLimitInformation, &l, sizeof l), in = AssignProcessToJobObject(job, p.hProcess);
    ResumeThread(p.hThread); DWORD w = WaitForSingleObject(p.hProcess, 120000); GetExitCodeProcess(p.hProcess, &code);
    say("[STACKFULL] %s: job limit %d %d, waited %lu, exit code %lx\n", arg, set, in, w, code);
    if (w) TerminateProcess(p.hProcess, 99);
    CloseHandle(p.hThread); CloseHandle(p.hProcess); CloseHandle(job); return code;
}

int main(int argc, char **argv)
{
    if (argc > 1) { shift = argc > 2 ? atoi(argv[2]) : 0; return child(!strcmp(argv[1], "full")); }
    say("[STACKFULL] start\n");
    // 101: the handler ran. It has to with memory free. With none left it may run out of stack itself
    // (the roadmap's entry on SetThreadStackGuarantee), but never everywhere.
    int ran[2] = { 0, 0 };
    for (int full = 1; full >= 0; full--)
        for (int k = 0; k < 4096; k += 256) {
            char a[32]; sprintf(a, "%s %d", full ? "full" : "free", k); ran[full] += run(a) == 101;
        }
    BOOL ok = ran[0] == 16 && ran[1] > 0;
    say("[STACKFULL] the handler ran in %d of 16 places without memory, %d of 16 with\n", ran[1], ran[0]);
    say("[STACKFULL] done %s\n", ok ? "PASS" : "FAIL"); return !ok;
}
