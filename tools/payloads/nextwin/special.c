/* The next active window in special states: what the previous window's program did meanwhile, owned
 * windows, tool windows, another desktop, nothing left, and where the keys go afterwards. A and B
 * are windows of two other programs that take orders. special.h holds what Windows 11 prints. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "special.h"
ULONG __cdecl DbgPrint(const char *format, ...);
enum { HANG = WM_APP + 1, HIDE, SHOW, KILL, MINI, DISABLE, ENABLE };
static void say(const char *t)
{
    DWORD n; HANDLE o = GetStdHandle(STD_OUTPUT_HANDLE);
    if (o && o != INVALID_HANDLE_VALUE) { WriteFile(o, t, strlen(t), &n, NULL); WriteFile(o, "\r\n", 2, &n, NULL); }
    DbgPrint("[NEXTWIN] special: %s\n", t);
}
static void pump(DWORD ms)
{
    MSG m; DWORD end = GetTickCount() + ms;
    for (;;) { int left = (int)(end - GetTickCount()); while (PeekMessageA(&m, 0, 0, 0, PM_REMOVE)) DispatchMessageA(&m);
        if (left <= 0) return; MsgWaitForMultipleObjects(0, NULL, FALSE, left, QS_ALLINPUT); }
}
static LRESULT CALLBACK proc(HWND h, UINT m, WPARAM w, LPARAM l)
{
    switch (m) {
    case HANG: Sleep(7000); return 0;
    case HIDE: ShowWindow(h, SW_HIDE); return 0;
    case SHOW: ShowWindow(h, SW_SHOWNOACTIVATE); return 0;
    case KILL: DestroyWindow(h); return 0;
    case MINI: ShowWindow(h, SW_SHOWMINNOACTIVE); return 0;
    case DISABLE: EnableWindow(h, FALSE); return 0;
    case WM_KEYDOWN: { char t[40]; GetWindowTextA(h, t, 30); wsprintfA(t + strlen(t), " got %c", (int)w); SetWindowTextA(h, t); return 0; }
    case ENABLE: EnableWindow(h, TRUE); return 0;
    }
    return DefWindowProcA(h, m, w, l);
}
static HWND make(const char *title, DWORD style, DWORD ex, HWND owner)
{
    WNDCLASSA wc = {0}; HWND h;
    wc.lpfnWndProc = proc; wc.lpszClassName = "nextwin"; wc.hInstance = GetModuleHandleA(NULL); RegisterClassA(&wc);
    h = CreateWindowExA(ex, "nextwin", title, style, 200, 200, 200, 200, owner, 0, 0, 0);
    ShowWindow(h, SW_SHOWNOACTIVATE); return h;
}
#define WIN WS_OVERLAPPEDWINDOW
#define POP (WS_POPUP | WS_CAPTION)
static HWND find(const char *t) { HWND h; int i; for (i = 0; i < 100 && !(h = FindWindowA("nextwin", t)); i++) pump(50); return h; }
static int lines, failures;
static HANDLE pa, pb; static HWND A, B;
static HANDLE start(const char *t)
{
    char self[MAX_PATH], cmd[MAX_PATH + 20]; STARTUPINFOA si = {sizeof(si)}; PROCESS_INFORMATION pi;
    GetModuleFileNameA(NULL, self, MAX_PATH); wsprintfA(cmd, "\"%s\" %s", self, t);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, DETACHED_PROCESS, NULL, NULL, &si, &pi)) return 0;
    CloseHandle(pi.hThread); return pi.hProcess;
}
static void name(HWND h, char *b)
{
    char c[40]; if (!h) { strcpy(b, "none"); return; }
    GetClassNameA(h, c, 40); if (!strcmp(c, "nextwin")) GetWindowTextA(h, b, 40); else strcpy(b, c);
}
void to_front(HWND hwnd);
static void front(HWND h) { to_front(h); }
static char line[400];
static void begin(const char *t)
{
    pa = start("A"); pb = start("B"); A = find("A"); B = find("B"); pump(200); strcpy(line, t); strcat(line, ":");
}
static void see(const char *w) { char f[40], a[40]; name(GetForegroundWindow(), f); name(GetActiveWindow(), a); wsprintfA(line + strlen(line), " %s front %s active %s;", w, f, a); }
/* A window that gets a key adds it to its title. */
static void titles(void) { char a[40], b[40]; GetWindowTextA(A, a, 40); GetWindowTextA(B, b, 40); wsprintfA(line + strlen(line), " titles '%s' '%s';", a, b); }
static void finish(void)
{
    TerminateProcess(pa, 0); TerminateProcess(pb, 0); WaitForSingleObject(pa, 5000); WaitForSingleObject(pb, 5000);
    CloseHandle(pa); CloseHandle(pb); pump(200);
    lines++;
    if (lines <= (int)(sizeof(wanted) / sizeof(wanted[0])) && !strcmp(line, wanted[lines - 1])) strcat(line, " ok");
    else { failures++; strcat(line, " FAIL, want:"); say(line); lstrcpynA(line, lines <= (int)(sizeof(wanted) / sizeof(wanted[0])) ? wanted[lines - 1] : "nothing", 380); }
    say(line);
}
static HWND others[200]; static int nothers;
static BOOL CALLBACK collect(HWND h, LPARAM l)
{
    char c[40]; DWORD p; GetClassNameA(h, c, 40); GetWindowThreadProcessId(h, &p);
    if (IsWindowVisible(h) && p != GetCurrentProcessId() && strcmp(c, "Shell_TrayWnd") && strcmp(c, "Progman") && strcmp(c, "WorkerW") && nothers < 200) others[nothers++] = h;
    return TRUE;
}
static DWORD WINAPI desk_thread(void *d) { SetThreadDesktop((HDESK)d); SetForegroundWindow(make("D", WIN, 0, 0)); pump(1500); return 0; }

