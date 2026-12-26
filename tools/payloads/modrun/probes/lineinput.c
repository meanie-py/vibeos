/* modrun probe: lines typed into a console that reads them itself (ENABLE_LINE_INPUT), as for
 * `set /p` and getchar. The keys are put into the input buffer; no keyboard is needed. */
#include <windows.h>
#include <stdio.h>

static HANDLE in, out;

struct reading {
    WCHAR text[400];
    DWORD want, got;
    BOOL ok;
};

static DWORD WINAPI reader(void *arg)
{
    struct reading *r = arg;
    r->ok = ReadConsoleW(in, r->text, r->want, &r->got, NULL);
    return 0;
}

static void show(const char *what, struct reading *r)
{
    HANDLE thread = CreateThread(NULL, 0, reader, r, 0, NULL);
    DWORD i;
    if (WaitForSingleObject(thread, 5000) != WAIT_OBJECT_0) {
        printf("%s: no line after 5 seconds\nprobe done\n", what);
        ExitProcess(1);
    }
    CloseHandle(thread);
    printf("%s: %d '", what, r->ok);
    for (i = 0; i < r->got; i++)
        printf(r->text[i] >= ' ' ? "%c" : "<%d>", r->text[i]);
    puts("'");
}

/* the count and the last four characters */
static void long_part(const char *what, struct reading *r)
{
    HANDLE thread = CreateThread(NULL, 0, reader, r, 0, NULL);
    DWORD i;
    if (WaitForSingleObject(thread, 5000) != WAIT_OBJECT_0) {
        printf("%s: no line after 5 seconds\nprobe done\n", what);
        ExitProcess(1);
    }
    CloseHandle(thread);
    printf("%s: %d, %lu characters, end '", what, r->ok, r->got);
    for (i = r->got > 4 ? r->got - 4 : 0; i < r->got; i++)
        printf(r->text[i] >= ' ' ? "%c" : "<%d>", r->text[i]);
    puts("'");
}

static void key(WORD vk, WCHAR c, DWORD state)
{
    INPUT_RECORD r[2] = { { 0 } };
    DWORD written;
    r[0].EventType = KEY_EVENT;
    r[0].Event.KeyEvent.bKeyDown = TRUE;
    r[0].Event.KeyEvent.wRepeatCount = 1;
    r[0].Event.KeyEvent.wVirtualKeyCode = vk;
    r[0].Event.KeyEvent.uChar.UnicodeChar = c;
    r[0].Event.KeyEvent.dwControlKeyState = state;
    r[1] = r[0];
    r[1].Event.KeyEvent.bKeyDown = FALSE;
    WriteConsoleInputW(in, r, 2, &written);
}

static void type(const char *text)
{
    for (; *text; text++)
        key((WORD)(*text >= 'a' && *text <= 'z' ? *text - 'a' + 'A' : 0), (WCHAR)*text, 0);
}

static void line(const char *what)
{
    struct reading r = { { 0 }, 400 };
    key(VK_RETURN, '\r', 0);
    show(what, &r);
}

int main(void)
{
    const DWORD mode = ENABLE_PROCESSED_INPUT | ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT |
                       ENABLE_INSERT_MODE | ENABLE_EXTENDED_FLAGS;
    struct reading part = { { 0 }, 3 };
    CONSOLE_SCREEN_BUFFER_INFO info;
    COORD start = { 0, 0 };
    WCHAR echo[8] = { 0 };
    DWORD got = 0;

    setvbuf(stdout, NULL, _IONBF, 0);
    FreeConsole();
    AllocConsole();
    in = CreateFileW(L"CONIN$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                     OPEN_EXISTING, 0, NULL);
    out = CreateFileW(L"CONOUT$", GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                      OPEN_EXISTING, 0, NULL);
    printf("mode: %d\n", SetConsoleMode(in, mode));
    FlushConsoleInputBuffer(in);

    type("hello");
    line("letters");
    GetConsoleScreenBufferInfo(out, &info);
    ReadConsoleOutputCharacterW(out, echo, 5, start, &got);
    printf("echo: '%ls', cursor %d,%d\n", echo, info.dwCursorPosition.X, info.dwCursorPosition.Y);

    line("only Enter");
    type("abx");
    key(VK_BACK, '\b', 0);
    type("c");
    line("backspace");
    type("ac");
    key(VK_LEFT, 0, ENHANCED_KEY);
    type("b");
    line("insert");
    type("bc");
    key(VK_HOME, 0, ENHANCED_KEY);
    type("a");
    key(VK_DELETE, 0, ENHANCED_KEY);
    line("home and delete");
    type("gone");
    key(VK_ESCAPE, 27, 0);
    type("kept");
    line("escape");

    type("abcde");
    key(VK_RETURN, '\r', 0);
    show("first part", &part);
    show("second part", &part);
    show("third part", &part);

    /* longer than the 256 characters a console sets aside, and read in two parts */
    {
        static struct reading half = { { 0 }, 200 };
        int i;
        for (i = 0; i < 300; i++)
            type("x");
        type("yz");
        key(VK_RETURN, '\r', 0);
        long_part("long line, first part", &half);
        long_part("long line, second part", &half);
        FlushConsoleInputBuffer(in);
    }
    type("a");
    key('A', 1, LEFT_CTRL_PRESSED);
    type("b");
    line("Ctrl+A");

    SetConsoleMode(in, mode & ~ENABLE_ECHO_INPUT);
    GetConsoleScreenBufferInfo(out, &info);
    start = info.dwCursorPosition;
    type("hidden");
    line("no echo");
    GetConsoleScreenBufferInfo(out, &info);
    ReadConsoleOutputCharacterW(out, echo, 6, start, &got);
    printf("cursor moved by %d,%d, text '%ls'\n", info.dwCursorPosition.X - start.X,
           info.dwCursorPosition.Y - start.Y, echo);

    SetConsoleMode(in, mode & ~(ENABLE_ECHO_INPUT | ENABLE_LINE_INPUT));
    type("raw");
    show("without lines", &part);
    puts("probe done");
    return 0;
}
