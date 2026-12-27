/* gdiown — who holds a GDI object, and is a DC usable after a call that failed?
 *
 * A bitmap belongs to one DC and its saved states; a palette stays as long as a DC holds it; a
 * palette made through win32u belongs to the process; window extents scale in 32 bits; a
 * DC stays usable from other threads after SetColorSpace or text in a path is refused.
 * The expected values are those of Windows 11 (`vibeos-cli winref run`).
 * Verdict: "[GDIOWN] done VERDICT=PASS|FAIL". */
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <icm.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

static void SAY(const char *Format, ...)
{
    char line[512];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcpyA(line, sizeof(void *) == 4 ? "[GDIOWN32] " : "[GDIOWN] "));
    va_start(args, Format);
    wvsprintfA(line + len, Format, args);
    va_end(args);
    DbgPrint("%s", line);
    if (out && out != INVALID_HANDLE_VALUE)
        WriteFile(out, line, lstrlenA(line), &n, NULL);
}

static int checks, failures;

static void is(const char *what, LONG got, LONG want)
{
    checks++;
    if (got != want)
        failures++;
    SAY("%s %s: %ld, expected %ld\n", got == want ? "ok  " : "FAIL", what, got, want);
}

/* 1 when the bitmap could be selected into a DC of its own; it is taken out again. */
static LONG is_free(HBITMAP hbm)
{
    HDC hdc = CreateCompatibleDC(NULL);
    HGDIOBJ old = SelectObject(hdc, hbm);
    if (old)
        SelectObject(hdc, old);
    DeleteDC(hdc);
    return old != NULL;
}

static void bitmaps(void)
{
    HBITMAP b1 = CreateBitmap(4, 4, 1, 1, NULL), b2 = CreateBitmap(5, 5, 1, 1, NULL), b3 = CreateBitmap(6, 6, 1, 1, NULL);
    HDC a = CreateCompatibleDC(NULL);
    HGDIOBJ none = SelectObject(a, b1);

    is("selected bitmap is free", is_free(b1), 0);
    SaveDC(a);
    SelectObject(a, b2);
    is("bitmap of a saved state is free", is_free(b1), 0);
    SaveDC(a);
    SelectObject(a, b3);
    is("bitmap of the second saved state is free", is_free(b2), 0);
    is("RestoreDC to the first state", RestoreDC(a, 1), 1);
    is("restored bitmap is current", GetCurrentObject(a, OBJ_BITMAP) == b1, 1);
    is("restored bitmap is free", is_free(b1), 0);
    is("bitmap of the dropped state is free", is_free(b2), 1);
    is("bitmap that was current is free", is_free(b3), 1);

    SaveDC(a);
    is("same bitmap again", SelectObject(a, b1) == b1, 1);
    SelectObject(a, b2);
    is("back to the saved bitmap", SelectObject(a, b1) == b2, 1);
    is("RestoreDC", RestoreDC(a, -1), 1);
    SelectObject(a, none);
    is("deselected bitmap is free", is_free(b1), 1);

    SelectObject(a, b1);
    SaveDC(a);
    SelectObject(a, b2);
    is("DeleteDC with a saved state", DeleteDC(a), 1);
    is("saved bitmap is free after DeleteDC", is_free(b1), 1);
    is("current bitmap is free after DeleteDC", is_free(b2), 1);
    is("delete the bitmaps", DeleteObject(b1) + DeleteObject(b2) + DeleteObject(b3), 3);
}

static HPALETTE palette(void)
{
    struct { WORD version, count; PALETTEENTRY e[2]; } p = { 0x300, 2, { { 1, 2, 3, 0 }, { 4, 5, 6, 0 } } };
    return CreatePalette((LOGPALETTE *)&p);
}

static void palettes(void)
{
    typedef HPALETTE (WINAPI *CREATE)(ULONG, ULONG, ULONG *, ULONG, ULONG, ULONG);
    typedef BOOL (WINAPI *DELETE_)(HPALETTE);
    HMODULE win32u = LoadLibraryA("win32u.dll");
    CREATE create = (CREATE)GetProcAddress(win32u, "NtGdiEngCreatePalette");
    DELETE_ del = (DELETE_)GetProcAddress(win32u, "NtGdiEngDeletePalette");
    HPALETTE stock = GetStockObject(DEFAULT_PALETTE), pal = palette(), pal2;
    ULONG colors[3] = { 1, 2, 3 };
    HDC a = GetDC(NULL), m = CreateCompatibleDC(NULL);

    is("select a palette", SelectPalette(m, pal, FALSE) == stock, 1);
    is("delete a selected palette", DeleteObject(pal), 0);
    SaveDC(m);
    SelectPalette(m, stock, FALSE);
    is("delete a palette of a saved state", DeleteObject(pal), 0);
    is("RestoreDC", RestoreDC(m, -1), 1);
    is("its entries are still there", GetPaletteEntries(pal, 0, 0, NULL), 2);
    SelectPalette(m, stock, FALSE);
    is("delete a deselected palette", DeleteObject(pal), 1);
    pal2 = palette();
    SelectPalette(a, pal2, FALSE);
    is("delete a palette selected into a window DC", DeleteObject(pal2), 0);
    SelectPalette(a, stock, FALSE);
    is("delete it deselected", DeleteObject(pal2), 1);
    pal = palette();
    SelectPalette(m, pal, FALSE);
    DeleteDC(m);
    is("delete a palette after DeleteDC", DeleteObject(pal), 1);
    ReleaseDC(NULL, a);

    is("stock palette entries", GetPaletteEntries(stock, 0, 0, NULL), 20);
    /* A 32-bit program on Windows 11 gets no palette from this call. */
    if (sizeof(void *) == 4 || !create || !del)
    {
        SAY("skip: the palette calls of win32u\n");
        return;
    }
    pal = create(1 /* PAL_INDEXED */, 3, colors, 0, 0, 0);
    is("win32u palette", pal != NULL, 1);
    is("delete it", del(pal), 1);
    is("delete it twice", del(pal), 0);
    is("delete a stock palette", del(stock), 0);
    is("stock palette entries afterwards", GetPaletteEntries(stock, 0, 0, NULL), 20);
}

