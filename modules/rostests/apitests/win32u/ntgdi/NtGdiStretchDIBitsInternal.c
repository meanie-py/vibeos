/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     LGPL-2.0-or-later (https://spdx.org/licenses/LGPL-2.0-or-later)
 * PURPOSE:     Test for NtGdiStretchDIBitsInternal's and NtGdiCreateDIBitmapInternal's header
 */

#include "../win32nt.h"

#ifndef CBM_CREATDIB
#define CBM_CREATDIB 2
#endif

START_TEST(NtGdiStretchDIBitsInternal)
{
    /* The size of the header, the size that is passed with it, and whether that works. Windows 11 takes only the exact size
       of the header with its colors; ours also takes a larger one, and 40, which aren't tested here. */
    static const struct { DWORD biSize; UINT MaxInfo; BOOL Works; } Sizes[] =
    {
        { 40, sizeof(BITMAPINFOHEADER) + 256 * 4, TRUE },
        { 40, 39, FALSE }, { 40, 12, FALSE }, { 40, 11, FALSE }, { 40, 0, FALSE },
        { 0, 1064, FALSE }, { 11, 1064, FALSE }, { 1065, 1064, FALSE }, { 0x10000, 1064, FALSE },
        { 0x7FFFFFFF, 1064, FALSE }, { 0xFFFFFFFF, 1064, FALSE },
    };
    struct { BITMAPINFOHEADER Header; RGBQUAD Colors[256 + 256]; } Info;
    HDC hdc = CreateCompatibleDC(NULL);
    HBITMAP hbmp = CreateBitmap(4, 4, 1, 32, NULL), hbmNew;
    BYTE Bits[16];
    INT i, ret;

    SelectObject(hdc, hbmp);
    FillMemory(Bits, sizeof(Bits), 1);
    for (i = 0; i < _countof(Sizes); i++)
    {
        ZeroMemory(&Info, sizeof(Info));
        Info.Header.biSize = Sizes[i].biSize;
        Info.Header.biWidth = Info.Header.biHeight = 4;
        Info.Header.biPlanes = 1;
        Info.Header.biBitCount = 8;
        Info.Colors[1].rgbRed = 0xFF;

        SetPixel(hdc, 0, 0, RGB(0, 0, 0xFF));
        ret = NtGdiStretchDIBitsInternal(hdc, 0, 0, 4, 4, 0, 0, 4, 4, Bits, (BITMAPINFO *)&Info, DIB_RGB_COLORS,
                                         SRCCOPY, Sizes[i].MaxInfo, sizeof(Bits), NULL);
        ok(ret == (Sizes[i].Works ? 4 : 0), "%d: StretchDIBits gives %d\n", i, ret);
        if (Sizes[i].MaxInfo >= 48)
            ok(GetPixel(hdc, 0, 0) == (Sizes[i].Works ? RGB(0xFF, 0, 0) : RGB(0, 0, 0xFF)),
               "%d: pixel %06lx\n", i, GetPixel(hdc, 0, 0));

        if (Sizes[i].MaxInfo == 0) /* On Windows 11 like no header at all */
            continue;
        hbmNew = NtGdiCreateDIBitmapInternal(hdc, 4, 4, CBM_INIT, Bits, (BITMAPINFO *)&Info, DIB_RGB_COLORS,
                                             Sizes[i].MaxInfo, sizeof(Bits), 0, NULL);
        ok((hbmNew != NULL) == Sizes[i].Works, "%d: CreateDIBitmap gives %p\n", i, hbmNew);
        DeleteObject(hbmNew);
    }
    /* A format of its own needs a header; without one the bitmap is like the DC's */
    for (i = 0; i < 4; i++)
    {
        DWORD Init = (i & 1 ? CBM_CREATDIB : 0) | (i & 2 ? CBM_INIT : 0);

        SetLastError(0xdeadbeef);
        hbmNew = NtGdiCreateDIBitmapInternal(hdc, 4, 4, Init, Bits, NULL, DIB_RGB_COLORS, 0, sizeof(Bits), 0, NULL);
        ok((hbmNew != NULL) == !(i & 1), "init %lu without a header gives %p\n", Init, hbmNew);
        ok_err(i & 1 ? ERROR_INVALID_PARAMETER : 0xdeadbeef);
        DeleteObject(hbmNew);
    }
    DeleteDC(hdc);
    DeleteObject(hbmp);
}
