/* Which window becomes active when the active one is destroyed, hidden or minimized.
 * M1, M2: windows of this thread. T: of another thread of this process. A, B: of two other programs. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "expected.h"
ULONG __cdecl DbgPrint(const char *format, ...);
static void say(const char *t)
{
    DWORD n; HANDLE o = GetStdHandle(STD_OUTPUT_HANDLE);
    if (o && o != INVALID_HANDLE_VALUE) { WriteFile(o, t, strlen(t), &n, NULL); WriteFile(o, "\r\n", 2, &n, NULL); }
    DbgPrint("[NEXTWIN] %s\n", t);
}
static void pump(DWORD ms)
{
    MSG m; DWORD end = GetTickCount() + ms;
    for (;;) { int left = (int)(end - GetTickCount()); while (PeekMessageA(&m, 0, 0, 0, PM_REMOVE)) DispatchMessageA(&m);
        if (left <= 0) return; MsgWaitForMultipleObjects(0, NULL, FALSE, left, QS_ALLINPUT); }
}
static HWND make(const char *title, DWORD ex, HWND owner)
{
    WNDCLASSA wc = {0}; HWND h;
    wc.lpfnWndProc = DefWindowProcA; wc.lpszClassName = "nextwin"; wc.hInstance = GetModuleHandleA(NULL); RegisterClassA(&wc);
    h = CreateWindowExA(ex, "nextwin", title, WS_OVERLAPPEDWINDOW, 200, 200, 200, 200, owner, 0, 0, 0);
    ShowWindow(h, SW_SHOWNOACTIVATE); return h;
}
static HWND find(const char *t) { HWND h; int i; for (i = 0; i < 100 && !(h = FindWindowA("nextwin", t)); i++) pump(50); return h; }
static HANDLE start(const char *t)
{
    char self[MAX_PATH], cmd[MAX_PATH + 20]; STARTUPINFOA si = {sizeof(si)}; PROCESS_INFORMATION pi;
    GetModuleFileNameA(NULL, self, MAX_PATH); wsprintfA(cmd, "\"%s\" %s", self, t);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, FALSE, DETACHED_PROCESS, NULL, NULL, &si, &pi)) return 0;
    CloseHandle(pi.hThread); return pi.hProcess;
}
static DWORD WINAPI thread(void *p) { make("T", 0, 0); pump(INFINITE / 4); return 0; }
static void name(HWND h, char *b)
{
    char c[40];
    if (!h) { strcpy(b, "none"); return; }
    GetClassNameA(h, c, 40);
    if (!strcmp(c, "nextwin")) GetWindowTextA(h, b, 40); else strcpy(b, c);
}
/* Windows refuses to change the front window once another program has had the user's attention; a
 * press of ALT lifts that. Only done when refused, so a normal run sends no key. */
void to_front(HWND hwnd)
{
    SetForegroundWindow(hwnd); pump(150);
    if (GetForegroundWindow() == hwnd) return;
    keybd_event(VK_MENU, 0, 0, 0); SetForegroundWindow(hwnd); keybd_event(VK_MENU, 0, KEYEVENTF_KEYUP, 0); pump(150);
}
int special(void);
int helper(const char *title);
static HWND W[5]; /* M1, M2, T, A, B */
static int lines, failures;
/* stack: from the top down. history: activated in this order, the last is the one that goes. */
static int at(char c) { return c == '1' ? 0 : c == '2' ? 1 : c == 'T' ? 2 : c == 'A' ? 3 : 4; }
static void go(HWND hwnd, const char *how)
{
    if (!strcmp(how, "destroy")) DestroyWindow(hwnd);
    else ShowWindow(hwnd, !strcmp(how, "hide") ? SW_HIDE : SW_MINIMIZE);
}
static void result(char *line, int ok) { lines++; if (!ok) failures++; strcat(line, ok ? " ok" : " FAIL"); say(line); }

