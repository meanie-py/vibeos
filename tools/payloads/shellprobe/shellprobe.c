/* shellprobe — where does the desktop's "My Computer" icon come from?
 *
 * The desktop draws My Computer as shell32's blank page (CRegFolder's "everything has failed"
 * icon) on every arch, while My Network Places, whose icon comes the same way, is right.
 * The one difference in the registry is the empty per-user key
 * HKCU\...\Explorer\CLSID\{20D04FE0-...} (hivedef.inf): CGuidItemExtractIcon looks for a
 * DefaultIcon under it first (HCU_GetIconW) and only then under HKCR. This prints each step of
 * that lookup for both items, plus what the shell itself answers (IExtractIconW), so the line
 * that differs names the culprit. Verdict: "[SHELLPROBE] done". */
#define COBJMACROS
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <shlobj.h>
#include <shellapi.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

static void SAY(const char *Format, ...)
{
    char line[600];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcpyA(line, "[SHELLPROBE] "));
    va_start(args, Format);
    wvsprintfA(line + len, Format, args);
    va_end(args);
    lstrcatA(line, "\n");
    DbgPrint("%s", line);
    if (out && out != INVALID_HANDLE_VALUE)
        WriteFile(out, line, lstrlenA(line), &n, NULL);
}

static void narrow(const WCHAR *w, char *a, int n)
{
    if (!WideCharToMultiByte(CP_ACP, 0, w, -1, a, n, NULL, NULL))
        lstrcpyA(a, "?");
}

/* Open `root\path`, then read its default value: the two calls HCR_RegGetIconW makes. */
static void reg_default(const char *tag, HKEY root, const WCHAR *path)
{
    HKEY key;
    LONG rc = RegOpenKeyExW(root, path, 0, KEY_READ, &key);
    char a[400], v[400];
    narrow(path, a, sizeof(a));
    if (rc) {
        SAY("%s open %s -> %ld", tag, a, rc);
        return;
    }
    {
        WCHAR buf[400];
        DWORD type = 0xDEAD, size = sizeof(buf);
        buf[0] = 0;
        rc = RegQueryValueExW(key, NULL, NULL, &type, (BYTE *)buf, &size);
        narrow(buf, v, sizeof(v));
        SAY("%s open %s -> 0; default value -> %ld type=%lu size=%lu \"%s\"", tag, a, rc, type, size,
            rc ? "" : v);
    }
    RegCloseKey(key);
}

/* mingw's C IExtractIconWVtbl (DECLARE_INTERFACE_ in C) leaves out the IUnknown slots, so a
 * call through it lands three slots early: GetIconLocation became QueryInterface(riid=0x2). */
typedef struct {
    HRESULT(STDMETHODCALLTYPE *QueryInterface)(void *, REFIID, void **);
    ULONG(STDMETHODCALLTYPE *AddRef)(void *);
    ULONG(STDMETHODCALLTYPE *Release)(void *);
    HRESULT(STDMETHODCALLTYPE *GetIconLocation)(void *, UINT, LPWSTR, UINT, int *, UINT *);
    HRESULT(STDMETHODCALLTYPE *Extract)(void *, LPCWSTR, UINT, HICON *, HICON *, UINT);
} EXTRACTICONW_VTBL;
typedef struct { const EXTRACTICONW_VTBL *lpVtbl; } EXTRACTICONW_OBJ;

static void shell_icon(const char *tag, const WCHAR *parse)
{
    IShellFolder *desk = NULL;
    LPITEMIDLIST pidl = NULL;
    EXTRACTICONW_OBJ *ex = NULL;
    HRESULT hr;
    WCHAR loc[MAX_PATH];
    char a[MAX_PATH];
    int idx = -999;
    UINT flags = 0;
    SHFILEINFOW sfi;

    hr = SHGetDesktopFolder(&desk);
    if (FAILED(hr)) {
        SAY("%s SHGetDesktopFolder hr=%08lx", tag, hr);
        return;
    }
    hr = IShellFolder_ParseDisplayName(desk, NULL, NULL, (LPWSTR)parse, NULL, &pidl, NULL);
    SAY("%s ParseDisplayName hr=%08lx", tag, hr);
    if (SUCCEEDED(hr)) {
        hr = IShellFolder_GetUIObjectOf(desk, NULL, 1, (LPCITEMIDLIST *)&pidl, &IID_IExtractIconW, NULL,
                                        (void **)&ex);
        SAY("%s GetUIObjectOf(IExtractIconW) hr=%08lx", tag, hr);
        if (SUCCEEDED(hr)) {
            loc[0] = 0;
            hr = ex->lpVtbl->GetIconLocation((void *)ex, GIL_FORSHELL, loc, MAX_PATH, &idx, &flags);
            narrow(loc, a, sizeof(a));
            SAY("%s GetIconLocation hr=%08lx \"%s\" index=%d flags=%x", tag, hr, a, idx, flags);
            ex->lpVtbl->Release((void *)ex);
        }
        memset(&sfi, 0, sizeof(sfi));
        SHGetFileInfoW((LPCWSTR)pidl, 0, &sfi, sizeof(sfi), SHGFI_PIDL | SHGFI_SYSICONINDEX | SHGFI_LARGEICON);
        SAY("%s SHGetFileInfo sysicon index=%d", tag, sfi.iIcon);
        CoTaskMemFree(pidl);
    }
    IShellFolder_Release(desk);
}


