/* tlsprobe: implicit TLS in a DLL loaded after process start (Vista's rule; NT 5.2 gave such a
 * DLL no index, so it read slot 0, the EXE's block: how Chrome's chrome.dll faulted). Checks the
 * main thread, a thread that already existed at the LoadLibrary, and one made after it, each
 * seeing its own copy of the initialized value and a clean zero-fill tail. Then the last
 * FreeLibrary: the DLL goes, a thread can start without it, and a second load gives every
 * thread, also the ones that used the first, a fresh copy. A load that DllMain refuses leaves
 * nothing behind. Last, load and unload in a loop while other threads start and end, each
 * reading its own copy from a second DLL that stays, also in an FLS callback at its end; and
 * the same while threads are killed with TerminateThread. Before that, 150 copies of the DLL are
 * loaded once each under the same load, since every first load gives all threads a block, also
 * where a DLL is never unloaded. Windows' answers are in
 * tlsprobe.win11.txt. */
#include <windows.h>
#include <stdio.h>

typedef int (*get_t)(void); typedef void (*set_t)(int); typedef LONG (*cb_t)(void);
static get_t get; static set_t set; static get_t clean;
static HANDLE go, done;

static BOOL load(const char *path)
{
    HMODULE m = LoadLibraryA(path);
    printf("[TLSPROBE] LoadLibrary %s\n", m ? "ok" : "FAILED");
    if (!m) return FALSE;
    get = (get_t)GetProcAddress(m, "tls_get"); set = (set_t)GetProcAddress(m, "tls_set");
    clean = (get_t)GetProcAddress(m, "tls_zeros_clean");
    printf("[TLSPROBE] tls callbacks run at load: %ld\n", ((cb_t)GetProcAddress(m, "tls_callbacks"))());
    return TRUE;
}

static void report(const char *who)
{
    int v = get(), z = clean();
    set(v + 1);
    printf("[TLSPROBE] %-14s seed=%d zeros_clean=%d after_set=%d\n", who, v, z, get());
}

static DWORD WINAPI early(LPVOID p) { (void)p; WaitForSingleObject(go, INFINITE); report("early thread"); SetEvent(done); return 0; }
static DWORD WINAPI late(LPVOID p) { (void)p; report("late thread"); return 0; }

static DWORD WINAPI idle(LPVOID p) { (void)p; return 7; }
static HANDLE again, parked_ready;
static DWORD WINAPI parked(LPVOID p) { (void)p; report("parked thread"); SetEvent(parked_ready); WaitForSingleObject(again, INFINITE); report("parked again"); return 0; }

/* A second DLL with thread-locals: the same file under another name. */
static get_t held; static set_t held_set;
static volatile LONG stop, started, wrong, called, wrong_at_end, killed, upper_wrong, not_started;
static DWORD fls, upper; /* upper: a TlsAlloc slot of 64 or higher, which lives on the heap */
static VOID WINAPI at_end(PVOID p) { (void)p; if (held() != 1) InterlockedIncrement(&wrong_at_end);
    if (TlsGetValue(upper) != &upper) InterlockedIncrement(&upper_wrong);
    InterlockedIncrement(&called); }
static DWORD WINAPI brief(LPVOID p)
{
    (void)p;
    if (held() != 42) InterlockedIncrement(&wrong);
    held_set(1); Sleep(0);
    if (held() != 1) InterlockedIncrement(&wrong);
    TlsSetValue(upper, &upper); FlsSetValue(fls, &fls);
    return 0;
}
/* Free commit goes to stderr: a leak shows as a drop from round to round. */
static void memory(const char *when)
{
    MEMORYSTATUSEX m = { sizeof(m) };
    GlobalMemoryStatusEx(&m);
    fprintf(stderr, "[TLSPROBE] %s: %lu KB free\n", when, (unsigned long)(m.ullAvailPageFile / 1024));
}
/* Killed in its own code, where it holds no lock of the loader or the heap. Nobody frees a killed
 * thread's data, over 1 MB with 300 DLLs loaded, so only a few are killed. */
