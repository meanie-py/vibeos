/* timerlen: how long each kind of wait really lasts, begun at a random point within a clock tick.
 * One line per kind and length: how many of COUNT ended early, and the shortest, mean and longest time by
 * the performance counter (absolute waits: by the system time). Then a wait that is interrupted again and
 * again, and the rate of periodic timers.
 * On Windows 11 a wait lasts from the time asked for to about one tick more; Sleep is never early, the
 * others by up to 1 ms (a timer queue 1.1). Long waits are the host's doing as often as ours, so only early ones fail.
 * "timerlen all" takes more lengths. Verdict: "[TIMERLEN] done PASS|FAIL". */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

#define COUNT 100
NTSYSAPI LONG NTAPI NtDelayExecution(BOOLEAN alertable, LARGE_INTEGER *interval);
NTSYSAPI LONG NTAPI NtQueryTimer(HANDLE timer, int info, void *data, ULONG size, ULONG *used);
NTSYSAPI LONG NTAPI NtQueryTimerResolution(ULONG *coarsest, ULONG *finest, ULONG *current);

static HANDLE never, fired, plain, precise;
static PTP_TIMER pool;
static int failures;
static double tick_ms;
static double now(void)
{
    static LARGE_INTEGER f; LARGE_INTEGER t;
    if (!f.QuadPart) QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&t); return t.QuadPart * 1000.0 / f.QuadPart;
}
static void say(const char *line) { OutputDebugStringA(line); fputs(line, stdout); fflush(stdout); }
static VOID CALLBACK on_queue(PVOID p, BOOLEAN b) { SetEvent(fired); }
static VOID CALLBACK on_pool(PTP_CALLBACK_INSTANCE i, PVOID p, PTP_TIMER t) { SetEvent(fired); }
static LARGE_INTEGER after(int ms) { LARGE_INTEGER d; d.QuadPart = -10000LL * ms; return d; }
/* An absolute wait is measured by the clock its due time came from. In vibeos that clock only moves with the
 * tick, so by the performance counter such a wait looks up to a tick too short although it ends when asked. */
static LONGLONG system_time(void)
{
    FILETIME n; LARGE_INTEGER d;
    GetSystemTimePreciseAsFileTime(&n); d.LowPart = n.dwLowDateTime; d.HighPart = n.dwHighDateTime; return d.QuadPart;
}
static LONGLONG due_at; /* 0 for a relative wait */
static LARGE_INTEGER at(int ms) { LARGE_INTEGER d; d.QuadPart = due_at = system_time() + 10000LL * ms; return d; }
static void timer(HANDLE t, LARGE_INTEGER due) { SetWaitableTimer(t, &due, 0, NULL, NULL, FALSE); WaitForSingleObject(t, INFINITE); }

static void w_sleep(int ms) { Sleep(ms); }
static void w_wait(int ms) { WaitForSingleObject(never, ms); }
static void w_delay(int ms) { LARGE_INTEGER d = after(ms); NtDelayExecution(FALSE, &d); }
static void w_delay_at(int ms) { LARGE_INTEGER d = at(ms); NtDelayExecution(FALSE, &d); }
static void w_plain(int ms) { timer(plain, after(ms)); }
static void w_plain_at(int ms) { timer(plain, at(ms)); }
static void w_precise(int ms) { timer(precise, after(ms)); }
static volatile LONG poking;
static DWORD WINAPI poke(void *thread) /* a kernel APC for the waiting thread every few milliseconds */
{
    while (poking) { SuspendThread(thread); ResumeThread(thread); Sleep(3); }
    return 0;
}
static void w_poked(int ms)
{
    HANDLE me, t;
    DuplicateHandle(GetCurrentProcess(), GetCurrentThread(), GetCurrentProcess(), &me, 0, FALSE, DUPLICATE_SAME_ACCESS);
    poking = 1; t = CreateThread(NULL, 0, poke, me, 0, NULL);
    Sleep(ms);
    poking = 0; WaitForSingleObject(t, INFINITE); CloseHandle(t); CloseHandle(me);
}
static void w_precise_at(int ms) { timer(precise, at(ms)); }
static void w_user(int ms)
{
    MSG m; UINT_PTR id = SetTimer(NULL, 0, ms, NULL);
    while (GetMessageW(&m, NULL, 0, 0) > 0 && m.message != WM_TIMER) ;
    KillTimer(NULL, id);
}
static void w_queue(int ms)
{
    HANDLE t; CreateTimerQueueTimer(&t, NULL, on_queue, NULL, ms, 0, WT_EXECUTEDEFAULT);
    WaitForSingleObject(fired, INFINITE); DeleteTimerQueueTimer(NULL, t, INVALID_HANDLE_VALUE);
}
static void w_pool(int ms)
{
    LARGE_INTEGER d = after(ms); FILETIME f = { d.LowPart, d.HighPart };
    SetThreadpoolTimer(pool, &f, 0, 0); WaitForSingleObject(fired, INFINITE);
}
static const struct { const char *name; void (*wait)(int); } kinds[] = {
    {"Sleep", w_sleep}, {"WaitForSingleObject", w_wait}, {"NtDelayExecution", w_delay}, {"NtDelayExecution absolute", w_delay_at},
    {"waitable timer", w_plain}, {"waitable timer absolute", w_plain_at}, {"high-resolution timer", w_precise},
    {"high-resolution timer absolute", w_precise_at}, {"SetTimer", w_user}, {"timer queue", w_queue}, {"threadpool timer", w_pool},
    {"Sleep, interrupted", w_poked},
};