/* The desktop's top-left corner, where My Computer sits, as [WINWATCH-IMG] rows (one RGB332
 * byte per pixel, hex); tools/payloads/chrome/winshot.py <serial.log> <out.png> rebuilds it. */
static void dump_corner(int w, int h)
{
    HDC screen = GetDC(NULL), mem = CreateCompatibleDC(screen);
    BITMAPINFO bi;
    unsigned *px = NULL;
    HBITMAP bmp;
    static char line[2 * 256 + 1];
    int x, y;

    memset(&bi, 0, sizeof(bi));
    bi.bmiHeader.biSize = sizeof(bi.bmiHeader);
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = -h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, (void **)&px, NULL, 0);
    SelectObject(mem, bmp);
    BitBlt(mem, 0, 0, w, h, screen, 0, 0, SRCCOPY);
    SAY("corner %dx%d", w, h);
    {
        char hdr[64];
        wsprintfA(hdr, "[WINWATCH-IMG] %d %d\n", w, h);
        DbgPrint("%s", hdr);
    }
    for (y = 0; y < h; y++) {
        for (x = 0; x < w; x++) {
            unsigned c = px[y * w + x];
            unsigned r = (c >> 16) & 0xff, g = (c >> 8) & 0xff, b = c & 0xff;
            wsprintfA(line + 2 * x, "%02x", (r & 0xe0) | ((g >> 3) & 0x1c) | (b >> 6));
        }
        DbgPrint("[WINWATCH-IMG] %d %s\n", y, line);
    }
    DeleteObject(bmp);
    DeleteDC(mem);
    ReleaseDC(NULL, screen);
}

int WINAPI WinMain(HINSTANCE h, HINSTANCE p, LPSTR c, int s)
{
    static const WCHAR hcu_mc[] =
        L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\CLSID\\{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
    static const WCHAR hcu_mc_icon[] =
        L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\CLSID\\{20D04FE0-3AEA-1069-A2D8-08002B30309D}"
        L"\\DefaultIcon";
    static const WCHAR hcu_np_icon[] =
        L"SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\CLSID\\{208D2C60-3AEA-1069-A2D7-08002B30309D}"
        L"\\DefaultIcon";
    HICON large = NULL, small = NULL;
    UINT got;
    WCHAR shell32[MAX_PATH];

    (void)h; (void)p; (void)c; (void)s;
    Sleep(20000); /* let explorer and shell32's registration settle */
    CoInitialize(NULL);

    for (int pass = 0; pass < 2; pass++) {
    SAY("--- pass %d (%lu ms after logon)", pass, GetTickCount());
    SAY("--- registry, the order CGuidItemExtractIcon reads it");
    reg_default("mycomputer hcu-key", HKEY_CURRENT_USER, hcu_mc);
    reg_default("mycomputer hcu-icon", HKEY_CURRENT_USER, hcu_mc_icon);
    reg_default("mycomputer hcr-icon", HKEY_CLASSES_ROOT, L"CLSID\\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\\DefaultIcon");
    reg_default("netplaces hcu-icon", HKEY_CURRENT_USER, hcu_np_icon);
    reg_default("netplaces hcr-icon", HKEY_CLASSES_ROOT, L"CLSID\\{208D2C60-3AEA-1069-A2D7-08002B30309D}\\DefaultIcon");
    reg_default("nonexistent hcu", HKEY_CURRENT_USER, L"SOFTWARE\\VibeOS-shellprobe\\No\\Such\\Key");

    SAY("--- the shell's own answer");
    shell_icon("mycomputer", L"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}");
    shell_icon("netplaces", L"::{208D2C60-3AEA-1069-A2D7-08002B30309D}");
    if (pass == 0)
        Sleep(120000); /* the live CD registers its components after logon; look again after */
    }

    dump_corner(96, 96);
    GetSystemDirectoryW(shell32, MAX_PATH);
    lstrcatW(shell32, L"\\shell32.dll");
    got = ExtractIconExW(shell32, -16, &large, &small, 1);
    SAY("ExtractIconExW(shell32,-16) -> %u large=%p small=%p", got, large, small);
    got = ExtractIconExW(shell32, 17, &large, &small, 1);
    SAY("ExtractIconExW(shell32,17) -> %u large=%p small=%p", got, large, small);

    SAY("done");
    return 0;
}
