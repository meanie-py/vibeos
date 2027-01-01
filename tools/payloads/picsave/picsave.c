/*
 * Saves one picture in every common pixel format with every encoder of gdiplus, loads the file
 * again and compares the pixels. Runs unchanged on Windows 11, where it passes.
 *
 * One line a case: [PICSAVE] <source format> <encoder> <size>: save, load, loaded format, colours,
 * mean and largest difference per channel, and what became of the older file when a save failed.
 */
#define COBJMACROS
#include <windows.h>
#include <stdio.h>
#include <stdarg.h>

typedef struct { UINT32 GdiplusVersion; void *cb; BOOL a, b; } StartupInput;
typedef struct { UINT Flags, Count; DWORD Entries[256]; } Palette;
int WINAPI GdiplusStartup(ULONG_PTR *, const StartupInput *, void *);
int WINAPI GdipCreateBitmapFromScan0(INT, INT, INT, INT, BYTE *, void **);
int WINAPI GdipCreateBitmapFromFile(const WCHAR *, void **);
int WINAPI GdipCloneBitmapAreaI(INT, INT, INT, INT, INT, void *, void **);
int WINAPI GdipBitmapSetPixel(void *, INT, INT, DWORD);
int WINAPI GdipBitmapGetPixel(void *, INT, INT, DWORD *);
int WINAPI GdipSaveImageToFile(void *, const WCHAR *, const CLSID *, const void *);
int WINAPI GdipDisposeImage(void *);
int WINAPI GdipGetImagePixelFormat(void *, INT *);
int WINAPI GdipGetImagePaletteSize(void *, INT *);
int WINAPI GdipGetImagePalette(void *, Palette *, INT);
int WINAPI GdipGetImageWidth(void *, UINT *);
int WINAPI GdipGetImageHeight(void *, UINT *);

static const struct { const char *name; INT format; } formats[] = {
    {"1bpp", 0x30101}, {"4bpp", 0x30402}, {"8bpp", 0x30803}, {"555", 0x21005}, {"565", 0x21006},
    {"1555", 0x61007}, {"24rgb", 0x21808}, {"32rgb", 0x22009}, {"32argb", 0x26200A},
    {"32pargb", 0xE200B}, {"48rgb", 0x10300C}, {"64argb", 0x34400D}, {"64pargb", 0x1A400E},
};
static const struct { const char *name; DWORD id; int lossy; } encoders[] = {
    {"bmp", 0x557cf400, 0}, {"jpg", 0x557cf401, 1}, {"gif", 0x557cf402, 1},
    {"tif", 0x557cf405, 0}, {"png", 0x557cf406, 0},
};
static const struct { INT w, h; } sizes[] = {{64, 40}, {40, 64}};

static void say(const char *fmt, ...)
{
    char line[512];
    va_list args;
    va_start(args, fmt);
    vsnprintf(line, sizeof(line), fmt, args);
    va_end(args);
    fputs(line, stdout);
    fflush(stdout);
    OutputDebugStringA(line);
}

/* A gradient with a few hard edges: every channel differs, and there are far more than 256 colours. */
static DWORD colour(INT x, INT y, INT w, INT h)
{
    if (x < 8 && y < 8)
        return 0xFF000000 | ((x & 4) ? 0xFF0000 : 0) | ((y & 4) ? 0xFF : 0);
    return 0xFF000000 | (x * 255 / (w - 1)) << 16 | (y * 255 / (h - 1)) << 8 | ((x + y) * 255 / (w + h - 2));
}

/* Any of the older file left? */
static LONGLONG file_size(const WCHAR *path)
{
    WIN32_FILE_ATTRIBUTE_DATA data;
    if (!GetFileAttributesExW(path, GetFileExInfoStandard, &data)) return -1;
    return (LONGLONG)data.nFileSizeHigh << 32 | data.nFileSizeLow;
}

