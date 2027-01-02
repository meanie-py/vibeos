/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     LGPL-2.0-or-later (https://spdx.org/licenses/LGPL-2.0-or-later)
 * PURPOSE:     Test for NtGdiGetGlyphOutline
 */

#include "../win32nt.h"

START_TEST(NtGdiGetGlyphOutline)
{
    static const MAT2 Identity = { { 0, 1 }, { 0, 0 }, { 0, 0 }, { 0, 1 } };
    HDC hdc = CreateCompatibleDC(NULL);
    GLYPHMETRICS gm;
    BYTE *Pages;
    DWORD dwOld;

    SelectObject(hdc, CreateFontW(20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, L"Tahoma"));
    ok(NtGdiGetGlyphOutline(hdc, L'A', GGO_BITMAP, &gm, 0, NULL, &Identity, FALSE) != GDI_ERROR, "failed\n");

    /* A matrix that can't be read to the end, and one that isn't the program's */
    Pages = VirtualAlloc(NULL, 2 * 4096, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    CopyMemory(Pages + 4096 - sizeof(MAT2), &Identity, sizeof(MAT2));
    VirtualProtect(Pages + 4096, 4096, PAGE_NOACCESS, &dwOld);
    ok(NtGdiGetGlyphOutline(hdc, L'A', GGO_BITMAP, &gm, 0, NULL, (MAT2 *)(Pages + 4096 - sizeof(MAT2)), FALSE) != GDI_ERROR, "failed\n");
    ok_long(NtGdiGetGlyphOutline(hdc, L'A', GGO_BITMAP, &gm, 0, NULL, (MAT2 *)(Pages + 4096 - sizeof(MAT2) / 2), FALSE), GDI_ERROR);
    ok_long(NtGdiGetGlyphOutline(hdc, L'A', GGO_BITMAP, &gm, 0, NULL, (MAT2 *)(ULONG_PTR)-0x1000, FALSE), GDI_ERROR);
    VirtualFree(Pages, 0, MEM_RELEASE);
    DeleteDC(hdc);
}
