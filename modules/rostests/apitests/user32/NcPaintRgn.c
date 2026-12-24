/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     Test for the WM_NCPAINT update region on frame geometry changes
 * COPYRIGHT:   Copyright 2026 Ahmed Arif <arif.ing@outlook.com>
 */

#include "precomp.h"

/*
 * When the frame geometry of a window changes, SetWindowPos copies the bits it
 * can instead of repainting them. The copied bits carry the old caption along,
 * so the whole non-client frame has to end up in the WM_NCPAINT update region,
 * or the caption buttons are left painted at their former position (CORE-20769).
 */

/* WM_NCPAINT passes this instead of a region when the whole window is to be painted. */
#define NCPAINT_WHOLE_WINDOW ((HRGN)1)

/* Accumulated non-client update region of the current operation, screen coordinates. */
static HRGN g_hrgnNcUpdate;
static BOOL g_bWholeWindow;
static INT g_cNcPaint;

static
VOID
ResetNcPaint(VOID)
{
    SetRectRgn(g_hrgnNcUpdate, 0, 0, 0, 0);
    g_bWholeWindow = FALSE;
    g_cNcPaint = 0;
}

static
LRESULT
CALLBACK
NcPaintWndProc(
    _In_ HWND hWnd,
    _In_ UINT message,
    _In_ WPARAM wParam,
    _In_ LPARAM lParam)
{
    if (message == WM_NCPAINT)
    {
        HRGN hrgn = (HRGN)wParam;

        g_cNcPaint++;

        if (hrgn == NCPAINT_WHOLE_WINDOW)
            g_bWholeWindow = TRUE;
        else if (hrgn != NULL)
            CombineRgn(g_hrgnNcUpdate, g_hrgnNcUpdate, hrgn, RGN_OR);
    }

    return DefWindowProcW(hWnd, message, wParam, lParam);
}

