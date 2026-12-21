/*
 * con32 — WoW64: a 32-bit process can own and use a console.
 *
 * Every console call is a CSR message to consrv in the 64-bit csrss, and the message
 * layouts differ by pointer width, so wow64 widens each request and narrows each reply by
 * its generated layout row (wow64-rust csr_layout.rs / csr_marshal.rs). This probe drives
 * the paths a console program needs, checking each answer against what it wrote rather
 * than trusting a TRUE return:
 *   AllocConsole        the connect message's CONSRV_API_CONNECTINFO (handles back out)
 *   mode get/set        a plain handle-carrying body
 *   WriteConsole        both the in-message static buffer and a capture buffer (> 80 bytes)
 *   read back           ReadConsoleOutputCharacter must return exactly what was written
 *   title set/get       a capture buffer in each direction
 *
 * Output: "[CON32] <check> ok|FAIL ..." lines, then
 *         "[CON32] done PASS ok=N" or "[CON32] done FAIL ok=N of M".
 */
#include <windows.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[CON32] " __VA_ARGS__)

static int ok, total;

static void check(int cond, const char *what, unsigned long detail)
{
    total++;
    if (cond)
        ok++;
    SAY("%s %s (%lu)\n", what, cond ? "ok" : "FAIL", detail);
}

/* Write `s` at the cursor and read the same cells back. */
static void write_and_read_back(HANDLE out, const char *what, const char *s)
{
    CONSOLE_SCREEN_BUFFER_INFO csbi;
    char back[512];
    DWORD n = 0, got = 0, len = (DWORD)strlen(s);
    BOOL w;

    if (!GetConsoleScreenBufferInfo(out, &csbi)) {
        check(0, what, GetLastError());
        return;
    }
    w = WriteConsoleA(out, s, len, &n, NULL);
    check(w && n == len, what, w ? n : GetLastError());
    memset(back, 0, sizeof(back));
    w = ReadConsoleOutputCharacterA(out, back, len, csbi.dwCursorPosition, &got);
    check(w && got == len && memcmp(back, s, len) == 0, "  read back", w ? got : GetLastError());
}

int main(void)
{
    char big[201], title[64];
    CONSOLE_SCREEN_BUFFER_INFO csbi;
    HANDLE out, in;
    DWORD mode = 0, mode2 = 0;
    BOOL r;
    int i;

    SAY("start pid=%lu\n", GetCurrentProcessId());

    r = AllocConsole();
    check(r, "AllocConsole", r ? 0 : GetLastError());
    if (!r) {
        SAY("done FAIL ok=%d of %d\n", ok, total);
        return 1;
    }
    check(GetConsoleWindow() != NULL, "GetConsoleWindow", (unsigned long)(ULONG_PTR)GetConsoleWindow());

    out = GetStdHandle(STD_OUTPUT_HANDLE);
    in = GetStdHandle(STD_INPUT_HANDLE);
    check(out != INVALID_HANDLE_VALUE && out != NULL, "stdout handle", (unsigned long)(ULONG_PTR)out);
    check(in != INVALID_HANDLE_VALUE && in != NULL, "stdin handle", (unsigned long)(ULONG_PTR)in);

    r = GetConsoleMode(in, &mode);
    check(r, "GetConsoleMode", r ? mode : GetLastError());
    r = SetConsoleMode(in, mode & ~ENABLE_ECHO_INPUT & ~ENABLE_LINE_INPUT);
    check(r, "SetConsoleMode", r ? 0 : GetLastError());
    r = GetConsoleMode(in, &mode2);
    check(r && mode2 == (mode & ~ENABLE_ECHO_INPUT & ~ENABLE_LINE_INPUT), "  mode round trip", mode2);
    SetConsoleMode(in, mode);

    r = GetConsoleScreenBufferInfo(out, &csbi);
    check(r && csbi.dwSize.X > 0 && csbi.dwSize.Y > 0, "GetConsoleScreenBufferInfo",
          r ? (unsigned long)csbi.dwSize.X << 16 | (unsigned short)csbi.dwSize.Y : GetLastError());

    check(GetConsoleCP() != 0, "GetConsoleCP", GetConsoleCP());
    check(GetConsoleOutputCP() != 0, "GetConsoleOutputCP", GetConsoleOutputCP());

    write_and_read_back(out, "WriteConsole static", "con32 says hello");
    for (i = 0; i < 200; i++)
        big[i] = (char)('A' + i % 26);
    big[200] = 0;
    write_and_read_back(out, "WriteConsole capture", big);

    r = SetConsoleTitleA("con32 WoW64 console probe");
    check(r, "SetConsoleTitle", r ? 0 : GetLastError());
    memset(title, 0, sizeof(title));
    i = (int)GetConsoleTitleA(title, sizeof(title));
    check(i > 0 && strcmp(title, "con32 WoW64 console probe") == 0, "  title round trip", (unsigned long)i);

    r = FreeConsole();
    check(r, "FreeConsole", r ? 0 : GetLastError());

    if (ok == total)
        SAY("done PASS ok=%d\n", ok);
    else
        SAY("done FAIL ok=%d of %d\n", ok, total);
    return ok == total ? 0 : 1;
}
