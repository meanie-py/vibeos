/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Both halves of a POINT passed by value arrive, and a BOOL result is exactly 0 or 1
 *
 * A POINT is one register for a 64-bit caller and two stack slots for a 32-bit one, so run this
 * as both.
 */

#include "precomp.h"

static BOOL Drag(HWND hWnd, LONG x, LONG y, LONG xMove, LONG yMove)
{
    POINT pt = { x, y };
    MSG msg;
    BOOL Ret;

    PostMessageW(hWnd, WM_MOUSEMOVE, MK_LBUTTON, MAKELPARAM(xMove, yMove));
    PostMessageW(hWnd, WM_LBUTTONUP, 0, MAKELPARAM(xMove, yMove));
    Ret = DragDetect(hWnd, pt);
    while (PeekMessageW(&msg, NULL, WM_MOUSEFIRST, WM_MOUSELAST, PM_REMOVE))
        ;
    return Ret;
}

START_TEST(PointArguments)
{
    HWND hWnd, hChild;
    TITLEBARINFO tbi;
    POINT pt;
    BOOL Ret;

    hWnd = CreateWindowW(L"static", L"", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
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

    /* The mouse stays, moves in one direction only, then the button goes up. */
    ok(Drag(hWnd, 300, 200, 300, 200) == FALSE, "a drag without moving\n");
    ok(Drag(hWnd, 300, 200, 300, 260) == TRUE, "no drag after moving down\n");
    ok(Drag(hWnd, 300, 200, 360, 200) == TRUE, "no drag after moving right\n");
    ok(Drag(hWnd, 300, -200, 300, -200) == FALSE, "a drag without moving, above the window\n");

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
