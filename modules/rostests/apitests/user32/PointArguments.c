/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Both halves of a POINT passed by value arrive, and a BOOL result is exactly 0 or 1
 *
 * A POINT is one register for a 64-bit caller and two stack slots for a 32-bit one, so run this
 * as both.
 */

#include "precomp.h"

static void Pump(void)
{
    MSG msg;
    int i;

    for (i = 0; i < 10; i++)
    {
        while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
            DispatchMessageW(&msg);
        Sleep(10);
    }
}

/* Presses the button at x, y, moves by dx, dy and releases it; pt is where DragDetect is told it
 * was pressed. */
static BOOL Drag(HWND hWnd, LONG x, LONG y, LONG dx, LONG dy, POINT pt)
{
    BOOL Ret;

    SetCursorPos(x, y);
    Pump();
    mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, 0);
    Pump();
    ok(GetKeyState(VK_LBUTTON) < 0, "the button is not down\n");
    SetCursorPos(x + dx, y + dy);
    Sleep(30); /* Windows needs it to see the move and the release as two events. */
    mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
    Sleep(30);
    Ret = DragDetect(hWnd, pt);
    Pump();
    return Ret;
}

START_TEST(PointArguments)
{
    HWND hWnd, hChild;
    TITLEBARINFO tbi;
    POINT pt;
    BOOL Ret;

    /* A static control lets the mouse through to the window below it; a dialog doesn't. */
    hWnd = CreateWindowExW(WS_EX_TOPMOST, L"#32770", L"", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                           50, 50, 500, 400, NULL, NULL, NULL, NULL);
    ok(hWnd != NULL, "no window\n");
    hChild = CreateWindowW(L"button", L"", WS_CHILD | WS_VISIBLE,
                           20, 200, 100, 50, hWnd, NULL, NULL, NULL);
    ok(hChild != NULL, "no child window\n");

    /* Only y is off the screen, then only x. */
    pt.x = 10; pt.y = 10;
    ok(MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) != NULL, "10,10 is on no monitor\n");
    pt.y = -5000;
    ok(MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) == NULL, "10,-5000 is on a monitor\n");
    ok(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) != NULL, "10,-5000: no nearest monitor\n");
    ok(MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY) != NULL, "10,-5000: no primary monitor\n");
    pt.x = -5000; pt.y = 10;
    ok(MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) == NULL, "-5000,10 is on a monitor\n");
    ok(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) != NULL, "-5000,10: no nearest monitor\n");

    /* pt is on the screen, not in the window. The mouse stays, then moves in one direction only,
     * then pt is off in one direction only. */
    pt.x = 300; pt.y = 200;
    ok(Drag(hWnd, 300, 200, 0, 0, pt) == FALSE, "a drag without moving\n");
    ok(Drag(hWnd, 300, 200, 0, 60, pt) == TRUE, "no drag after moving down\n");
    ok(Drag(hWnd, 300, 200, 60, 0, pt) == TRUE, "no drag after moving right\n");
    ok(Drag(hWnd, 300, 200, 2, 2, pt) == FALSE, "a drag after moving a little\n");
    pt.y = 260;
    ok(Drag(hWnd, 300, 200, 0, 60, pt) == FALSE, "a drag after moving down to pt\n");
    ok(Drag(hWnd, 300, 200, 1, 0, pt) == TRUE, "no drag far above pt\n");
    ok(DragDetect(hWnd, pt) == FALSE, "a drag with the button up\n");
    ok(GetCapture() != hWnd, "the window still has the mouse\n");

    pt.x = 30; pt.y = 210;
    ok(ChildWindowFromPoint(hWnd, pt) == hChild, "ChildWindowFromPoint: not the child\n");
    ok(ChildWindowFromPointEx(hWnd, pt, CWP_ALL) == hChild, "ChildWindowFromPointEx: not the child\n");
    ok(RealChildWindowFromPoint(hWnd, pt) == hChild, "RealChildWindowFromPoint: not the child\n");
    pt.y = 10;
    ok(ChildWindowFromPoint(hWnd, pt) == hWnd, "ChildWindowFromPoint: not the parent\n");
    ok(ChildWindowFromPointEx(hWnd, pt, CWP_ALL) == hWnd, "ChildWindowFromPointEx: not the parent\n");
    ok(RealChildWindowFromPoint(hWnd, pt) == hWnd, "RealChildWindowFromPoint: not the parent\n");

    tbi.cbSize = sizeof(tbi);
    Ret = GetTitleBarInfo(hWnd, &tbi);
    ok(Ret == TRUE, "GetTitleBarInfo returned 0x%x\n", Ret);
    Ret = GetTitleBarInfo((HWND)(ULONG_PTR)0xdead, &tbi);
    ok(Ret == FALSE, "GetTitleBarInfo of no window returned 0x%x\n", Ret);
    Ret = DestroyWindow(hWnd);
    ok(Ret == TRUE, "DestroyWindow returned 0x%x\n", Ret);
    Ret = DestroyWindow(hWnd);
    ok(Ret == FALSE, "the second DestroyWindow returned 0x%x\n", Ret);
}
