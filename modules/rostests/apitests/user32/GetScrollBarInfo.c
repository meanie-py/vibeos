/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     The state GetScrollBarInfo reports
 */

#include "precomp.h"

static DWORD State(HWND hWnd, LONG Object, int Line)
{
    SCROLLBARINFO sbi;

    memset(&sbi, 0, sizeof(sbi));
    sbi.cbSize = sizeof(sbi);
    ok(GetScrollBarInfo(hWnd, Object, &sbi), "line %d: failed, error %lu\n", Line, GetLastError());
    ok(sbi.cbSize == sizeof(sbi), "line %d: cbSize %lu\n", Line, sbi.cbSize);
    return sbi.rgstate[0];
}

#define EXPECT(hwnd, object, want) \
    do { DWORD s = State(hwnd, object, __LINE__); \
         ok(s == (want), "state 0x%lx, expected 0x%lx\n", s, (DWORD)(want)); } while (0)

static void Range(HWND hWnd, int Bar, int Max, UINT Page)
{
    SCROLLINFO si = { sizeof(si), SIF_RANGE | SIF_PAGE | SIF_DISABLENOSCROLL, 0, Max, Page };

    SetScrollInfo(hWnd, Bar, &si, FALSE);
}

START_TEST(GetScrollBarInfo)
{
    HWND hWnd, hBar;

    hWnd = CreateWindowW(L"static", L"", WS_OVERLAPPEDWINDOW | WS_VSCROLL | WS_HSCROLL | WS_VISIBLE,
                         50, 50, 300, 300, NULL, NULL, NULL, NULL);
    hBar = CreateWindowW(L"scrollbar", L"", WS_CHILD | WS_VISIBLE | SBS_HORZ,
                         10, 10, 200, 20, hWnd, NULL, NULL, NULL);
    ok(hWnd && hBar, "no windows\n");

    Range(hWnd, SB_VERT, 100, 10);
    EXPECT(hWnd, OBJID_VSCROLL, 0);

    /* Everything fits on one page. */
    Range(hWnd, SB_VERT, 100, 101);
    EXPECT(hWnd, OBJID_VSCROLL, STATE_SYSTEM_UNAVAILABLE);

    /* A control is unavailable while its window is disabled. */
    Range(hBar, SB_CTL, 100, 10);
    EXPECT(hBar, OBJID_CLIENT, 0);
    EnableWindow(hBar, FALSE);
    EXPECT(hBar, OBJID_CLIENT, STATE_SYSTEM_UNAVAILABLE);
    EnableWindow(hBar, TRUE);
    EXPECT(hBar, OBJID_CLIENT, 0);

    /* Not there at all. */
    Range(hWnd, SB_VERT, 100, 10);
    ShowScrollBar(hWnd, SB_VERT, FALSE);
    EXPECT(hWnd, OBJID_VSCROLL, STATE_SYSTEM_INVISIBLE);

    DestroyWindow(hWnd);
}
