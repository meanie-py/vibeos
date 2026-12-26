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

int main(void)
{
    bitmaps();
    palettes();
    extents();
    locks();
    infodc();
    colorspaces();
    regions();
    rounding();
    in_32_bits();
    SAY("done VERDICT=%s (%d of %d checks failed)\n", failures ? "FAIL" : "PASS", failures, checks);
    return failures != 0;
}