static int one(const WCHAR *dir, int f, int e, int s)
{
    CLSID clsid = {encoders[e].id, 0x1a04, 0x11d3, {0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e}};
    INT w = sizes[s].w, h = sizes[s].h, x, y, st, format = 0, bytes = 0, load, largest = 0, colours = 0;
    UINT gotw = 0, goth = 0;
    ULONGLONG sum = 0;
    void *full = NULL, *source = NULL, *back = NULL;
    WCHAR path[MAX_PATH];
    LONGLONG size;
    int ok, mean;
    static Palette palette;

    wsprintfW(path, L"%s\\p%d_%d_%d.%S", dir, f, e, s, encoders[e].name);
    GdipCreateBitmapFromScan0(w, h, 0, 0x26200A, NULL, &full);
    for (y = 0; y < h; y++)
        for (x = 0; x < w; x++) GdipBitmapSetPixel(full, x, y, colour(x, y, w, h));
    st = GdipCloneBitmapAreaI(0, 0, w, h, formats[f].format, full, &source);
    GdipDisposeImage(full);
    if (st)
    {
        say("[PICSAVE] %s %s %dx%d: SKIP, no source picture (%d)\n", formats[f].name, encoders[e].name, w, h, st);
        return 0;
    }

    /* An older file of 5000 bytes stands there first. */
    {
        static const char filler[5000];
        DWORD done;
        HANDLE file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        WriteFile(file, filler, sizeof(filler), &done, NULL);
        CloseHandle(file);
    }
    st = GdipSaveImageToFile(source, path, &clsid, NULL);
    size = file_size(path);
    if (st)
    {
        say("[PICSAVE] %s %s %dx%d: BAD save=%d, the older file has %d of 5000 bytes\n", formats[f].name,
            encoders[e].name, w, h, st, (int)size);
        GdipDisposeImage(source);
        return 1;
    }
    load = GdipCreateBitmapFromFile(path, &back);
    if (!load)
    {
        GdipGetImagePixelFormat(back, &format);
        GdipGetImageWidth(back, &gotw);
        GdipGetImageHeight(back, &goth);
        if ((format & 0x10000) && !GdipGetImagePaletteSize(back, &bytes) && bytes <= (INT)sizeof(palette)
            && !GdipGetImagePalette(back, &palette, bytes))
            colours = palette.Count;
        for (y = 0; y < h && gotw == (UINT)w && goth == (UINT)h; y++)
            for (x = 0; x < w; x++)
            {
                DWORD a = 0, b = 0;
                int shift;
                GdipBitmapGetPixel(source, x, y, &a);
                if (GdipBitmapGetPixel(back, x, y, &b)) b = ~a;
                for (shift = 0; shift < 32; shift += 8)
                {
                    int d = abs((int)(a >> shift & 0xFF) - (int)(b >> shift & 0xFF));
                    sum += d;
                    if (d > largest) largest = d;
                }
            }
        GdipDisposeImage(back);
    }
    GdipDisposeImage(source);
    mean = (int)(sum * 100 / (w * h * 4));
    /* Windows 11: GIF up to 10.98, JPG up to 4.31. Its PNG of 48 and 64 bits loads as 32 bits with other values. */
    ok = !load && gotw == (UINT)w && goth == (UINT)h
        && (mean <= (encoders[e].lossy ? 1300 : 400) || (encoders[e].id == 0x557cf406 && (formats[f].format >> 8 & 0xFF) > 32));
    say("[PICSAVE] %s %s %dx%d: %s save=0 bytes=%d load=%d format=%x colours=%d mean=%d.%02d largest=%d\n",
        formats[f].name, encoders[e].name, w, h, ok ? "ok" : "BAD", (int)size, load, format, colours,
        mean / 100, mean % 100, largest);
    return !ok;
}

/* A picture too wide for the format: the save fails after the target was opened. */
static void failing(const WCHAR *dir)
{
    static const char filler[5000];
    int e;
    for (e = 0; e < (int)ARRAYSIZE(encoders); e++)
    {
        CLSID clsid = {encoders[e].id, 0x1a04, 0x11d3, {0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e}};
        WCHAR path[MAX_PATH];
        void *wide = NULL;
        DWORD done, old;
        HANDLE file;
        int st;
        wsprintfW(path, L"%s\\wide.%S", dir, encoders[e].name);
        file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        WriteFile(file, filler, sizeof(filler), &done, NULL);
        CloseHandle(file);
        st = GdipCreateBitmapFromScan0(70000, 1, 0, 0x21808, NULL, &wide);
        if (st) { say("[PICSAVE] wide %s: no picture (%d)\n", encoders[e].name, st); continue; }
        st = GdipSaveImageToFile(wide, path, &clsid, NULL);
        say("[PICSAVE] wide %s: save=%d, the file has %d bytes (was 5000)\n", encoders[e].name, st, (int)file_size(path));
        GdipDisposeImage(wide);

        /* An older file nobody may write. */
        file = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
        WriteFile(file, filler, sizeof(filler), &done, NULL);
        CloseHandle(file);
        old = GetFileAttributesW(path);
        SetFileAttributesW(path, FILE_ATTRIBUTE_READONLY);
        GdipCreateBitmapFromScan0(16, 16, 0, 0x21808, NULL, &wide);
        st = GdipSaveImageToFile(wide, path, &clsid, NULL);
        say("[PICSAVE] read-only %s: save=%d, the file has %d bytes (was 5000)\n", encoders[e].name, st, (int)file_size(path));
        SetFileAttributesW(path, old);
        GdipDisposeImage(wide);
    }
}

