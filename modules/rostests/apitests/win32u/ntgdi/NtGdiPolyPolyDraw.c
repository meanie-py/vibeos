/*
 * PROJECT:         ReactOS api tests
 * LICENSE:         GPL - See COPYING in the top level directory
 * PURPOSE:         Test for NtGdiPolyPolyDraw
 * PROGRAMMERS:
 */

#include "../win32nt.h"


static
void
Test_Params(void)
{
    ULONG_PTR ret;
    ULONG Count1[4] = {3, 2, 4, 3};
    ULONG Count2[2] = {0, 3};
    ULONG Count3[2] = {0, 0};
    ULONG Count4[2] = {1, 3};
    ULONG Count5[2] = {0x80000001, 0x80000001};
    POINT Points[6] = {{0,0}, {1,1}, {3,-3}, {-2,2}, {4,2}, {2,4}};
    HDC hDC;

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 0);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 2);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 3);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 4);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 5);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(NULL, NULL, NULL, 0, 6);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

////////////////////////////////////////////////////////////////////////////////

    /* Test with an invalid DC */

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(0, Points, Count1, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_HANDLE);

    hDC = (HDC)0x12345;

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 0);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_HANDLE);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 2);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_HANDLE);

    SetLastError(0xdeadbeef);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 3);
    TEST(ret == 0);
    ok_long(GetLastError(), 0xdeadbeef);

    SetLastError(0xdeadbeef);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 4);
    TEST(ret == 0);
    ok_long(GetLastError(), 0xdeadbeef);

    SetLastError(0xdeadbeef);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 5);
    TEST(ret == 0);
    ok_long(GetLastError(), 0xdeadbeef);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 6);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw((HDC)1, Points, Count1, 1, 6);
    TEST((ret & GDI_HANDLE_BASETYPE_MASK) == GDI_OBJECT_TYPE_REGION);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw((HDC)0, Points, Count1, 1, 6);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 0, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count2, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_HANDLE);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, NULL, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, (PVOID)(LONG_PTR)0x81000000, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, NULL, Count1, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, (PVOID)(LONG_PTR)0x81000000, Count1, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);


////////////////////////////////////////////////////////////////////////////////

    /* Test with a valid DC */

    hDC = CreateCompatibleDC(NULL);
    ASSERT(hDC);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 0);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 1);
    TEST(ret == 1);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 2);
    TEST(ret == 1);
    TEST(GetLastError() == 0);

#if 0
    SetLastError(0);
    // better don't do this on win xp!!! (random crashes)
//    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 3);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_PARAMETER);

    SetLastError(0);
    // better don't do this on win xp!!! (random crashes)
//    ret = NtGdiPolyPolyDraw(hDC, Points, Count1, 2, 4);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_PARAMETER);

#endif

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count2, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_PARAMETER);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count3, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 0);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count4, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == ERROR_INVALID_PARAMETER);

    SetLastError(0);
    ret = NtGdiPolyPolyDraw(hDC, Points, Count5, 2, 1);
    TEST(ret == 0);
    TEST(GetLastError() == 87);

}


/* The counts, their sum and the function decide together; the answers are Windows 11's */
static void
Test_Counts(void)
{
    static const struct { INT iFunc; ULONG Counts[2]; BOOL Drawn; DWORD Error; } Tests[] =
    {
        { GdiPolyPolygon,  { 3, 3 },                   TRUE,  0xBEEF },
        { GdiPolyPolygon,  { 1, 3 },                   FALSE, ERROR_INVALID_PARAMETER },
        { GdiPolyPolygon,  { 0x80000000, 0x80000000 }, FALSE, ERROR_INVALID_PARAMETER },
        { GdiPolyPolygon,  { 0xFFFFFFFF, 4 },          FALSE, ERROR_INVALID_PARAMETER },
        { GdiPolyPolygon,  { 0x20000000, 3 },          FALSE, 0xBEEF },
        { GdiPolyPolygon,  { 0x7FFFFFFF, 3 },          FALSE, 0xBEEF },
        { GdiPolyPolyLine, { 3, 3 },                   TRUE,  0xBEEF },
        { GdiPolyPolyLine, { 0xFFFFFFFE, 5 },          FALSE, ERROR_INVALID_PARAMETER },
        { GdiPolyPolyRgn,  { 3, 3 },                   TRUE,  0xBEEF },
        { GdiPolyPolyRgn,  { 0xFFFFFFFE, 5 },          FALSE, ERROR_INVALID_PARAMETER },
        { GdiPolyPolyRgn,  { 0x20000000, 3 },          FALSE, 0xBEEF },
        /* One curve at a time */
        { GdiPolyBezier,   { 3, 3 },                   FALSE, 0xBEEF },
        { GdiPolyLineTo,   { 3, 3 },                   FALSE, 0xBEEF },
        { GdiPolyBezierTo, { 3, 3 },                   FALSE, 0xBEEF },
    };
    POINT Points[6] = {{0,0}, {1,1}, {3,-3}, {-2,2}, {4,2}, {2,4}};
    HDC hDC = CreateCompatibleDC(NULL);
    ULONG_PTR ret;
    INT i;

    for (i = 0; i < _countof(Tests); i++)
    {
        BOOL Region = (Tests[i].iFunc == GdiPolyPolyRgn);

        SetLastError(0xBEEF);
        ret = NtGdiPolyPolyDraw(Region ? (HDC)ALTERNATE : hDC, Points, (PULONG)Tests[i].Counts, 2, Tests[i].iFunc);
        ok((ret != 0) == Tests[i].Drawn, "%d: got %Ix\n", i, ret);
        ok(GetLastError() == Tests[i].Error, "%d: error %lu, expected %lu\n", i, GetLastError(), Tests[i].Error);
        if (Region && ret)
            DeleteObject((HGDIOBJ)ret);
    }
    DeleteDC(hDC);
}

START_TEST(NtGdiPolyPolyDraw)
{
    Test_Params();
    Test_Counts();

}

