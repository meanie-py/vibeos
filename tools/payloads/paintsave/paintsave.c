/* paintsave: Paint saves over an existing picture, driven through its own window.
 *
 * For each format a picture stands in the folder. Paint opens it, inverts the colours and saves; the file must
 * then hold the inverted picture. Then the file is held open by this program in a way that lets others
 * write but not replace it: Paint must ask, leave the file alone after No, and save after Yes. Last, a
 * read-only file: Paint must report an error and the file must stay as it was. No temporary file may be left.
 */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[PAINTSAVE] " __VA_ARGS__)

typedef struct { UINT32 GdiplusVersion; void *cb; BOOL a, b; } StartupInput;
int WINAPI GdiplusStartup(ULONG_PTR *, const StartupInput *, void *);
int WINAPI GdipCreateBitmapFromScan0(INT, INT, INT, INT, BYTE *, void **);
int WINAPI GdipCreateBitmapFromFile(const WCHAR *, void **);
int WINAPI GdipBitmapSetPixel(void *, INT, INT, DWORD);
int WINAPI GdipBitmapGetPixel(void *, INT, INT, DWORD *);
int WINAPI GdipSaveImageToFile(void *, const WCHAR *, const CLSID *, const void *);
int WINAPI GdipDisposeImage(void *);
int WINAPI GdipGetImageWidth(void *, UINT *);
int WINAPI GdipGetImageHeight(void *, UINT *);

#define W 64
#define H 48
#define IDM_FILESAVE 203         /* mspaint/resource.h */
#define IDM_IMAGEINVERTCOLORS 253

static const struct { const WCHAR *ext; DWORD id; int limit; } formats[] = {
    {L"bmp", 0x557cf400, 0}, {L"png", 0x557cf406, 0}, {L"tif", 0x557cf405, 0},
    {L"jpg", 0x557cf401, 8}, {L"gif", 0x557cf402, 20}, /* mean difference per colour value */
};
static WCHAR dir[MAX_PATH];
static int failed;

static void check(BOOL ok, const WCHAR *ext, const char *what)
{
    SAY("%s %ls: %s\n", ok ? "ok  " : "FAIL", ext, what);
    failed += !ok;
}

static DWORD colour(int x, int y)
{
    return 0xFF000000 | (x * 255 / (W - 1)) << 16 | (y * 255 / (H - 1)) << 8 | (x + y) * 255 / (W + H - 2);
}

static BOOL write_picture(const WCHAR *path, DWORD id)
{
    CLSID clsid = {id, 0x1a04, 0x11d3, {0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e}};
    void *image = NULL;
    if (GdipCreateBitmapFromScan0(W, H, 0, 0x21808, NULL, &image)) return FALSE;
    for (int y = 0; y < H; y++)
        for (int x = 0; x < W; x++) GdipBitmapSetPixel(image, x, y, colour(x, y));
    int st = GdipSaveImageToFile(image, path, &clsid, NULL);
    GdipDisposeImage(image);
    return !st;
}

/* Mean difference to the first picture, inverted or not; 999 when the file is no picture of that size. */
static int difference(const WCHAR *path, BOOL inverted)
{
    void *image = NULL;
    UINT w = 0, h = 0;
    LONG sum = 0;
    if (GdipCreateBitmapFromFile(path, &image)) return 999;
    GdipGetImageWidth(image, &w);
    GdipGetImageHeight(image, &h);
    for (int y = 0; y < H && w == W && h == H; y++)
        for (int x = 0; x < W; x++)
        {
            DWORD c = 0, want = colour(x, y) ^ (inverted ? 0xFFFFFF : 0);
            GdipBitmapGetPixel(image, x, y, &c);
            for (int s = 0; s < 24; s += 8) sum += abs((int)(c >> s & 255) - (int)(want >> s & 255));
        }
    GdipDisposeImage(image);
    return w == W && h == H ? sum / (W * H * 3) : 999;
}

