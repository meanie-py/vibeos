/*
 * PROJECT:         ReactOS api tests
 * LICENSE:         GPL - See COPYING in the top level directory
 * PURPOSE:         Test for NtGdiGetDIBitsInternal
 * PROGRAMMERS:
 */

#include "../win32nt.h"

/* taken from gdi32, bitmap.c */
UINT
FASTCALL
DIB_BitmapMaxBitsSize( PBITMAPINFO Info, UINT ScanLines )
{
    UINT MaxBits = 0;

    if (Info->bmiHeader.biSize == sizeof(BITMAPCOREHEADER))
    {
       PBITMAPCOREHEADER Core = (PBITMAPCOREHEADER)Info;
       MaxBits = Core->bcBitCount * Core->bcPlanes * Core->bcWidth;
    }
    else  /* assume BITMAPINFOHEADER */
    {
       if ((Info->bmiHeader.biCompression) && (Info->bmiHeader.biCompression != BI_BITFIELDS))
           return Info->bmiHeader.biSizeImage;
    // Planes are over looked by Yuan. I guess assumed always 1.
       MaxBits = Info->bmiHeader.biBitCount * Info->bmiHeader.biPlanes * Info->bmiHeader.biWidth;
    }
    MaxBits = ((MaxBits + 31) & ~31 ) / 8; // From Yuan, ScanLineSize = (Width * bitcount + 31)/32
    return (MaxBits * ScanLines);  // ret the full Size.
}


