/* Writes through handles that may only append, and through ones that may do more. Every line is
 * a plain fact, compared with Windows 11's (windows11.txt). It keeps its lines in memory: a log
 * file would depend on what is tested here. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <string.h>

#define W(a) FILE_##a##_DATA
static NTSTATUS (NTAPI *nt_write)(HANDLE, HANDLE, void *, void *, IO_STATUS_BLOCK *, const void *, ULONG, LARGE_INTEGER *, ULONG *);
static char lines[20000];
static BOOL live; /* also print at once, so that a crash shows where it was */
static void say(const char *fmt, ...)
{
    char b[500]; va_list v;
    va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0;
    strcat(lines, b);
    if (live) OutputDebugStringA(b);
}
/* What the file holds, with a dot for a zero. */
static const char *get(void)
{
    static char b[100]; DWORD n = 0, i; HANDLE h = CreateFileA("append.tmp", GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    ReadFile(h, b, sizeof b - 1, &n, NULL); b[n] = 0; CloseHandle(h);
    for (i = 0; i < n; i++) if (!b[i]) b[i] = '.';
    return b;
}
static HANDLE start(DWORD access, DWORD flags)
{
    DWORD n; HANDLE h = CreateFileA("append.tmp", GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    WriteFile(h, "0123456789", 10, &n, NULL); CloseHandle(h);
    return CreateFileA("append.tmp", access, 7, NULL, OPEN_EXISTING, flags, NULL);
}
/* One NtWriteFile. at: an offset, or NONE for no pointer. */
#define NONE 1000
static void nt(HANDLE h, const char *text, LONGLONG at)
{
    IO_STATUS_BLOCK io; LARGE_INTEGER o; HANDLE e = CreateEventA(NULL, TRUE, FALSE, NULL); NTSTATUS st;
    o.QuadPart = at; io.Status = 0x55; io.Information = 0;
    st = nt_write(h, e, NULL, NULL, &io, text, strlen(text), at == NONE ? NULL : &o, NULL);
    if (st == STATUS_PENDING) { WaitForSingleObject(e, 10000); st = io.Status; }
    say(" %lx/%lu", st, st < 0 ? 0 : (ULONG)io.Information); CloseHandle(e);
}
static void position(HANDLE h) { say(", position %ld", (long)SetFilePointer(h, 0, NULL, FILE_CURRENT)); }

static void handles(const char *what, DWORD access, DWORD flags)
{
    static const struct { const char *name; LONGLONG at; } offsets[] = {
        { "no offset", NONE }, { "offset 0", 0 }, { "offset 3", 3 }, { "offset 15", 15 }, { "at the end (-1)", -1 }, { "at the position (-2)", -2 }, { "offset -3", -3 } };
    int i; HANDLE h;
    for (i = 0; i < 7; i++) {
        h = start(access | SYNCHRONIZE, flags);
        say("[APPEND] %s, %s:", what, offsets[i].name);
        nt(h, "ab", offsets[i].at); nt(h, "c", offsets[i].at);
        if (!(flags & FILE_FLAG_OVERLAPPED)) position(h);
        say(", '%s'\n", get()); CloseHandle(h);
    }
}
static void win32(const char *what, DWORD access)
{
    DWORD n = 0; HANDLE h = start(access, 0), g = CreateFileA("append.tmp", access, 7, NULL, OPEN_EXISTING, 0, NULL); BOOL ok;
    say("[APPEND] %s, two handles in turn:", what);
    ok = WriteFile(h, "a", 1, &n, NULL); ok &= WriteFile(g, "b", 1, &n, NULL); ok &= WriteFile(h, "c", 1, &n, NULL); ok &= WriteFile(g, "d", 1, &n, NULL);
    say(" %d", ok); position(h); position(g); say(", '%s'\n", get());
    SetFilePointer(h, 2, NULL, FILE_BEGIN); ok = WriteFile(h, "e", 1, &n, NULL);
    say("[APPEND] %s, after moving to 2: %d", what, ok); position(h); say(", '%s'\n", get());
    ok = WriteFile(h, "", 0, &n, NULL); say("[APPEND] %s, nothing: %d", what, ok); position(h); say(", '%s'\n", get());
    CloseHandle(h); CloseHandle(g);
}
/* Unbuffered: whole sectors only. How many pages the file holds, by their first letter. */
static void unbuffered(const char *what, DWORD access, DWORD flags)
{
    static const LONGLONG offsets[] = { NONE, 0, 3, 4096, -1, -2, -3 };
    char *page = VirtualAlloc(NULL, 4097, MEM_COMMIT, PAGE_READWRITE), seen[10], *p; DWORD n; int i; HANDLE h, r;
    for (i = 0; i < 7; i++) {
        h = CreateFileA("append.tmp", GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL); memset(page, 'o', 4096);
        WriteFile(h, page, 4096, &n, NULL); WriteFile(h, page, 4096, &n, NULL); CloseHandle(h);
        h = CreateFileA("append.tmp", access | SYNCHRONIZE, 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING | flags, NULL);
        say("[APPEND] %s, unbuffered, offset %d:", what, (int)offsets[i]);
        memset(page, 'a', 4096); nt(h, page, offsets[i]);
        if (!(flags & FILE_FLAG_OVERLAPPED)) position(h);
        CloseHandle(h); p = seen;
        r = CreateFileA("append.tmp", GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
        while (p < seen + 9 && ReadFile(r, page, 4096, &n, NULL) && n) *p++ = page[0];
        *p = 0; CloseHandle(r); say(", '%s'\n", seen);
    }
    VirtualFree(page, 0, MEM_RELEASE);
}
/* A pipe has no end to write to. */
static void pipes(const char *what, DWORD access)
{
    char b[20] = ""; DWORD n = 0; HANDLE p, c;
    p = CreateNamedPipeA("\\\\.\\pipe\\append-test", PIPE_ACCESS_INBOUND, PIPE_TYPE_BYTE, 1, 100, 100, 0, NULL);
    c = CreateFileA("\\\\.\\pipe\\append-test", access | SYNCHRONIZE, 0, NULL, OPEN_EXISTING, 0, NULL);
    say("[APPEND] pipe, %s:", what); if (c == INVALID_HANDLE_VALUE) say(" error %lu", GetLastError());
    else { nt(c, "ab", NONE); nt(c, "c", -1); nt(c, "d", 0); if (PeekNamedPipe(p, NULL, 0, NULL, &n, NULL) && n) ReadFile(p, b, 19, &n, NULL); }
    say(", '%s'\n", b); if (c != INVALID_HANDLE_VALUE) CloseHandle(c); CloseHandle(p);
}
static void grade(const char *home)
{
    static char want[20000]; char p[MAX_PATH + 20], *g = lines, *w = want, *ge, *we; DWORD got = 0; int n = 0, bad = 0; HANDLE h;
    sprintf(p, "%s\\windows11.txt", home); h = CreateFileA(p, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    if (h != INVALID_HANDLE_VALUE) { ReadFile(h, want, sizeof want - 1, &got, NULL); CloseHandle(h); }
    while (*g || *w) {
        ge = strchr(g, '\n'); we = strchr(w, '\n'); if (ge) *ge = 0; if (we) *we = 0;
        n++; OutputDebugStringA(g); OutputDebugStringA("\n");
        if (strcmp(g, w)) { bad++; OutputDebugStringA("[APPEND] DIFF want "); OutputDebugStringA(w); OutputDebugStringA("\n"); }
        g = ge ? ge + 1 : g + strlen(g); w = we ? we + 1 : w + strlen(w);
    }
    sprintf(want, "[APPEND] %d lines, %d differ from Windows 11\n[APPEND] done %s\n", n, bad, bad || !got ? "FAIL" : "PASS"); OutputDebugStringA(want);
}
/* So that a write that never returns is a failure too. */
static DWORD WINAPI watchdog(void *unused)
{
    (void)unused; Sleep(60000); OutputDebugStringA("[APPEND] stuck after:\n"); OutputDebugStringA(lines); OutputDebugStringA("\n[APPEND] done FAIL\n");
    ExitProcess(1);
}
int main(int argc, char **argv)
{
    char home[MAX_PATH], temp[MAX_PATH]; DWORD n; int i; HANDLE h;
    live = argc < 2;
    CloseHandle(CreateThread(NULL, 0, watchdog, NULL, 0, NULL));
    GetWindowsDirectoryA(home, MAX_PATH); strcpy(home + 3, "append");
    if (!SetCurrentDirectoryA("C:\\TEMP")) { GetTempPathA(MAX_PATH, temp); SetCurrentDirectoryA(temp); }
    if (argc > 1 && strcmp(argv[1], "print")) SetCurrentDirectoryA(argv[1]); /* another volume */
    nt_write = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtWriteFile");
    handles("append only", W(APPEND), 0);
    handles("append only, overlapped", W(APPEND), FILE_FLAG_OVERLAPPED);
    handles("append only, write through", W(APPEND), FILE_FLAG_WRITE_THROUGH);
    handles("append and write", W(APPEND) | W(WRITE), 0);
    handles("append and write, overlapped", W(APPEND) | W(WRITE), FILE_FLAG_OVERLAPPED);
    handles("write only", W(WRITE), 0);
    handles("append and read", W(APPEND) | W(READ), 0);
    win32("append only", W(APPEND)); win32("append and write", W(APPEND) | W(WRITE));
    unbuffered("write only", W(WRITE), 0); unbuffered("write only, overlapped", W(WRITE), FILE_FLAG_OVERLAPPED);
    for (i = 0; i < 2; i++) {
        h = CreateFileA("append.tmp", W(APPEND) | (i ? W(WRITE) : 0), 7, NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        say("[APPEND] append%s, unbuffered: error %lu\n", i ? " and write" : " only", h == INVALID_HANDLE_VALUE ? GetLastError() : 0); if (h != INVALID_HANDLE_VALUE) CloseHandle(h);
    }
    pipes("append only", W(APPEND)); pipes("write only", W(WRITE)); pipes("both", W(APPEND) | W(WRITE)); DeleteFileA("append.tmp");
    if (argc > 1 && !strcmp(argv[1], "print")) WriteFile(GetStdHandle(STD_OUTPUT_HANDLE), lines, strlen(lines), &n, NULL); else grade(home);
    return 0;
}
