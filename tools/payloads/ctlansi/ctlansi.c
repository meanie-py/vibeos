/* Which procedure a new window gets, and whether that one is given ANSI or wide text, after its
 * class's procedure was changed. The two must belong together: a wide procedure that is given
 * ANSI text reads past its end. Compared with Windows 11 (windows11-32.txt, windows11-64.txt). */
#include <windows.h>
#include <stdio.h>
#include <string.h>

static char lines[60000];
static BOOL print; /* write the lines out, instead of grading them */
static void say(const char *fmt, ...)
{
    char b[500]; va_list v;
    va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0;
    strcat(lines, b); /* and at once, so that a crash shows where it was */
    if (print) { DWORD n; WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), b, strlen(b), &n, NULL); } else OutputDebugStringA(b);
}

static WNDPROC ctl_a, ctl_w; /* the control's own two, from windows of the class as it was */
static WNDPROC next_a, next_w; /* what the test's procedure passes messages on to */
static char got; /* how the name came to the test's procedure */

static char kind(const void *text) { const BYTE *t = text; return t[0] != 'a' ? '?' : t[1] ? 'A' : 'W'; }
static LRESULT CALLBACK own(HWND h, UINT m, WPARAM w, LPARAM l)
{
    if (m == WM_NCCREATE) got = kind(((CREATESTRUCTA *)l)->lpszName);
    if (IsWindowUnicode(h)) return next_w ? CallWindowProcW(next_w, h, m, w, l) : DefWindowProcW(h, m, w, l);
    return next_a ? CallWindowProcA(next_a, h, m, w, l) : DefWindowProcA(h, m, w, l);
}
static const char *name(WNDPROC p)
{
    if (p == own) return "own";
    if (p == ctl_a && p == ctl_w) return "same";
    if (p == ctl_a) return "ctlA";
    if (p == ctl_w) return "ctlW";
    return ((ULONG_PTR)p >> 16 & 0xffff) == 0xffff ? "handle" : "other";
}
static HWND make(const char *class, BOOL wide)
{
    WCHAR cw[40]; CLIENTCREATESTRUCT mdi = { 0 }; DWORD style = strcmp(class, "MDICLIENT") ? WS_POPUP : WS_CHILD;
    static HWND parent; if (!parent) parent = CreateWindowA("static", "p", WS_POPUP, 0, 0, 90, 90, NULL, NULL, NULL, NULL);
    MultiByteToWideChar(CP_ACP, 0, class, -1, cw, 40);
    if (wide) return CreateWindowW(cw, L"abc", style, 0, 0, 50, 50, style == WS_CHILD ? parent : NULL, NULL, GetModuleHandleA(NULL), &mdi);
    return CreateWindowA(class, "abc", style, 0, 0, 50, 50, style == WS_CHILD ? parent : NULL, NULL, GetModuleHandleA(NULL), &mdi);
}
static void windows(const char *class, const char *state)
{
    int wide;
    for (wide = 0; wide < 2; wide++) {
        WCHAR w[20] = L"-"; char a[20] = "-"; HWND h; got = '-';
        h = make(class, wide);
        if (!h) { say("[CTLANSI] %s, %s, made with %c: none\n", class, state, wide ? 'W' : 'A'); continue; }
        say("[CTLANSI] %s, %s, made with %c: %s, A %s, W %s, class A %s W %s, name came as %c", class, state, wide ? 'W' : 'A',
            IsWindowUnicode(h) ? "wide" : "ansi", name((WNDPROC)GetWindowLongPtrA(h, GWLP_WNDPROC)), name((WNDPROC)GetWindowLongPtrW(h, GWLP_WNDPROC)),
            name((WNDPROC)GetClassLongPtrA(h, GCLP_WNDPROC)), name((WNDPROC)GetClassLongPtrW(h, GCLP_WNDPROC)), got);
        SendMessageA(h, WM_GETTEXT, 20, (LPARAM)a); SendMessageW(h, WM_GETTEXT, 20, (LPARAM)w); say(", text '%s' '%ls'", a, w);
        SendMessageA(h, WM_SETTEXT, 0, (LPARAM)"xyz"); SendMessageW(h, WM_GETTEXT, 20, (LPARAM)w); say(" '%ls'", w);
        SendMessageW(h, WM_SETTEXT, 0, (LPARAM)L"uvw"); SendMessageA(h, WM_GETTEXT, 20, (LPARAM)a); say(" '%s'\n", a);
        DestroyWindow(h);
    }
}
static void set(HWND h, BOOL wide, WNDPROC p)
{
    if (wide) SetClassLongPtrW(h, GCLP_WNDPROC, (LONG_PTR)p); else SetClassLongPtrA(h, GCLP_WNDPROC, (LONG_PTR)p);
}
static void class_states(const char *class)
{
    HWND a = make(class, FALSE), w = make(class, TRUE); WNDPROC was_a, was_w, handle;
    if (!a || !w) { say("[CTLANSI] %s: no window\n", class); return; }
    ctl_a = (WNDPROC)GetWindowLongPtrA(a, GWLP_WNDPROC); ctl_w = (WNDPROC)GetWindowLongPtrW(w, GWLP_WNDPROC);
    was_a = (WNDPROC)GetClassLongPtrA(a, GCLP_WNDPROC); was_w = (WNDPROC)GetClassLongPtrW(a, GCLP_WNDPROC);
    say("[CTLANSI] %s: class has %s for A, %s for W\n", class, name(was_a), name(was_w));
    windows(class, "as it was");
    next_a = was_a; next_w = was_w;
    set(a, FALSE, own); windows(class, "own set with A");
    set(a, FALSE, was_a); windows(class, "put back with A");
    set(a, TRUE, own); windows(class, "own set with W");
    set(a, TRUE, was_w); windows(class, "put back with W");
    /* A handle: what the other kind of caller is told about a procedure that isn't its own. */
    set(a, TRUE, own); handle = (WNDPROC)GetClassLongPtrA(a, GCLP_WNDPROC); say("[CTLANSI] %s: own set with W is %s for A\n", class, name(handle));
    set(a, FALSE, handle); windows(class, "that set with A");
    set(a, FALSE, own); handle = (WNDPROC)GetClassLongPtrW(a, GCLP_WNDPROC); say("[CTLANSI] %s: own set with A is %s for W\n", class, name(handle));
    set(a, TRUE, handle); windows(class, "that set with W");
    /* The wrong one of the two, by both callers. */
    set(a, FALSE, was_w); windows(class, "the W one set with A");
    set(a, TRUE, was_a); windows(class, "the A one set with W");
    set(a, TRUE, was_w); DestroyWindow(a); DestroyWindow(w); next_a = next_w = NULL;
}
static void subclassed(const char *class)
{
    int wide, with;
    for (wide = 0; wide < 2; wide++) for (with = 0; with < 2; with++) {
        HWND h = make(class, wide); WCHAR w[20] = L"-"; WNDPROC old; if (!h) continue;
        next_a = (WNDPROC)GetWindowLongPtrA(h, GWLP_WNDPROC); next_w = (WNDPROC)GetWindowLongPtrW(h, GWLP_WNDPROC);
        old = (WNDPROC)(with ? SetWindowLongPtrW(h, GWLP_WNDPROC, (LONG_PTR)own) : SetWindowLongPtrA(h, GWLP_WNDPROC, (LONG_PTR)own));
        say("[CTLANSI] %s made with %c, subclassed with %c: %s", class, wide ? 'W' : 'A', with ? 'W' : 'A', IsWindowUnicode(h) ? "wide" : "ansi");
        SendMessageA(h, WM_SETTEXT, 0, (LPARAM)"xyz"); SendMessageW(h, WM_GETTEXT, 20, (LPARAM)w); say(" '%ls'", w);
        if (with) SetWindowLongPtrW(h, GWLP_WNDPROC, (LONG_PTR)old); else SetWindowLongPtrA(h, GWLP_WNDPROC, (LONG_PTR)old);
        SendMessageW(h, WM_SETTEXT, 0, (LPARAM)L"uvw"); SendMessageW(h, WM_GETTEXT, 20, (LPARAM)w);
        say(", put back: %s '%ls'\n", IsWindowUnicode(h) ? "wide" : "ansi", w); DestroyWindow(h); next_a = next_w = NULL;
    }
}
/* The program's own classes: two with its own procedure, two that borrow a control's. */
static void registered(void)
{
    WNDCLASSA a = { 0 }; WNDCLASSW w = { 0 };
    a.hInstance = w.hInstance = GetModuleHandleA(NULL);
    a.lpfnWndProc = own; a.lpszClassName = "own-a"; RegisterClassA(&a); w.lpfnWndProc = own; w.lpszClassName = L"own-w"; RegisterClassW(&w);
    ctl_a = ctl_w = NULL; windows("own-a", "as it was"); windows("own-w", "as it was");
    GetClassInfoA(NULL, "static", &a); a.hInstance = w.hInstance; a.lpszClassName = "static-a"; a.style &= ~CS_GLOBALCLASS; RegisterClassA(&a);
    GetClassInfoW(NULL, L"static", &w); w.hInstance = a.hInstance; w.lpszClassName = L"static-w"; w.style &= ~CS_GLOBALCLASS; RegisterClassW(&w);
    class_states("static-a"); class_states("static-w");
}
/* An ANSI copy of a message's text: zero bytes must follow it, so that a wide function which is
 * given it by mistake stops there. Three, with its own, make a zero word at either alignment. */
