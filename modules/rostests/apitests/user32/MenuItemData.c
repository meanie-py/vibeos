/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     LGPL-2.0-or-later (https://spdx.org/licenses/LGPL-2.0-or-later)
 * PURPOSE:     Test for the value a program attaches to a menu item
 */

#include "precomp.h"

#ifdef _WIN64
#define DATA_1 0x123456789ABCDEF0ULL
#define DATA_2 0xFEDCBA9876543210ULL
#else
#define DATA_1 0x9ABCDEF0
#define DATA_2 0x76543210
#endif

static ULONG_PTR Measured, Drawn;

static LRESULT CALLBACK WndProc(HWND hWnd, UINT uMsg, WPARAM wParam, LPARAM lParam)
{
    if (uMsg == WM_MEASUREITEM)
    {
        MEASUREITEMSTRUCT *pmis = (MEASUREITEMSTRUCT *)lParam;
        Measured = pmis->itemData;
        pmis->itemWidth = pmis->itemHeight = 20;
        return TRUE;
    }
    if (uMsg == WM_DRAWITEM)
    {
        Drawn = ((DRAWITEMSTRUCT *)lParam)->itemData;
        return TRUE;
    }
    return DefWindowProcW(hWnd, uMsg, wParam, lParam);
}

static ULONG_PTR GetData(HMENU hMenu, UINT Item)
{
    MENUITEMINFOW mii = { sizeof(mii), MIIM_DATA };

    ok(GetMenuItemInfoW(hMenu, Item, FALSE, &mii), "item %u: error %lu\n", Item, GetLastError());
    return mii.dwItemData;
}

START_TEST(MenuItemData)
{
    MENUITEMINFOW mii = { sizeof(mii), MIIM_ID | MIIM_FTYPE | MIIM_DATA };
    WNDCLASSW wc = { 0 };
    MSG msg;
    HMENU hMenu = CreateMenu();
    HWND hWnd;

    mii.fType = MFT_OWNERDRAW;
    mii.wID = 1;
    mii.dwItemData = DATA_1;
    ok(InsertMenuItemW(hMenu, 0, TRUE, &mii), "error %lu\n", GetLastError());
    ok(GetData(hMenu, 1) == DATA_1, "got %Ix\n", GetData(hMenu, 1));

    mii.fMask = MIIM_DATA;
    mii.dwItemData = DATA_2;
    ok(SetMenuItemInfoW(hMenu, 1, FALSE, &mii), "error %lu\n", GetLastError());
    ok(GetData(hMenu, 1) == DATA_2, "got %Ix\n", GetData(hMenu, 1));

    ok(AppendMenuW(hMenu, MF_OWNERDRAW, 2, (LPCWSTR)(ULONG_PTR)DATA_1), "error %lu\n", GetLastError());
    ok(GetData(hMenu, 2) == DATA_1, "got %Ix\n", GetData(hMenu, 2));
    ok(ModifyMenuW(hMenu, 2, MF_BYCOMMAND | MF_OWNERDRAW, 2, (LPCWSTR)(ULONG_PTR)DATA_2), "error %lu\n", GetLastError());
    ok(GetData(hMenu, 2) == DATA_2, "got %Ix\n", GetData(hMenu, 2));
    ok(DeleteMenu(hMenu, 2, MF_BYCOMMAND), "error %lu\n", GetLastError());

    /* The window that draws the item gets the same value */
    wc.lpfnWndProc = WndProc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.lpszClassName = L"MenuItemDataTest";
    RegisterClassW(&wc);
    hWnd = CreateWindowW(wc.lpszClassName, L"MenuItemData", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                         50, 50, 300, 200, NULL, hMenu, wc.hInstance, NULL);
    ok(hWnd != NULL, "error %lu\n", GetLastError());
    DrawMenuBar(hWnd);
    while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
        DispatchMessageW(&msg);
    ok(Measured == DATA_2, "got %Ix\n", Measured);
    ok(Drawn == DATA_2, "got %Ix\n", Drawn);
    DestroyWindow(hWnd);
}
