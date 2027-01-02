/* Programs are ended while they become GUI programs, and the window system goes on working.
 *
 * Loading user32 makes a thread's first call into the window system, which has to wait for the user
 * lock. If the program is ended meanwhile, the thread still gets the lock, and then a process that
 * takes no window data any more is refused.
 *
 * Four threads here create and destroy windows without pause, so that the lock is always wanted. Each
 * child says when it is about to load user32 and when it has; the first children are left alone, which
 * gives the time that takes, and the others are ended at different points of it. */
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>

#define MEASURED 10
#define ROUNDS 600

static HWND (WINAPI *create)(DWORD, LPCWSTR, LPCWSTR, DWORD, int, int, int, int, HWND, HMENU, HINSTANCE, LPVOID);
static BOOL (WINAPI *destroy)(HWND);
static volatile LONG stop, windows;

static void say(const char *fmt, ...)
{
    char b[300]; va_list ap;
    va_start(ap, fmt); vsnprintf(b, sizeof b, fmt, ap); va_end(ap); b[sizeof b - 1] = 0;
    OutputDebugStringA(b);
}

static double ms(void)
{
    LARGE_INTEGER t, f; QueryPerformanceCounter(&t); QueryPerformanceFrequency(&f);
    return t.QuadPart * 1000.0 / f.QuadPart;
}

static DWORD WINAPI busy(void *unused)
{
    (void)unused;
    while (!stop)
    {
        HWND w = create(0, L"STATIC", L"", WS_POPUP, 0, 0, 10, 10, NULL, NULL, NULL, NULL);
        if (w) { destroy(w); InterlockedIncrement(&windows); }
    }
    return 0;
}

int main(int argc, char **argv)
{
    HANDLE about, loaded, t[4]; HMODULE user; char self[MAX_PATH], name[64]; double took = 0, start;
    int i, ended = 0, before = 0, failed = 0;
    if (argc > 2)
    {
        sprintf(name, "guikill-about-%.20s", argv[2]); about = OpenEventA(EVENT_MODIFY_STATE, FALSE, name);
        sprintf(name, "guikill-loaded-%.20s", argv[2]); loaded = OpenEventA(EVENT_MODIFY_STATE, FALSE, name);
        SetEvent(about);
        LoadLibraryA("user32.dll");
        SetEvent(loaded);
        Sleep(INFINITE);
    }
    sprintf(name, "guikill-about-%lu", GetCurrentProcessId()); about = CreateEventA(NULL, FALSE, FALSE, name);
    sprintf(name, "guikill-loaded-%lu", GetCurrentProcessId()); loaded = CreateEventA(NULL, FALSE, FALSE, name);
    user = LoadLibraryA("user32.dll");
    create = (void *)GetProcAddress(user, "CreateWindowExW"); destroy = (void *)GetProcAddress(user, "DestroyWindow");
    if (!about || !loaded || !create || !destroy) { say("[GUIKILL] done FAIL: no events or no user32\n"); return 1; }
    GetModuleFileNameA(NULL, self, MAX_PATH);
    say("[GUIKILL] start: %d programs\n", MEASURED + ROUNDS);
    for (i = 0; i < 4; i++) t[i] = CreateThread(NULL, 0, busy, NULL, 0, NULL);

    for (i = 0; i < MEASURED + ROUNDS && !failed; i++)
    {
        STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; char line[MAX_PATH + 40];
        snprintf(line, sizeof line, "\"%s\" child %lu", self, GetCurrentProcessId());
        ResetEvent(about); ResetEvent(loaded);
        if (!CreateProcessA(self, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) { say("[GUIKILL] no program %d, error %lu\n", i, GetLastError()); failed = 1; break; }
        if (WaitForSingleObject(about, 60000)) { say("[GUIKILL] program %d doesn't start\n", i); failed = 1; }
        start = ms();
        if (i < MEASURED)
        {
            if (WaitForSingleObject(loaded, 60000)) { say("[GUIKILL] program %d doesn't load user32\n", i); failed = 1; }
            took += (ms() - start) / MEASURED;
            if (i == MEASURED - 1) say("[GUIKILL] loading user32 takes %d us\n", (int)(took * 1000));
        }
        else
        {
            double wait = took * 1.2 * ((i * 37) % 100) / 100;
            while (ms() - start < wait) ;
            ended++;
            if (WaitForSingleObject(loaded, 0)) before++;
        }
        TerminateProcess(pi.hProcess, 1);
        if (WaitForSingleObject(pi.hProcess, 60000)) { say("[GUIKILL] program %d doesn't end\n", i); failed = 1; }
        CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
        if (i % 100 == 99) say("[GUIKILL] %d programs, %ld windows\n", i + 1, windows);
    }
    stop = 1;
    if (WaitForMultipleObjects(4, t, TRUE, 60000) >= 4) { say("[GUIKILL] the window threads don't end\n"); failed = 1; }
    /* Without a fair number ended on the way, this tested nothing. */
    if (before < ROUNDS / 4) failed = 1;
    say("[GUIKILL] done %s: %d programs ended, %d of them before user32 was loaded, %ld windows\n", failed ? "FAIL" : "PASS", ended, before, windows);
    return failed;
}
