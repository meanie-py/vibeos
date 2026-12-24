/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     MIT (https://spdx.org/licenses/MIT)
 * PURPOSE:     Test for CreateDIBSection with a file mapping
 */

#include <apitest.h>
#include <wingdi.h>

static HBITMAP Create(HANDLE hSection, LONG cx, LONG cy, PVOID *ppvBits)
{
    BITMAPINFO bmi = { { sizeof(BITMAPINFOHEADER) } };

    bmi.bmiHeader.biWidth = cx;
    bmi.bmiHeader.biHeight = cy;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    *ppvBits = NULL;
    return CreateDIBSection(NULL, &bmi, DIB_RGB_COLORS, ppvBits, hSection, 0);
}

START_TEST(CreateDIBSection)
{
    static const LONG Refused[][2] = { { 16384, 65536 }, { 16384, -65536 }, { 32768, 65536 } };
    HANDLE hSection;
    HBITMAP hbm;
    PVOID pvBits;
    DIBSECTION ds;
    UINT i;

    hSection = CreateFileMappingW(INVALID_HANDLE_VALUE, NULL, PAGE_READWRITE, 0, 0x10000, NULL);
    ok(hSection != NULL, "CreateFileMappingW failed: %lu\n", GetLastError());
    if (!hSection)
        return;

    /* A bitmap that fits */
    hbm = Create(hSection, 64, 64, &pvBits);
    ok(hbm != NULL, "64 x 64 failed: %lu\n", GetLastError());
    ok(pvBits != NULL, "no bits\n");
    if (hbm)
    {
        ok(GetObjectW(hbm, sizeof(ds), &ds) == sizeof(ds), "GetObjectW failed\n");
        ok(ds.dsBm.bmWidthBytes == 256, "%ld bytes a line\n", ds.dsBm.bmWidthBytes);
        ok(ds.dshSection == hSection, "section %p\n", ds.dshSection);
        DeleteObject(hbm);
    }

    /* A size of 4 GB or more is no size */
    for (i = 0; i < _countof(Refused); i++)
    {
        hbm = Create(hSection, Refused[i][0], Refused[i][1], &pvBits);
        ok(hbm == NULL, "%ld x %ld: a bitmap\n", Refused[i][0], Refused[i][1]);
        ok(pvBits == NULL, "%ld x %ld: bits %p\n", Refused[i][0], Refused[i][1], pvBits);
        if (hbm)
            DeleteObject(hbm);
    }

    CloseHandle(hSection);
}