static const char *after; /* the text the message's copy should hold last */
static WNDPROC watched;
static LRESULT CALLBACK watch(HWND h, UINT m, WPARAM w, LPARAM l)
{
    if (after && (m == WM_SETTEXT || m == LB_ADDSTRING || m == LB_FINDSTRING)) {
        const char *t = (const char *)l; int n = strlen(t);
        say(" %s", strcmp(t, after) ? "wrong text" : !t[n + 1] && !t[n + 2] ? "zeros" : "something");
    }
    if (after && m == WM_NCCREATE) { const char *t = ((CREATESTRUCTA *)l)->lpszClass; int n = strlen(t); say(" %s", !t[n + 1] && !t[n + 2] ? "zeros" : "something"); }
    return watched ? CallWindowProcA(watched, h, m, w, l) : DefWindowProcA(h, m, w, l);
}
static void behind_the_text(void)
{
    static const char *const texts[] = { "", "a", "ab", "abc", "abcd", "WndText", "12345678", "123456789012345", "1234567890123456" };
    static const struct { const char *name; UINT m; } messages[] = { { "WM_SETTEXT", WM_SETTEXT }, { "LB_ADDSTRING", LB_ADDSTRING }, { "LB_FINDSTRING", LB_FINDSTRING } };
    WNDCLASSA c = { 0 }; WCHAR w[20]; int i, k; HWND h = make("listbox", TRUE);
    watched = (WNDPROC)SetWindowLongPtrA(h, GWLP_WNDPROC, (LONG_PTR)watch);
    for (k = 0; k < 3; k++) {
        say("[CTLANSI] behind the text of %s:", messages[k].name);
        for (i = 0; i < 9; i++) { MultiByteToWideChar(CP_ACP, 0, texts[i], -1, w, 20); after = texts[i]; SendMessageW(h, messages[k].m, messages[k].m == LB_FINDSTRING ? -1 : 0, (LPARAM)w); }
        after = NULL; say("\n");
    }
    DestroyWindow(h); watched = NULL;
    c.hInstance = GetModuleHandleA(NULL); c.lpfnWndProc = watch; c.lpszClassName = "ctlansi-watch"; RegisterClassA(&c);
    say("[CTLANSI] behind the texts of WM_NCCREATE:"); after = "";
    for (i = 0; i < 9; i++) { MultiByteToWideChar(CP_ACP, 0, texts[i], -1, w, 20); h = CreateWindowW(L"ctlansi-watch", w, WS_POPUP, 0, 0, 9, 9, NULL, NULL, c.hInstance, NULL); DestroyWindow(h); }
    after = NULL; say("\n");
}
/* A program's ANSI procedure that itself calls the wide DefWindowProc (Wine's msg test has one):
 * the title is then the ANSI text of WM_NCCREATE read as wide text, up to those zeros. A window
 * made with CreateWindowA only has to survive: Windows passes the caller's own string there, and
 * its title is whatever follows that. */
