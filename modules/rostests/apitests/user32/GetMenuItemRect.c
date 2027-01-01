/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     LGPL-2.0-or-later (https://spdx.org/licenses/LGPL-2.0-or-later)
 * PURPOSE:     Test for GetMenuItemRect
 */

#include "precomp.h"

START_TEST(GetMenuItemRect)
{
    HWND hwnd = CreateWindowW(L"STATIC", L"GetMenuItemRect", WS_OVERLAPPEDWINDOW, 10, 10, 200, 200, NULL, NULL, NULL, NULL);
    HMENU hMenu = CreatePopupMenu();
    RECT rc;

    AppendMenuW(hMenu, MF_STRING, 1, L"An entry");

    SetLastError(0xBEEF);
    ok_int(GetMenuItemRect(hwnd, hMenu, 0, &rc), TRUE);
    ok_err(0xBEEF);

    /* No such entry */
    ok_int(GetMenuItemRect(hwnd, hMenu, 5, &rc), FALSE);
    ok_err(0xBEEF);

    /* The rectangle has to be memory of this program */
    ok_int(GetMenuItemRect(hwnd, hMenu, 0, NULL), FALSE);
    ok_err(ERROR_NOACCESS);
    SetLastError(0xBEEF);
    ok_int(GetMenuItemRect(hwnd, hMenu, 0, (LPRECT)(LONG_PTR)0x80000000000000ll), FALSE);
    ok_err(ERROR_NOACCESS);

    DestroyMenu(hMenu);
    DestroyWindow(hwnd);
}