/* The other programs: a window that takes the orders above. */
int helper(const char *title) { make(title, WIN, 0, 0); pump(INFINITE / 4); return 0; }

int special(void)
{
    HWND m1, m2, d, x; int h, i;
    static const char *const state[] = {"minimized", "disabled", "hidden", "hung", "destroyed"};
    static const UINT order[] = {MINI, DISABLE, HIDE, HANG, KILL};
    {
        for (h = 0; h < 2; h++) for (i = 0; i < 5; i++)
        {
            char t[100]; wsprintfA(t, "B, A, M2 in turn, A %s, M2 %s", state[i], h ? "hidden" : "destroyed"); begin(t);
            m2 = make("M2", WIN, 0, 0); front(B); front(A); front(m2); see("before");
            PostMessageA(A, order[i], 0, 0); pump(300);
            if (h) ShowWindow(m2, SW_HIDE); else DestroyWindow(m2);
            pump(400); see("after"); if (h) DestroyWindow(m2); finish();
        }
        begin("B, A, M2 in turn, M2 destroyed, then A hides itself"); m2 = make("M2", WIN, 0, 0);
        front(B); front(A); front(m2); DestroyWindow(m2); pump(300); see("first"); PostMessageA(A, HIDE, 0, 0); pump(400); see("then"); finish();
        begin("M1, A, B, M2 in turn, M2 destroyed, then B, then A hide"); m1 = make("M1", WIN, 0, 0); m2 = make("M2", WIN, 0, 0);
        front(m1); front(A); front(B); front(m2); DestroyWindow(m2); pump(300); see("first"); PostMessageA(B, HIDE, 0, 0); pump(400); see("then");
        PostMessageA(A, HIDE, 0, 0); pump(400); see("last"); DestroyWindow(m1); finish();
        begin("M1, its dialog in turn, dialog destroyed"); m1 = make("M1", WIN, 0, 0); d = make("dialog", POP, 0, m1);
        front(A); front(m1); front(d); DestroyWindow(d); pump(300); see("after"); DestroyWindow(m1); finish();
        begin("M1, A, M1's dialog in turn, dialog destroyed"); m1 = make("M1", WIN, 0, 0); d = make("dialog", POP, 0, m1);
        front(m1); front(A); front(d); DestroyWindow(d); pump(300); see("after"); DestroyWindow(m1); finish();
        begin("M1, A, M1's dialog in turn, dialog hidden"); m1 = make("M1", WIN, 0, 0); d = make("dialog", POP, 0, m1);
        front(m1); front(A); front(d); ShowWindow(d, SW_HIDE); pump(300); see("after"); DestroyWindow(m1); finish();
        begin("M1 disabled, its dialog, A, dialog in turn, M1 enabled, dialog destroyed"); m1 = make("M1", WIN, 0, 0); d = make("dialog", POP, 0, m1);
        front(m1); EnableWindow(m1, FALSE); front(d); front(A); front(d); EnableWindow(m1, TRUE); DestroyWindow(d); pump(300); see("after"); DestroyWindow(m1); finish();
        begin("M1, M1's owned window (no popup), destroyed after A"); m1 = make("M1", WIN, 0, 0); d = make("owned", WIN, 0, m1);
        front(m1); front(A); front(d); DestroyWindow(d); pump(300); see("after"); DestroyWindow(m1); finish();
        begin("dialog's owner M1 destroyed with it, A before"); m1 = make("M1", WIN, 0, 0); d = make("dialog", POP, 0, m1);
        front(B); front(A); front(d); DestroyWindow(m1); pump(300); see("after"); finish();
        begin("A, tool window, M2 in turn, M2 destroyed"); x = make("tool", WIN, WS_EX_TOOLWINDOW, 0); m2 = make("M2", WIN, 0, 0);
        front(A); front(x); front(m2); DestroyWindow(m2); pump(300); see("after"); DestroyWindow(x); finish();
        begin("A, no-activate window, M2 in turn, M2 destroyed"); x = make("noactivate", WIN, WS_EX_NOACTIVATE, 0); m2 = make("M2", WIN, 0, 0);
        front(A); front(m2); SetWindowPos(x, m2, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); DestroyWindow(m2); pump(300); see("after"); DestroyWindow(x); finish();
        begin("B, A, M2 in turn, M2 destroyed, a key pressed"); m2 = make("M2", WIN, 0, 0); front(B); front(A); front(m2); DestroyWindow(m2); pump(300);
        keybd_event('5', 0, 0, 0); keybd_event('5', 0, KEYEVENTF_KEYUP, 0); pump(400); see("after"); titles(); finish();
        begin("B, A, M2 in turn, M2 hidden, a key pressed at once"); m2 = make("M2", WIN, 0, 0); front(B); front(A); front(m2); ShowWindow(m2, SW_HIDE);
        keybd_event('5', 0, 0, 0); keybd_event('5', 0, KEYEVENTF_KEYUP, 0); pump(400); see("after"); titles(); DestroyWindow(m2); finish();
        {
            HDESK old = GetThreadDesktop(GetCurrentThreadId()), nd; HANDLE t; int ok;
            begin("B, A, M2 in turn, another desktop shown and left, M2 destroyed"); m2 = make("M2", WIN, 0, 0); front(B); front(A); front(m2);
            nd = CreateDesktopA("nextwin_d", NULL, NULL, 0, GENERIC_ALL, NULL); t = CreateThread(NULL, 0, desk_thread, nd, 0, NULL); pump(300);
            ok = SwitchDesktop(nd); pump(800); ok += SwitchDesktop(old); pump(500); wsprintfA(line + strlen(line), " switches %d;", ok); see("back");
            DestroyWindow(m2); pump(400); see("after"); WaitForSingleObject(t, 5000); CloseHandle(t); CloseDesktop(nd); finish();
        }
        for (h = 0; h < 3; h++)
        {
            char t[80]; wsprintfA(t, "no other program's window visible, M2 %s", h == 0 ? "destroyed" : h == 1 ? "hidden" : "minimized"); begin(t);
            m2 = make("M2", WIN, 0, 0); nothers = 0; EnumWindows(collect, 0); for (i = 0; i < nothers; i++) ShowWindowAsync(others[i], SW_HIDE); pump(500);
            front(m2); see("before"); if (h == 0) DestroyWindow(m2); else ShowWindow(m2, h == 1 ? SW_HIDE : SW_MINIMIZE); pump(500); see("after");
            for (i = 0; i < nothers; i++) ShowWindowAsync(others[i], SW_SHOWNOACTIVATE); if (h) DestroyWindow(m2); finish();
        }
    }
    return failures;
}
