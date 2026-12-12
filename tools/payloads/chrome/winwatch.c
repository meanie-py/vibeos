/* winwatch: run a GUI command, watch its top-level windows, and grade the first that matches.
 * Usage: winwatch <secs> <title substring> <command line...>
 *
 * Rung 3 of the Chrome ladder: a normal Chrome window (--no-sandbox --disable-gpu). A windowed
 * browser never exits, so the sweep cannot simply wait for it. This starts the command, prints
 * every visible top-level window its process creates and each later title change, and when a
 * title contains <title substring> waits for painting to settle, then samples the window's pixels
 * off the screen. The page sets its own title from script, so a matching title means the
 * renderer ran V8 and the browser displayed the result. The pixel count says the window was
 * actually drawn (a window that never paints shows one or two colours). Then it ends the
 * command: Chrome's children exit when the browser's pipes close, and the sweep's `timeout`
 * line kills any that do not.
 *
 * Prints "[WINWATCH] PASS ..." or "[WINWATCH] FAIL ..." and exits 0 or 1. */
#include <windows.h>
#include <stdio.h>
#include <string.h>

static void say(const char *fmt, ...)
{
    char b[600];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(b, sizeof b, fmt, ap);
    va_end(ap);
    printf("[WINWATCH] %s\n", b);
    fflush(stdout);
}

#define MAXW 64
static struct {
    HWND h;
    char title[256];
} seen[MAXW];
static int nseen;
static DWORD child_pid;
static HWND match;
static const char *want;

static BOOL CALLBACK each(HWND h, LPARAM unused)
{
    DWORD pid = 0;
    char title[256] = "", cls[128] = "";
    int i;
    (void)unused;
    GetWindowThreadProcessId(h, &pid);
    if (pid != child_pid || !IsWindowVisible(h))
        return TRUE;
    GetWindowTextA(h, title, sizeof title);
    for (i = 0; i < nseen && seen[i].h != h; i++)
        ;
    if (i == nseen) {
        RECT r;
        if (nseen == MAXW)
            return TRUE;
        seen[nseen].h = h;
        seen[nseen].title[0] = 0;
        nseen++;
        GetClassNameA(h, cls, sizeof cls);
        GetWindowRect(h, &r);
        say("window %p class \"%s\" at (%ld,%ld) %ldx%ld", (void *)h, cls, r.left, r.top,
            r.right - r.left, r.bottom - r.top);
    }
    if (strcmp(seen[i].title, title)) {
        strcpy(seen[i].title, title);
        say("window %p title \"%s\"", (void *)h, title);
    }
    if (!match && strstr(title, want))
        match = h;
    return TRUE;
}

/* Distinct colours in the window's on-screen client area, bucketed to 4 bits per channel so
 * dithering does not count; and the share of the most common one. */
