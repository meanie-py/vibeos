/* modrun probe: a graphics call gives back all its kernel memory, whether it succeeds or not.
 * Every case runs many rounds, and the kernel's pool use afterwards is what it was before. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <stdlib.h>

#define ROUNDS 4000
#define SLACK (512 * 1024) /* what the rest of the system may take meanwhile */
#define CHARS 1000

typedef struct {
    ULONG tag, paged_allocs, paged_frees;
    SIZE_T paged_used;
    ULONG nonpaged_allocs, nonpaged_frees;
    SIZE_T nonpaged_used;
} POOLTAG_ROW;
typedef struct {
    ULONG count;
    POOLTAG_ROW row[1];
} POOLTAG_TABLE;

typedef int (WINAPI *STRETCH)(HDC, int, int, int, int, int, int, int, int, void *, BITMAPINFO *,
                              DWORD, DWORD, UINT, UINT, HANDLE);
typedef BOOL (WINAPI *WIDTHS)(HDC, UINT, UINT, const WCHAR *, ULONG, void *);

static STRETCH stretch;
static WIDTHS widths;
static HDC memory_dc;
static BITMAPINFO info;
static BYTE pixels[16 * 16 * 4];
static WCHAR text[CHARS];
static INT result[CHARS];
static void *unreadable;
static void *font;
static DWORD font_size;
static LOGFONTW font_face; /* what to ask for to get that font */
static WCHAR this_file[MAX_PATH];

/* Bytes of kernel pool in use, or 0 when the kernel doesn't say. */
static SIZE_T pool_used(void)
{
    static POOLTAG_TABLE *table;
    static ULONG size = 1024 * 1024;
    SIZE_T used = 0;
    ULONG i, got = 0;

    if (!table && !(table = malloc(size)))
        return 0;
    if (NtQuerySystemInformation(22 /* SystemPoolTagInformation */, table, size, &got) < 0)
        return 0;
    for (i = 0; i < table->count; i++)
        used += table->row[i].paged_used + table->row[i].nonpaged_used;
    return used;
}

static int call_stretch(HDC dc, void *bits)
{
    return stretch(dc, 0, 0, 16, 16, 0, 0, 16, 16, bits, &info, DIB_RGB_COLORS, SRCCOPY,
                   sizeof(info), sizeof(pixels), NULL);
}

static int bitmap_good(void) { return call_stretch(memory_dc, pixels); }
static int bitmap_no_dc(void) { return call_stretch((HDC)(LONG_PTR)0x12345, pixels); }
static int bitmap_no_pixels(void) { return call_stretch(memory_dc, unreadable); }
static int widths_good(void) { return widths(memory_dc, 0, CHARS, text, 0, result); }
static int widths_no_dc(void) { return widths((HDC)(LONG_PTR)0x12345, 0, CHARS, text, 0, result); }
static int widths_no_text(void) { return widths(memory_dc, 0, CHARS, unreadable, 0, result); }

static int font_good(void)
{
    DWORD fonts = 0;
    HANDLE handle = AddFontMemResourceEx(font, font_size, NULL, &fonts);
    return handle && fonts && RemoveFontMemResourceEx(handle);
}

/* Draws with a font from memory, which goes away while it is selected, and draws again. */
static int font_selected(void)
{
    DWORD fonts = 0;
    HANDLE handle = AddFontMemResourceEx(font, font_size, NULL, &fonts);
    HFONT object = CreateFontIndirectW(&font_face);
    HGDIOBJ old = SelectObject(memory_dc, object);
    SIZE size;
    int ok = handle && object && old;

    ok &= TextOutW(memory_dc, 0, 0, text, 20) && GetTextExtentPoint32W(memory_dc, text, 20, &size);
    ok &= RemoveFontMemResourceEx(handle);
    ok &= TextOutW(memory_dc, 0, 0, text, 20) && GetTextExtentPoint32W(memory_dc, text, 20, &size);
    SelectObject(memory_dc, old);
    return ok && DeleteObject(object);
}

/* The same in a process that ends with the font loaded and selected. */
static int font_left_behind(void)
{
    WCHAR line[MAX_PATH + 16];
    STARTUPINFOW startup = { sizeof(startup) };
    PROCESS_INFORMATION process;
    DWORD code = 1;

    wsprintfW(line, L"\"%s\" child", this_file);
    if (!CreateProcessW(this_file, line, NULL, NULL, FALSE, 0, NULL, NULL, &startup, &process))
        return 0;
    if (WaitForSingleObject(process.hProcess, 60000) == WAIT_OBJECT_0)
        GetExitCodeProcess(process.hProcess, &code);
    CloseHandle(process.hThread);
    CloseHandle(process.hProcess);
    return code == 0;
}