#define KILLS 40
static DWORD WINAPI victim(LPVOID ready) { held_set(2); SetEvent((HANDLE)ready); for (;;) held_set(held()); return 0; }
static DWORD WINAPI killer(LPVOID p)
{
    HANDLE ready = CreateEventA(NULL, FALSE, FALSE, NULL);
    (void)p;
    while (!stop && killed < KILLS)
    {
        HANDLE t = CreateThread(NULL, 65536, victim, ready, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
        if (!t) { InterlockedIncrement(&not_started); break; }
        WaitForSingleObject(ready, INFINITE); TerminateThread(t, 9);
        WaitForSingleObject(t, INFINITE); CloseHandle(t);
        InterlockedIncrement(&killed);
    }
    CloseHandle(ready);
    return 0;
}
static DWORD WINAPI starter(LPVOID p)
{
    (void)p;
    while (!stop)
    {
        HANDLE t = CreateThread(NULL, 0, brief, NULL, 0, NULL);
        if (!t) { InterlockedIncrement(&not_started); break; }
        WaitForSingleObject(t, INFINITE); CloseHandle(t);
        InterlockedIncrement(&started);
    }
    return 0;
}
static void churn(const char *path, BOOL kill)
{
    char copy[MAX_PATH], name[32]; HMODULE m; HANDLE t[4]; int i, n, bad = 0; DWORD begin = GetTickCount();
    GetTempPathA(MAX_PATH - 16, copy); sprintf(name, "tlsh%lu%d.dll", GetCurrentProcessId(), kill); lstrcatA(copy, name);
    m = CopyFileA(path, copy, FALSE) ? LoadLibraryA(copy) : NULL;
    if (!m) { printf("[TLSPROBE] churn: no second DLL, err=%lu\n", GetLastError()); return; }
    held = (get_t)GetProcAddress(m, "tls_get"); held_set = (set_t)GetProcAddress(m, "tls_set");
    stop = started = wrong = called = wrong_at_end = killed = upper_wrong = not_started = 0;
    for (i = 0; i < 3; i++) t[i] = CreateThread(NULL, 0, starter, NULL, 0, NULL);
    if (kill) t[3] = CreateThread(NULL, 0, killer, NULL, 0, NULL);
    for (n = 0; GetTickCount() - begin < 20000; n++)
    {
        HMODULE d = LoadLibraryA(path);
        if (!d) { bad++; break; }
        if (((get_t)GetProcAddress(d, "tls_get"))() != 42) bad++;
        ((set_t)GetProcAddress(d, "tls_set"))(n);
        FreeLibrary(d);
    }
    stop = 1; WaitForMultipleObjects(kill ? 4 : 3, t, TRUE, INFINITE);
    memory(kill ? "after churn with kills" : "after churn");
    fprintf(stderr, "[TLSPROBE] churn in 20 s: %d loads, %ld threads, %ld callbacks, %ld killed\n", n, started, called, killed);
    printf("[TLSPROBE] %s: loads %s, %d bad; threads %s, %ld wrong; DLL %s\n", kill ? "churn with kills" : "churn", n > 20 ? "over 20" : "too few", bad,
           started > 20 ? "over 20" : "too few", wrong, GetModuleHandleA("tlsdll.dll") ? "still loaded" : "gone");
    printf("[TLSPROBE] %s: FLS callbacks %s, %ld wrong, upper slot %ld wrong; killed %s; %ld threads not started\n", kill ? "churn with kills" : "churn",
           called > 20 ? "over 20" : "too few", wrong_at_end, upper_wrong, kill ? (killed == KILLS ? "40" : "too few") : "none", not_started);
}

/* Every first load of a DLL walks all threads, whether or not DLLs are unloaded. */
static void pile(const char *path, BOOL kill)
{
    char dir[MAX_PATH], copy[MAX_PATH]; HANDLE t[4]; int i, n, bad = 0, count = kill ? 4 : 3;
    HMODULE m;
    GetTempPathA(MAX_PATH - 24, dir);
    sprintf(copy, "%stlsp%lu%d.dll", dir, GetCurrentProcessId(), kill);
    m = CopyFileA(path, copy, FALSE) ? LoadLibraryA(copy) : NULL;
    if (!m) { printf("[TLSPROBE] pile: no first DLL, err=%lu\n", GetLastError()); return; }
    held = (get_t)GetProcAddress(m, "tls_get"); held_set = (set_t)GetProcAddress(m, "tls_set");
    stop = started = wrong = called = wrong_at_end = killed = upper_wrong = not_started = 0;
    if (!kill) fls = FlsAlloc(at_end);
    memory("before pile");
    for (i = 0; i < count; i++) t[i] = CreateThread(NULL, 0, i < 3 ? starter : killer, NULL, 0, NULL);
    for (n = 0; n < 150; n++)
    {
        HMODULE d;
        sprintf(copy, "%stlsp%lu%d-%d.dll", dir, GetCurrentProcessId(), kill, n);
        d = CopyFileA(path, copy, FALSE) ? LoadLibraryA(copy) : NULL;
        if (!d) { printf("[TLSPROBE] pile: copy %d failed, err=%lu\n", n, GetLastError()); bad++; break; }
        if (((get_t)GetProcAddress(d, "tls_get"))() != 42) bad++;
    }
    stop = 1; WaitForMultipleObjects(count, t, TRUE, INFINITE);
    memory(kill ? "after pile with kills" : "after pile");
    fprintf(stderr, "[TLSPROBE] pile: %d loads, %ld threads, %ld callbacks, %ld killed\n", n, started, called, killed);
    printf("[TLSPROBE] %s: %d loads, %d bad; threads %ld wrong, %ld not started; FLS callbacks %ld wrong, upper slot %ld wrong\n", kill ? "pile with kills" : "pile", n, bad, wrong, not_started, wrong_at_end, upper_wrong);
}

int main(int argc, char **argv)
{
    char path[MAX_PATH]; HANDLE t, p; DWORD code = 0; int i;
    (void)argc;
    setvbuf(stdout, NULL, _IONBF, 0);
    do upper = TlsAlloc(); while (upper < 64);
    lstrcpynA(path, argv[0], MAX_PATH);
    *strrchr(path, '\\') = 0; lstrcatA(path, "\\tlsdll.dll");
    go = CreateEventA(NULL, TRUE, FALSE, NULL); done = CreateEventA(NULL, TRUE, FALSE, NULL);
    t = CreateThread(NULL, 0, early, NULL, 0, NULL);
    Sleep(200);
    if (!load(path)) return 1;
    report("main thread");
    SetEvent(go); WaitForSingleObject(done, INFINITE); CloseHandle(t);
    t = CreateThread(NULL, 0, late, NULL, 0, NULL); WaitForSingleObject(t, INFINITE); CloseHandle(t);
    report("main again");
    again = CreateEventA(NULL, TRUE, FALSE, NULL); parked_ready = CreateEventA(NULL, TRUE, FALSE, NULL);
    p = CreateThread(NULL, 0, parked, NULL, 0, NULL); WaitForSingleObject(parked_ready, INFINITE);
    FreeLibrary(GetModuleHandleA("tlsdll.dll"));
    printf("[TLSPROBE] after FreeLibrary the DLL is %s\n", GetModuleHandleA("tlsdll.dll") ? "still loaded" : "gone");
    t = CreateThread(NULL, 0, idle, NULL, 0, NULL); WaitForSingleObject(t, INFINITE); GetExitCodeThread(t, &code); CloseHandle(t);
    printf("[TLSPROBE] a thread without the DLL: %lu\n", code);
    if (!load(path)) return 1;
    report("main reloaded");
    SetEvent(again); WaitForSingleObject(p, INFINITE); CloseHandle(p);
    for (i = 0; i < 200; i++) { FreeLibrary(GetModuleHandleA("tlsdll.dll")); if (!LoadLibraryA(path)) break; }
    printf("[TLSPROBE] loaded %d more times\n", i);
    get = (get_t)GetProcAddress(GetModuleHandleA("tlsdll.dll"), "tls_get"); set = (set_t)GetProcAddress(GetModuleHandleA("tlsdll.dll"), "tls_set");
    clean = (get_t)GetProcAddress(GetModuleHandleA("tlsdll.dll"), "tls_zeros_clean");
    report("main at last");
    FreeLibrary(GetModuleHandleA("tlsdll.dll"));
    SetEnvironmentVariableA("TLSDLL_REFUSE", "1");
    { HMODULE m = LoadLibraryA(path); DWORD err = GetLastError();
      printf("[TLSPROBE] refused load: %s err=%lu, DLL %s\n", m ? "ok" : "failed", m ? 0 : err, GetModuleHandleA("tlsdll.dll") ? "still loaded" : "gone"); }
    SetEnvironmentVariableA("TLSDLL_REFUSE", NULL);
    if (!load(path)) return 1;
    report("after refusal");
    FreeLibrary(GetModuleHandleA("tlsdll.dll"));
    pile(path, FALSE);
    pile(path, TRUE);
    churn(path, FALSE);
    churn(path, TRUE);
    printf("[TLSPROBE] done\n");
    return 0;
}
