/* shellprobe — where does the desktop's "My Computer" icon come from?
 *
 * The desktop draws My Computer as shell32's blank page (CRegFolder's "everything has failed"
 * icon) on every arch, while My Network Places, whose icon comes the same way, is right.
 * The one difference in the registry is the empty per-user key
 * HKCU\...\Explorer\CLSID\{20D04FE0-...} (hivedef.inf): CGuidItemExtractIcon looks for a
 * DefaultIcon under it first (HCU_GetIconW) and only then under HKCR. This prints each step of
 * that lookup for both items, plus what the shell itself answers (IExtractIconW), so the line
 * that differs names the culprit.
 *
 * It also runs dxdiag and the Date/Time applet and prints their windows (control text, and a
 * picture for winshot.py), with each drive's type as kernel32 and the device map see it. The
 * payload stages the probe twice, 64-bit and 32-bit, so the same steps run natively and under
 * WoW64 (`[SHELLPROBE32]`): dxdiag's System page and timedate.cpl's clock were broken on the
 * i386 kernel, and the 32-bit run says whether WoW64 user mode inherits that. The 64-bit copy
 * goes first and waits for the 32-bit one. Verdict: "[SHELLPROBE] done". */
#define COBJMACROS
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <shlobj.h>
#include <shellapi.h>
#include <wchar.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
NTSTATUS NTAPI NtQueryInformationProcess(HANDLE, ULONG, PVOID, ULONG, PULONG);

/* "SHELLPROBE32" only in the copy the 64-bit one starts under WoW64; the main copy keeps the
 * payload's marker on every arch, i386 included. */
static const char *g_tag = "SHELLPROBE";

static void SAY(const char *Format, ...)
{
    char line[600];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcatA(lstrcatA(lstrcpyA(line, "["), g_tag), "] "));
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


/* A screen rectangle as `[<marker>]` rows, sampled every `step` pixels (one RGB332 byte per
 * pixel, hex); tools/payloads/chrome/winshot.py <serial.log> <out.png> <marker> rebuilds it.
 * Rows stay under 200 samples so a line fits DbgPrint's 512 bytes. */
static void dump_rect(const char *marker, int x0, int y0, int w, int h, int step)
{
    HDC screen = GetDC(NULL), mem = CreateCompatibleDC(screen);
    BITMAPINFO bi;
    unsigned *px = NULL;
    HBITMAP bmp;
    static char line[2 * 200 + 1];
    int x, y, ow, oh;

    while (w / step > 200)
        step++;
    ow = w / step;
    oh = h / step;
    memset(&bi, 0, sizeof(bi));
    bi.bmiHeader.biSize = sizeof(bi.bmiHeader);
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = -h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, (void **)&px, NULL, 0);
    if (!bmp || !px) {
        SAY("%s: CreateDIBSection failed", marker);
        DeleteDC(mem);
        ReleaseDC(NULL, screen);
        return;
    }
    SelectObject(mem, bmp);
    BitBlt(mem, 0, 0, w, h, screen, x0, y0, SRCCOPY);
    SAY("picture %s: %d,%d %dx%d step %d", marker, x0, y0, w, h, step);
    DbgPrint("[%s] %d %d\n", marker, ow, oh);
    for (y = 0; y < oh; y++) {
        for (x = 0; x < ow; x++) {
            unsigned c = px[y * step * w + x * step];
            unsigned r = (c >> 16) & 0xff, g = (c >> 8) & 0xff, b = c & 0xff;
            wsprintfA(line + 2 * x, "%02x", (r & 0xe0) | ((g >> 3) & 0x1c) | (b >> 6));
        }
        DbgPrint("[%s] %d %s\n", marker, y, line);
    }
    DeleteObject(bmp);
    DeleteDC(mem);
    ReleaseDC(NULL, screen);
}

/* Each drive as kernel32 types it, its \?? link, and the raw device-map entry GetDriveTypeW
 * reads first (ProcessDeviceMap): a type outside 2..6 there is what shell32 draws with the
 * red-X "not connected" icon. */
