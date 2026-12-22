/* constorm: consoles opening while other consoles close, on one csrss console window thread.
 *
 * One thread per desktop owns every console window. consrv used to ask it to create a window
 * with a posted thread message, then wait for the answer with no timeout, and closing a console
 * made that thread empty its whole message queue. So one console's close could throw away
 * another's create request, and the process opening it hung for good at startup, inside its
 * csrss connect (wow64-wine, 20261221-194426-v0OJPD).
 *
 * WORKERS processes loop AllocConsole/FreeConsole and count each pair in shared memory.
 * Phase "held": another process keeps a console open, so the window thread never exits.
 * Phase "bare": nobody does, so the thread also exits and restarts under the workers.
 * A worker that makes no progress for STALL_MS is the failure, as is a failed AllocConsole.
 * Run it on a build without the fix first: if that passes, this is not exercising the race. */
#include <windows.h>
#include <stdlib.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[CONSTORM] " __VA_ARGS__)

#define WORKERS  6
#define PHASE_MS 20000
#define STALL_MS 20000

struct shared { volatile LONG stop, held; volatile LONG pairs[WORKERS], fails[WORKERS]; };

static struct shared *map(void)
{
    HANDLE h = CreateFileMappingA(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0,
                                  sizeof(struct shared), "constorm-shared");
    return h ? (struct shared *)MapViewOfFile(h, FILE_MAP_ALL_ACCESS, 0, 0, 0) : NULL;
}

static HANDLE spawn(const char *role)
{
    char exe[MAX_PATH], cmd[MAX_PATH + 32];
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    GetModuleFileNameA(NULL, exe, sizeof exe);
    wsprintfA(cmd, "\"%s\" %s", exe, role);
    si.dwFlags = STARTF_USESHOWWINDOW;
    si.wShowWindow = SW_HIDE;
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        SAY("FAIL spawn %s err=%lu\n", role, GetLastError());
        return NULL;
    }
    CloseHandle(pi.hThread);
    return pi.hProcess;
}

static int worker(struct shared *s, int i)
{
    while (!s->stop) {
        if (!AllocConsole()) {
            if (InterlockedIncrement(&s->fails[i]) == 1)
                SAY("FAIL worker %d AllocConsole err=%lu\n", i, GetLastError());
            Sleep(50);
            continue;
        }
        FreeConsole();
        InterlockedIncrement(&s->pairs[i]);
    }
    return 0;
}

static int hold(struct shared *s)
{
    s->held = AllocConsole() ? 1 : -1;
    while (!s->stop)
        Sleep(100);
    FreeConsole();
    return 0;
}

/* 1 if every worker kept going and exited, 0 otherwise. */
static int phase(struct shared *s, const char *name, int holder)
{
    HANDLE h[WORKERS + 1];
    DWORD start, seen[WORKERS];
    LONG last[WORKERS], total = 0, fails = 0;
    int i, n = 0, ok = 1;
    char role[32];

    ZeroMemory(s, sizeof *s);
    if (holder) {
        if (!(h[n++] = spawn("hold")))
            return 0;
        for (i = 0; !s->held && i < 200; i++)
            Sleep(100);
        if (s->held != 1) {
            SAY("FAIL %s: the holder got no console (%ld)\n", name, s->held);
            return 0;
        }
    }
    start = GetTickCount();
    for (i = 0; i < WORKERS; i++) {
        wsprintfA(role, "work %d", i);
        if (!(h[n++] = spawn(role)))
            return 0;
        last[i] = 0;
        seen[i] = start;
    }
    while (GetTickCount() - start < PHASE_MS) {
        Sleep(250);
        for (i = 0; i < WORKERS; i++) {
            LONG p = s->pairs[i] + s->fails[i];
            if (p != last[i]) {
                last[i] = p;
                seen[i] = GetTickCount();
            }
        }
    }
    s->stop = 1;
    if (WaitForMultipleObjects(n, h, TRUE, STALL_MS) == WAIT_TIMEOUT) {
        ok = 0;
        for (i = 0; i < WORKERS; i++)
            if (WaitForSingleObject(h[n - WORKERS + i], 0) == WAIT_TIMEOUT)
                SAY("HUNG %s worker %d after %ld pairs, still for %lu ms\n", name, i,
                    s->pairs[i], GetTickCount() - seen[i]);
        if (holder && WaitForSingleObject(h[0], 0) == WAIT_TIMEOUT)
            SAY("HUNG %s holder\n", name);
    }
    for (i = 0; i < WORKERS; i++) {
        total += s->pairs[i];
        fails += s->fails[i];
        if (!s->pairs[i])
            ok = 0;
    }
    SAY("phase %s pairs=%ld failed=%ld %s\n", name, total, fails, ok && !fails ? "ok" : "BAD");
    return ok && !fails;
}

int main(int argc, char **argv)
{
    struct shared *s = map();
    int held, bare = 0;
    if (!s) {
        SAY("done VERDICT=FAIL no shared memory err=%lu\n", GetLastError());
        return 1;
    }
    if (argc > 2 && !lstrcmpA(argv[1], "work"))
        return worker(s, atoi(argv[2]));
    if (argc > 1 && !lstrcmpA(argv[1], "hold"))
        return hold(s);
    SAY("start workers=%d\n", WORKERS);
    held = phase(s, "held", 1);
    if (held) /* a hung phase leaves a stuck csrss thread behind; nothing after it means much */
        bare = phase(s, "bare", 0);
    SAY("done VERDICT=%s\n", held && bare ? "PASS" : "FAIL");
    return 0;
}