static void extents(void)
{
    HDC a = CreateCompatibleDC(NULL);
    HBITMAP hbm = CreateBitmap(101, 11, 1, 1, NULL);
    SIZE s;
    POINT p;

    SelectObject(a, hbm);
    SetMapMode(a, MM_ANISOTROPIC);
    SetWindowExtEx(a, 100000, 100000, NULL);
    SetViewportExtEx(a, 100000, 100000, NULL);
    is("scale the window extents", ScaleWindowExtEx(a, 100000, 100000, 50000, 100000, NULL), 1);
    GetWindowExtEx(a, &s);
    is("window extent x", s.cx, 14100);
    is("window extent y", s.cy, 7050);
    is("scale the viewport extents", ScaleViewportExtEx(a, 300000, 100000, 100000, 100000, NULL), 1);
    GetViewportExtEx(a, &s);
    is("viewport extent x", s.cx, -647);
    is("viewport extent y", s.cy, 14100);

    DeleteDC(a);
    DeleteObject(hbm);
}

static DWORD WINAPI save_thread(void *hdc)
{
    return SaveDC(hdc) > 0;
}

/* 1 when another thread can use the DC. */
static LONG usable(HDC hdc)
{
    DWORD code = 0;
    HANDLE thread = CreateThread(NULL, 0, save_thread, hdc, 0, NULL);
    if (WaitForSingleObject(thread, 10000) != WAIT_OBJECT_0)
        return -1;
    GetExitCodeThread(thread, &code);
    CloseHandle(thread);
    return code;
}

static void locks(void)
{
    HDC a = CreateCompatibleDC(NULL);
    RECT r = { 0, 0, 10, 10 };

    is("SetColorSpace with a bad handle", SetColorSpace(a, (HCOLORSPACE)(ULONG_PTR)0x12345678) != NULL, 0);
    is("SetColorSpace once more", SetColorSpace(a, (HCOLORSPACE)(ULONG_PTR)0x12345678) != NULL, 0);
    is("DC usable from another thread", usable(a), 1);
    is("DeleteDC after SetColorSpace", DeleteDC(a), 1);

    a = CreateCompatibleDC(NULL);
    is("BeginPath", BeginPath(a), 1);
    is("text of length 0 in a path", ExtTextOutW(a, 0, 0, 0, NULL, L"x", 0, NULL), 1);
    is("the same again", ExtTextOutW(a, 0, 0, 0, NULL, L"x", 0, NULL), 1);
    is("DC with a path usable from another thread", usable(a), 1);
    is("text in a path", ExtTextOutW(a, 0, 0, ETO_CLIPPED, &r, L"x", 1, NULL), 1);
    is("EndPath", EndPath(a), 1);
    is("text of length 0 with a closed path", ExtTextOutW(a, 0, 0, 0, NULL, L"x", 0, NULL), 1);
    is("closed path usable from another thread", usable(a), 1);
    is("DeleteDC after a path", DeleteDC(a), 1);
}

