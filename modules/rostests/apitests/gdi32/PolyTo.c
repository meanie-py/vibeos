/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Point counts, position and path of PolylineTo, PolyBezierTo and PolyBezier
 */

#include "precomp.h"

typedef BOOL (WINAPI *POLYPROC)(HDC, const POINT *, DWORD);

static const POINT Pts[7] = { {10, 1}, {20, 2}, {30, 3}, {40, 4}, {50, 5}, {60, 6}, {70, 7} };

/* The counts that work move the position to the last point; the others leave it. */
static void Counts(HDC hdc, const char *Name, POLYPROC Proc, BOOL Moves, const char *Good)
{
    DWORD n;
    POINT pt;
    BOOL ret;

    for (n = 1; n <= 7; n++)
    {
        BOOL Works = Good[n - 1] == '1';

        MoveToEx(hdc, 3, 3, NULL);
        ret = Proc(hdc, Pts, n);
        ok(!!ret == Works, "%s, %lu points: returned %d\n", Name, n, ret);
        GetCurrentPositionEx(hdc, &pt);
        if (Works && Moves)
            ok(pt.x == Pts[n - 1].x && pt.y == Pts[n - 1].y,
               "%s, %lu points: position %ld,%ld\n", Name, n, pt.x, pt.y);
        else
            ok(pt.x == 3 && pt.y == 3, "%s, %lu points: position %ld,%ld\n", Name, n, pt.x, pt.y);
    }
}

static void ExpectPath(HDC hdc, int Line, const POINT *Want, const char *Types, int Count)
{
    POINT Got[16];
    BYTE Type[16];
    int i, n = GetPath(hdc, Got, Type, _countof(Got));

    ok(n == Count, "line %d: %d points, expected %d\n", Line, n, Count);
    for (i = 0; i < min(n, Count); i++)
    {
        BYTE t = Types[i] == 'm' ? PT_MOVETO : Types[i] == 'l' ? PT_LINETO : PT_BEZIERTO;

        ok(Got[i].x == Want[i].x && Got[i].y == Want[i].y, "line %d: point %d is %ld,%ld\n",
           Line, i, Got[i].x, Got[i].y);
        ok(Type[i] == t, "line %d: type %d is %d\n", Line, i, Type[i]);
    }
}

static void Paths(HDC hdc)
{
    static const POINT Line1[] = { {5, 6}, {10, 1} };
    static const POINT Line2[] = { {5, 6}, {10, 1}, {20, 2} };
    static const POINT Curve[] = { {5, 6}, {10, 1}, {20, 2}, {30, 3} };
    static const POINT Both[] = { {5, 6}, {10, 1}, {20, 2}, {10, 1}, {20, 2}, {30, 3} };

    /* The position is set before the path begins, ... */
    MoveToEx(hdc, 5, 6, NULL);
    BeginPath(hdc);
    ok(PolylineTo(hdc, Pts, 1), "failed\n");
    EndPath(hdc);
    ExpectPath(hdc, __LINE__, Line1, "ml", 2);

    MoveToEx(hdc, 5, 6, NULL);
    BeginPath(hdc);
    ok(PolyBezierTo(hdc, Pts, 3), "failed\n");
    EndPath(hdc);
    ExpectPath(hdc, __LINE__, Curve, "mbbb", 4);

    /* ... or in it. */
    BeginPath(hdc);
    MoveToEx(hdc, 5, 6, NULL);
    ok(PolylineTo(hdc, Pts, 2), "failed\n");
    EndPath(hdc);
    ExpectPath(hdc, __LINE__, Line2, "mll", 3);

    /* The second figure goes on where the first ended. */
    BeginPath(hdc);
    MoveToEx(hdc, 5, 6, NULL);
    ok(PolylineTo(hdc, Pts, 2), "failed\n");
    ok(PolyBezierTo(hdc, Pts, 3), "failed\n");
    EndPath(hdc);
    ExpectPath(hdc, __LINE__, Both, "mllbbb", 6);
}

static void Pixels(HDC hdc)
{
    static const POINT End = { 20, 10 };

    PatBlt(hdc, 0, 0, 100, 100, WHITENESS);
    MoveToEx(hdc, 5, 10, NULL);
    ok(PolylineTo(hdc, &End, 1), "failed\n");
    ok(GetPixel(hdc, 5, 10) == 0, "the start isn't drawn\n");
    ok(GetPixel(hdc, 19, 10) == 0, "the line isn't drawn\n");
    ok(GetPixel(hdc, 20, 10) == RGB(255, 255, 255), "the end is drawn\n");
}

START_TEST(PolyTo)
{
    HDC hdc = CreateCompatibleDC(NULL);
    HBITMAP hbm = CreateBitmap(100, 100, 1, 32, NULL);
    HGDIOBJ hOld = SelectObject(hdc, hbm);

    Counts(hdc, "PolylineTo", PolylineTo, TRUE, "1111111");
    Counts(hdc, "PolyBezierTo", PolyBezierTo, TRUE, "0010010");
    Counts(hdc, "PolyBezier", PolyBezier, FALSE, "0001001");
    Paths(hdc);
    Pixels(hdc);

    SelectObject(hdc, hOld);
    DeleteObject(hbm);
    DeleteDC(hdc);
}