static int child(void)
{
    DWORD fonts = 0;

    if (!AddFontMemResourceEx(font, font_size, NULL, &fonts) || !fonts)
        return 2;
    SelectObject(memory_dc, CreateFontIndirectW(&font_face));
    return TextOutW(memory_dc, 0, 0, text, 20) ? 0 : 3;
}

static int font_bad(void)
{
    DWORD fonts = 0;
    return AddFontMemResourceEx(pixels, sizeof(pixels), NULL, &fonts) != NULL;
}

static void run(const char *what, int (*call)(void), int rounds)
{
    SIZE_T before, after;
    int i, succeeded = 0;

    call(); /* what a first call sets up for good isn't counted */
    before = pool_used();
    for (i = 0; i < rounds; i++)
        succeeded += call() != 0;
    after = pool_used();
    printf("%s: succeeded=%s memory-back=%d\n", what,
           succeeded == rounds ? "all" : succeeded ? "some" : "none",
           before && after && after < before + SLACK);
    printf("# %s: %d of %d, pool %Iu before, %Iu after\n", what, succeeded, rounds, before, after);
}

static void load_font(void)
{
    BOOL (WINAPI *describe)(const WCHAR *, DWORD *, void *, DWORD) =
        (void *)GetProcAddress(GetModuleHandleW(L"gdi32.dll"), "GetFontResourceInfoW");
    LOGFONTW faces[8];
    DWORD size = sizeof(faces);
    WCHAR folder[MAX_PATH], path[MAX_PATH * 2];
    WIN32_FIND_DATAW found;
    HANDLE search, file;

    GetWindowsDirectoryW(folder, MAX_PATH);
    wsprintfW(path, L"%s\\Fonts\\*.ttf", folder);
    search = FindFirstFileW(path, &found);
    if (search == INVALID_HANDLE_VALUE)
        return;
    FindClose(search);
    wsprintfW(path, L"%s\\Fonts\\%s", folder, found.cFileName);
    file = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, 0, NULL);
    if (file == INVALID_HANDLE_VALUE)
        return;
    font = malloc(found.nFileSizeLow);
    if (!font || !ReadFile(file, font, found.nFileSizeLow, &font_size, NULL))
        font_size = 0;
    CloseHandle(file);
    if (describe && describe(path, &size, faces, 2 /* as LOGFONTs */))
        font_face = faces[0];
}

int main(int argc, char **argv)
{
    HMODULE win32u = LoadLibraryW(L"win32u.dll");
    HBITMAP bitmap;
    HANDLE *events;
    SIZE_T before;
    int i;

    setvbuf(stdout, NULL, _IONBF, 0);
    stretch = (STRETCH)(void *)GetProcAddress(win32u, "NtGdiStretchDIBitsInternal");
    widths = (WIDTHS)(void *)GetProcAddress(win32u, "NtGdiGetCharWidthW");
    memory_dc = CreateCompatibleDC(NULL);
    bitmap = CreateBitmap(64, 64, 1, 32, NULL);
    SelectObject(memory_dc, bitmap);
    unreadable = VirtualAlloc(NULL, 0x10000, MEM_RESERVE, PAGE_NOACCESS);
    info.bmiHeader.biSize = sizeof(info.bmiHeader);
    info.bmiHeader.biWidth = info.bmiHeader.biHeight = 16;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    for (i = 0; i < CHARS; i++)
        text[i] = L'a' + i % 26;
    load_font();
    GetModuleFileNameW(NULL, this_file, MAX_PATH);
    if (argc > 1)
        return child();
    printf("setup: calls=%d dc=%d font=%d\n", stretch && widths, memory_dc && bitmap && unreadable,
           font_size && font_face.lfFaceName[0]);
    if (!stretch || !widths)
        return 1;

    /* The measure itself: memory that is kept shows. */
    events = calloc(20000, sizeof(*events));
    before = pool_used();
    for (i = 0; i < 20000; i++)
        events[i] = CreateEventW(NULL, FALSE, FALSE, NULL);
    printf("measure: kept-memory-shows=%d\n", before && pool_used() > before + SLACK);
    for (i = 0; i < 20000; i++)
        CloseHandle(events[i]);

    run("bitmap", bitmap_good, ROUNDS);
    run("bitmap, no such dc", bitmap_no_dc, ROUNDS);
    run("bitmap, unreadable pixels", bitmap_no_pixels, ROUNDS);
    run("widths", widths_good, ROUNDS / 10);
    run("widths, no such dc", widths_no_dc, ROUNDS);
    run("widths, unreadable text", widths_no_text, ROUNDS);
    run("font, not a font", font_bad, ROUNDS);
    run("font", font_good, ROUNDS / 4);
    run("font, removed while selected", font_selected, ROUNDS / 4);
    run("font, its process ended", font_left_behind, 50);
    puts("probe done");
    return 0;
}
