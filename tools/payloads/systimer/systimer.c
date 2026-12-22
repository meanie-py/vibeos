/*
 * systimer: a system timer's message runs that timer's own procedure.
 *
 * TrackMouseEvent(TME_HOVER) starts a system timer. Its WM_SYSTIMER message names the timer by
 * window and ID, and dispatching it makes win32k post WM_MOUSEHOVER. The "newer-timer" check
 * creates another timer between taking the message and dispatching it. The "no-such-timer"
 * check dispatches a message whose ID no timer has.
 *
 * The native program runs its own checks, then the 32-bit build of the same file.
 *
 * Output: "[SYSTIMER] <bits> <what> PASS|FAIL ..." lines, then "[SYSTIMER] done PASS|FAIL".
 */
#define _WIN32_WINNT 0x0600
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[SYSTIMER] " __VA_ARGS__)
#define BITS ((int)sizeof(void *) * 8)

#define WM_SYSTIMER 0x0118
#define HOVER_MS 200
#define WAIT_MS 5000

static int hovers;

static LRESULT CALLBACK proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp)
{
    hovers += msg == WM_MOUSEHOVER;
    return DefWindowProcA(hwnd, msg, wp, lp);
}

static void pump(DWORD ms)
{
    DWORD start = GetTickCount();
    MSG msg;

    while (GetTickCount() - start < ms) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageA(&msg);
        Sleep(10);
    }
}

static int check(HWND window, const char *what, BOOL newer_timer)
{
    TRACKMOUSEEVENT track = { sizeof track, TME_HOVER, window, HOVER_MS };
    TRACKMOUSEEVENT query = { sizeof query, TME_QUERY };
    DWORD start;
    BOOL set;
    MSG msg;
    int fired = 0, good;

    hovers = 0;
    set = TrackMouseEvent(&track);
    /* The first message is enough: the timer repeats, and a later one must not hide a miss. */
    for (start = GetTickCount(); !fired && GetTickCount() - start < WAIT_MS; Sleep(10))
        while (!fired && PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_SYSTIMER && msg.hwnd == window) {
                fired = 1;
                if (newer_timer)
                    SetTimer(window, 1, 600000, NULL);
            }
            DispatchMessageA(&msg);
        }
    TrackMouseEvent(&query);
    track.dwFlags |= TME_CANCEL;
    TrackMouseEvent(&track);
    pump(50);
    KillTimer(window, 1);
    good = set && fired && hovers == 1 && !(query.dwFlags & TME_HOVER);
    SAY("%d %s %s set=%d fired=%d hovers=%d still-tracked=%lx\n", BITS, what, good ? "PASS" : "FAIL", set, fired, hovers,
        query.dwFlags & TME_HOVER);
    return !good;
}

/* A message made by hand: a timer of ours exists, but not with this ID. */
static int check_no_such_timer(HWND window)
{
    MSG msg = { window, WM_SYSTIMER, 0x4321, 1 };
    LRESULT ret;

    hovers = 0;
    SetTimer(window, 1, 600000, NULL);
    ret = DispatchMessageA(&msg);
    pump(50);
    KillTimer(window, 1);
    SAY("%d no-such-timer %s ret=%d hovers=%d\n", BITS, !ret && !hovers ? "PASS" : "FAIL", (int)ret, hovers);
    return ret || hovers;
}

/* Runs the 32-bit build; its exit code is its number of failures. */
static int run_32bit(void)
{
    char command[MAX_PATH];
    STARTUPINFOA start = { sizeof start };
    PROCESS_INFORMATION child;
    DWORD code = 1;

    ExpandEnvironmentStringsA("%ALLUSERSPROFILE%\\systimer32.exe child", command, sizeof command);
    if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, 0, NULL, NULL, &start, &child)) {
        SAY("32-bit program did not start, error=%lu\n", GetLastError());
        return 1;
    }
    WaitForSingleObject(child.hProcess, 90000);
    GetExitCodeProcess(child.hProcess, &code);
    SAY("32-bit program exit=%lu\n", code);
    return code ? 1 : 0;
}

int main(int argc, char **argv)
{
    WNDCLASSA wc = {0};
    HWND window;
    RECT rect;
    int failures = 0, i;

    wc.lpfnWndProc = proc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "systimer";
    RegisterClassA(&wc);
    window = CreateWindowExA(WS_EX_TOPMOST, "systimer", "systimer", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                             60, 60, 300, 300, NULL, NULL, wc.hInstance, NULL);
    if (!window) {
        SAY("%d no window, error=%lu\n", BITS, GetLastError());
        if (argc < 2)
            SAY("done FAIL\n");
        return 1;
    }
    /* win32k tracks the window it last saw the mouse in. */
    GetWindowRect(window, &rect);
    SetCursorPos((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2);
    pump(500);
    for (i = 0; i < 3; i++) {
        failures += check(window, "alone", FALSE);
        failures += check(window, "newer-timer", TRUE);
    }
    failures += check_no_such_timer(window);
    DestroyWindow(window);
    if (argc > 1)
        return failures;
    failures += run_32bit();
    SAY("done %s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
