/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     Test for menus opened by keyboard (WM_SYSCOMMAND, SC_KEYMENU)
 */

#include "precomp.h"

#define ID_FILE_NEW 101
#define ID_EDIT_UNDO 201

static HMENU s_hFile, s_hEdit, s_hOpened;
static UINT s_cLoops, s_cIdle;
static HWND s_hwndLoop;

static LRESULT CALLBACK WndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam)
{
    switch (uMsg)
    {
        case WM_ENTERMENULOOP:
            s_cLoops++;
            s_hwndLoop = hwnd;
            SetTimer(hwnd, 1, 300, NULL); /* never wait for a key */
            break;
        case WM_INITMENUPOPUP:
            s_hOpened = (HMENU)wParam;
            break;
        case WM_ENTERIDLE:
            s_cIdle++;
            break;
        case WM_TIMER:
            KillTimer(hwnd, 1);
            EndMenu();
            return 0;
    }
    return DefWindowProcW(hwnd, uMsg, wParam, lParam);
}

static void Send(HWND hwnd, WCHAR ch)
{
    MSG msg;

    s_cLoops = s_cIdle = 0;
    s_hOpened = NULL;
    s_hwndLoop = NULL;
    SendMessageW(hwnd, WM_SYSCOMMAND, SC_KEYMENU, ch);
    KillTimer(hwnd, 1);
    while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
        DispatchMessageW(&msg);
}

START_TEST(KeyMenu)
{
    HMENU hBar;
    HWND hwnd, hChild, hPlain;

    RegisterSimpleClass(WndProc, L"KeyMenuTest");
    s_hFile = CreatePopupMenu();
    AppendMenuW(s_hFile, MF_STRING, ID_FILE_NEW, L"&New");
    s_hEdit = CreatePopupMenu();
    AppendMenuW(s_hEdit, MF_STRING, ID_EDIT_UNDO, L"&Undo");
    hBar = CreateMenu();
    AppendMenuW(hBar, MF_POPUP, (UINT_PTR)s_hFile, L"&File");
    AppendMenuW(hBar, MF_POPUP, (UINT_PTR)s_hEdit, L"&Edit");

    hwnd = CreateWindowExW(0, L"KeyMenuTest", L"KeyMenu", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                           50, 50, 300, 200, NULL, hBar, NULL, NULL);
    ok(hwnd != NULL, "no window: %lu\n", GetLastError());
    hChild = CreateWindowExW(0, L"KeyMenuTest", L"", WS_CHILD | WS_VISIBLE,
                             0, 0, 100, 50, hwnd, NULL, NULL, NULL);
    ok(hChild != NULL, "no child: %lu\n", GetLastError());
    SetForegroundWindow(hwnd);

    /* Alt or F10 alone: the menu bar, nothing opened */
    Send(hwnd, 0);
    ok(s_cLoops == 1, "bar: %u loops\n", s_cLoops);
    ok(s_hOpened == NULL, "bar: opened %p\n", s_hOpened);

    /* Alt and a letter: that menu */
    Send(hwnd, L'f');
    ok(s_cLoops == 1, "f: %u loops\n", s_cLoops);
    ok(s_hOpened == s_hFile, "f: opened %p, not %p\n", s_hOpened, s_hFile);
    Send(hwnd, L'e');
    ok(s_cLoops == 1, "e: %u loops\n", s_cLoops);
    ok(s_hOpened == s_hEdit, "e: opened %p, not %p\n", s_hOpened, s_hEdit);

    /* A child window: the menu of the window it is in */
    Send(hChild, L'e');
    ok(s_cLoops == 1, "child: %u loops\n", s_cLoops);
    ok(s_hwndLoop == hwnd, "child: loop of %p, not %p\n", s_hwndLoop, hwnd);
    ok(s_hOpened == s_hEdit, "child: opened %p, not %p\n", s_hOpened, s_hEdit);

    /* The system menu */
    Send(hwnd, L' ');
    ok(s_cLoops == 1, "space: %u loops\n", s_cLoops);
    ok(s_hOpened != NULL && s_hOpened != s_hFile && s_hOpened != s_hEdit,
       "space: opened %p\n", s_hOpened);

    /* A window with neither menu nor system menu */
    hPlain = CreateWindowExW(0, L"KeyMenuTest", L"", WS_POPUP | WS_VISIBLE,
                             400, 50, 100, 100, NULL, NULL, NULL, NULL);
    Send(hPlain, 0);
    ok(s_cLoops == 0, "no menu: %u loops\n", s_cLoops);
    DestroyWindow(hPlain);

    DestroyWindow(hwnd);
}