static LRESULT CALLBACK pass_on(HWND h, UINT m, WPARAM w, LPARAM l) { return DefWindowProcW(h, m, w, l); }
static void passed_on(void)
{
    static const char *const texts[] = { "", "a", "ab", "abc", "abcd", "Test dialog" };
    WNDCLASSA c = { 0 }; int i, k, n, wide; WCHAR w[60];
    c.hInstance = GetModuleHandleA(NULL); c.lpfnWndProc = pass_on; c.lpszClassName = "ctlansi-pass"; RegisterClassA(&c);
    for (wide = 0; wide < 2; wide++) for (i = 0; i < 6; i++) {
        HWND h; MultiByteToWideChar(CP_ACP, 0, texts[i], -1, w, 60);
        h = wide ? CreateWindowW(L"ctlansi-pass", w, WS_POPUP, 0, 0, 9, 9, NULL, NULL, c.hInstance, NULL)
                 : CreateWindowA("ctlansi-pass", texts[i], WS_POPUP, 0, 0, 9, 9, NULL, NULL, c.hInstance, NULL);
        if (!wide) { SendMessageW(h, WM_SETTEXT, 0, (LPARAM)L"WndText"); DestroyWindow(h); continue; }
        n = InternalGetWindowText(h, w, 60); say("[CTLANSI] '%s' made with W, passed on as wide: %d:", texts[i], n);
        for (k = 0; k < n; k++) say(" %04x", w[k]);
        SendMessageW(h, WM_SETTEXT, 0, (LPARAM)L"WndText"); n = InternalGetWindowText(h, w, 60); say(", then %d:", n);
        for (k = 0; k < n; k++) say(" %04x", w[k]);
        say("\n"); DestroyWindow(h);
    }
}