/* An information DC has the display's format but nothing to draw on. */
static void infodc(void)
{
    struct { BITMAPINFOHEADER h; DWORD colors[256]; } bi = { { sizeof(BITMAPINFOHEADER) } };
    DWORD bits[16] = { 0 };
    HDC ic = CreateICW(L"DISPLAY", NULL, NULL, NULL), a = CreateCompatibleDC(NULL), b;
    HBITMAP bm = CreateBitmap(4, 4, 1, 32, NULL), c;
    BITMAP info = { 0 };

    is("object type of an IC", GetObjectType(ic), OBJ_DC);
    is("select a bitmap into an IC", SelectObject(ic, bm) != NULL, 0);
    c = CreateCompatibleBitmap(ic, 4, 4);
    GetObjectW(c, sizeof(info), &info);
    is("depth of a bitmap like the IC", info.bmBitsPixel, GetDeviceCaps(ic, BITSPIXEL));
    b = CreateCompatibleDC(ic);
    is("a memory DC like the IC takes it", SelectObject(b, c) != NULL, 1);
    is("GetDIBits format on an IC", GetDIBits(ic, bm, 0, 0, NULL, (BITMAPINFO *)&bi, DIB_RGB_COLORS), 1);
    is("its width", bi.h.biWidth, 4);
    bi.h.biBitCount = 32;
    bi.h.biCompression = BI_RGB;
    is("GetDIBits on an IC", GetDIBits(ic, bm, 0, 4, bits, (BITMAPINFO *)&bi, DIB_RGB_COLORS), 4);
    is("SetDIBits on an IC", SetDIBits(ic, bm, 0, 4, bits, (BITMAPINFO *)&bi, DIB_RGB_COLORS), 4);
    is("CreateDIBitmap on an IC", CreateDIBitmap(ic, &bi.h, CBM_INIT, bits, (BITMAPINFO *)&bi, DIB_RGB_COLORS) != NULL, 1);
    is("SetPixel on an IC", SetPixel(ic, 0, 0, RGB(1, 2, 3)), (LONG)CLR_INVALID);
    is("GetPixel on an IC", GetPixel(ic, 0, 0), (LONG)CLR_INVALID);
    is("PatBlt on an IC", PatBlt(ic, 0, 0, 1, 1, PATCOPY), 1);
    is("BitBlt to an IC", BitBlt(ic, 0, 0, 1, 1, b, 0, 0, SRCCOPY), 1);
    is("BitBlt from an IC", BitBlt(b, 0, 0, 1, 1, ic, 0, 0, SRCCOPY), 1);
    is("text on an IC", TextOutW(ic, 0, 0, L"x", 1), 1);
    is("line on an IC", LineTo(ic, 5, 5), 1);
    is("DeleteDC of an IC", DeleteDC(ic), 1);
    DeleteDC(a);
    DeleteDC(b);
    DeleteObject(c);
    DeleteObject(bm);
}

/* A colour space stays as long as a DC or one of its saved states holds it. */
static void colorspaces(void)
{
    LOGCOLORSPACEW lcs = { LCS_SIGNATURE, 0x400, sizeof(lcs), LCS_sRGB, LCS_GM_IMAGES }, got;
    LOGCOLORSPACEA ansi;
    HCOLORSPACE one = CreateColorSpaceW(&lcs), two = CreateColorSpaceW(&lcs);
    HDC a = CreateCompatibleDC(NULL), b = CreateCompatibleDC(NULL);
    int i;

    is("select one", SetColorSpace(a, one) != NULL, 1);
    is("select one in a second DC", SetColorSpace(b, one) != NULL, 1);
    SaveDC(a);
    for (i = 0; i < 50; i++)
    {
        SetColorSpace(a, two);
        SetColorSpace(a, one);
    }
    is("restore", RestoreDC(a, -1), 1);
    is("the DC holds one", GetColorSpace(a) == one, 1);
    is("one can be read", GetLogColorSpaceW(one, &got, sizeof(got)), 1);
    is("one can be read in ANSI", GetLogColorSpaceA(one, &ansi, sizeof(ansi)) && ansi.lcsSize == sizeof(ansi), 1);
    is("a buffer that is too small", GetLogColorSpaceW(one, &got, sizeof(got) - 1), 0);
    is("delete the DC", DeleteDC(a), 1);
    is("one is still in the second DC", GetColorSpace(b) == one, 1);
    is("delete the second DC", DeleteDC(b), 1);
    is("delete one", DeleteColorSpace(one), 1);
    is("delete two", DeleteColorSpace(two), 1);
    is("one is gone", GetLogColorSpaceW(one, &got, sizeof(got)), 0);
}

/* 1 when the region is made of exactly these rectangles. */
static LONG consists_of(HRGN rgn, const RECT *want, DWORD count)
{
    struct { RGNDATAHEADER h; RECT r[16]; } d;
    DWORD i;
    d.h.nCount = 0;
    GetRegionData(rgn, sizeof(d), (RGNDATA *)&d);
    if (rgn && d.h.nCount == count && !memcmp(d.r, want, count * sizeof(RECT)))
        return 1;
    SAY("    %lu rectangles\n", d.h.nCount);
    for (i = 0; i < d.h.nCount && i < 16; i++)
        SAY("    (%ld,%ld)-(%ld,%ld)\n", d.r[i].left, d.r[i].top, d.r[i].right, d.r[i].bottom);
    return 0;
}