static
VOID
PumpMessages(VOID)
{
    MSG msg;

    while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
    {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

/* Verify that nothing of the non-client frame was left out of the update region. */
static
VOID
ExpectWholeFrameRepainted(
    _In_ HWND hWnd,
    _In_ PCSTR pszStage)
{
    RECT rcWindow, rcClient;
    HRGN hrgnFrame, hrgnClient, hrgnMissing;
    INT type;

    GetWindowRect(hWnd, &rcWindow);
    GetClientRect(hWnd, &rcClient);
    MapWindowPoints(hWnd, NULL, (PPOINT)&rcClient, 2);

    hrgnFrame = CreateRectRgnIndirect(&rcWindow);
    hrgnClient = CreateRectRgnIndirect(&rcClient);
    hrgnMissing = CreateRectRgn(0, 0, 0, 0);

    /* The non-client frame is what the window covers but the client area does not. */
    CombineRgn(hrgnFrame, hrgnFrame, hrgnClient, RGN_DIFF);
    /* A maximized window reaches past the screen, and nothing is painted there. */
    SetRectRgn(hrgnClient, 0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
    CombineRgn(hrgnFrame, hrgnFrame, hrgnClient, RGN_AND);
    type = CombineRgn(hrgnMissing, hrgnFrame, g_hrgnNcUpdate, RGN_DIFF);

    ok(g_cNcPaint > 0, "%s: no WM_NCPAINT was sent\n", pszStage);

    if (!g_bWholeWindow)
    {
        RECT rcMissing;

        GetRgnBox(hrgnMissing, &rcMissing);
        ok(type == NULLREGION,
           "%s: (%ld,%ld)-(%ld,%ld) of the non-client frame is not in the update region\n",
           pszStage, rcMissing.left, rcMissing.top, rcMissing.right, rcMissing.bottom);
    }

    DeleteObject(hrgnMissing);
    DeleteObject(hrgnClient);
    DeleteObject(hrgnFrame);
}

/* Redraw a part, in window coordinates, and see which region WM_NCPAINT brings. */
static
VOID
ExpectPart(
    _In_ HWND hWnd,
    _In_ INT left,
    _In_ INT top,
    _In_ INT right,
    _In_ INT bottom,
    _In_ PCSTR pszPart)
{
    RECT rcWindow, rcWant, rcClient, rcGot;
    INT type;

    GetWindowRect(hWnd, &rcWindow);
    SetRect(&rcWant, left, top, right, bottom);
    OffsetRect(&rcWant, rcWindow.left, rcWindow.top);
    rcClient = rcWant;
    MapWindowPoints(NULL, hWnd, (PPOINT)&rcClient, 2);
    ResetNcPaint();
    RedrawWindow(hWnd, &rcClient, NULL, RDW_INVALIDATE | RDW_FRAME | RDW_UPDATENOW);
    PumpMessages();
    ok(g_cNcPaint == 1, "%s: %d WM_NCPAINT\n", pszPart, g_cNcPaint);
    ok(!g_bWholeWindow, "%s: the whole window is to be painted\n", pszPart);
    type = GetRgnBox(g_hrgnNcUpdate, &rcGot);
    ok(type == SIMPLEREGION && EqualRect(&rcGot, &rcWant),
       "%s: region type %d, %ld,%ld to %ld,%ld in the window\n", pszPart, type,
       rcGot.left - rcWindow.left, rcGot.top - rcWindow.top,
       rcGot.right - rcWindow.left, rcGot.bottom - rcWindow.top);
}

START_TEST(NcPaintRgn)
{
    WNDCLASSEXW wc;
    HWND hWnd, hCover;
    ATOM atom;

    ZeroMemory(&wc, sizeof(wc));
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = NcPaintWndProc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.hCursor = LoadCursorW(NULL, (PCWSTR)IDC_ARROW);
    wc.hbrBackground = (HBRUSH)(COLOR_WINDOW + 1);
    wc.lpszClassName = L"NcPaintRgnTestClass";

    atom = RegisterClassExW(&wc);
    if (atom == 0)
    {
        skip("RegisterClassExW failed with %lu\n", GetLastError());
        return;
    }

    g_hrgnNcUpdate = CreateRectRgn(0, 0, 0, 0);
    if (g_hrgnNcUpdate == NULL)
    {
        skip("CreateRectRgn failed with %lu\n", GetLastError());
        UnregisterClassW(wc.lpszClassName, wc.hInstance);
        return;
    }

    hWnd = CreateWindowExW(0,
                           wc.lpszClassName,
                           L"NcPaintRgn",
                           WS_OVERLAPPEDWINDOW,
                           100, 100, 400, 300,
                           NULL, NULL, wc.hInstance, NULL);
    if (hWnd == NULL)
    {
        skip("CreateWindowExW failed with %lu\n", GetLastError());
        DeleteObject(g_hrgnNcUpdate);
        UnregisterClassW(wc.lpszClassName, wc.hInstance);
        return;
    }

    /* Get the window on screen and fully painted, so that the frame is settled. */
    ShowWindow(hWnd, SW_SHOW);
    UpdateWindow(hWnd);
    PumpMessages();

    ResetNcPaint();
    ShowWindow(hWnd, SW_MAXIMIZE);
    UpdateWindow(hWnd);
    PumpMessages();
    ExpectWholeFrameRepainted(hWnd, "maximize");

    ResetNcPaint();
    ShowWindow(hWnd, SW_RESTORE);
    UpdateWindow(hWnd);
    PumpMessages();
    ExpectWholeFrameRepainted(hWnd, "restore");

    /* The message brings what needs painting, whether or not that touches the frame. */
    ExpectPart(hWnd, 0, 50, 40, 90, "strip across the left border");
    ExpectPart(hWnd, 100, 100, 130, 130, "inside");
    DestroyWindow(hWnd);
    hWnd = CreateWindowExW(0, wc.lpszClassName, L"NcPaintRgn", WS_POPUP,
                           100, 100, 200, 200, NULL, NULL, wc.hInstance, NULL);
    ShowWindow(hWnd, SW_SHOWNOACTIVATE);
    UpdateWindow(hWnd);
    PumpMessages();
    ExpectPart(hWnd, 50, 50, 80, 80, "no frame");
    ResetNcPaint();
    RedrawWindow(hWnd, NULL, NULL, RDW_INVALIDATE | RDW_FRAME | RDW_UPDATENOW);
    ok(g_cNcPaint == 1 && g_bWholeWindow, "whole: %d WM_NCPAINT\n", g_cNcPaint);

    /* A window past the edge of the screen: whole is all of it, not what shows. */
    SetWindowPos(hWnd, NULL, -10, -10, 10000, 10000, SWP_NOZORDER | SWP_NOACTIVATE);
    UpdateWindow(hWnd);
    PumpMessages();
    ResetNcPaint();
    RedrawWindow(hWnd, NULL, NULL, RDW_INVALIDATE | RDW_FRAME | RDW_UPDATENOW);
    ok(g_cNcPaint == 1 && g_bWholeWindow, "past the screen: %d WM_NCPAINT\n", g_cNcPaint);
    ExpectPart(hWnd, 50, 50, 80, 80, "inside, past the screen");
    SetWindowPos(hWnd, NULL, 100, 100, 200, 200, SWP_NOZORDER | SWP_NOACTIVATE);
    UpdateWindow(hWnd);
    PumpMessages();
    hCover = CreateWindowExW(WS_EX_TOPMOST, L"static", L"", WS_POPUP,
                             200, 50, 200, 300, NULL, NULL, NULL, NULL);
    ShowWindow(hCover, SW_SHOWNOACTIVATE);
    UpdateWindow(hCover);
    PumpMessages();
    ExpectPart(hWnd, 0, 0, 100, 200, "all that shows");
    ResetNcPaint();
    RedrawWindow(hWnd, NULL, NULL, RDW_INVALIDATE | RDW_FRAME | RDW_UPDATENOW);
    ok(g_cNcPaint == 1 && g_bWholeWindow, "half covered, whole: %d WM_NCPAINT\n", g_cNcPaint);

    /* A window that appears is painted whole, covered or not. */
    ShowWindow(hWnd, SW_HIDE);
    PumpMessages();
    ResetNcPaint();
    /* Right below the cover: hiding it may have brought another window to the front. */
    SetWindowPos(hWnd, hCover, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    UpdateWindow(hWnd);
    PumpMessages();
    {
        POINT pt = { 110, 110 };
        HWND hFront = WindowFromPoint(pt);
        WCHAR szClass[64] = L"";

        GetClassNameW(hFront, szClass, _countof(szClass));
        ok(hFront == hWnd, "shown: a %S window is in front\n", szClass);
    }
    ok(g_cNcPaint > 0 && g_bWholeWindow, "shown: %d WM_NCPAINT\n", g_cNcPaint);
    DestroyWindow(hCover);

    DestroyWindow(hWnd);
    PumpMessages();

    DeleteObject(g_hrgnNcUpdate);
    UnregisterClassW(wc.lpszClassName, wc.hInstance);
}