/* stack: from the top down. history: activated in this order, the last is the one that goes. */
/* False: some other window had come to the front before the case began, so nothing was tried. */
static int test(int n)
{
    const char *stack = cases[n].stack, *history = cases[n].history, *p;
    char line[300], front[40], active[40], later[40];
    HWND last = 0, above = HWND_TOP;
    HANDLE t = 0;
    DWORD id = 0;

    W[0] = strchr(stack, '1') ? make("M1", 0, 0) : 0;
    W[1] = make("M2", 0, 0);
    W[2] = 0;
    if (strchr(stack, 'T')) { t = CreateThread(NULL, 0, thread, NULL, 0, &id); W[2] = find("T"); }
    for (p = history; *p; p++) { last = W[at(*p)]; to_front(last); }
    for (p = stack; *p; p++)
    {
        SetWindowPos(W[at(*p)], above, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        above = W[at(*p)];
    }
    pump(150);
    name(GetForegroundWindow(), front);
    if (strcmp(front, "M2"))
    {
        wsprintfA(line, "stack %s, active in turn %s: %s came to the front, again", stack, history, front); say(line);
        goto done;
    }
    wsprintfA(line, "stack %s, active in turn %s, front %s, %s: ", stack, history, front, cases[n].how);
    go(last, cases[n].how);
    name(GetActiveWindow(), active);
    pump(250);
    name(GetForegroundWindow(), later);
    wsprintfA(line + strlen(line), "active %s, front %s, want %s, %s:", active, later, cases[n].active, cases[n].front);
    result(line, !strcmp(active, cases[n].active) && !strcmp(later, cases[n].front));
done:
    if (W[0]) DestroyWindow(W[0]);
    if (IsWindow(W[1])) DestroyWindow(W[1]);
    if (t) { PostThreadMessageA(id, WM_QUIT, 0, 0); TerminateThread(t, 0); CloseHandle(t); }
    pump(100);
    return !strcmp(front, "M2");
}

/* The active window of a program that is not in front stays active when it is hidden or minimized,
 * without the focus. When it is destroyed, the topmost window becomes active, A not counted, if it is
 * of the same thread; else none.
 * order: M1, M2, M3, T and B from the top down. history: activated in this order, before A.
 * ex1: M1's extended style, or 1 for a disabled M1. */
static const struct { const char *how, *order, *history; DWORD ex1; const char *active, *focus; } back[] = {
    {"destroy", "2", "2", 0, "none", "none"}, {"hide", "2", "2", 0, "M2", "none"}, {"minimize", "2", "2", 0, "M2", "none"},
    {"hide", "21", "2", 0, "M2", "none"}, {"minimize", "21", "2", 0, "M2", "none"},
    {"destroy", "213", "2", 0, "M1", "M1"}, {"destroy", "213", "132", 0, "M1", "M1"}, {"destroy", "231", "312", 0, "M3", "M3"},
    {"destroy", "12", "2", 0, "M1", "M1"}, {"destroy", "12", "12", 0, "M1", "M1"},
    {"destroy", "123", "2", 0, "M1", "M1"}, {"destroy", "123", "312", 0, "M1", "M1"},
    {"destroy", "2B1", "12", 0, "none", "none"}, {"destroy", "2T", "T2", 0, "none", "none"}, {"destroy", "2T1", "1T2", 0, "none", "none"},
    {"destroy", "213", "2", WS_EX_TOOLWINDOW, "M3", "M3"}, {"destroy", "21", "2", WS_EX_TOOLWINDOW, "none", "none"},
    {"destroy", "213", "2", WS_EX_NOACTIVATE, "M3", "M3"}, {"destroy", "213", "2", 1, "M3", "M3"},
};
static void behind(int n)
{
    const char *p; char line[300], active[40], focus[40], front[40];
    HWND m3 = strchr(back[n].order, '3') ? make("M3", 0, 0) : 0, above = HWND_TOP;
    HANDLE t = 0; DWORD id = 0; int tries;

    W[0] = strchr(back[n].order, '1') ? make("M1", back[n].ex1 == 1 ? 0 : back[n].ex1, 0) : 0;
    if (back[n].ex1 == 1) EnableWindow(W[0], FALSE);
    W[1] = make("M2", 0, 0);
    if (strchr(back[n].order, 'T')) { t = CreateThread(NULL, 0, thread, NULL, 0, &id); W[2] = find("T"); }
    for (tries = 0; tries < 10; tries++)
    {
        for (p = back[n].history; *p; p++) to_front(*p == '3' ? m3 : W[at(*p)]);
        to_front(W[3]);
        if (GetForegroundWindow() == W[3]) break;
        pump(1000);
    }
    for (p = back[n].order; *p; p++)
    {
        HWND h = *p == '3' ? m3 : W[at(*p)];
        SetWindowPos(h, above, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        above = h;
    }
    pump(150);
    SetActiveWindow(W[1]);
    go(W[1], back[n].how);
    name(GetActiveWindow(), active);
    name(GetFocus(), focus);
    pump(200);
    name(GetForegroundWindow(), front);
    wsprintfA(line, "behind A, order %s, active in turn %s, style %lx, %s: active %s, focus %s, front %s:", back[n].order, back[n].history, back[n].ex1, back[n].how, active, focus, front);
    result(line, !strcmp(active, back[n].active) && !strcmp(focus, back[n].focus) && !strcmp(front, "A"));
    if (W[0]) DestroyWindow(W[0]);
    if (IsWindow(W[1])) DestroyWindow(W[1]);
    if (m3) DestroyWindow(m3);
    if (t) { PostThreadMessageA(id, WM_QUIT, 0, 0); TerminateThread(t, 0); CloseHandle(t); }
    pump(100);
}

int main(int argc, char **argv)
{
    HANDLE a, b;
    char line[80];
    HWND last;
    int i, tries, quiet;

    if (argc > 1) return helper(argv[1]);
    FreeConsole();
    /* Until nothing new has come to the front for ten seconds: programs still start with the desktop. */
    for (quiet = 0, last = 0; quiet < 10; quiet++) { HWND now = GetForegroundWindow(); if (now != last) quiet = 0; last = now; pump(1000); }
    a = start("A"); b = start("B");
    W[3] = find("A"); W[4] = find("B");
    pump(500);
    wsprintfA(line, "start A=%d B=%d", W[3] != 0, W[4] != 0); say(line);
    for (i = 0; i < (int)(sizeof(back) / sizeof(back[0])); i++) behind(i);
    for (i = 0; i < (int)(sizeof(cases) / sizeof(cases[0])); i++)
    {
        for (tries = 0; tries < 10 && !test(i); tries++) pump(1000);
        if (tries == 10) { wsprintfA(line, "case %d could not be set up:", i); result(line, 0); }
    }
    TerminateProcess(a, 0); TerminateProcess(b, 0); WaitForSingleObject(a, 5000); WaitForSingleObject(b, 5000);
    failures += special();
    wsprintfA(line, "done VERDICT=%s (%d failed)", failures ? "FAIL" : "PASS", failures); say(line);
    return 0;
}