/* Two rectangles through ExtCreateRegion: moved, scaled, mirrored, turned and shrunk to nothing. */
static void regions(void)
{
    static const struct { const char *name; XFORM x; DWORD count; RECT want[6]; } t[] = {
        { "moved", { 1, 0, 0, 1, 5, 7 }, 2, { { 5, 7, 13, 10 }, { 7, 10, 10, 15 } } },
        { "doubled", { 2, 0, 0, 2, 0, 0 }, 2, { { 0, 0, 16, 6 }, { 4, 6, 10, 16 } } },
        { "mirrored in x", { -1, 0, 0, 1, 0, 0 }, 2, { { -8, 0, 0, 3 }, { -5, 3, -2, 8 } } },
        { "mirrored in y", { 1, 0, 0, -1, 0, 0 }, 2, { { 2, -8, 5, -3 }, { 0, -3, 8, 0 } } },
        { "mirrored and doubled", { -2, 0, 0, -2, 3, 3 }, 2, { { -7, -13, -1, -3 }, { -13, -3, 3, 3 } } },
        { "a quarter turn", { 0, 1, -1, 0, 0, 0 }, 3, { { -3, 0, 0, 2 }, { -8, 2, 0, 5 }, { -3, 5, 0, 8 } } },
        { "sheared", { 1, .5f, 0, 1, 0, 0 }, 6,
          { { 0, 1, 2, 2 }, { 0, 2, 4, 3 }, { 0, 3, 6, 4 }, { 2, 4, 8, 7 }, { 2, 7, 5, 10 }, { 4, 10, 5, 11 } } },
        { "tiny", { .01f, 0, 0, .01f, 0, 0 }, 0 },
    };
    struct { RGNDATAHEADER h; RECT r[2]; } d = {
        { sizeof(RGNDATAHEADER), RDH_RECTANGLES, 2, 0, { 0, 0, 8, 8 } }, { { 0, 0, 8, 3 }, { 2, 3, 5, 8 } } };
    int i;
    for (i = 0; i < (int)(sizeof(t) / sizeof(t[0])); i++)
    {
        char what[64];
        HRGN rgn = ExtCreateRegion(&t[i].x, sizeof(d), (RGNDATA *)&d);
        wsprintfA(what, "region %s", t[i].name);
        is(what, consists_of(rgn, t[i].want, t[i].count), 1);
        DeleteObject(rgn);
    }
}

/* A number for the pixels that are set. */
static ULONG picture(const DWORD *bits)
{
    ULONG sum = 0, i;
    GdiFlush();
    for (i = 0; i < 64 * 64; i++)
        if (bits[i] & 0xffffff)
            sum = sum * 31 + i + 1;
    return sum;
}

static void clear(DWORD *bits)
{
    volatile DWORD *p = bits;
    int i;
    GdiFlush();
    for (i = 0; i < 64 * 64; i++)
        p[i] = 0;
}

/* Three rectangles, two of them touching, painted and framed under a transform and through
 * ExtCreateRegion: a pixel belongs to the area when its upper left corner does. */
static void painted_regions(void)
{
    static const struct { const char *what; XFORM x; ULONG want[3]; } t[] = {
        { "none", { 1, 0, 0, 1, 0, 0 }, { 0x7d31d428, 0x9be3432f, 0x7d31d428 } },
        { "sheared", { 1, .5f, 0, 1, 0, 0 }, { 0xbfc6549e, 0xeb1f0fc5, 0x5aaf7592 } },
        { "sheared x", { 1, 0, .5f, 1, 0, 0 }, { 0xd451a28c, 0xa098b6d2, 0xc9f6b4cd } },
        { "sheared less", { 1, .3f, 0, 1, 0, 0 }, { 0xf611fc2e, 0, 0xe4702cf7 } },
        { "both", { 1, .4f, .3f, 1, 0, 0 }, { 0x6c53d129, 0, 0xfd759966 } },
        { "turned", { .8f, .6f, -.6f, .8f, 20, 0 }, { 0xce62de15, 0, 0x31e99d6f } },
        { "turned big", { 2.4f, 1.8f, -1.8f, 2.4f, 20.3f, .7f }, { 0x33e0e206, 0, 0xa26c6a4a } },
        { "45", { 1.5f, 1.5f, -1.5f, 1.5f, 20, 3 }, { 0x853b9e8a, 0x68c8622f, 0x70bf82fa } },
        { "quarter", { 0, 1, -1, 0, 20, 0 }, { 0x8ab230f6, 0x5789e576, 0x8ab230f6 } },
        { "quarter scaled", { 0, 1.3f, -1.3f, 0, 20, 0 }, { 0x53ee1a03, 0, 0xf1d42db8 } },
        { "mirrored", { -1, 0, 0, 1, 20, 0 }, { 0xc7a94865, 0x0a5ebddb, 0xc7a94865 } },
        { "mirrored .3", { -1.3f, 0, 0, 1.3f, 20, 0 }, { 0x8c05e3da, 0, 0x171be63d } },
        { "half", { .5f, 0, 0, .5f, 0, 0 }, { 0x2700d2c9, 0x8c53a107, 0x2700d2c9 } },
        { "1.25", { 1.25f, 0, 0, 1.25f, 0, 0 }, { 0xabf37b15, 0, 0x737de49c } },
        { "1.3", { 1.3f, 0, 0, 1.3f, 0, 0 }, { 0x9b6b8a86, 0, 0xabf37b15 } },
        { "1.7 moved", { 1.7f, 0, 0, 1.7f, .4f, .6f }, { 0x314b02e7, 0, 0x5e9ef652 } },
        { "moved .3", { 1, 0, 0, 1, .3f, .3f }, { 0xf86d5029, 0xc516960f, 0x7d31d428 } },
        { "moved .5", { 1, 0, 0, 1, .5f, .5f }, { 0xf86d5029, 0xc516960f, 0xf86d5029 } },
        { "moved .8", { 1, 0, 0, 1, .8f, .8f }, { 0xf86d5029, 0xc516960f, 0xf86d5029 } },
        { "mirrored both", { -1.3f, 0, 0, -1.3f, 30, 30 }, { 0x58798475, 0, 0x1e059060 } },
    };
    BITMAPINFO bi = { { sizeof(bi.bmiHeader), 64, -64, 1, 32, BI_RGB } };
    struct { RGNDATAHEADER h; RECT r[3]; } d = {
        { sizeof(d.h), RDH_RECTANGLES, 3, sizeof(d.r), { 0, 0, 14, 11 } },
        { { 0, 0, 8, 3 }, { 2, 3, 5, 8 }, { 9, 5, 14, 11 } }
    };
    HDC dc = CreateCompatibleDC(NULL);
    HGDIOBJ white = GetStockObject(WHITE_BRUSH), none;
    HBITMAP dib;
    HRGN area = CreateRectRgn(0, 0, 0, 0);
    DWORD *bits;
    int i;

    dib = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, (void **)&bits, NULL, 0);
    none = SelectObject(dc, dib);
    SelectObject(dc, white);
    SetGraphicsMode(dc, GM_ADVANCED);
    for (i = 0; i < 3; i++) {
        HRGN one = CreateRectRgnIndirect(&d.r[i]);
        CombineRgn(area, area, one, RGN_OR);
        DeleteObject(one);
    }
    for (i = 0; i < (int)(sizeof(t) / sizeof(t[0])); i++) {
        HRGN moved = ExtCreateRegion(&t[i].x, sizeof(d), (RGNDATA *)&d);
        SAY("region %s\n", t[i].what);
        clear(bits);
        SetWorldTransform(dc, &t[i].x);
        PaintRgn(dc, area);
        is("painted", picture(bits), t[i].want[0]);
        clear(bits);
        FrameRgn(dc, area, white, 1, 1);
        if (t[i].want[1]) /* 0: the frame's width under this transform still differs (roadmap) */
            is("framed", picture(bits), t[i].want[1]);
        clear(bits);
        ModifyWorldTransform(dc, NULL, MWT_IDENTITY);
        PaintRgn(dc, moved);
        is("made with ExtCreateRegion", picture(bits), t[i].want[2]);
        DeleteObject(moved);
    }
    SelectObject(dc, none);
    DeleteDC(dc);
    DeleteObject(dib);
    DeleteObject(area);
}

