/*
 * moveddll - WoW64: a 32-bit gdi32 or user32 works when it can't have its preferred address.
 *
 * Both DLLs call into the 64-bit host through their own Wow64Transition pointer. The host sets it
 * when the DLL is mapped, and the 32-bit loader relocates a DLL that was mapped elsewhere after
 * that. Each case is a process of its own, because a DLL can't be moved once it is loaded:
 *
 *   where <dll>          loads it and returns its address (in 64 KB units)
 *   move <dll> <where>   reserves that address first, loads the DLL, checks that it is elsewhere,
 *                        and makes calls that reach the kernel through it
 *
 * So the program imports neither. "both" occupies the two addresses together.
 *
 * Output: "[MOVEDDLL] <case>: ..." lines, then "[MOVEDDLL] done VERDICT=PASS|FAIL".
 */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);

static void say(const char *format, ...)
{
    char line[400];
    va_list args;
    va_start(args, format);
    _vsnprintf(line, sizeof(line) - 1, format, args);
    va_end(args);
    line[sizeof(line) - 1] = 0;
    DbgPrint("[MOVEDDLL] %s\n", line);
    printf("[MOVEDDLL] %s\n", line);
    fflush(stdout);
}

static int failed;

static void check(int good, const char *what, unsigned long detail)
{
    if (!good)
        failed++;
    say("  %s %s (0x%lx)", good ? "ok  " : "FAIL", what, detail);
}

#define GET(module, name) __typeof__(&name) p##name = (__typeof__(&name))(void *)GetProcAddress(module, #name)

static void use_gdi32(HMODULE gdi32)
{
    GET(gdi32, CreateCompatibleDC);
    GET(gdi32, CreateBitmap);
    GET(gdi32, CreateSolidBrush);
    GET(gdi32, SelectObject);
    GET(gdi32, PatBlt);
    GET(gdi32, GetPixel);
    GET(gdi32, DeleteObject);
    GET(gdi32, DeleteDC);
    HDC dc = pCreateCompatibleDC(NULL);
    HBITMAP bitmap = pCreateBitmap(16, 16, 1, 32, NULL);
    HBRUSH brush = pCreateSolidBrush(RGB(0x12, 0x34, 0x56));
    COLORREF color;

    check(dc && bitmap && brush, "gdi32: a DC, a bitmap and a brush", GetLastError());
    pSelectObject(dc, bitmap);
    pSelectObject(dc, brush);
    check(pPatBlt(dc, 0, 0, 16, 16, PATCOPY), "gdi32: PatBlt", GetLastError());
    color = pGetPixel(dc, 7, 7);
    check(color == RGB(0x12, 0x34, 0x56), "gdi32: GetPixel reads the brush's color", color);
    check(pDeleteDC(dc) && pDeleteObject(bitmap) && pDeleteObject(brush), "gdi32: deleted", GetLastError());
}

static LRESULT(WINAPI *def_window_proc)(HWND, UINT, WPARAM, LPARAM);

static LRESULT CALLBACK window_proc(HWND window, UINT message, WPARAM wparam, LPARAM lparam)
{
    if (message == WM_APP)
        return wparam * 2 + lparam;
    return def_window_proc(window, message, wparam, lparam);
}

static void use_user32(HMODULE user32)
{
    GET(user32, RegisterClassA);
    GET(user32, CreateWindowExA);
    GET(user32, SetWindowTextA);
    GET(user32, GetWindowTextA);
    GET(user32, SendMessageA);
    GET(user32, DestroyWindow);
    GET(user32, IsWindow);
    WNDCLASSA class = {0};
    char text[40] = "";
    HWND window;
    LRESULT answer;

    def_window_proc = (void *)GetProcAddress(user32, "DefWindowProcA");
    class.lpfnWndProc = window_proc;
    class.hInstance = GetModuleHandleA(NULL);
    class.lpszClassName = "moveddll";
    check(pRegisterClassA(&class) != 0, "user32: RegisterClass", GetLastError());
    window = pCreateWindowExA(0, "moveddll", "one", WS_OVERLAPPED, 0, 0, 90, 90, NULL, NULL, class.hInstance, NULL);
    check(window != NULL, "user32: CreateWindowEx", GetLastError());
    check(pSetWindowTextA(window, "two") && pGetWindowTextA(window, text, sizeof(text)) == 3 && !strcmp(text, "two"),
          "user32: the text that was set", GetLastError());
    answer = pSendMessageA(window, WM_APP, 20, 2);
    check(answer == 42, "user32: SendMessage", answer);
    check(pDestroyWindow(window) && !pIsWindow(window), "user32: DestroyWindow", GetLastError());
}