/* Where ours still differs, and why. A line that comes right has to leave this list. */
static const struct { int bits; const char *start, *why; } known[] = {
    { 0, "scrollbar made with W, subclassed with A", "a scroll bar's procedure is the kernel's; its flag stays wide" },
    { 0, "scrollbar, put back with A, made with A", "the same" },
    { 0, "scrollbar, put back with A, made with W", "the same" },
    { 0, "scrollbar, the W one set with A, made with A", "the same" },
    { 0, "scrollbar, the W one set with A, made with W", "the same" },
    { 32, "static-a, put back with W, made with A", "a wide window with the ANSI procedure: the text is cut, as on 64-bit Windows" },
    { 32, "static-a, put back with W, made with W", "the same" },
    { 32, "static-a, the A one set with W, made with A", "the same" },
    { 32, "static-a, the A one set with W, made with W", "the same" },
};
static BOOL is_known(const char *line)
{
    int i;
    for (i = 0; i < (int)(sizeof known / sizeof *known); i++)
        if ((!known[i].bits || known[i].bits == (int)sizeof(void *) * 8) && !strncmp(line + 10, known[i].start, strlen(known[i].start))) return TRUE;
    return FALSE;
}
/* A line without its texts and without the procedures' names: which procedure a caller is told
 * (the other kind's, or a handle) differs even between 32-bit and 64-bit Windows. */
