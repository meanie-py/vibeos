/*
 * menukeys: menus by keyboard, with keys from the machine's own keyboard (payload.yaml presses
 * them through QEMU). The program only looks at what reaches it.
 */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>

#define ID_NEW 101
#define ID_UNDO 201

static int s_new, s_undo, s_loops, s_lostActive, s_escHere, s_done;

static void Say(const char *fmt, ...)
{
    char line[256];
    va_list args;

    va_start(args, fmt);
    vsnprintf(line, sizeof(line), fmt, args);
    va_end(args);
    OutputDebugStringA(line);
}

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wParam, LPARAM lParam)
{
    switch (msg)
    {
        case WM_ENTERMENULOOP:
            Say("[MENUKEYS] menu loop %d\n", ++s_loops);
            break;
        case WM_COMMAND:
            Say("[MENUKEYS] command %u\n", LOWORD(wParam));
            s_new += LOWORD(wParam) == ID_NEW;
            s_undo += LOWORD(wParam) == ID_UNDO;
            return 0;
        case WM_ACTIVATE:
            Say("[MENUKEYS] activate %u\n", LOWORD(wParam));
            s_lostActive += s_undo == 2 && LOWORD(wParam) == WA_INACTIVE;
            break;
        case WM_KEYDOWN:
            Say("[MENUKEYS] key 0x%02x\n", (unsigned)wParam);
            s_escHere += wParam == VK_ESCAPE;
            s_done |= wParam == VK_F9;
            break;
        case WM_TIMER:
            Say("[MENUKEYS] no F9 in time\n");
            s_done = 1;
            return 0;
    }
    return DefWindowProcW(hwnd, msg, wParam, lParam);
}

static int s_failures;

static void Check(int good, const char *what, int got)
{
    Say("[MENUKEYS] %s: %s (%d)\n", good ? "ok" : "FAILED", what, got);
    s_failures += !good;
}

int main(void)
{
    WNDCLASSW wc = { 0 };
    HMENU hBar = CreateMenu(), hFile = CreatePopupMenu(), hEdit = CreatePopupMenu();
    HWND hwnd;
    MSG msg;
    int i, front = 0;

    AppendMenuW(hFile, MF_STRING, ID_NEW, L"&New");
    AppendMenuW(hEdit, MF_STRING, ID_UNDO, L"&Undo");
    AppendMenuW(hBar, MF_POPUP, (UINT_PTR)hFile, L"&File");
    AppendMenuW(hBar, MF_POPUP, (UINT_PTR)hEdit, L"&Edit");
    wc.lpfnWndProc = WndProc;
    wc.lpszClassName = L"MenuKeys";
    wc.hbrBackground = (HBRUSH)(COLOR_WINDOW + 1);
    RegisterClassW(&wc);
    hwnd = CreateWindowW(L"MenuKeys", L"MenuKeys", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                         100, 100, 400, 300, NULL, hBar, NULL, NULL);

    /* The shell is still starting: wait until this window has stayed in front for five seconds. */
    for (i = 0; i < 600 && front < 50; i++)
    {
        while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageW(&msg);
        front = GetForegroundWindow() == hwnd ? front + 1 : 0;
        if (!front)
            SetForegroundWindow(hwnd);
        Sleep(100);
    }
    Say("[MENUKEYS] ready\n");
    SetTimer(hwnd, 1, 60000, NULL);
    while (!s_done && GetMessageW(&msg, NULL, 0, 0) > 0)
    {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    Check(s_new == 1, "F10, F, Enter: New", s_new);
    Check(s_undo == 2, "Alt+E, U and Alt, E, U: Undo", s_undo);
    Check(s_loops == 3, "menu loops", s_loops);
    Check(s_lostActive == 1, "Ctrl+Esc: the Start menu is active", s_lostActive);
    Check(s_escHere == 0, "Esc goes to the Start menu", s_escHere);
    Say("[MENUKEYS] done VERDICT=%s\n", s_failures ? "FAIL" : "PASS");
    return s_failures;
}
