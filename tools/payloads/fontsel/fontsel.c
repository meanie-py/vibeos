/* fontsel: does "MS Sans Serif" select the bitmap face, as on Windows?
 *
 * Windows 11 has no FontSubstitutes entry for "MS Sans Serif": the name is SSERIFE.FON, a
 * raster font (winref 20261204-212636-43YkoV). A legacy dialog (DS_SETFONT "MS Sans Serif")
 * therefore draws in the bitmap face, and DirectWrite refuses it. This probe shows such a
 * dialog (the host screenshots it), reads back the font the dialog really got, and checks
 * plain CreateFont selections at the sizes the .fon carries.
 */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <wchar.h>

/* DbgPrint for the guest's serial; stdout too, so `fontsel.exe > out.txt` gives the same
 * lines on Windows 11 (winref), where DbgPrint goes nowhere. */
#define SAY(...) (DbgPrint("[FONTSEL] " __VA_ARGS__), printf("[FONTSEL] " __VA_ARGS__), fflush(stdout))
ULONG __cdecl DbgPrint(const char *fmt, ...);

static int failures;

/* Report the face selected into a DC and its kind; FALSE unless it is raster MS Sans Serif. */
static BOOL check_dc(const char *what, HDC dc)
{
    WCHAR face[LF_FACESIZE] = {0};
    TEXTMETRICW tm;
    char a[LF_FACESIZE * 2];
    GetTextFaceW(dc, LF_FACESIZE, face);
    GetTextMetricsW(dc, &tm);
    WideCharToMultiByte(CP_ACP, 0, face, -1, a, sizeof(a), NULL, NULL);
    /* TMPF_VECTOR (2) and TMPF_TRUETYPE (4) are both clear for a raster font. */
    BOOL raster = !(tm.tmPitchAndFamily & (TMPF_VECTOR | TMPF_TRUETYPE));
    /* A raster font has no sfnt tables, so GetFontData is GDI_ERROR on Windows. It is the
     * check that does not trust tmPitchAndFamily, which is what a TrueType substitute
     * would have to get wrong to pass. */
    DWORD data = GetFontData(dc, 0, 0, NULL, 0);
    BOOL ok = !lstrcmpW(face, L"MS Sans Serif") && raster && data == GDI_ERROR;
    SAY("%s %s: face=\"%s\" height=%ld pitch=0x%02x raster=%d fontdata=%s\n", ok ? "PASS" : "FAIL",
        what, a, tm.tmHeight, tm.tmPitchAndFamily, raster, data == GDI_ERROR ? "none" : "present");
    if (!ok)
        failures++;
    return ok;
}

/* A face that is TrueType on every Windows: its TEXTMETRIC must say so (control). */
static void check_truetype(const WCHAR *name)
{
    HDC dc = GetDC(NULL);
    LOGFONTW lf = {0};
    lf.lfHeight = -11;
    lf.lfCharSet = DEFAULT_CHARSET;
    lstrcpyW(lf.lfFaceName, name);
    HFONT f = CreateFontIndirectW(&lf);
    HGDIOBJ old = SelectObject(dc, f);
    WCHAR face[LF_FACESIZE] = {0};
    TEXTMETRICW tm;
    char a[LF_FACESIZE * 2];
    GetTextFaceW(dc, LF_FACESIZE, face);
    GetTextMetricsW(dc, &tm);
    WideCharToMultiByte(CP_ACP, 0, face, -1, a, sizeof(a), NULL, NULL);
    BOOL tt = (tm.tmPitchAndFamily & (TMPF_VECTOR | TMPF_TRUETYPE)) == (TMPF_VECTOR | TMPF_TRUETYPE);
    DWORD data = GetFontData(dc, 0, 0, NULL, 0);
    SAY("%s control %s: pitch=0x%02x truetype=%d fontdata=%s\n", tt && data != GDI_ERROR ? "PASS" : "FAIL",
        a, tm.tmPitchAndFamily, tt, data == GDI_ERROR ? "none" : "present");
    if (!tt || data == GDI_ERROR)
        failures++;
    SelectObject(dc, old);
    DeleteObject(f);
    ReleaseDC(NULL, dc);
}

static void check_create(int points)
{
    HDC dc = GetDC(NULL);
    LOGFONTW lf = {0};
    lf.lfHeight = -MulDiv(points, GetDeviceCaps(dc, LOGPIXELSY), 72);
    lf.lfCharSet = DEFAULT_CHARSET;
    lstrcpyW(lf.lfFaceName, L"MS Sans Serif");
    HFONT f = CreateFontIndirectW(&lf);
    HGDIOBJ old = SelectObject(dc, f);
    char what[32];
    snprintf(what, sizeof(what), "CreateFont %dpt", points);
    check_dc(what, dc);
    SelectObject(dc, old);
    DeleteObject(f);
    ReleaseDC(NULL, dc);
}