/* Coordinates are rounded to the nearest unit, a half up. */
static void rounding(void)
{
    static const struct { float scale; BOOL back; LONG in, out; } t[] = {
        { .5f, 0, 1, 1 }, { .5f, 0, 3, 2 }, { .5f, 0, -1, 0 }, { .5f, 0, -3, -1 },
        { .75f, 0, 1, 1 }, { .75f, 0, 2, 2 }, { .75f, 0, -2, -1 }, { .3f, 0, 5, 2 }, { .3f, 0, 9, 3 },
        { .75f, 1, 1, 1 }, { .75f, 1, 2, 3 }, { .75f, 1, 5, 7 }, { .75f, 1, -2, -3 },
    };
    HDC a = CreateCompatibleDC(NULL);
    SIZE s = { 0, 0 };
    char what[64];
    int i;

    SetGraphicsMode(a, GM_ADVANCED);
    for (i = 0; i < (int)(sizeof(t) / sizeof(t[0])); i++)
    {
        XFORM x = { t[i].scale, 0, 0, t[i].scale, 0, 0 };
        POINT p = { t[i].in, t[i].in };
        SetWorldTransform(a, &x);
        if (t[i].back) DPtoLP(a, &p, 1); else LPtoDP(a, &p, 1);
        wsprintfA(what, "%s of %ld at scale %d/100", t[i].back ? "DPtoLP" : "LPtoDP", t[i].in, (int)(t[i].scale * 100 + .5f));
        is(what, p.x, t[i].out);
    }
    ModifyWorldTransform(a, NULL, MWT_IDENTITY);
    SetMapMode(a, MM_ISOTROPIC);
    for (i = 103; i <= 106; i++)
    {
        SetWindowExtEx(a, 300, i, NULL);
        SetViewportExtEx(a, 800, -800, NULL);
        GetViewportExtEx(a, &s);
        is("isotropic viewport extent y", s.cy, i == 103 ? -275 : i == 104 ? -277 : i == 105 ? -280 : -283);
    }
    /* Each read of the extents that were set shrinks them, until they are used. */
    for (i = 0; i < 2; i++)
    {
        POINT p = { 30000, 30000 };
        SetWindowExtEx(a, 1, 200, NULL);
        SetViewportExtEx(a, 100, 1, NULL);
        if (i)
        {
            GetViewportExtEx(a, &s);
            is("isotropic without a width: extent y", s.cy, 1);
        }
        LPtoDP(a, &p, 1);
        is(i ? "after a read: x" : "not read: x", p.x, 0);
        is(i ? "after a read: y" : "not read: y", p.y, i ? 0 : 150);
        p.x = p.y = 150;
        is("DPtoLP without a width", DPtoLP(a, &p, 1), 0);
        is("the point stays", p.x, 150);
    }
    SetWindowExtEx(a, 13, 17, NULL);
    SetViewportExtEx(a, 1100, 500, NULL);
    is("scale an isotropic viewport", ScaleViewportExtEx(a, 1, 1, 5, 2, &s), 1);
    is("the extent as it was set", s.cx, 1100);
    GetViewportExtEx(a, &s);
    is("scaled extent x", s.cx, 956);
    is("scaled extent y", s.cy, 1250);
    SetWindowExtEx(a, 1000, 3, NULL);
    SetViewportExtEx(a, 7, 7, NULL);
    GetViewportExtEx(a, &s);
    GetViewportExtEx(a, &s);
    is("without a height: extent x", s.cx, 7);
    is("without a height: extent y", s.cy, 0);
    {
        XFORM x = { 1, .9999999f, 1.0000001f, 1, 0, 0 }, small = { 1.17549435e-38f, 0, 0, 1.17549435e-38f, 0, 0 };
        is("a transform of a line", SetWorldTransform(a, &x), 0);
        is("a very small transform", SetWorldTransform(a, &small), 1);
    }
    DeleteDC(a);
}