/* How unevenly the ticks arrive: a wait may end early by a small part of that. */
static double unevenness(void)
{
    volatile ULONG *time = (volatile ULONG *)0x7ffe0008; /* InterruptTime.LowPart, 100 ns */
    ULONG old = *time, start = old; double begin = now(), off, least = 1e9, most = -1e9; int i;
    for (i = 0; i < 50; i++) {
        while (*time == old && now() - begin < 5000) ;
        old = *time; off = now() - begin - (old - start) / 10000.0;
        if (off < least) least = off; if (off > most) most = off;
    }
    return most - least;
}
/* The time left right after setting is never more than what was asked for. Our clock can step back by
 * 1/256 of a tick (0.06 ms) at a late tick, so that much is allowed. */
static void time_left(int ms)
{
    struct { LARGE_INTEGER left; BOOLEAN state; } info; double least = 1e9, most = -1e9, left, until; int i, bad; LONG status = 0; char line[256];
    for (i = 0; i < COUNT; i++) {
        LARGE_INTEGER due = after(ms);
        until = now() + (rand() % 1600) / 100.0;
        while (now() < until) ;
        SetWaitableTimer(plain, &due, 0, NULL, NULL, FALSE); status |= NtQueryTimer(plain, 0, &info, sizeof info, NULL);
        left = info.left.QuadPart / 10000.0; if (left < least) least = left; if (left > most) most = left;
        CancelWaitableTimer(plain);
    }
    bad = status || most > ms + 0.07; failures += bad;
    sprintf(line, "[TIMERLEN] %stime left of %d ms: %.3f to %.3f, status %lx\n", bad ? "FAIL " : "", ms, least, most, status); say(line);
}
static void one_shot(int k, int ms)
{
    double shortest = 1e9, longest = 0, sum = 0, d, begin, until; int i, early = 0, bad; char line[256];
    for (i = 0; i < COUNT; i++) {
        until = now() + (rand() % 1600) / 100.0; /* each wait ends on a tick; get away from it */
        while (now() < until) ;
        due_at = 0; begin = now(); kinds[k].wait(ms); d = now() - begin;
        if (due_at) d = ms + (system_time() - due_at) / 10000.0;
        early += d < ms; sum += d; if (d < shortest) shortest = d; if (d > longest) longest = d;
    }
    bad = kinds[k].wait != w_user && shortest < ms - (kinds[k].wait == w_queue ? 1.5 : 1.0); /* SetTimer is early on Windows too */
    failures += bad;
    sprintf(line, "[TIMERLEN] %s%-30s %3d ms: early %3d/%d shortest %7.2f mean %7.2f longest %7.2f\n", bad ? "FAIL " : "", kinds[k].name, ms, early, COUNT, shortest, sum / COUNT, longest);
    say(line);
    if (bad) { sprintf(line, "[TIMERLEN] the ticks arrive up to %.2f ms unevenly\n", unevenness()); say(line); }
}
/* The signals of a periodic timer over ten seconds. It can't signal more often than there are ticks. */
static void periodic(const char *name, HANDLE t, int ms)
{
    LARGE_INTEGER due = after(ms); double begin, d = 0, expected = ms > tick_ms ? ms : tick_ms; int n = 0, bad; char line[256];
    SetWaitableTimer(t, &due, ms, NULL, NULL, FALSE); WaitForSingleObject(t, INFINITE);
    for (begin = now(); d < 10000; d = now() - begin, n++) WaitForSingleObject(t, INFINITE);
    CancelWaitableTimer(t);
    bad = d / n < ms * 0.98 || d / n > expected * 1.25;
    failures += bad;
    sprintf(line, "[TIMERLEN] %speriodic %s %d ms: %d signals in %.0f ms, one per %.2f\n", bad ? "FAIL " : "", name, ms, n, d, d / n); say(line);
}

int main(int argc, char **argv)
{
    static const int few[] = {1, 10, 50}, many[] = {1, 2, 5, 10, 15, 16, 20, 31, 32, 50, 100}, periods[] = {10, 20, 50};
    const int *lengths = argc > 1 ? many : few, count = argc > 1 ? sizeof many / sizeof *many : sizeof few / sizeof *few;
    ULONG coarsest = 0, finest = 0, current = 0; unsigned k; int i; DWORD adjust, increment; BOOL off; char line[256];
    srand(GetTickCount());
    never = CreateEventW(NULL, TRUE, FALSE, NULL); fired = CreateEventW(NULL, FALSE, FALSE, NULL);
    plain = CreateWaitableTimerExW(NULL, NULL, 0, TIMER_ALL_ACCESS);
    precise = CreateWaitableTimerExW(NULL, NULL, 2 /* high resolution */, TIMER_ALL_ACCESS);
    pool = CreateThreadpoolTimer(on_pool, NULL, NULL);
    GetSystemTimeAdjustment(&adjust, &increment, &off); tick_ms = increment / 10000.0;
    NtQueryTimerResolution(&coarsest, &finest, &current);
    sprintf(line, "[TIMERLEN] start: tick %lu (coarsest %lu, finest %lu) x 100 ns, high-resolution timer %s\n", current, coarsest, finest, precise ? "created" : "refused"); say(line);
    for (k = 0; k < sizeof kinds / sizeof *kinds; k++) {
        if (!precise && (kinds[k].wait == w_precise || kinds[k].wait == w_precise_at)) continue;
        for (i = 0; i < count; i++) one_shot(k, lengths[i]);
    }
    for (i = 0; i < 3; i++) time_left(few[i]);
    for (i = 0; i < 3; i++) { periodic("waitable timer", plain, periods[i]); if (precise) periodic("high-resolution timer", precise, periods[i]); }
    sprintf(line, "[TIMERLEN] done %s, %d failed\n", failures ? "FAIL" : "PASS", failures); say(line);
    return 0;
}