static void drives(void)
{
    struct { ULONG DriveMap; UCHAR DriveType[32]; } map;
    NTSTATUS st;
    DWORD mask = GetLogicalDrives();
    int i;

    memset(&map, 0, sizeof(map));
    st = NtQueryInformationProcess(GetCurrentProcess(), 23 /* ProcessDeviceMap */, &map, sizeof(map), NULL);
    SAY("drives: GetLogicalDrives=%08lx devicemap status=%08lx DriveMap=%08lx", mask, st, map.DriveMap);
    for (i = 0; i < 26; i++) {
        WCHAR root[4] = { (WCHAR)('A' + i), ':', '\\', 0 }, dev[3] = { (WCHAR)('A' + i), ':', 0 };
        WCHAR target[300];
        char a[300];
        if (!(mask & (1u << i)) && !(map.DriveMap & (1u << i)))
            continue;
        target[0] = 0;
        if (!QueryDosDeviceW(dev, target, 300))
            lstrcpyW(target, L"(QueryDosDevice failed)");
        narrow(target, a, sizeof(a));
        SAY("drive %c: GetDriveTypeW=%u devicemap type=%u -> %s", 'A' + i, GetDriveTypeW(root),
            map.DriveType[i], a);
    }
}

/* Child control text, which a window draws without help: a blank System page shows up here as
 * empty statics, whatever the pixels say. */
static BOOL CALLBACK child_text(HWND w, LPARAM depth)
{
    WCHAR cls[64], txt[200];
    char a[64], b[200];
    RECT r;
    if (!IsWindowVisible(w))
        return TRUE;
    GetClassNameW(w, cls, 64);
    txt[0] = 0;
    /* WM_GETTEXT, not GetWindowTextW: across processes that returns only the stored caption,
     * so an edit control always read as empty. */
    SendMessageTimeoutW(w, WM_GETTEXT, 200, (LPARAM)txt, SMTO_ABORTIFHUNG, 2000, NULL);
    narrow(cls, a, sizeof(a));
    narrow(txt, b, sizeof(b));
    GetWindowRect(w, &r);
    SAY("  ctl id=%d %s (%ld,%ld %ldx%ld) \"%s\"", GetDlgCtrlID(w), a, r.left, r.top, r.right - r.left,
        r.bottom - r.top, b);
    (void)depth;
    return TRUE;
}

struct find { DWORD pid; HWND found[8]; int n; };
static BOOL CALLBACK top_of_pid(HWND w, LPARAM lp)
{
    struct find *f = (struct find *)lp;
    DWORD pid = 0;
    GetWindowThreadProcessId(w, &pid);
    if (pid == f->pid && IsWindowVisible(w) && GetWindowTextLengthW(w) > 0 && f->n < 8)
        f->found[f->n++] = w;
    return TRUE;
}

