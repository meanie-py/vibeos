/*
 * boosttest: does the balance set manager keep outranked threads alive?
 *
 * A child process spins at priority 13 and never sleeps, so on one CPU a priority-8 thread runs
 * only when KiScanReadyQueues (ke/balmgr.rs, same limits as balmgr.c) boosts it to 15:
 *   one scan a second; a thread qualifies after 300 ticks Ready (4.7 s at 15.6 ms);
 *   a scan examines at most 16 threads and boosts at most 10; a boost lasts 4 quantum units.
 * So with few threads a turn is due every 5-6 s, and with N much larger than 50 about every
 * N/10 s, a little later when other processes' threads queue too.
 *
 * N threads spin and note when they last ran. A gap over GAP_MS counts as one wait. The verdict
 * is FAIL when any thread waited longer than twice its limit, or never ran at all.
 * Run it with --smp 1: a second CPU gives the threads somewhere else to run.
 */
#include <windows.h>
#include <stdlib.h>
ULONG __cdecl DbgPrint(const char *, ...);
#define SAY(...) DbgPrint("[BOOSTTEST] " __VA_ARGS__)
#define MAX_THREADS 150
#define GAP_MS 1000

struct shared { volatile LONG hog, stop; };
static struct shared *g;
static volatile LONG g_stop;
static volatile DWORD g_t0; /* 0 until the hog runs */
static struct slot { volatile DWORD last, longest, turns, ran; } g_slot[MAX_THREADS];

static DWORD WINAPI victim(void *arg)
{
    struct slot *s = arg;
    DWORD turn = 0;
    s->last = GetTickCount();
    while (!g_stop) {
        DWORD now = GetTickCount(), t0 = g_t0, from = s->last;
        if (t0) {
            if ((LONG)(from - t0) < 0)
                from = t0;
            if ((LONG)(now - from) > GAP_MS) {
                if (now - from > s->longest)
                    s->longest = now - from;
                s->turns++;
                turn = now;
            } else if (turn)
                s->ran += now - from;
        }
        s->last = now;
    }
    return 0;
}

static int hog(void)
{
    InterlockedExchange(&g->hog, 1);
    while (!g->stop)
        ;
    return 0;
}

static int phase(int n, DWORD secs)
{
    HANDLE h[MAX_THREADS];
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    char exe[MAX_PATH], cmd[MAX_PATH + 8];
    DWORD end, limit = 6000, worst = 0, best = ~0u, turns = 0, ran = 0, i;
    int never = 0, late = 0;

    ZeroMemory(g_slot, sizeof g_slot);
    g_t0 = 0;
    g_stop = g->stop = g->hog = 0;
    for (i = 0; i < (DWORD)n; i++) {
        h[i] = CreateThread(NULL, 0x10000, victim, &g_slot[i], STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
        if (!h[i]) {
            SAY("FAIL thread %lu err=%lu\n", i, GetLastError());
            g_stop = 1;
            return 0;
        }
    }
    GetModuleFileNameA(NULL, exe, sizeof exe);
    wsprintfA(cmd, "\"%s\" hog", exe);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, HIGH_PRIORITY_CLASS, NULL, NULL, &si, &pi)) {
        SAY("FAIL hog err=%lu\n", GetLastError());
        g_stop = 1;
        return 0;
    }
    for (i = 0; !g->hog && i < 1200; i++)
        Sleep(50);
    if (!g->hog)
        SAY("FAIL the hog never ran\n");
    g_t0 = GetTickCount();
    Sleep(secs * 1000);
    end = GetTickCount();
    for (i = 0; i < (DWORD)n; i++) { /* a wait still open at the end counts too */
        DWORD from = (LONG)(g_slot[i].last - g_t0) < 0 ? g_t0 : g_slot[i].last;
        DWORD open = end - from, l = g_slot[i].longest > open ? g_slot[i].longest : open;
        if (!g_slot[i].turns)
            never++;
        if (l > worst)
            worst = l;
        if (l < best)
            best = l;
        turns += g_slot[i].turns;
        ran += g_slot[i].ran;
    }
    g->stop = 1;
    g_stop = 1;
    WaitForSingleObject(pi.hProcess, 60000);
    for (i = 0; i < (DWORD)n; i++) {
        WaitForSingleObject(h[i], 60000);
        CloseHandle(h[i]);
    }
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    if (n / 10 * 1000 + 1000 > (int)limit)
        limit = n / 10 * 1000 + 1000;
    late = worst > 2 * limit;
    SAY("n=%d secs=%lu turns=%lu (%lu per thread) longest wait: %lu..%lu ms, expected about %lu; "
        "never ran=%d; ms per turn=%lu %s\n", n, (end - g_t0) / 1000, turns, turns / n, best, worst,
        limit, never, turns ? ran / turns : 0, never || late ? "BAD" : "ok");
    return g->hog && !never && !late;
}

int main(int argc, char **argv)
{
    HANDLE m = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, sizeof *g, "boosttest");
    SYSTEM_INFO info;
    int ok;
    g = m ? MapViewOfFile(m, FILE_MAP_ALL_ACCESS, 0, 0, sizeof *g) : NULL;
    if (!g) {
        SAY("done VERDICT=FAIL no shared memory err=%lu\n", GetLastError());
        return 1;
    }
    if (argc > 1 && !lstrcmpA(argv[1], "hog"))
        return hog();
    GetSystemInfo(&info);
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL); /* 15: above the hog */
    Sleep(20000); /* let the desktop settle, so its threads are not in the queue as well */
    SAY("start cpus=%lu\n", info.dwNumberOfProcessors);
    ok = phase(4, 40);
    ok &= phase(60, 60);
    ok &= phase(150, 90);
    SAY("done VERDICT=%s\n", ok ? "PASS" : "FAIL");
    return 0;
}