/* A DLGTEMPLATE as a resource compiler emits it for FONT 8, "MS Sans Serif". */
static WORD *align4(WORD *p) { return (WORD *)(((ULONG_PTR)p + 3) & ~(ULONG_PTR)3); }
static WORD *put_str(WORD *p, const WCHAR *s)
{
    do
        *p++ = *s;
    while (*s++);
    return p;
}
static WORD *put_item(WORD *p, DWORD style, short x, short y, short cx, short cy, WORD id,
                      WORD cls, const WCHAR *text)
{
    DLGITEMTEMPLATE *it = (DLGITEMTEMPLATE *)align4(p);
    it->style = style | WS_CHILD | WS_VISIBLE;
    it->dwExtendedStyle = 0;
    it->x = x; it->y = y; it->cx = cx; it->cy = cy; it->id = id;
    p = (WORD *)(it + 1);
    *p++ = 0xFFFF; *p++ = cls;
    p = put_str(p, text);
    *p++ = 0; /* no creation data */
    return p;
}

/* Any visible top-level "Please wait..." box (first-boot device install) still up? */
static BOOL CALLBACK find_wait(HWND h, LPARAM found)
{
    WCHAR title[64];
    if (IsWindowVisible(h) && GetWindowTextW(h, title, 64) && !wcsncmp(title, L"Please wait", 11)) {
        *(BOOL *)found = TRUE;
        return FALSE;
    }
    return TRUE;
}
static BOOL CALLBACK count_visible(HWND h, LPARAM n)
{
    WCHAR title[64] = {0};
    char a[128];
    if (IsWindowVisible(h)) {
        GetWindowTextW(h, title, 64);
        WideCharToMultiByte(CP_ACP, 0, title, -1, a, sizeof(a), NULL, NULL);
        SAY("  visible top-level %p \"%s\"\n", (void *)h, a);
        ++*(int *)n;
    }
    return TRUE;
}
static void where_am_i(void)
{
    WCHAR ws[64] = {0}, desk[64] = {0};
    char a[64], b[64];
    GetUserObjectInformationW(GetProcessWindowStation(), UOI_NAME, ws, sizeof(ws), NULL);
    GetUserObjectInformationW(GetThreadDesktop(GetCurrentThreadId()), UOI_NAME, desk, sizeof(desk), NULL);
    HDESK input = OpenInputDesktop(0, FALSE, DESKTOP_READOBJECTS);
    WCHAR in[64] = {0};
    char c[64];
    if (input) {
        GetUserObjectInformationW(input, UOI_NAME, in, sizeof(in), NULL);
        CloseDesktop(input);
    }
    WideCharToMultiByte(CP_ACP, 0, ws, -1, a, sizeof(a), NULL, NULL);
    WideCharToMultiByte(CP_ACP, 0, desk, -1, b, sizeof(b), NULL, NULL);
    WideCharToMultiByte(CP_ACP, 0, in, -1, c, sizeof(c), NULL, NULL);
    int n = 0;
    EnumWindows(count_visible, (LPARAM)&n);
    SAY("winsta=%s desktop=%s input desktop=%s (open %s) visible top-levels=%d\n", a, b, c,
        input ? "ok" : "failed", n);
}

/* Paint straight onto the screen DC, so the screenshot shows the rendering even when the
 * window manager keeps the dialog itself out of view: the dialog as WM_PRINT draws it, and
 * a sample line per size in MS Sans Serif with Tahoma beneath for comparison. */
static void paint_evidence(HBITMAP dlgbmp, int w, int h)
{
    HDC screen = GetDC(NULL);
    HDC mem = CreateCompatibleDC(screen);
    HGDIOBJ oldbmp = SelectObject(mem, dlgbmp);
    RECT bg = {8, 8, 8 + (w > 360 ? w : 360) + 16, 8 + h + 16 + 4 * 22 + 8};
    FillRect(screen, &bg, (HBRUSH)GetStockObject(WHITE_BRUSH));
    BitBlt(screen, 16, 16, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, oldbmp);
    DeleteDC(mem);
    static const struct { const WCHAR *face; int pt; } lines[] = {
        {L"MS Sans Serif", 8}, {L"MS Sans Serif", 10}, {L"MS Sans Serif", 12}, {L"Tahoma", 8},
    };
    int y = 16 + h + 8;
    SetBkMode(screen, TRANSPARENT);
    for (int i = 0; i < 4; i++) {
        HFONT f = CreateFontW(-MulDiv(lines[i].pt, 96, 72), 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET,
                              0, 0, 0, 0, lines[i].face);
        HGDIOBJ old = SelectObject(screen, f);
        WCHAR s[96];
        wsprintfW(s, L"%s %dpt: The quick brown fox 0123456789", lines[i].face, lines[i].pt);
        TextOutW(screen, 16, y, s, lstrlenW(s));
        SelectObject(screen, old);
        DeleteObject(f);
        y += 22;
    }
    ReleaseDC(NULL, screen);
}