/* The size of the buffer: 0 means the size that the header gives, and one that is too small fails */
static void
TestMaxBits(HDC hdc)
{
    static const struct { UINT Scans, MaxBits; INT Lines; UINT Written; } Sizes[] =
    {
        { 8, 512, 8, 512 }, { 8, 513, 8, 512 }, { 8, 4096, 8, 512 }, { 8, 0, 8, 512 },
        { 8, 511, 0, 0 }, { 8, 508, 0, 0 }, { 8, 64, 0, 0 }, { 8, 1, 0, 0 },
        { 1, 64, 1, 64 }, { 1, 512, 1, 64 }, { 1, 0, 1, 64 }, { 1, 63, 0, 0 }, { 1, 1, 0, 0 },
    };
    HBITMAP hbmp = CreateBitmap(16, 8, 1, 32, NULL);
    BITMAPINFO bmi;
    BYTE Bits[1024], *Pages;
    DWORD dwOld;
    INT i, k, Written;

    for (i = 0; i <= _countof(Sizes); i++)
    {
        ZeroMemory(&bmi, sizeof(bmi));
        bmi.bmiHeader.biSize = sizeof(bmi.bmiHeader);
        bmi.bmiHeader.biWidth = 16;
        bmi.bmiHeader.biHeight = 8;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        if (i == _countof(Sizes))
            break;
        FillMemory(Bits, sizeof(Bits), 0xA5);
        SetLastError(0xBEEF);
        k = NtGdiGetDIBitsInternal(hdc, hbmp, 0, Sizes[i].Scans, Bits, &bmi, DIB_RGB_COLORS,
                                   Sizes[i].MaxBits, sizeof(bmi));
        ok(k == Sizes[i].Lines, "%d: %d lines\n", i, k);
        ok(GetLastError() == 0xBEEF, "%d: error %lu\n", i, GetLastError());
        for (k = Written = 0; k < sizeof(Bits); k++)
        {
            if (Bits[k] != 0xA5)
                Written = k + 1;
        }
        ok(Written == Sizes[i].Written, "%d: %d bytes written\n", i, Written);
    }

    /* A buffer that can't be written to the end */
    Pages = VirtualAlloc(NULL, 2 * 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    VirtualProtect(Pages + 4096, 4096, PAGE_READONLY, &dwOld);
    ok_int(NtGdiGetDIBitsInternal(hdc, hbmp, 0, 8, Pages + 4096 - 256, &bmi, DIB_RGB_COLORS, 512, sizeof(bmi)), 0);
    VirtualProtect(Pages + 4096, 4096, PAGE_NOACCESS, &dwOld);
    ok_int(NtGdiGetDIBitsInternal(hdc, hbmp, 0, 8, Pages + 4096 - 256, &bmi, DIB_RGB_COLORS, 512, sizeof(bmi)), 0);
    VirtualFree(Pages, 0, MEM_RELEASE);
    DeleteObject(hbmp);
}

START_TEST(NtGdiGetDIBitsInternal)
{
    HBITMAP hBitmap;
    struct
    {
        BITMAPINFO bi;
        RGBQUAD Colors[20];
    } bmp;
//  BITMAPINFO bi;
    INT ScreenBpp;
    BITMAPCOREINFO bic;
    DWORD data[20*16];

    HDC hDCScreen = GetDC(NULL);
    ok(hDCScreen != NULL, "hDCScreen was NULL.\n");

    hBitmap = CreateCompatibleBitmap(hDCScreen, 16, 16);
    ok(hBitmap != NULL, "hBitmap was NULL.\n");

    SetLastError(ERROR_SUCCESS);
    ok_int(NtGdiGetDIBitsInternal(0, 0, 0, 0, NULL, NULL, 0, 0, 0), 0);
    ok_long(GetLastError(), ERROR_SUCCESS);

    SetLastError(ERROR_SUCCESS);
    ok_int(NtGdiGetDIBitsInternal((HDC)2345, 0, 0, 0, NULL, NULL, 0, 0, 0), 0);
    ok_long(GetLastError(), ERROR_SUCCESS);

    SetLastError(ERROR_SUCCESS);
    ok_int(NtGdiGetDIBitsInternal((HDC)2345, hBitmap, 0, 0, NULL, NULL, 0, 0, 0), 0);
    ok_long(GetLastError(), ERROR_SUCCESS);

    SetLastError(ERROR_SUCCESS);
    ok_int(NtGdiGetDIBitsInternal(hDCScreen, hBitmap, 0, 0, NULL, NULL, 0, 0, 0), 0);
    ok_long(GetLastError(), ERROR_SUCCESS);

    SetLastError(ERROR_SUCCESS);
    ok_int(NtGdiGetDIBitsInternal(hDCScreen, hBitmap, 0, 15, NULL, NULL, 0, 0, 0), 0);
    ok_long(GetLastError(), ERROR_SUCCESS);

    ZeroMemory(&bmp, sizeof(bmp));
    bmp.bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    FillMemory(&bmp.Colors, sizeof(bmp.Colors), 0x44);

    SetLastError(ERROR_SUCCESS);
    ok(NtGdiGetDIBitsInternal((HDC)0, hBitmap, 0, 15, NULL, &bmp.bi, 0, 0, 0) > 0,
       "NtGdiGetDIBitsInternal((HDC)0, hBitmap, 0, 15, NULL, &bmp.bi, 0, 0, 0) <= 0.\n");
    ok_long(GetLastError(), ERROR_SUCCESS);
    ok_int(bmp.Colors[0].rgbRed, 0x44);

    ZeroMemory(&bmp, sizeof(bmp));
    bmp.bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    FillMemory(&bmp.Colors, sizeof(bmp.Colors), 0x44);

    SetLastError(ERROR_SUCCESS);
    ok(NtGdiGetDIBitsInternal((HDC)2345, hBitmap, 0, 15, NULL, &bmp.bi, 0, 0, 0) > 0,
       "The return value was <= 0.\n");
    ok_long(GetLastError(), ERROR_SUCCESS);
    ok_int(bmp.Colors[0].rgbRed, 0x44);

    ZeroMemory(&bmp, sizeof(bmp));
    bmp.bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    FillMemory(&bmp.Colors, sizeof(bmp.Colors), 0x44);

    SetLastError(ERROR_SUCCESS);
    ok(NtGdiGetDIBitsInternal(hDCScreen, hBitmap, 0, 15, NULL, &bmp.bi, DIB_RGB_COLORS,
       DIB_BitmapMaxBitsSize(&bmp.bi, 15), 0) > 0, "The return value was <= 0.\n");
    ok_long(GetLastError(), ERROR_SUCCESS);

    ScreenBpp = GetDeviceCaps(hDCScreen, BITSPIXEL);

    ok_long(bmp.bi.bmiHeader.biWidth, 16);
    ok_long(bmp.bi.bmiHeader.biHeight, 16);
    ok_long(bmp.bi.bmiHeader.biBitCount, ScreenBpp);
    ok_long(bmp.bi.bmiHeader.biSizeImage, (16 * 16) * (ScreenBpp / 8));

    ok_int(bmp.Colors[0].rgbRed, 0x44);

    /* Test with pointer */
//  ZeroMemory(&bmp.bi, sizeof(BITMAPINFO));
    bmp.bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
//  FillMemory(&bmp.Colors, sizeof(bmp.Colors), 0x11223344);

    SetLastError(ERROR_SUCCESS);
    ok(NtGdiGetDIBitsInternal(hDCScreen, hBitmap, 0, 15, (void*)data, &bmp.bi, DIB_RGB_COLORS,
       DIB_BitmapMaxBitsSize(&bmp.bi, 15), 0) > 0, "The return value was <= 0.\n");
    ok_long(GetLastError(), ERROR_SUCCESS);

    ok_long(bmp.bi.bmiHeader.biWidth, 16);
    ok_long(bmp.bi.bmiHeader.biHeight, 16);
    ok_long(bmp.bi.bmiHeader.biBitCount, ScreenBpp);
    ok_long(bmp.bi.bmiHeader.biSizeImage, (16 * 16) * (ScreenBpp / 8));

    //ok(bmp.Colors[0].rgbRed != 0x44, "bmp.Colors[0].rgbRed was 0x44.\n");

    /* Test a BITMAPCOREINFO structure */
    SetLastError(ERROR_SUCCESS);
    ZeroMemory(&bic, sizeof(BITMAPCOREINFO));
    bic.bmciHeader.bcSize = sizeof(BITMAPCOREHEADER);
    ok(NtGdiGetDIBitsInternal(hDCScreen, hBitmap, 0, 15, NULL, (PBITMAPINFO)&bic, DIB_RGB_COLORS,
       DIB_BitmapMaxBitsSize((PBITMAPINFO)&bic, 15), 0) > 0, "The return value was <= 0.\n");
    ok_long(GetLastError(), ERROR_SUCCESS);

    TestMaxBits(hDCScreen);

    ReleaseDC(NULL, hDCScreen);
    DeleteObject(hBitmap);

}
