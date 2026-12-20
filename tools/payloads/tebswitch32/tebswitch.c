/*
 * tebswitch — WoW64 regression probe: a 32-bit thread's fs base must be its own TEB32
 * after every return to user mode.
 *
 * amd64 reaches a WoW64 thread's TEB32 through the per-CPU GDT descriptor KGDT64_R3_CMTEB
 * (selector 0x53), whose base KiSwapContextResume rewrites for each incoming WoW64 thread;
 * wow64cpu's EnterGuest reloads fs from it on every entry to 32-bit code. The bug: the switch
 * asked the ATTACHED process (ApcState.Process) whether the thread was WoW64. CreateProcess
 * attaches the parent's thread to the child to build its PEB (MmCreatePeb) before the child
 * is marked WoW64, so a switch-in inside that window skipped the rewrite, and the thread went
 * back to 32-bit code on the previous thread's TEB32: a live sibling's, or a freed one (the
 * appstorm32 launcher hang, 7 of 24 boots at -smp 2, fs:[0x18] in BasePushProcessParameters).
 *
 * What this probe is, and is not: an END-TO-END check that 32-bit threads keep their own
 * TEB32 under migration, recycling and CreateProcess. It is NOT a reliable reproducer: on the
 * unfixed kernel it passed 8 of 8 boots (smoke 20261218-142123-iwICjy, -143739-3epYjP), the
 * attach window being too short to hit on demand. The deterministic red proof is the host
 * test kernel_safety::wow64 (the old predicate fails it).
 *
 * Spawner threads loop CreateProcess(self, suspended) + TerminateProcess and check fs:[0x18]
 * against their own TEB after every return. The window is short, so it is widened the way
 * the launcher met it: spawners run at the lowest priority and the workers above normal on
 * 1 ms timers, so a worker readied by the clock preempts a spawner mid-CreateProcess, and the
 * spawner resumes on a CPU whose descriptor a worker set. Workers also check after every
 * syscall (yield, delays, an event ping-pong) and are recycled so freed TEB32s exist.
 * More threads than CPUs, no affinity: they migrate.
 *
 * Output: "[TEBSWITCH] done PASS ..." or "[TEBSWITCH] done FAIL ..." (first mismatch named).
 * An access violation reading through fs (a freed TEB32) is caught by a vectored handler
 * and reported as FAIL rather than hanging the payload.
 */
#include <windows.h>
#include <stdio.h>

typedef LONG NTSTATUS;
typedef struct {
    NTSTATUS ExitStatus;
    PVOID TebBaseAddress;
    struct { HANDLE UniqueProcess, UniqueThread; } ClientId;
    ULONG_PTR AffinityMask;
    LONG Priority, BasePriority;
} THREAD_BASIC_INFORMATION;
NTSTATUS NTAPI NtQueryInformationThread(HANDLE, ULONG, PVOID, ULONG, PULONG);
NTSTATUS NTAPI NtYieldExecution(void);
NTSTATUS NTAPI NtDelayExecution(BOOLEAN, PLARGE_INTEGER);

#define WORKERS 8          /* pairs ping-pong; > CPUs at -smp 2 and -smp 4 */
#define SPAWNERS 3
#define SECONDS 20
ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint(__VA_ARGS__)

static volatile LONG g_stop, g_fail;
static volatile LONG64 g_checks;
static volatile LONG g_spawns, g_recycled;
static HANDLE g_ev[WORKERS];
static char g_first[200];

static __inline ULONG fs_self(void) {
    ULONG v;
    __asm__ __volatile__("movl %%fs:0x18, %0" : "=r"(v));
    return v;
}

static LONG CALLBACK on_fault(EXCEPTION_POINTERS *e) {
    if (e->ExceptionRecord->ExceptionCode == EXCEPTION_ACCESS_VIOLATION) {
        if (InterlockedIncrement(&g_fail) == 1)
            _snprintf(g_first, sizeof g_first, "AV eip=%08lx addr=%08lx (fs base on a dead TEB32?)",
                      (ULONG)(ULONG_PTR)e->ExceptionRecord->ExceptionAddress,
                      (ULONG)e->ExceptionRecord->ExceptionInformation[1]);
        SAY("[TEBSWITCH] done FAIL checks=%lld first=%s\n", (long long)g_checks, g_first);
        ExitProcess(3);
    }
    return EXCEPTION_CONTINUE_SEARCH;
}