static void pixels(HWND h, int *distinct, int *top_pct, int *w, int *hgt)
{
    static unsigned char hit[4096];
    static unsigned counts[4096];
    RECT r;
    HDC screen, mem;
    HBITMAP bmp;
    BITMAPINFO bi;
    unsigned *px;
    int x, n, most = 0;
    POINT o = {0, 0};
    /* Windows answers GetClientRect for another process's window; if ours does not, say so
     * (that is a win32k gap of its own) and sample the window rectangle instead. */
    if (GetClientRect(h, &r) && ClientToScreen(h, &o)) {
        *w = r.right;
        *hgt = r.bottom;
    } else {
        say("GetClientRect/ClientToScreen failed: %lu; sampling the window rectangle",
            GetLastError());
        if (!GetWindowRect(h, &r)) {
            say("GetWindowRect failed: %lu", GetLastError());
            *w = *hgt = *distinct = *top_pct = 0;
            return;
        }
        o.x = r.left;
        o.y = r.top;
        *w = r.right - r.left;
        *hgt = r.bottom - r.top;
    }
    *distinct = *top_pct = 0;
    if (*w <= 0 || *hgt <= 0)
        return;
    screen = GetDC(NULL);
    mem = CreateCompatibleDC(screen);
    memset(&bi, 0, sizeof bi);
    bi.bmiHeader.biSize = sizeof bi.bmiHeader;
    bi.bmiHeader.biWidth = *w;
    bi.bmiHeader.biHeight = -*hgt;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, (void **)&px, NULL, 0);
    if (!bmp) {
        say("CreateDIBSection failed: %lu", GetLastError());
        DeleteDC(mem);
        ReleaseDC(NULL, screen);
        return;
    }
    SelectObject(mem, bmp);
    if (!BitBlt(mem, 0, 0, *w, *hgt, screen, o.x, o.y, SRCCOPY))
        say("BitBlt failed: %lu", GetLastError());
    GdiFlush();
    memset(hit, 0, sizeof hit);
    memset(counts, 0, sizeof counts);
    n = *w * *hgt;
    for (x = 0; x < n; x++) {
        unsigned c = px[x];
        unsigned k = ((c >> 12) & 0xF00) | ((c >> 8) & 0xF0) | ((c >> 4) & 0xF);
        if (!hit[k]) {
            hit[k] = 1;
            ++*distinct;
        }
        if (++counts[k] > (unsigned)most)
            most = (int)counts[k];
    }
    *top_pct = (int)((long long)most * 100 / n);
    /* The picture itself, over serial: 4x4 blocks averaged, one RGB332 byte each, a hex row per
     * line. tools/payloads/chrome/winshot.py turns the lines back into a PNG. Neither the
     * boot's C: volume nor its screen survives a smoke run, and this costs ~50 KB of serial. */
    {
        int bw = *w / 4, bh = *hgt / 4, bx, by;
        static char line[2 * 512 + 1];
        printf("[WINWATCH-IMG] %d %d\n", bw, bh);
        for (by = 0; by < bh && bw <= 512; by++) {
            for (bx = 0; bx < bw; bx++) {
                unsigned r = 0, g = 0, b = 0, dx, dy;
                for (dy = 0; dy < 4; dy++)
                    for (dx = 0; dx < 4; dx++) {
                        unsigned c = px[(by * 4 + dy) * *w + bx * 4 + dx];
                        r += (c >> 16) & 0xff;
                        g += (c >> 8) & 0xff;
                        b += c & 0xff;
                    }
                r /= 16;
                g /= 16;
                b /= 16;
                sprintf(line + 2 * bx, "%02x", (r & 0xe0) | ((g >> 3) & 0x1c) | (b >> 6));
            }
            printf("[WINWATCH-IMG] %d %s\n", by, line);
        }
        fflush(stdout);
    }
    DeleteObject(bmp);
    DeleteDC(mem);
    ReleaseDC(NULL, screen);
}

int main(int argc, char **argv)
{
    STARTUPINFOA si;
    PROCESS_INFORMATION pi;
    char *cmd = GetCommandLineA(), *p;
    int secs, i, distinct = 0, top = 0, w = 0, h = 0;
    DWORD start, matched_at = 0;
    if (argc < 4) {
        fprintf(stderr, "usage: winwatch <secs> <title substring> <command line...>\n");
        return 2;
    }
    secs = atoi(argv[1]);
    want = argv[2];
    /* The command line after our first three tokens, verbatim (quotes kept). */
    p = cmd;
    for (i = 0; i < 3; i++) {
        int q = 0;
        while (*p == ' ' || *p == '\t')
            p++;
        while (*p && (q || (*p != ' ' && *p != '\t'))) {
            if (*p == '"')
                q = !q;
            p++;
        }
    }
    while (*p == ' ' || *p == '\t')
        p++;
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    si.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW;
    si.wShowWindow = SW_SHOWNORMAL;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    si.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
    si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    if (!CreateProcessA(NULL, p, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) {
        say("FAIL CreateProcess error %lu: %s", GetLastError(), p);
        return 1;
    }
    child_pid = pi.dwProcessId;
    say("started pid %lu, waiting up to %d s for a window titled *%s*", child_pid, secs, want);
    start = GetTickCount();
    for (;;) {
        DWORD now = GetTickCount(), code;
        EnumWindows(each, 0);
        if (match && !matched_at) {
            matched_at = now;
            say("matched after %lu s; letting it paint", (now - start) / 1000);
        }
        /* Painting settles some seconds after the title changes under TCG. */
        if (matched_at && now - matched_at >= 15000)
            break;
        if (WaitForSingleObject(pi.hProcess, 0) == WAIT_OBJECT_0) {
            GetExitCodeProcess(pi.hProcess, &code);
            say("FAIL the command exited first, code 0x%lx", code);
            return 1;
        }
        if (now - start >= (DWORD)secs * 1000) {
            say("FAIL no window titled *%s* within %d s (%d window(s) seen)", want, secs, nseen);
            TerminateProcess(pi.hProcess, 1);
            return 1;
        }
        Sleep(2000);
    }
    pixels(match, &distinct, &top, &w, &h);
    say("client %dx%d: %d distinct colours, the commonest covers %d%%", w, h, distinct, top);
    TerminateProcess(pi.hProcess, 0);
    /* Text on a page needs more than a background and an outline. */
    if (distinct < 8 || top > 98) {
        say("FAIL window titled \"%s\" did not paint", want);
        return 1;
    }
    say("PASS a window titled *%s* painted", want);
    return 0;
}