static int child_move(const char *which, ULONG_PTR gdi32_at, ULONG_PTR user32_at)
{
    int move_gdi32 = strcmp(which, "user32") != 0, move_user32 = strcmp(which, "gdi32") != 0;
    HMODULE gdi32, user32;

    check(!GetModuleHandleA("gdi32") && !GetModuleHandleA("user32"), "neither is loaded yet", 0);
    if (move_gdi32)
        check(VirtualAlloc((void *)gdi32_at, 0x10000, MEM_RESERVE, PAGE_NOACCESS) != NULL, "gdi32's address is taken", gdi32_at);
    if (move_user32)
        check(VirtualAlloc((void *)user32_at, 0x10000, MEM_RESERVE, PAGE_NOACCESS) != NULL, "user32's address is taken", user32_at);
    gdi32 = LoadLibraryA("gdi32.dll");
    check(gdi32 != NULL, "LoadLibrary(gdi32)", gdi32 ? (ULONG_PTR)gdi32 : GetLastError());
    user32 = LoadLibraryA("user32.dll");
    check(user32 != NULL, "LoadLibrary(user32)", user32 ? (ULONG_PTR)user32 : GetLastError());
    if (!gdi32 || !user32)
        return failed;
    check(((ULONG_PTR)gdi32 != gdi32_at) == move_gdi32, "gdi32 is where the case wants it", (ULONG_PTR)gdi32);
    check(((ULONG_PTR)user32 != user32_at) == move_user32, "user32 is where the case wants it", (ULONG_PTR)user32);
    use_gdi32(gdi32);
    use_user32(user32);
    return failed;
}

static DWORD run(const char *arguments)
{
    char self[MAX_PATH], line[MAX_PATH + 80];
    STARTUPINFOA start = {sizeof(start)};
    PROCESS_INFORMATION process;
    DWORD code = 0xdead;

    GetModuleFileNameA(NULL, self, sizeof(self));
    sprintf(line, "\"%s\" %s", self, arguments);
    if (!CreateProcessA(self, line, NULL, NULL, TRUE, 0, NULL, NULL, &start, &process)) {
        say("CreateProcess(%s) failed: %lu", arguments, GetLastError());
        return code;
    }
    if (WaitForSingleObject(process.hProcess, 60000) != WAIT_OBJECT_0)
        TerminateProcess(process.hProcess, 0xdeae);
    WaitForSingleObject(process.hProcess, 5000);
    GetExitCodeProcess(process.hProcess, &code);
    CloseHandle(process.hThread);
    CloseHandle(process.hProcess);
    return code;
}

int main(int argc, char **argv)
{
    static const char *const cases[] = {"gdi32", "user32", "both"};
    DWORD gdi32_at, user32_at, code;
    char arguments[80];
    int i, bad = 0;

    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    if (argc == 3 && !strcmp(argv[1], "where"))
        return (ULONG_PTR)LoadLibraryA(argv[2]) >> 16;
    if (argc == 5 && !strcmp(argv[1], "move"))
        return child_move(argv[2], strtoul(argv[3], NULL, 16), strtoul(argv[4], NULL, 16));

    gdi32_at = run("where gdi32.dll") << 16;
    user32_at = run("where user32.dll") << 16;
    say("gdi32 at %08lx, user32 at %08lx", gdi32_at, user32_at);
    for (i = 0; i < 3; i++) {
        say("%s moved:", cases[i]);
        sprintf(arguments, "move %s %lx %lx", cases[i], gdi32_at, user32_at);
        code = run(arguments);
        say("%s moved: %s (0x%lx)", cases[i], code ? "FAIL" : "PASS", code);
        bad += code != 0;
    }
    say("done VERDICT=%s", bad ? "FAIL" : "PASS");
    return bad;
}
