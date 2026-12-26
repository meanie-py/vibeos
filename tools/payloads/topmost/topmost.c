/* Does a topmost window stay above a normal window that another program opens after it?
 * T: the topmost window of this process, red. N: the normal window of a second process, blue, or a
 * console. After each step a line says which is higher in the z-order, whether each has
 * WS_EX_TOPMOST, whose pixel the screen shows where they overlap, and who has the foreground.
 * Order, styles and pixel decide the verdict; the foreground is only printed. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
ULONG __cdecl DbgPrint(const char *format, ...);
#define RED RGB(200, 0, 0)
#define BLUE RGB(0, 0, 200)
#define AT_X 400
#define AT_Y 300
static int failures, lines;

static void say(const char *t)
{
    DWORD n;
    HANDLE o = GetStdHandle(STD_OUTPUT_HANDLE);
    if (o && o != INVALID_HANDLE_VALUE) {
        WriteFile(o, t, (DWORD)strlen(t), &n, NULL);
        WriteFile(o, "\r\n", 2, &n, NULL);
    }
    DbgPrint("[TOPMOST] %s\n", t);
}
static void pump(DWORD ms)
{
    MSG m;
    DWORD end = GetTickCount() + ms;
    for (;;) {
        int left = (int)(end - GetTickCount());
        while (PeekMessageA(&m, 0, 0, 0, PM_REMOVE)) {
            TranslateMessage(&m);
            DispatchMessageA(&m);
        }
        if (left <= 0)
            return;
        MsgWaitForMultipleObjects(0, NULL, FALSE, left, QS_ALLINPUT);
    }
}
static LRESULT CALLBACK wndproc(HWND h, UINT m, WPARAM w, LPARAM l)
{
    if (m == WM_DESTROY && GetWindowLongPtrA(h, GWLP_USERDATA))
        PostQuitMessage(0);
    return DefWindowProcA(h, m, w, l);
}
static HWND window(const char *cls, COLORREF colour, DWORD ex, int x, int y, int cx, int cy, HWND owner)
{
    WNDCLASSA wc = {0};
    wc.lpfnWndProc = wndproc;
    wc.lpszClassName = cls;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.hbrBackground = CreateSolidBrush(colour);
    RegisterClassA(&wc);
    return CreateWindowExA(ex, cls, cls, WS_OVERLAPPEDWINDOW, x, y, cx, cy, owner, 0, wc.hInstance, 0);
}
static INT_PTR CALLBACK dlgproc(HWND h, UINT m, WPARAM w, LPARAM l)
{
    static HBRUSH red;
    (void)h; (void)w; (void)l;
    if (m == WM_CTLCOLORDLG)
        return (INT_PTR)(red ? red : (red = CreateSolidBrush(RED)));
    return m == WM_INITDIALOG;
}
static HWND dialog(DWORD ex, HWND owner)
{
    struct { DLGTEMPLATE t; WORD menu, cls, title; } d = {{0}};
    HWND h;
    d.t.style = WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_MODALFRAME;
    d.t.dwExtendedStyle = ex;
    d.t.cx = 150; d.t.cy = 100;
    h = CreateDialogIndirectParamA(GetModuleHandleA(NULL), &d.t, owner, dlgproc, 0);
    SetWindowPos(h, 0, 200, 150, 400, 300, SWP_NOZORDER | SWP_NOACTIVATE);
    return h;
}

static int topmost(HWND h) { return (GetWindowLongA(h, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0; }
static void check(const char *variant, const char *step, HWND t, HWND n)
{
    char b[300];
    const char *order = "?", *pixel, *front;
    int ti = -1, ni = -1, i = 0, good;
    HWND h, fg = GetForegroundWindow();
    HDC dc = GetDC(NULL);
    COLORREF c = GetPixel(dc, AT_X, AT_Y);
    ReleaseDC(NULL, dc);
    for (h = GetTopWindow(NULL); h && i < 1000; h = GetWindow(h, GW_HWNDNEXT), i++) {
        if (h == t) ti = i;
        if (h == n) ni = i;
    }
    if (ti >= 0 && ni >= 0) order = ti < ni ? "T>N" : "N>T";
    else if (ti >= 0) order = n ? "N missing" : "T";
    pixel = c == RED ? "T" : c == BLUE ? "N" : "other";
    front = fg == t ? "T" : n && fg == n ? "N" : fg ? "other" : "none";
    good = (!n || (ti >= 0 && ni >= 0 && ti < ni && !topmost(n))) && ti >= 0 && topmost(t) && c == RED;
    if (!good) failures++;
    lines++;
    sprintf(b, "%s %-28s %-11s order=%-9s topmost T=%d N=%d pixel=%s (%06lx) front=%s", good ? "ok  " : "FAIL",
            variant, step, order, topmost(t), n ? topmost(n) : 0, pixel, (unsigned long)c, front);
    say(b);
}

static HANDLE start(char *cmd, DWORD flags)
{
    STARTUPINFOA si = {sizeof(si)};
    PROCESS_INFORMATION pi;
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, flags, NULL, NULL, &si, &pi))
        return 0;
    CloseHandle(pi.hThread);
    return pi.hProcess;
}
/* An elevated console has "Administrator: " before its title, and cmd adds the command after it. */
static HWND find(const char *cls, const char *title)
{
    char b[200];
    int i;
    for (i = 0; i < 200; i++) {
        HWND h = 0;
        while ((h = FindWindowExA(NULL, h, cls, NULL)))
            if (IsWindowVisible(h) && GetWindowTextA(h, b, sizeof(b)) && strstr(b, title))
                return h;
        pump(50);
    }
    return 0;
}
/* Windows refuses the foreground to a program the user isn't working with; a press of ALT lifts that. */
static void to_front(HWND h)
{
    SetForegroundWindow(h);
    pump(150);
    if (GetForegroundWindow() == h)
        return;
    keybd_event(VK_MENU, 0, 0, 0);
    SetForegroundWindow(h);
    keybd_event(VK_MENU, 0, KEYEVENTF_KEYUP, 0);
    pump(150);
}
/* second: 's' only shown, 'f' also SetForegroundWindow, 'c' a console */
static void variant(int as_dialog, int owned, int at_creation, char second)
{
    char name[60], cmd[MAX_PATH + 40], self[MAX_PATH];
    HWND owner = 0, t, n;
    HANDLE p;
    DWORD ex = at_creation ? WS_EX_TOPMOST : 0;
    sprintf(name, "%s%s,%s,%s", as_dialog ? "dialog" : "window", owned ? "+owner" : "",
            at_creation ? "created" : "setpos", second == 's' ? "shown" : second == 'f' ? "front" : "console");
    if (owned) {
        owner = window("topmost-owner", RGB(0, 160, 0), 0, 20, 420, 150, 100, 0);
        ShowWindow(owner, SW_SHOWNORMAL);
    }
    t = as_dialog ? dialog(ex, owner) : window("topmost-T", RED, ex, 200, 150, 400, 300, owner);
    if (!at_creation) {
        char b[150];
        DWORD pid = 0;
        BOOL r;
        GetWindowThreadProcessId(GetForegroundWindow(), &pid);
        SetLastError(0);
        r = SetWindowPos(t, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
        sprintf(b, "     %s: SetWindowPos=%d gle=%lu topmost=%d, foreground was %s", name, r, GetLastError(),
                topmost(t), pid == GetCurrentProcessId() ? "ours" : "another program's");
        say(b);
    }
    ShowWindow(t, SW_SHOWNORMAL);
    ShowWindow(t, SW_SHOWNORMAL);
    pump(300);
    check(name, "alone", t, 0);
    to_front(t);
    check(name, "alone,front", t, 0);

    if (second == 'c') {
        strcpy(cmd, "cmd.exe /k title topmost-console");
        p = start(cmd, CREATE_NEW_CONSOLE);
        n = find("ConsoleWindowClass", "topmost-console");
    } else {
        GetModuleFileNameA(NULL, self, MAX_PATH);
        sprintf(cmd, "\"%s\" %c", self, second);
        p = start(cmd, 0);
        n = find("topmost-N", "topmost-N");
    }
    if (!n) {
        char b[100];
        sprintf(b, "NOT RUN %s: no second window", name);
        say(b);
        if (second != 'c') failures++;
    } else {
        pump(1000);
        check(name, "2nd opened", t, n);
        if (second == 'c') {
            SetWindowPos(n, 0, 250, 180, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            pump(500);
            check(name, "2nd moved", t, n);
        }
        to_front(t);
        check(name, "T front", t, n);
        to_front(n);
        check(name, "2nd front", t, n);
    }
    if (p) {
        if (second == 'c') TerminateProcess(p, 0);
        else if (n) PostMessageA(n, WM_CLOSE, 0, 0);
        if (WaitForSingleObject(p, 5000) != WAIT_OBJECT_0) TerminateProcess(p, 1);
        CloseHandle(p);
    }
    DestroyWindow(t);
    if (owner) DestroyWindow(owner);
    pump(300);
}
static BOOL CALLBACK find_wait(HWND h, LPARAM found)
{
    char title[64];
    if (IsWindowVisible(h) && GetWindowTextA(h, title, 64) && !strncmp(title, "Please wait", 11))
        *(BOOL *)found = TRUE;
    return TRUE;
}

int main(int argc, char **argv)
{
    int d, o, c, i;
    char b[100];
    if (argc > 1) {
        MSG m;
        HWND n = window("topmost-N", BLUE, 0, 250, 180, 400, 300, 0);
        SetWindowLongPtrA(n, GWLP_USERDATA, 1);
        ShowWindow(n, SW_SHOWNORMAL);
        if (argv[1][0] == 'f') SetForegroundWindow(n);
        while (GetMessageA(&m, 0, 0, 0) > 0) {
            TranslateMessage(&m);
            DispatchMessageA(&m);
        }
        return 0;
    }
    /* The first boot's "Please wait... Installing devices" box is topmost itself. */
    for (i = 0; i < 360; i++) {
        BOOL up = FALSE;
        EnumWindows(find_wait, (LPARAM)&up);
        if (!up) break;
        Sleep(500);
    }
    say("start");
    for (d = 0; d < 2; d++)
        for (o = 0; o <= d; o++)
            for (c = 0; c < 2; c++) {
                variant(d, o, c, 's');
                variant(d, o, c, 'f');
                variant(d, o, c, 'c');
            }
    sprintf(b, "done VERDICT=%s lines=%d failures=%d", failures ? "FAIL" : "PASS", lines, failures);
    say(b);
    return failures != 0;
}
