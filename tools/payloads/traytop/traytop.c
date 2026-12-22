/* traytop - the taskbar must be topmost again after a full-screen window.
 *
 * Explorer puts the taskbar at the bottom while a window covers the whole monitor, which takes
 * its topmost state away. Nothing gave it back, so one full-screen window left every later
 * window able to cover the taskbar. The desktop window covers the monitor too, and must not
 * count as one: it is what becomes active when the last window goes.
 *
 * "closed" destroys the full-screen window, "minimized" minimizes it. Explorer looks for
 * full-screen windows on a one-second timer, hence the waits.
 */
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);

#define WAIT_MS 10000

static int tray_topmost(void)
{
    HWND tray = FindWindowA("Shell_TrayWnd", NULL);
    return tray && (GetWindowLongA(tray, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0;
}

/* 1 once the taskbar's topmost state is `want`, 0 if it still isn't after WAIT_MS. */
static int wait_topmost(const char *name, const char *when, int want)
{
    DWORD start = GetTickCount();
    char front[64] = "none";
    MSG msg;

    while (tray_topmost() != want && GetTickCount() - start < WAIT_MS)
    {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageA(&msg);
        Sleep(50);
    }
    GetClassNameA(GetForegroundWindow(), front, sizeof(front));
    DbgPrint("[TRAYTOP] %s: %s: taskbar topmost=%d, want %d, after %lu ms; %s is in front\n",
             name, when, tray_topmost(), want, GetTickCount() - start, front);
    return tray_topmost() == want;
}

static int run(const char *name, int minimize)
{
    HWND hwnd;
    int ok = wait_topmost(name, "before", 1);

    hwnd = CreateWindowExA(0, "traytop", name, WS_POPUP | WS_VISIBLE, 0, 0,
                           GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN), NULL,
                           NULL, NULL, NULL);
    if (!hwnd)
    {
        DbgPrint("[TRAYTOP] %s: no window, error %lu\n", name, GetLastError());
        return 0;
    }
    SetForegroundWindow(hwnd);
    ok &= wait_topmost(name, "full screen", 0);
    if (minimize)
        ShowWindow(hwnd, SW_MINIMIZE);
    else
        DestroyWindow(hwnd);
    ok &= wait_topmost(name, "after", 1);
    if (minimize)
        DestroyWindow(hwnd);
    DbgPrint("[TRAYTOP] %s: %s\n", name, ok ? "PASS" : "FAIL");
    return ok;
}

int main(void)
{
    WNDCLASSA cls = {0};
    int ok;

    cls.lpfnWndProc = DefWindowProcA;
    cls.hbrBackground = (HBRUSH)(COLOR_WINDOW + 1);
    cls.lpszClassName = "traytop";
    RegisterClassA(&cls);
    ok = run("closed", 0);
    ok &= run("minimized", 1);
    DbgPrint("[TRAYTOP] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
    return !ok;
}