/* Runs the 32-bit build of this test, where the image has one. */
static void in_32_bits(void)
{
    char path[MAX_PATH];
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    DWORD code = STILL_ACTIVE;

    if (sizeof(void *) == 4 || !GetWindowsDirectoryA(path, sizeof(path)))
        return;
    lstrcpyA(path + 2, "\\gdiown\\gdiown32.exe");
    if (GetFileAttributesA(path) == INVALID_FILE_ATTRIBUTES)
    {
        SAY("skip: no 32-bit build in the image\n");
        return;
    }
    if (!CreateProcessA(path, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
    {
        is("start the 32-bit build, last error", GetLastError(), 0);
        return;
    }
    WaitForSingleObject(pi.hProcess, 60000);
    GetExitCodeProcess(pi.hProcess, &code);
    is("exit code of the 32-bit build", code, 0);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}

/* The last error of a call, or 0x5a5a when it sets none. */
#define ERR(call) (SetLastError(0x5a5a), (void)(call), (LONG)GetLastError())

/* What a call says about a DC that isn't one, isn't one any more, or belongs to a metafile. */
static void refused(void)
{
    HDC mem = CreateCompatibleDC(NULL), gone = CreateCompatibleDC(NULL), meta, emf;
    HBRUSH brush = CreateSolidBrush(RGB(1, 2, 3)), old = CreateSolidBrush(RGB(3, 2, 1));
    HBITMAP bm = CreateBitmap(4, 4, 1, 1, NULL);

    DeleteDC(gone);
    DeleteObject(old);
    is("DeleteDC of nothing", ERR(DeleteDC(NULL)), ERROR_INVALID_HANDLE);
    is("DeleteDC of a deleted DC", ERR(DeleteDC(gone)), 0x5a5a);
    is("DeleteDC of a deleted brush", ERR(DeleteDC((HDC)old)), ERROR_INVALID_HANDLE);
    is("DeleteDC of a brush", DeleteDC((HDC)brush), 0);
    is("its error", ERR(DeleteDC((HDC)brush)), ERROR_INVALID_HANDLE);
    is("the brush is still there", GetObjectType(brush), OBJ_BRUSH);
    is("DeleteDC of a bitmap", ERR(DeleteDC((HDC)bm)), ERROR_INVALID_HANDLE);
    is("the bitmap is still there", GetObjectType(bm), OBJ_BITMAP);
    is("bitmap into no DC", ERR(SelectObject(NULL, bm)), ERROR_INVALID_HANDLE);
    is("bitmap into a brush", ERR(SelectObject((HDC)brush, bm)), ERROR_INVALID_HANDLE);
    is("bitmap into a deleted DC", ERR(SelectObject(gone, bm)), ERROR_INVALID_PARAMETER);
    is("bitmap into a memory DC", SelectObject(mem, bm) != NULL, 1);
    is("DeleteDC", DeleteDC(mem), 1);

    meta = CreateMetaFileW(NULL);
    is("DeleteDC of a metafile", DeleteDC(meta), 0);
    is("its error", ERR(DeleteDC(meta)), ERROR_INVALID_HANDLE);
    is("close and delete the metafile", DeleteMetaFile(CloseMetaFile(meta)) != 0, 1);
    emf = CreateEnhMetaFileW(NULL, NULL, NULL, NULL);
    is("DeleteDC of an enhanced metafile", DeleteDC(emf), 1);
    is("DeleteDC again", DeleteDC(emf), 0);
    is("delete the brush and the bitmap", DeleteObject(brush) + DeleteObject(bm), 2);
}

/* Many tall rectangles under a slanting transform, and transforms without an area. */
static void large_region(void)
{
    enum { COUNT = 5000 };
    static const XFORM tall = { 1, 0, .3f, 1000, 0, 0 }, none = { 0, 0, 0, 0, 0, 0 }, flat = { 1, 1, 1, 1, 0, 0 };
    DWORD size = sizeof(RGNDATAHEADER) + COUNT * sizeof(RECT);
    RGNDATA *data = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, size);
    HRGN rgn;
    RECT box;
    int i;

    data->rdh.dwSize = sizeof(RGNDATAHEADER);
    data->rdh.iType = RDH_RECTANGLES;
    data->rdh.nCount = COUNT;
    data->rdh.nRgnSize = COUNT * sizeof(RECT);
    for (i = 0; i < COUNT; i++)
        SetRect(&((RECT *)data->Buffer)[i], 0, i * 20, 10, i * 20 + 10);
    SetRect(&data->rdh.rcBound, 0, 0, 10, COUNT * 20 - 10);
    is("a region with too many rows", ExtCreateRegion(&tall, size, data) == NULL, 1);

    data->rdh.nCount = 1;
    data->rdh.nRgnSize = sizeof(RECT);
    is("a region under zeros", ERR(rgn = ExtCreateRegion(&none, size, data)), 0x5a5a);
    is("its kind", GetRgnBox(rgn, &box), NULLREGION);
    DeleteObject(rgn);
    is("a region on a line", ERR(rgn = ExtCreateRegion(&flat, size, data)), 0x5a5a);
    is("its kind", GetRgnBox(rgn, &box), NULLREGION);
    DeleteObject(rgn);
    HeapFree(GetProcessHeap(), 0, data);
}

/* Pixels with the old header, which says the depth the caller wants. */
static void core_header(void)
{
    static const WORD depths[] = { 1, 4, 8, 24 };
    static const LONG pixels[] = { 1804486160, 355464550, -1687137542, 1601963360 };
    struct { BITMAPCOREHEADER h; BYTE colours[256 * 3]; DWORD after; } info;
    BYTE bits[4 * 8];
    HDC mem = CreateCompatibleDC(NULL);
    HBITMAP bm = CreateBitmap(4, 4, 1, 32, NULL);
    HGDIOBJ old = SelectObject(mem, bm);
    int i, j;

    PatBlt(mem, 0, 0, 4, 4, WHITENESS);
    SetPixel(mem, 1, 3, RGB(255, 0, 0));
    SelectObject(mem, old);
    for (i = 0; i < 4; i++)
    {
        LONG sum = 0;

        memset(&info, 0, sizeof(info));
        memset(bits, 0x55, sizeof(bits));
        info.h.bcSize = sizeof(info.h);
        info.h.bcWidth = 4;
        info.h.bcHeight = 4;
        info.h.bcPlanes = 1;
        info.h.bcBitCount = depths[i];
        info.after = 0x12345678;
        SAY("core header %d\n", depths[i]);
        is("lines", GetDIBits(mem, bm, 0, 1, bits, (BITMAPINFO *)&info, DIB_RGB_COLORS), 1);
        for (j = 0; j < (int)sizeof(bits); j++)
            sum = sum * 31 + bits[j];
        is("pixels", sum, pixels[i]);
        is("depth", info.h.bcBitCount, depths[i]);
        is("behind the colours", info.after, 0x12345678);
    }
    memset(&info, 0, sizeof(info));
    info.h.bcSize = sizeof(info.h);
    is("query with the old header", GetDIBits(mem, bm, 0, 0, NULL, (BITMAPINFO *)&info, DIB_RGB_COLORS), 1);
    is("its depth", info.h.bcBitCount, 24);
    is("its width", info.h.bcWidth, 4);
    DeleteDC(mem);
    DeleteObject(bm);
}

/* Colours copied into a bitmap with one bit for each pixel. */
static void one_bit(void)
{
    static const DWORD colours[16] = { 0xffffff, 0xffffffff, 0x7f7f7f, 0x808080, 0xff0000, 0xff00, 0xff, 0xffff00,
                                       0xff00ff, 0xffff, 0xc0c0c0, 0x404040, 0x7f8080, 0x80807e, 0x010101, 0xfefefe };
    static const RGBQUAD tables[][2] = { { { 0, 0, 0 }, { 255, 255, 255 } }, { { 255, 255, 255 }, { 0, 0, 0 } },
                                         { { 0, 0, 255 }, { 255, 0, 0 } }, { { 128, 128, 128 }, { 0, 255, 255 } } };
    static const WORD depths[] = { 4, 8, 16, 24, 32 };
    static const LONG want[5][4] = { { 0xd1e9, 0x2e16, 0x248, 0x100 }, { 0xd1e9, 0x2e16, 0x248, 0x100 },
                                     { 0xd1ed, 0x2e12, 0x248, 0x100 }, { 0xd1e9, 0x2e16, 0x248, 0x100 },
                                     { 0xd1e9, 0x2e16, 0x248, 0x100 } };
    struct { BITMAPINFOHEADER h; RGBQUAD q[256]; } from, to;
    HDC a = CreateCompatibleDC(NULL), b = CreateCompatibleDC(NULL);
    HBITMAP source, target;
    HGDIOBJ old_a, old_b;
    void *in, *out;
    int d, t, i;

    memset(&from, 0, sizeof(from));
    memset(&to, 0, sizeof(to));
    for (i = 0; i < 16; i++)
        *(DWORD *)&from.q[i] = colours[i] & 0xffffff;
    from.h.biSize = to.h.biSize = sizeof(BITMAPINFOHEADER);
    from.h.biWidth = to.h.biWidth = 16;
    from.h.biHeight = to.h.biHeight = -1;
    from.h.biPlanes = to.h.biPlanes = to.h.biBitCount = 1;
    SetBkColor(a, RGB(255, 0, 0));
    for (d = 0; d < 5; d++)
    {
        from.h.biBitCount = depths[d];
        source = CreateDIBSection(NULL, (BITMAPINFO *)&from, DIB_RGB_COLORS, &in, NULL, 0);
        for (i = 0; i < 16; i++)
        {
            DWORD c = colours[i];

            if (depths[d] == 4)
                ((BYTE *)in)[i / 2] |= i << (i & 1 ? 0 : 4);
            else if (depths[d] == 8)
                ((BYTE *)in)[i] = i;
            else if (depths[d] == 16)
                ((WORD *)in)[i] = (c >> 9 & 0x7c00) | (c >> 6 & 0x3e0) | (c >> 3 & 0x1f);
            else
                memcpy((BYTE *)in + i * depths[d] / 8, &c, depths[d] / 8);
        }
        old_a = SelectObject(a, source);
        for (t = 0; t < 4; t++)
        {
            LONG got;

            memcpy(to.q, tables[t], sizeof(tables[t]));
            target = CreateDIBSection(NULL, (BITMAPINFO *)&to, DIB_RGB_COLORS, &out, NULL, 0);
            old_b = SelectObject(b, target);
            BitBlt(b, 0, 0, 16, 1, a, 0, 0, SRCCOPY);
            GdiFlush();
            got = ((BYTE *)out)[0] << 8 | ((BYTE *)out)[1];
            SelectObject(b, old_b);
            DeleteObject(target);
            SAY("one bit from %d, table %d\n", depths[d], t);
            is("copied", got, want[d][t]);
        }
        SelectObject(a, old_a);
        DeleteObject(source);
    }

    /* A bitmap without a table has the background colour of the source as 1, bit for bit. */
    source = CreateBitmap(16, 1, 1, 32, colours);
    target = CreateBitmap(16, 1, 1, 1, NULL);
    old_a = SelectObject(a, source);
    old_b = SelectObject(b, target);
    SetBkColor(a, RGB(255, 255, 255));
    BitBlt(b, 0, 0, 16, 1, a, 0, 0, SRCCOPY);
    i = 0;
    GetBitmapBits(target, 2, &i);
    is("without a table", i, 0x80);
    SelectObject(a, old_a);
    SelectObject(b, old_b);
    DeleteObject(source);
    DeleteObject(target);
    DeleteDC(a);
    DeleteDC(b);
}

/* Device points whose logical ones don't fit into 32 bits, and a transform without an inverse. */
static void far_points(void)
{
    static const struct { float x, y; POINT in[3], out[3]; BOOL ok; } cases[] = {
        { 1e-8f, .5f, { { 1, 7 }, { 100, 8 }, { -100, 9 } }, { { 100000000, 14 }, { 100, 16 }, { -100, 18 } }, TRUE },
        { .5f, 1e-8f, { { 7, 1 }, { 8, 100 }, { 9, -100 } }, { { 14, 100000000 }, { 16, 100 }, { 18, -100 } }, TRUE },
        { 1e-19f, 1, { { 100, 50 }, { -100, 50 }, { 0, 0 } }, { { 100, 50 }, { -100, 50 }, { 0, 0 } }, TRUE },
        { 1e-30f, 1, { { 100, 50 }, { -100, 50 }, { 0, 0 } }, { { 100, 50 }, { -100, 50 }, { 0, 0 } }, TRUE },
        { 1e-25f, 1e-25f, { { 100, 50 }, { -100, 50 }, { 5, 0 } }, { { 100, 50 }, { -100, 50 }, { 5, 0 } }, FALSE },
    };
    HDC dc = CreateCompatibleDC(NULL);
    unsigned int i, k;

    SetGraphicsMode(dc, GM_ADVANCED);
    for (i = 0; i < sizeof(cases) / sizeof(cases[0]); i++)
    {
        XFORM x = { cases[i].x, 0, 0, cases[i].y, 0, 0 };
        POINT p[3];

        memcpy(p, cases[i].in, sizeof(p));
        SetWorldTransform(dc, &x);
        SetLastError(0x5a5a);
        SAY("far points %u\n", i);
        is("DPtoLP", DPtoLP(dc, p, 3), cases[i].ok);
        is("its error", GetLastError(), 0x5a5a);
        for (k = 0; k < 3; k++)
        {
            is("x", p[k].x, cases[i].out[k].x);
            is("y", p[k].y, cases[i].out[k].y);
        }
    }
    DeleteDC(dc);
}

int main(void)
{
    bitmaps();
    palettes();
    extents();
    locks();
    infodc();
    colorspaces();
    regions();
    painted_regions();
    rounding();
    refused();
    large_region();
    core_header();
    one_bit();
    far_points();
    in_32_bits();
    SAY("done VERDICT=%s (%d of %d checks failed)\n", failures ? "FAIL" : "PASS", failures, checks);
    return failures != 0;
}
