/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     MenuItemFromPoint on the items of a menu bar and beside them
 */

#include "precomp.h"

START_TEST(MenuItemFromPoint)
{
    HMENU hMenu = CreateMenu();
    HWND hWnd;
    RECT rc;
    POINT pt;
    int i, Got;

    AppendMenuW(hMenu, MF_STRING, 1, L"First");
    AppendMenuW(hMenu, MF_STRING, 2, L"Second");
    hWnd = CreateWindowW(L"static", L"", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                         50, 50, 500, 300, NULL, hMenu, NULL, NULL);
    ok(hWnd != NULL, "no window\n");
    UpdateWindow(hWnd);

    for (i = 0; i < 2; i++)
    {
        ok(GetMenuItemRect(hWnd, hMenu, i, &rc), "no rectangle for item %d\n", i);
        pt.x = (rc.left + rc.right) / 2;
        pt.y = (rc.top + rc.bottom) / 2;
        Got = MenuItemFromPoint(hWnd, hMenu, pt);
        ok(Got == i, "item %d: got %d\n", i, Got);
    }

    /* On the bar, right of the last item. */
    pt.x = rc.right + 50;
    Got = MenuItemFromPoint(hWnd, hMenu, pt);
    ok(Got == -1, "beside the items: got %d\n", Got);

    /* Far from the window. */
    pt.x = pt.y = 5;
    Got = MenuItemFromPoint(hWnd, hMenu, pt);
    ok(Got == -1, "outside the window: got %d\n", Got);

    DestroyWindow(hWnd);
}