/* Bring each visible titled top-level window of `pid` to the front, then print it. */
static void show_windows(const char *what, DWORD pid)
{
    struct find f;
    int i;
    memset(&f, 0, sizeof(f));
    f.pid = pid;
    EnumWindows(top_of_pid, (LPARAM)&f);
    SAY("%s: %d window(s) of pid %lu", what, f.n, pid);
    for (i = 0; i < f.n; i++) {
        RECT r;
        WCHAR t[200];
        char a[200], marker[48];
        GetWindowTextW(f.found[i], t, 200);
        narrow(t, a, sizeof(a));
        SetWindowPos(f.found[i], HWND_TOPMOST, 300, 40, 0, 0, SWP_NOSIZE | SWP_SHOWWINDOW);
        Sleep(1500);
        GetWindowRect(f.found[i], &r);
        SAY("%s window \"%s\" at %ld,%ld %ldx%ld", what, a, r.left, r.top, r.right - r.left, r.bottom - r.top);
        EnumChildWindows(f.found[i], child_text, 0);
        wsprintfA(marker, "SHOT-%s-%s%d", g_tag, what, i);
        dump_rect(marker, r.left, r.top, r.right - r.left, r.bottom - r.top, 2);
        SetWindowPos(f.found[i], HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        PostMessageW(f.found[i], WM_CLOSE, 0, 0);
    }
}

typedef void(WINAPI *CONTROL_RUNDLLW)(HWND, HINSTANCE, LPCWSTR, DWORD);
static DWORD WINAPI run_timedate(void *arg)
{
    HMODULE sh = LoadLibraryW(L"shell32.dll");
    CONTROL_RUNDLLW run = sh ? (CONTROL_RUNDLLW)GetProcAddress(sh, "Control_RunDLLW") : NULL;
    (void)arg;
    SAY("timedate: shell32=%p Control_RunDLLW=%p", sh, run);
    if (run)
        run(NULL, sh, L"timedate.cpl", SW_SHOWNORMAL);
    return 0;
}

/* The My Computer folder window, for its drive icons (the red-X "not connected" overlay). */
static void my_computer(void)
{
    HWND w;
    DWORD pid = 0;
    ShellExecuteW(NULL, L"open", L"explorer.exe", L"::{20D04FE0-3AEA-1069-A2D8-08002B30309D}", NULL, SW_SHOWNORMAL);
    Sleep(10000);
    w = FindWindowW(L"CabinetWClass", NULL);
    if (!w)
        w = FindWindowW(L"ExploreWClass", NULL);
    SAY("my computer: folder window %p", w);
    if (!w)
        return;
    /* Only this window: its process is explorer, whose desktop window would take WM_CLOSE as
     * "shut down". */
    (void)pid;
    SetWindowPos(w, HWND_TOPMOST, 300, 40, 640, 420, SWP_SHOWWINDOW);
    Sleep(3000);
    {
        RECT r;
        GetWindowRect(w, &r);
        char marker[48];
        wsprintfA(marker, "SHOT-%s-mycomputer0", g_tag);
        dump_rect(marker, r.left, r.top, r.right - r.left, r.bottom - r.top, 2);
    }
    SetWindowPos(w, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
    PostMessageW(w, WM_CLOSE, 0, 0);
}

static void apps(void)
{
    WCHAR cmd[MAX_PATH];
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    BOOL wow = FALSE;

    IsWow64Process(GetCurrentProcess(), &wow);
    SAY("--- apps (IsWow64Process=%d)", wow);

    GetSystemDirectoryW(cmd, MAX_PATH);
    lstrcatW(cmd, L"\\dxdiag.exe");
    memset(&si, 0, sizeof(si));
    si.cb = sizeof(si);
    if (CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        BOOL childwow = FALSE;
        IsWow64Process(pi.hProcess, &childwow);
        SAY("dxdiag: pid %lu, child IsWow64Process=%d", pi.dwProcessId, childwow);
        Sleep(30000); /* dxdiag fills its System page from a worker after the window shows */
        show_windows("dxdiag", pi.dwProcessId);
        if (WaitForSingleObject(pi.hProcess, 10000))
            TerminateProcess(pi.hProcess, 0);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    } else {
        char a[MAX_PATH];
        narrow(cmd, a, sizeof(a));
        SAY("dxdiag: CreateProcess %s failed %lu", a, GetLastError());
    }

    CloseHandle(CreateThread(NULL, 0, run_timedate, NULL, 0, NULL));
    Sleep(15000);
    show_windows("timedate", GetCurrentProcessId());
    Sleep(3000);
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
    /* The payload stages the i386 build a second time as shellprobe32.exe, outside Startup (explorer
     * runs Startup items one at a time, so two copies there cannot hand over). The 64-bit copy
     * starts it after its own run; anything other than WoW64 has no use for it. */
    {
        WCHAR self[MAX_PATH];
        BOOL wow = FALSE;
        GetModuleFileNameW(NULL, self, MAX_PATH);
        IsWow64Process(GetCurrentProcess(), &wow);
        for (WCHAR *q = self; *q; q++)
            if (*q >= 'A' && *q <= 'Z')
                *q += 32;
        if (wcsstr(self, L"shellprobe32.exe")) {
            HANDLE go;
            if (!wow) {
                SAY("not under WoW64: the main copy covers this arch");
                return 0;
            }
            /* Launched by the 64-bit copy once its own windows are closed. */
            g_tag = "SHELLPROBE32";
            SAY("start");
            drives();
            apps();
            SAY("done");
            return 0;
        }
    }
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

    dump_rect("WINWATCH-IMG", 0, 0, 96, 96, 1);
    GetSystemDirectoryW(shell32, MAX_PATH);
    lstrcatW(shell32, L"\\shell32.dll");
    got = ExtractIconExW(shell32, -16, &large, &small, 1);
    SAY("ExtractIconExW(shell32,-16) -> %u large=%p small=%p", got, large, small);
    got = ExtractIconExW(shell32, 17, &large, &small, 1);
    SAY("ExtractIconExW(shell32,17) -> %u large=%p small=%p", got, large, small);

    drives();
    apps();
    my_computer();
#ifdef _WIN64
    {
        /* The same steps as a 32-bit program, under WoW64. */
        WCHAR cmd[MAX_PATH];
        STARTUPINFOW si;
        PROCESS_INFORMATION pi;
        ExpandEnvironmentStringsW(L"%ALLUSERSPROFILE%\\shellprobe32.exe", cmd, MAX_PATH);
        memset(&si, 0, sizeof(si));
        si.cb = sizeof(si);
        if (CreateProcessW(NULL, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
            SAY("32-bit copy: pid %lu, wait %lu", pi.dwProcessId, WaitForSingleObject(pi.hProcess, 8 * 60 * 1000));
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
        } else {
            char a[MAX_PATH];
            narrow(cmd, a, sizeof(a));
            SAY("32-bit copy: CreateProcess %s failed %lu", a, GetLastError());
        }
    }
#endif

    SAY("done");
    return 0;
}