static BYTE *contents(const WCHAR *path, DWORD *size)
{
    HANDLE f = CreateFileW(path, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    BYTE *data = NULL;
    *size = 0;
    if (f == INVALID_HANDLE_VALUE) return NULL;
    DWORD all = GetFileSize(f, NULL);
    if ((data = malloc(all + 1))) ReadFile(f, data, all, size, NULL);
    CloseHandle(f);
    return data;
}

static struct { DWORD pid; const WCHAR *name; HWND found; } search;
static BOOL CALLBACK look(HWND w, LPARAM unused)
{
    WCHAR name[32];
    DWORD pid = 0;
    (void)unused;
    GetWindowThreadProcessId(w, &pid);
    GetClassNameW(w, name, 32);
    if (pid != search.pid || !IsWindowVisible(w) || lstrcmpW(name, search.name)) return TRUE;
    search.found = w;
    return FALSE;
}
static HWND window(DWORD pid, const WCHAR *name, int ms)
{
    for (search.pid = pid, search.name = name;; ms -= 200)
    {
        search.found = NULL;
        EnumWindows(look, 0);
        if (search.found || ms <= 0) return search.found;
        Sleep(200);
    }
}

static HWND start(const WCHAR *path, PROCESS_INFORMATION *pi)
{
    WCHAR line[2 * MAX_PATH];
    STARTUPINFOW si = {sizeof(si)};
    wsprintfW(line, L"mspaint.exe \"%s\"", path);
    if (!CreateProcessW(NULL, line, NULL, NULL, FALSE, 0, NULL, NULL, &si, pi)) return NULL;
    WaitForInputIdle(pi->hProcess, 60000);
    HWND w = window(pi->dwProcessId, L"MSPaintApp", 60000);
    Sleep(2000);
    return w;
}

/* Let Paint save. Returns the message box it shows, or NULL once it has gone back to its loop. */
static HWND save(HWND paint, DWORD pid)
{
    DWORD_PTR r;
    PostMessageW(paint, WM_COMMAND, IDM_FILESAVE, 0);
    SendMessageTimeoutW(paint, WM_NULL, 0, 0, SMTO_NORMAL, 30000, &r);
    return window(pid, L"#32770", 3000);
}
static void answer(HWND box, int id)
{
    if (GetDlgItem(box, id)) SendMessageW(box, WM_COMMAND, id, 0);
    else SendMessageW(box, WM_CLOSE, 0, 0);
    Sleep(2000);
}
static void describe(HWND box)
{
    WCHAR text[512] = L"";
    HWND label = NULL;
    while ((label = FindWindowExW(box, label, L"Static", NULL)))
        if (GetWindowTextW(label, text, 512)) SAY("     Paint says: %ls\n", text);
}

static void one(int k)
{
    const WCHAR *ext = formats[k].ext;
    WCHAR path[MAX_PATH];
    PROCESS_INFORMATION pi;
    DWORD before, after;
    BYTE *old, *now;
    wsprintfW(path, L"%s\\picture.%s", dir, ext);
    if (!write_picture(path, formats[k].id) || difference(path, FALSE) > formats[k].limit)
    {
        check(FALSE, ext, "a picture to start from");
        return;
    }
    HWND paint = start(path, &pi);
    if (!paint)
    {
        check(FALSE, ext, "Paint's window");
        return;
    }

    SendMessageW(paint, WM_COMMAND, IDM_IMAGEINVERTCOLORS, 0);
    HWND box = save(paint, pi.dwProcessId);
    if (box) { describe(box); answer(box, IDNO); }
    int d = difference(path, TRUE);
    SAY("     %ls: mean difference %d\n", ext, d);
    check(!box && d <= 2 * formats[k].limit, ext, "the changed picture is in the file");

    /* Others may write, but not replace or remove. Back to the first colours. */
    SendMessageW(paint, WM_COMMAND, IDM_IMAGEINVERTCOLORS, 0);
    HANDLE hold = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_EXISTING, 0, NULL);
    old = contents(path, &before);
    box = save(paint, pi.dwProcessId);
    check(box && GetDlgItem(box, IDYES) && GetDlgItem(box, IDNO), ext, "Paint asks when the file can't be replaced");
    if (box) { describe(box); answer(box, IDNO); }
    now = contents(path, &after);
    check(old && now && before == after && !memcmp(old, now, after), ext, "after No the file is as it was");
    free(old);
    free(now);
    box = save(paint, pi.dwProcessId);
    if (box) answer(box, IDYES);
    if (hold != INVALID_HANDLE_VALUE) CloseHandle(hold);
    d = difference(path, FALSE);
    SAY("     %ls: mean difference %d\n", ext, d);
    check(box && d <= 3 * formats[k].limit, ext, "after Yes the picture is in the file");

    SendMessageW(paint, WM_COMMAND, IDM_IMAGEINVERTCOLORS, 0);
    SetFileAttributesW(path, FILE_ATTRIBUTE_READONLY);
    old = contents(path, &before);
    box = save(paint, pi.dwProcessId);
    check(box && !GetDlgItem(box, IDYES), ext, "a read-only file is an error");
    if (box) { describe(box); answer(box, IDOK); }
    now = contents(path, &after);
    check(old && now && before == after && !memcmp(old, now, after), ext, "the read-only file is as it was");
    free(old);
    free(now);
    SetFileAttributesW(path, FILE_ATTRIBUTE_NORMAL);

    /* Unsaved changes: Paint asks, and goes after No. */
    PostMessageW(paint, WM_CLOSE, 0, 0);
    box = window(pi.dwProcessId, L"#32770", 5000);
    if (box) answer(box, IDNO);
    check(WaitForSingleObject(pi.hProcess, 20000) == WAIT_OBJECT_0, ext, "Paint closes");
    TerminateProcess(pi.hProcess, 1);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}

/* On the live CD this starts beside the setup, which registers the picture codecs. */
static void wait_for_setup(void)
{
    for (int i = 0; i < 1200; i++, Sleep(500))
    {
        DWORD done = 0, size = sizeof(done);
        if (!RegGetValueW(HKEY_LOCAL_MACHINE, L"SYSTEM\\Setup", L"VibeosRegistrationDone", RRF_RT_REG_DWORD, NULL, &done, &size) && done) return;
    }
    DbgPrint("[PAINTSAVE] the setup never finished\n");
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

int main(void)
{
    StartupInput input = {1};
    ULONG_PTR token;
    WIN32_FIND_DATAW found;
    WCHAR pattern[MAX_PATH];

    wait_for_setup();
    work_folder(dir, L"paintsave");
    if (GdiplusStartup(&token, &input, NULL))
    {
        SAY("done VERDICT=FAIL (gdiplus does not start)\n");
        return 2;
    }
    for (int k = 0; k < (int)ARRAYSIZE(formats); k++) one(k);
    wsprintfW(pattern, L"%s\\*", dir);
    HANDLE f = FindFirstFileW(pattern, &found);
    int others = 0;
    do
        if (found.cFileName[0] != '.' && wcsncmp(found.cFileName, L"picture.", 8))
        {
            SAY("     left over: %ls\n", found.cFileName);
            others++;
        }
    while (FindNextFileW(f, &found));
    FindClose(f);
    check(!others, L"all", "no temporary file is left");
    SAY("done VERDICT=%s (%d failed)\n", failed ? "FAIL" : "PASS", failed);
    return failed != 0;
}