static BOOL wait_box_up(void)
{
    BOOL found = FALSE;
    EnumWindows(find_wait, (LPARAM)&found);
    return found;
}

static INT_PTR CALLBACK dlgproc(HWND h, UINT m, WPARAM w, LPARAM l)
{
    (void)h; (void)w; (void)l;
    return m == WM_INITDIALOG;
}

int main(void)
{
    static WORD buf[1024];
    SAY("start\n");
    /* The first boot's "Please wait... Installing devices" box would cover the dialog. */
    for (int i = 0; i < 360 && wait_box_up(); i++)
        Sleep(500);
    /* "Not up" isn't "gone": on a live CD setup often opens the box only after this line. */
    SAY("install box %s\n", wait_box_up() ? "still up" : "not up now");
    where_am_i();

    DLGTEMPLATE *t = (DLGTEMPLATE *)buf;
    t->style = DS_SETFONT | DS_CENTER | DS_MODALFRAME | WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE;
    t->cdit = 3;
    t->x = 20; t->y = 20; t->cx = 220; t->cy = 90;
    WORD *p = (WORD *)(t + 1);
    *p++ = 0; *p++ = 0;                       /* no menu, default class */
    p = put_str(p, L"Legacy dialog (MS Sans Serif 8)");
    *p++ = 8;                                 /* point size */
    p = put_str(p, L"MS Sans Serif");
    p = put_item(p, SS_LEFT, 10, 10, 200, 30, 100, 0x0082,
                 L"The quick brown fox jumps over the lazy dog. 0123456789");
    p = put_item(p, BS_AUTOCHECKBOX | WS_TABSTOP, 10, 44, 120, 12, 101, 0x0080, L"&Remember this");
    p = put_item(p, BS_DEFPUSHBUTTON | WS_TABSTOP, 160, 66, 50, 14, IDOK, 0x0080, L"OK");

    HWND dlg = CreateDialogIndirectParamW(GetModuleHandleW(NULL), t, NULL, dlgproc, 0);
    if (!dlg) {
        SAY("FAIL dialog: CreateDialogIndirect gle=%lu\n", GetLastError());
        failures++;
    } else {
        SetWindowPos(dlg, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
        /* The first ShowWindow of a process takes the launcher's show state (a Startup
         * item may get SW_HIDE or minimized); the second honours what it is told. */
        ShowWindow(dlg, SW_SHOWNORMAL);
        ShowWindow(dlg, SW_SHOWNORMAL);
        SetForegroundWindow(dlg);
        HFONT f = (HFONT)SendDlgItemMessageW(dlg, 100, WM_GETFONT, 0, 0);
        HDC dc = GetDC(dlg);
        HGDIOBJ old = SelectObject(dc, f);
        check_dc("dialog DS_SETFONT 8pt", dc);
        SelectObject(dc, old);
        ReleaseDC(dlg, dc);
        /* Pump long enough to paint, then ask the host for the screenshot. */
        DWORD until = GetTickCount() + 2000;
        MSG msg;
        while ((LONG)(until - GetTickCount()) > 0) {
            while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE)) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            Sleep(50);
        }
        RECT r;
        GetWindowRect(dlg, &r);
        SAY("dialog %p visible=%d iconic=%d rect=(%ld,%ld)-(%ld,%ld) foreground=%p\n", (void *)dlg,
            IsWindowVisible(dlg), IsIconic(dlg), r.left, r.top, r.right, r.bottom,
            (void *)GetForegroundWindow());
        int w = r.right - r.left, h = r.bottom - r.top;
        HDC sdc = GetDC(NULL);
        HDC mem = CreateCompatibleDC(sdc);
        HBITMAP bmp = CreateCompatibleBitmap(sdc, w, h);
        HGDIOBJ oldbmp = SelectObject(mem, bmp);
        SendMessageW(dlg, WM_PRINT, (WPARAM)mem,
                     PRF_CLIENT | PRF_NONCLIENT | PRF_CHILDREN | PRF_ERASEBKGND);
        SelectObject(mem, oldbmp);
        DeleteDC(mem);
        ReleaseDC(NULL, sdc);
        paint_evidence(bmp, w, h);
        SAY("shot legacy-dialog\n");
        /* Hold it, repainting, for longer than the harness waits after the boot marker (30 s on
         * arm64) before it reads the line above and takes the picture. */
        until = GetTickCount() + 45000;
        while ((LONG)(until - GetTickCount()) > 0) {
            while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))
                DispatchMessageW(&msg);
            paint_evidence(bmp, w, h);
            Sleep(250);
        }
        DeleteObject(bmp);
        DestroyWindow(dlg);
    }

    check_truetype(L"Tahoma");
    check_truetype(L"Arial");
    check_create(8);
    check_create(10);
    check_create(12);
    SAY("done VERDICT=%s failures=%d\n", failures ? "FAIL" : "PASS", failures);
    return failures;
}