static void bare(char *to, const char *line)
{
    while (*line) {
        if (!strncmp(line, ", A ", 4) || !strncmp(line, ", W ", 4) || !strncmp(line, ", class A ", 10)) { line++; while (*line && *line != ',') line++; }
        else if (*line == '\'') { line++; while (*line && *line != '\'') line++; if (*line) line++; }
        else *to++ = *line++;
    }
    *to = 0;
}
/* The same flag, and the text whole. Windows garbles it in some cases, which we needn't. */
static BOOL right(const char *g, const char *w)
{
    static char bg[500], bw[500];
    if (!strcmp(g, w) || strstr(w, ": class has ") || strstr(w, " is ")) return TRUE;
    bare(bg, g); bare(bw, w);
    if (strcmp(bg, bw)) return FALSE;
    return strstr(g, "'xyz'") && strstr(g, "'uvw'") && (!strstr(g, "text") || strstr(g, "'abc' 'abc'") || (strstr(g, "'' ''") && strstr(w, "'' ''")));
}
static int grade(const char *home)
{
    static char want[60000]; char p[MAX_PATH + 20], *g = lines, *w = want, *ge, *we; DWORD got_bytes = 0; int n = 0, bad = 0, gaps = 0; HANDLE h;
    sprintf(p, "%s\\windows11-%d.txt", home, (int)sizeof(void *) * 8); h = CreateFileA(p, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    if (h != INVALID_HANDLE_VALUE) { ReadFile(h, want, sizeof want - 1, &got_bytes, NULL); CloseHandle(h); }
    while (*g || *w) {
        BOOL ok, gap; ge = strchr(g, '\n'); we = strchr(w, '\n'); if (ge) *ge = 0; if (we) *we = 0; n++;
        ok = right(g, w); gap = is_known(w); gaps += gap;
        if (ok == gap) {
            bad++; OutputDebugStringA(gap ? "[CTLANSI] RIGHT NOW, take it off the list: " : "[CTLANSI] DIFF got  "); OutputDebugStringA(g);
            OutputDebugStringA("\n[CTLANSI]      want "); OutputDebugStringA(w); OutputDebugStringA("\n");
        }
        g = ge ? ge + 1 : g + strlen(g); w = we ? we + 1 : w + strlen(w);
    }
    sprintf(want, "[CTLANSI] %d-bit: %d lines, %d wrong, %d known gaps, %s\n", (int)sizeof(void *) * 8, n, bad, gaps, bad || !got_bytes ? "FAIL" : "PASS"); OutputDebugStringA(want);
    return bad || !got_bytes;
}
static DWORD WINAPI watchdog(void *unused)
{
    (void)unused; Sleep(90000); OutputDebugStringA("[CTLANSI] stuck\n"); ExitProcess(1);
}
/* ctlansi [print]: grades itself, or prints its lines. The 64-bit one runs the 32-bit one last. */
int main(int argc, char **argv)
{
    static const char *const classes[] = { "static", "button", "edit", "listbox", "combobox", "scrollbar", "ComboLBox", "MDICLIENT", "#32770" };
    char home[MAX_PATH], other[MAX_PATH + 20]; DWORD n = 1; int i, bad;
    print = argc > 1 && !strcmp(argv[1], "print"); CloseHandle(CreateThread(NULL, 0, watchdog, NULL, 0, NULL));
    for (i = 0; i < 9; i++) { subclassed(classes[i]); class_states(classes[i]); }
    registered(); behind_the_text(); passed_on();
    if (print) return 0;
    GetWindowsDirectoryA(home, MAX_PATH); strcpy(home + 3, "ctlansi"); bad = grade(home);
    if (sizeof(void *) == 8) {
        STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi;
        sprintf(other, "%s\\ctlansi32.exe", home);
        if (CreateProcessA(other, NULL, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) { WaitForSingleObject(pi.hProcess, 100000); GetExitCodeProcess(pi.hProcess, &n); sprintf(other, "[CTLANSI] 32-bit exit %lx\n", n); OutputDebugStringA(other); }
        else OutputDebugStringA("[CTLANSI] no 32-bit program\n");
        sprintf(other, "[CTLANSI] done %s\n", bad || n ? "FAIL" : "PASS"); OutputDebugStringA(other);
    }
    return bad;
}
