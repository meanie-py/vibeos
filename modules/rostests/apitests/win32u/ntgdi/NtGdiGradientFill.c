/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     LGPL-2.0-or-later (https://spdx.org/licenses/LGPL-2.0-or-later)
 * PURPOSE:     Test for NtGdiGradientFill
 */

#include "../win32nt.h"

START_TEST(NtGdiGradientFill)
{
    static const ULONG Modes[] = { GRADIENT_FILL_RECT_H, GRADIENT_FILL_RECT_V, GRADIENT_FILL_TRIANGLE };
    TRIVERTEX Vertices[3] = { { 0, 0, 0xFF00 }, { 20, 20, 0, 0xFF00 }, { 0, 20, 0, 0, 0xFF00 } };
    ULONG Mesh[3] = { 0, 1, 2 };
    /* Numbers of vertices and of mesh entries; none of the sizes but the first fits 32 bits */
    static const ULONG Counts[][2] = { { 3, 1 }, { 0x10000000, 1 }, { 0x10000003, 1 }, { 3, 0x20000001 }, { 3, 0xFFFFFFFF } };
    HDC hdc = CreateCompatibleDC(NULL);
    HBITMAP hbmp = CreateBitmap(32, 32, 1, 32, NULL);
    INT i, k;

    SelectObject(hdc, hbmp);
    for (i = 0; i < _countof(Modes); i++)
    {
        for (k = 0; k < _countof(Counts); k++)
        {
            SetLastError(0xBEEF);
            ok_int(NtGdiGradientFill(hdc, Vertices, Counts[k][0], Mesh, Counts[k][1], Modes[i]), k == 0);
            ok_err(k == 0 ? 0xBEEF : ERROR_INVALID_PARAMETER);
        }
    }
    DeleteDC(hdc);
    DeleteObject(hbmp);
}
