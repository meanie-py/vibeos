/*
 * procinfo: system information classes 5, 57 and 58, asked by a 64-bit and a 32-bit program.
 *
 * Class 57 is class 5 with a longer record per thread. The 64-bit program finds its own thread
 * in both lists and compares them, then starts the 32-bit build of this file, which does the
 * same through WoW64 (the 64-bit kernel's records have to be laid out again for it).
 *
 * The layouts are written out here, not taken from our headers, so the same binaries can run
 * on real Windows: ./vibeos-cli winref run <dir>.
 *
 * Output: "[PROCINFO] done PASS" or "[PROCINFO] done FAIL"; exit code = number of failures.
 */
#include <windows.h>
#include <stdio.h>

typedef struct { USHORT Length, MaximumLength; WCHAR *Buffer; } USTR;
typedef struct {
    ULONG NextEntryOffset, NumberOfThreads;
    LONGLONG Reserved1[6];
    USTR ImageName;
    LONG BasePriority;
    HANDLE UniqueProcessId, InheritedFromUniqueProcessId;
    ULONG HandleCount, SessionId;
    ULONG_PTR PageDirectoryBase, PeakVirtualSize, VirtualSize;
    ULONG PageFaultCount;
    SIZE_T Sizes[9];
    LONGLONG Io[6];
} PROCREC;
typedef struct {
    LONGLONG KernelTime, UserTime, CreateTime;
    ULONG WaitTime;
    PVOID StartAddress;
    HANDLE Process, Thread;
    LONG Priority, BasePriority;
    ULONG ContextSwitches, ThreadState, WaitReason, Pad;
} THRD;
typedef struct {
    THRD T;
    PVOID StackBase, StackLimit, Win32StartAddress, TebBase;
    ULONG_PTR Reserved[3];
} THRDX;
#ifdef _WIN64
#define BITS 64
_Static_assert(sizeof(PROCREC) == 0x100 && sizeof(THRD) == 0x50 && sizeof(THRDX) == 0x88, "layout");
#else
#define BITS 32
_Static_assert(sizeof(PROCREC) == 0xB8 && sizeof(THRD) == 0x40 && sizeof(THRDX) == 0x60, "layout");
#endif

LONG NTAPI NtQuerySystemInformation(ULONG, PVOID, ULONG, PULONG);
ULONG __cdecl DbgPrint(const char *, ...);

static int Failures;
#define SAY(...) do { char b_[400]; snprintf(b_, sizeof(b_), __VA_ARGS__); DbgPrint("%s", b_); printf("%s", b_); fflush(stdout); } while (0)
#define CHECK(c, ...) do { if (!(c)) { Failures++; SAY("[PROCINFO] %d-bit FAIL: ", BITS); SAY(__VA_ARGS__); } } while (0)

static void *List(ULONG Class)
{
    ULONG Size = 0x1000, Need;
    for (;;)
    {
        void *p = calloc(1, Size);
        LONG st;
        Need = 0;
        st = NtQuerySystemInformation(Class, p, Size, &Need);
        if (st >= 0) return p;
        free(p);
        if (st != (LONG)0xC0000004 || Size > 0x4000000)
        {
            CHECK(0, "class %lu returned %08lx\n", Class, st);
            return NULL;
        }
        CHECK(Need > Size, "class %lu: too small at %lu but needs %lu\n", Class, Size, Need);
        Size = (Need > Size ? Need : Size) + 0x4000;
    }
}

/* Finds this thread; Count gets the number of processes, so a list cut short shows. */
static THRD *Self(void *p, size_t Step, PROCREC **Found, int *Count)
{
    PROCREC *q = p;
    THRD *t = NULL;
    for (*Count = 1;; ++*Count)
    {
        if ((ULONG_PTR)q->UniqueProcessId == GetCurrentProcessId())
        {
            *Found = q;
            for (ULONG i = 0; i < q->NumberOfThreads; i++)
            {
                THRD *c = (THRD *)((char *)(q + 1) + i * Step);
                CHECK((ULONG_PTR)c->Process == GetCurrentProcessId(), "thread %lu names process %p\n", i, c->Process);
                if ((ULONG_PTR)c->Thread == GetCurrentThreadId()) t = c;
            }
        }
        if (!q->NextEntryOffset) return t;
        q = (PROCREC *)((char *)q + q->NextEntryOffset);
    }
}

