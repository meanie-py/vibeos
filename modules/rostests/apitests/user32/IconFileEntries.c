/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Which entry of an icon or cursor file is loaded when some of them are unusable
 *
 * Expected values measured on Windows 11 (10.0.26300): the entry that fits best is chosen from
 * all of them, and nothing is loaded if that one is unusable, even if another one is fine.
 */

#include "precomp.h"

#include <pshpack1.h>
typedef struct
{
    BYTE bWidth, bHeight, bColorCount, bReserved;
    WORD xHotspot, yHotspot;
    DWORD dwDIBSize, dwDIBOffset;
} FILE_ENTRY;
typedef struct
{
    WORD idReserved, idType, idCount;
    FILE_ENTRY idEntries[4];
} FILE_DIR;
#include <poppack.h>

static const int Sizes[4] = { 16, 32, 48, 64 };
static BYTE Buffer[sizeof(FILE_DIR) + 4 * (sizeof(BITMAPINFOHEADER) + 64 * 64 * 4 + 64 * 8)];

/* Writes a file with all four sizes. Each has its own red value; those not in Usable are damaged. */
static void WriteIconFile(PCSTR Path, BOOL Cursor, BOOL LargestFirst, UINT Usable, char Damage)
{
    FILE_DIR *Dir = (FILE_DIR *)Buffer;
    DWORD Position = sizeof(FILE_DIR), Written;
    HANDLE File;
    int i, n, p;

    ZeroMemory(Buffer, sizeof(Buffer));
    Dir->idType = Cursor ? 2 : 1;
    Dir->idCount = 4;
    for (i = 0; i < 4; i++)
    {
        FILE_ENTRY *Entry = &Dir->idEntries[i];
        BITMAPINFOHEADER *Header = (BITMAPINFOHEADER *)(Buffer + Position);
        int Size;

        n = LargestFirst ? 3 - i : i;
        Size = Sizes[n];
        Entry->bWidth = Entry->bHeight = Size;
        Entry->xHotspot = 1;
        Entry->yHotspot = Cursor ? 1 : 32;
        Entry->dwDIBSize = sizeof(*Header) + Size * Size * 4 + (Size + 31) / 32 * 4 * Size;
        Entry->dwDIBOffset = Position;
        Header->biSize = sizeof(*Header);
        Header->biWidth = Size;
        Header->biHeight = 2 * Size;
        Header->biPlanes = 1;
        Header->biBitCount = 32;
        for (p = 0; p < Size * Size; p++)
            ((DWORD *)(Header + 1))[p] = 0xFF000000 | (50 * (n + 1)) << 16;
        Position += Entry->dwDIBSize;
    }
    for (i = 0; i < 4; i++)
    {
        FILE_ENTRY *Entry = &Dir->idEntries[i];

        n = LargestFirst ? 3 - i : i;
        if (Usable & (1 << n))
            continue;
        if (Damage == 'o')
            Entry->dwDIBOffset = 0xFFFFFFFF;
        else if (Damage == 'h')
            Entry->dwDIBOffset = Position + 100;
        else if (Damage == 's')
            Entry->dwDIBSize = Position;
        else
            Entry->dwDIBSize = 0;
    }

    File = CreateFileA(Path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    ok(File != INVALID_HANDLE_VALUE, "CreateFileA failed: %lu\n", GetLastError());
    ok(WriteFile(File, Buffer, Position, &Written, NULL) && Written == Position, "WriteFile failed\n");
    CloseHandle(File);
}

/* The size whose picture the icon shows, as an index into Sizes; -1 for no icon. */
static int WhichSize(HICON Icon)
{
    ICONINFO Info;
    BITMAP Bitmap;
    HGDIOBJ Old;
    COLORREF Color;
    HDC hdc;

    if (!Icon)
        return -1;
    if (!GetIconInfo(Icon, &Info))
        return -2;
    hdc = CreateCompatibleDC(NULL);
    GetObjectA(Info.hbmMask, sizeof(Bitmap), &Bitmap);
    Old = SelectObject(hdc, Info.hbmColor);
    Color = GetPixel(hdc, Bitmap.bmWidth / 2, Bitmap.bmHeight / 2);
    SelectObject(hdc, Old);
    DeleteDC(hdc);
    DeleteObject(Info.hbmMask);
    DeleteObject(Info.hbmColor);
    DestroyIcon(Icon);
    return (GetRValue(Color) + 25) / 50 - 1;
}

START_TEST(IconFileEntries)
{
    static const char Damages[] = "ohsz";
    char Directory[MAX_PATH], Path[MAX_PATH];
    int Cursor, LargestFirst, Damage, Wanted, Best, Expected, Got;
    UINT Usable, Serial = 0;
    HICON Icon;

    GetTempPathA(sizeof(Directory), Directory);
    for (Cursor = 0; Cursor < 2; Cursor++)
    for (LargestFirst = 0; LargestFirst < 2; LargestFirst++)
    for (Damage = 0; Damage < 4; Damage++)
    for (Usable = 0; Usable < 16; Usable++)
    {
        /* A new name each time, so that no result can come from a cache. */
        sprintf(Path, "%sentries%u.%s", Directory, Serial++, Cursor ? "cur" : "ico");
        WriteIconFile(Path, Cursor, LargestFirst, Usable, Damages[Damage]);

        /* Wanted 4: a size of 0, which means that of the first entry. */
        for (Wanted = 0; Wanted <= 4; Wanted++)
        {
            int Size = Wanted < 4 ? Sizes[Wanted] : 0;

            Best = Wanted < 4 ? Wanted : LargestFirst ? 3 : 0;
            Expected = Usable & (1 << Best) ? Best : -1;
            if (Wanted < 4)
            {
                Icon = NULL;
                PrivateExtractIconsA(Path, 0, Size, Size, &Icon, NULL, 1, 0);
                Got = WhichSize(Icon);
                ok(Got == Expected, "extract: cursor %d, largest first %d, damage %c, usable %x, size %d: got %d, expected %d\n",
                   Cursor, LargestFirst, Damages[Damage], Usable, Size, Got, Expected);
            }

            /* For a cursor Windows reads the bitmap's header while it chooses. With an offset past
             * the end of the file the choice depends on what is in memory there, and differs
             * between 32-bit and 64-bit programs. */
            if (Expected < 0 && Cursor && Damage < 2)
                continue;
            Got = WhichSize(LoadImageA(NULL, Path, Cursor ? IMAGE_CURSOR : IMAGE_ICON, Size, Size, LR_LOADFROMFILE));
            ok(Got == Expected, "load: cursor %d, largest first %d, damage %c, usable %x, size %d: got %d, expected %d\n",
               Cursor, LargestFirst, Damages[Damage], Usable, Size, Got, Expected);
        }
        DeleteFileA(Path);
    }
}
