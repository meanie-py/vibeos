/* traytop - the taskbar must be topmost again after a full-screen window.
 *
 * Explorer puts the taskbar at the bottom while a window covers the whole monitor, which takes
 * its topmost state away. Nothing gave it back, so one full-screen window left every later
 * window able to cover the taskbar.
 *
 * "closed" destroys the full-screen window, "minimized" minimizes it. Explorer looks for
 * full-screen windows on a one-second timer, hence the waits. "desktop" brings the desktop
 * window to the front, which must not send the taskbar down.
 */
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);

#define WAIT_MS 15000
#define HOLD_MS 3000

static int tray_topmost(void)
{
    HWND tray = FindWindowA("Shell_TrayWnd", NULL);
    return tray && (GetWindowLongA(tray, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0;
}

/* 1 if the taskbar's topmost state becomes `want` within WAIT_MS and stays so for HOLD_MS.
 * `front`: a window to keep in front, since a program that starts late may take the
 * foreground, and only an active full-screen window sends the taskbar down. */
static int wait_topmost(const char *name, const char *when, int want, HWND front)
{
    DWORD start = GetTickCount(), since = start;
    char class_name[64] = "none";
    int ok = 0;
    MSG msg;

    while (!ok && GetTickCount() - start < WAIT_MS)
    {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageA(&msg);
        if (front && GetForegroundWindow() != front)
            SetForegroundWindow(front);
        if (tray_topmost() != want)
            since = GetTickCount();
        ok = GetTickCount() - since >= HOLD_MS;
        Sleep(50);
    }
    GetClassNameA(GetForegroundWindow(), class_name, sizeof(class_name));
    DbgPrint("[TRAYTOP] %s: %s: taskbar topmost=%d, want %d, since %lu ms: %s; %s is in front\n",
             name, when, tray_topmost(), want, since - start, ok ? "ok" : "FAILED", class_name);
    return ok;
}

static int run(const char *name, int minimize)
{
    HWND hwnd;
    int ok = wait_topmost(name, "before", 1, NULL);

    hwnd = CreateWindowExA(0, "traytop", name, WS_POPUP | WS_VISIBLE, 0, 0,
                           GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN), NULL,
                           NULL, NULL, NULL);
    if (!hwnd)
    {
        DbgPrint("[TRAYTOP] %s: no window, error %lu\n", name, GetLastError());
        return 0;
    }
    ok &= wait_topmost(name, "full screen", 0, hwnd);
    if (minimize)
        ShowWindow(hwnd, SW_MINIMIZE);
    else
        DestroyWindow(hwnd);
    ok &= wait_topmost(name, "after", 1, NULL);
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
    /* The desktop window covers the monitor as well, but it is not a full-screen program. */
    ok &= wait_topmost("desktop", "in front", 1, GetShellWindow());
    DbgPrint("[TRAYTOP] done VERDICT=%s\n", ok ? "PASS" : "FAIL");
    return !ok;
}