static DWORD WINAPI Idle(void *Event) { WaitForSingleObject(Event, INFINITE); return 0; }

int main(void)
{
    /* A second thread, so a wrong record length cannot hide behind a list of one. */
    HANDLE Event = CreateEventW(NULL, TRUE, FALSE, NULL), Other = CreateThread(NULL, 0, Idle, Event, 0, NULL);
    void *Plain = List(5), *Extended = List(57);
    ULONG Align = 0, Need = 0;
    LONG st;

    if (Plain && Extended)
    {
        PROCREC *p5 = NULL, *p57 = NULL;
        int n5, n57;
        THRD *a = Self(Plain, sizeof(THRD), &p5, &n5);
        THRDX *b = (THRDX *)Self(Extended, sizeof(THRDX), &p57, &n57);
        SAY("[PROCINFO] %d-bit: class 5 lists %d processes, class 57 %d\n", BITS, n5, n57);
        CHECK(a != NULL, "this thread is not in class 5\n");
        CHECK(b != NULL, "this thread is not in class 57\n");
        if (a && b)
        {
            SAY("[PROCINFO] %d-bit: stack %p..%p start %p teb %p (own teb %p)\n", BITS, b->StackLimit, b->StackBase,
                b->Win32StartAddress, b->TebBase, NtCurrentTeb());
            CHECK(p5->NumberOfThreads == p57->NumberOfThreads, "%lu threads, then %lu\n", p5->NumberOfThreads, p57->NumberOfThreads);
            CHECK(p57->ImageName.Length == p5->ImageName.Length && p57->ImageName.Length &&
                  !memcmp(p57->ImageName.Buffer, p5->ImageName.Buffer, p5->ImageName.Length), "image names differ\n");
            CHECK(a->CreateTime == b->T.CreateTime && a->CreateTime, "create times differ\n");
            CHECK(a->StartAddress == b->T.StartAddress, "start addresses %p and %p\n", a->StartAddress, b->T.StartAddress);
            CHECK(b->Win32StartAddress != NULL, "no Win32 start address\n");
#ifdef _WIN64
            CHECK(b->TebBase == (PVOID)NtCurrentTeb(), "TebBase %p, not %p\n", b->TebBase, NtCurrentTeb());
#endif
        }
    }

    st = NtQuerySystemInformation(58, &Align, sizeof(Align) - 1, &Need);
    CHECK(st == (LONG)0xC0000004, "class 58, short buffer: %08lx\n", st);
    st = NtQuerySystemInformation(58, &Align, sizeof(Align), &Need);
    CHECK(st == 0 && Need == sizeof(Align), "class 58: %08lx, length %lu\n", st, Need);
    CHECK(Align && !(Align & (Align - 1)), "class 58: alignment %lu\n", Align);
    SAY("[PROCINFO] %d-bit: alignment %lu, %d failures\n", BITS, Align, Failures);
    SetEvent(Event);
    WaitForSingleObject(Other, INFINITE);

#ifdef _WIN64
    {
        /* The 32-bit build sits beside this one on Windows, in \reactos\bin here. */
        STARTUPINFOA si = { sizeof(si) };
        PROCESS_INFORMATION pi;
        char Here[MAX_PATH], Bin[MAX_PATH], *s;
        DWORD Code = 1;
        GetModuleFileNameA(NULL, Here, MAX_PATH);
        if ((s = strrchr(Here, '\\'))) strcpy(s + 1, "procinfo32.exe");
        GetWindowsDirectoryA(Bin, MAX_PATH - 24);
        strcat(Bin, "\\bin\\procinfo32.exe");
        if (CreateProcessA(Here, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi) ||
            CreateProcessA(Bin, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
        {
            CHECK(WaitForSingleObject(pi.hProcess, 60000) == WAIT_OBJECT_0, "the 32-bit program did not finish\n");
            GetExitCodeProcess(pi.hProcess, &Code);
            CHECK(Code == 0, "the 32-bit program exited %lu\n", Code);
        }
        else CHECK(0, "cannot start the 32-bit program: %lu\n", GetLastError());
        SAY("[PROCINFO] done %s\n", Failures ? "FAIL" : "PASS");
    }
#endif
    return Failures;
}