/* A 24-bit picture's GIF has Windows' fixed table: 252 colours, a transparent entry, black. */
static int check_palette(const WCHAR *dir)
{
    static Palette palette;
    WCHAR path[MAX_PATH];
    void *back = NULL;
    INT bytes = 0;
    UINT i, wrong = 0;
    wsprintfW(path, L"%s\\p6_2_0.gif", dir);
    if (GdipCreateBitmapFromFile(path, &back)) return 1;
    if (GdipGetImagePaletteSize(back, &bytes) || bytes > (INT)sizeof(palette) || GdipGetImagePalette(back, &palette, bytes))
        palette.Count = 0;
    GdipDisposeImage(back);
    for (i = 0; i < palette.Count; i++)
    {
        DWORD want = i == 252 ? 0 : i > 252 ? 0xFF000000
            : 0xFF000000 | (i / 42 * 51) << 16 | (i / 6 % 7 * 255 + 3) / 6 << 8 | i % 6 * 51;
        if (palette.Entries[i] != want && !wrong++)
            say("[PICSAVE] palette entry %u is %08lx, not %08lx\n", i, palette.Entries[i], want);
    }
    say("[PICSAVE] palette: %u entries, %u wrong\n", palette.Count, wrong);
    return palette.Count != 256 || wrong;
}

/* On the live CD this starts beside the setup, which registers the picture codecs. */
static void wait_for_setup(void)
{
    for (int i = 0; i < 1200; i++, Sleep(500))
    {
        DWORD done = 0, size = sizeof(done);
        if (!RegGetValueW(HKEY_LOCAL_MACHINE, L"SYSTEM\\Setup", L"VibeosRegistrationDone", RRF_RT_REG_DWORD, NULL, &done, &size) && done) return;
    }
    DbgPrint("[PICSAVE] the setup never finished\n");
}

/* %TEMP% is read-only on amd64's live CD; its scratch disk has an empty \TEMP. */
static void work_folder(WCHAR *dir, const WCHAR *name)
{
    static const WCHAR *const scratch[] = {L"C:\\TEMP\\", L"D:\\TEMP\\", L"E:\\TEMP\\"};
    GetTempPathW(MAX_PATH - 50, dir);
    for (int i = 2; i >= 0; i--)
        if (GetFileAttributesW(scratch[i]) != INVALID_FILE_ATTRIBUTES) lstrcpyW(dir, scratch[i]);
    lstrcatW(dir, name);
    CreateDirectoryW(dir, NULL);
}

int main(int argc, char **argv)
{
    StartupInput input = {1};
    ULONG_PTR token;
    WCHAR dir[MAX_PATH - 40];
    int f, e, s, bad = 0, cases = 0;

    if (argc > 1)
    {
        wsprintfW(dir, L"%.200S", argv[1]);
        CreateDirectoryW(dir, NULL);
    }
    else
    {
        wait_for_setup();
        work_folder(dir, L"picsave");
    }
    if (GdiplusStartup(&token, &input, NULL))
    {
        say("[PICSAVE] RESULT FAIL: gdiplus does not start\n");
        return 2;
    }
    for (e = 0; e < (int)ARRAYSIZE(encoders); e++)
        for (f = 0; f < (int)ARRAYSIZE(formats); f++)
            for (s = 0; s < (int)ARRAYSIZE(sizes); s++, cases++) bad += one(dir, f, e, s);
    failing(dir);
    bad += check_palette(dir);
    say("[PICSAVE] RESULT %s: %d of %d cases bad\n", bad ? "FAIL" : "PASS", bad, cases);
    return bad != 0;
}