static DWORD WINAPI worker(LPVOID arg) {
    int me = (int)(ULONG_PTR)arg, partner = me ^ 1;
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    THREAD_BASIC_INFORMATION tbi = {0};
    ULONG own = fs_self();
    NTSTATUS st = NtQueryInformationThread(GetCurrentThread(), 0, &tbi, sizeof tbi, NULL);
    if (st == 0 && (ULONG)(ULONG_PTR)tbi.TebBaseAddress != own) {
        if (InterlockedIncrement(&g_fail) == 1)
            _snprintf(g_first, sizeof g_first, "worker %d at start: fs:[0x18]=%08lx kernel TEB=%08lx",
                      me, own, (ULONG)(ULONG_PTR)tbi.TebBaseAddress);
        return 1;
    }
    LARGE_INTEGER zero = {.QuadPart = 0}, one_ms = {.QuadPart = -10000};
    for (ULONG i = 0; !g_stop && i < 4000; i++) {
        switch (i % 4) {
        case 0: NtYieldExecution(); break;
        case 1: NtDelayExecution(FALSE, &zero); break;
        case 2: NtDelayExecution(FALSE, &one_ms); break; /* wake on the clock: preempts spawners */
        case 3: SetEvent(g_ev[partner]); WaitForSingleObject(g_ev[me], 2); break;
        }
        ULONG now = fs_self();
        InterlockedIncrement64(&g_checks);
        if (now != own) {
            if (InterlockedIncrement(&g_fail) == 1)
                _snprintf(g_first, sizeof g_first, "worker %d iter %lu: fs:[0x18]=%08lx own TEB=%08lx",
                          me, i, now, own);
            g_stop = 1;
            return 1;
        }
    }
    return 0;
}


static DWORD WINAPI spawner(LPVOID arg) {
    WCHAR self[MAX_PATH];
    ULONG own = fs_self();
    (void)arg;
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
    GetModuleFileNameW(NULL, self, MAX_PATH);
    while (!g_stop) {
        STARTUPINFOW si = {sizeof si};
        PROCESS_INFORMATION pi;
        WCHAR cmd[MAX_PATH + 16];
        _snwprintf(cmd, MAX_PATH + 16, L"\"%s\" child", self);
        if (CreateProcessW(self, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &si, &pi)) {
            TerminateProcess(pi.hProcess, 0);
            WaitForSingleObject(pi.hProcess, 5000);
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
            InterlockedIncrement(&g_spawns);
        }
        ULONG now = fs_self();
        InterlockedIncrement64(&g_checks);
        if (now != own) {
            if (InterlockedIncrement(&g_fail) == 1)
                _snprintf(g_first, sizeof g_first, "spawner after CreateProcess #%ld: fs:[0x18]=%08lx own TEB=%08lx",
                          g_spawns, now, own);
            g_stop = 1;
            return 1;
        }
    }
    return 0;
}

int main(void) {
    HANDLE t[WORKERS], sp[SPAWNERS];
    SYSTEM_INFO si;
    if (strstr(GetCommandLineA(), " child"))
        return 0; /* the spawner's suspended child; normally terminated before it runs */
    GetSystemInfo(&si);
    AddVectoredExceptionHandler(1, on_fault);
    SAY("[TEBSWITCH] start workers=%d spawners=%d cpus=%lu seconds=%d\n", WORKERS, SPAWNERS,
        si.dwNumberOfProcessors, SECONDS);
    for (int i = 0; i < WORKERS; i++)
        g_ev[i] = CreateEventA(NULL, FALSE, FALSE, NULL);
    for (int i = 0; i < WORKERS; i++)
        t[i] = CreateThread(NULL, 0, worker, (LPVOID)(ULONG_PTR)i, 0, NULL);
    for (int i = 0; i < SPAWNERS; i++)
        sp[i] = CreateThread(NULL, 0, spawner, NULL, 0, NULL);
    for (int s = 0; s < SECONDS * 10 && !g_stop; s++) {
        /* recycle finished workers: their TEB32s are freed and the slots reused */
        DWORD r = WaitForMultipleObjects(WORKERS, t, FALSE, 100);
        if (r < WAIT_OBJECT_0 + WORKERS && !g_stop) {
            int i = (int)(r - WAIT_OBJECT_0);
            CloseHandle(t[i]);
            t[i] = CreateThread(NULL, 0, worker, (LPVOID)(ULONG_PTR)i, 0, NULL);
            g_recycled++;
        }
    }
    g_stop = 1;
    WaitForMultipleObjects(WORKERS, t, TRUE, 10000);
    WaitForMultipleObjects(SPAWNERS, sp, TRUE, 10000);
    if (si.dwNumberOfProcessors < 2)
        SAY("[TEBSWITCH] note: 1 CPU, no migration possible; the check is vacuous here\n");
    if (g_fail)
        SAY("[TEBSWITCH] done FAIL checks=%lld spawns=%ld recycled=%ld first=%s\n", (long long)g_checks,
            g_spawns, g_recycled, g_first);
    else
        SAY("[TEBSWITCH] done PASS checks=%lld spawns=%ld recycled=%ld\n", (long long)g_checks, g_spawns,
            g_recycled);
    return g_fail ? 1 : 0;
}
