/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     LGPL-2.1+ (https://spdx.org/licenses/LGPL-2.1+)
 * PURPOSE:     A button is marked pressed before it takes the focus
 */

#include "precomp.h"

#define ID_BUTTON 7

static HWND s_hwndTop, s_hwndButton;
static INT s_nClicks, s_nDepth, s_nDeepest;

static LRESULT CALLBACK ParentProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam)
{
    if (uMsg == WM_COMMAND && wParam == MAKEWPARAM(ID_BUTTON, BN_CLICKED))
        s_nClicks++;
    return DefWindowProcA(hwnd, uMsg, wParam, lParam);
}

static LRESULT CALLBACK CbtProc(INT nCode, WPARAM wParam, LPARAM lParam)
{
    /* The limit only keeps a system that fails the test from running out of stack */
    if (nCode == HCBT_ACTIVATE && (HWND)wParam == s_hwndTop && s_nDepth < 10)
    {
        s_nDepth++;
        s_nDeepest = max(s_nDeepest, s_nDepth);
        SendMessageA(s_hwndButton, WM_LBUTTONDOWN, 0, 0);
        SendMessageA(s_hwndButton, WM_LBUTTONUP, 0, 0);
        s_nDepth--;
    }
    return CallNextHookEx(NULL, nCode, wParam, lParam);
}

static void Test_Style(HWND hwndOther, DWORD dwStyle)
{
    HWND hwndEdit;
    HHOOK hHook;

    winetest_push_context("style %lx", dwStyle);

    s_hwndTop = CreateWindowA("ButtonPress", "top", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                              50, 50, 200, 200, NULL, NULL, NULL, NULL);
    s_hwndButton = CreateWindowA("button", "b", WS_CHILD | WS_VISIBLE | dwStyle,
                                 0, 0, 50, 50, s_hwndTop, (HMENU)ID_BUTTON, NULL, NULL);
    hwndEdit = CreateWindowA("edit", "", WS_CHILD | WS_VISIBLE, 60, 0, 50, 50, s_hwndTop, NULL, NULL, NULL);
    ok(s_hwndTop && s_hwndButton && hwndEdit, "no window, error %lu\n", GetLastError());

    /* One press and release is one click. A radio button also reports one when it gets the
     * focus, but not when it gets it by being pressed. */
    SetActiveWindow(s_hwndTop);
    SetFocus(hwndEdit);
    s_nClicks = 0;
    SendMessageA(s_hwndButton, WM_LBUTTONDOWN, 0, 0);
    ok(s_nClicks == 0, "%d clicks before the release\n", s_nClicks);
    ok(GetFocus() == s_hwndButton, "focus is %p\n", GetFocus());
    ok(GetCapture() == s_hwndButton, "capture is %p\n", GetCapture());
    ok(SendMessageA(s_hwndButton, BM_GETSTATE, 0, 0) & BST_PUSHED, "not pushed\n");
    SendMessageA(s_hwndButton, WM_LBUTTONUP, 0, 0);
    ok(s_nClicks == 1, "%d clicks\n", s_nClicks);
    ok(GetCapture() == NULL, "capture is %p\n", GetCapture());

    SetFocus(hwndEdit);
    s_nClicks = 0;
    SendMessageA(s_hwndButton, BM_CLICK, 0, 0);
    ok(s_nClicks == 1, "BM_CLICK: %d clicks\n", s_nClicks);

    /* A press while the first one is still taking the focus does not take it again */
    SetActiveWindow(hwndOther);
    s_nClicks = s_nDeepest = 0;
    hHook = SetWindowsHookExA(WH_CBT, CbtProc, NULL, GetCurrentThreadId());
    SetActiveWindow(s_hwndTop);
    UnhookWindowsHookEx(hHook);
    ok(s_nDeepest == 2, "the hook ran %d deep\n", s_nDeepest);
    ok(s_nClicks == 1, "hook: %d clicks\n", s_nClicks);
    ok(GetActiveWindow() == s_hwndTop, "active is %p\n", GetActiveWindow());
    ok(GetFocus() == s_hwndButton, "focus is %p\n", GetFocus());
    ok(!(SendMessageA(s_hwndButton, BM_GETSTATE, 0, 0) & BST_PUSHED), "still pushed\n");

    DestroyWindow(s_hwndTop);
    winetest_pop_context();
}

START_TEST(ButtonPress)
{
    static const DWORD s_dwStyles[] = { BS_PUSHBUTTON, BS_DEFPUSHBUTTON, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON };
    WNDCLASSA wc = { 0 };
    HWND hwndOther;
    UINT i;

    wc.lpfnWndProc = ParentProc;
    wc.lpszClassName = "ButtonPress";
    ok(RegisterClassA(&wc) != 0, "RegisterClass failed, error %lu\n", GetLastError());
    hwndOther = CreateWindowA("ButtonPress", "other", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                              10, 10, 200, 200, NULL, NULL, NULL, NULL);
    SetForegroundWindow(hwndOther);

    for (i = 0; i < _countof(s_dwStyles); i++)
        Test_Style(hwndOther, s_dwStyles[i]);

    DestroyWindow(hwndOther);
}
