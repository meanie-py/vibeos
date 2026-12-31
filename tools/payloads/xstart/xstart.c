/* What a program sees when one of the same or of the other width starts it, and what its parent
 * gets back. One source, built as xstart64.exe and xstart32.exe; the 64-bit one, started without
 * arguments, runs all four pairings. Every line is a plain fact, to be compared with Windows'. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>

#define BITS ((int)sizeof(void *) * 8)
static HANDLE out; /* a child reports here */

static void say(const char *fmt, ...)
{
    char b[700]; va_list v; DWORD n; HANDLE log;
    va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0;
    if (out) { WriteFile(out, b, strlen(b), &n, NULL); return; }
    OutputDebugStringA(b);
    log = CreateFileA("xstart.log", FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, 0, NULL);
    if (log != INVALID_HANDLE_VALUE) { WriteFile(log, b, strlen(b), &n, NULL); CloseHandle(log); }
}
/* ASCII, with every other character as its number. */
static const char *u(const WCHAR *w)
{
    static char b[4][1000]; static int i; char *p = b[i = (i + 1) % 4], *start = p;
    if (!w) return "(null)";
    for (; *w && p < start + 990; w++) if (*w < 0x7f && *w >= 0x20) *p++ = (char)*w; else p += sprintf(p, "<%x>", *w);
    *p = 0; return start;
}
static void env(const WCHAR *name)
{
    WCHAR v[400], root[MAX_PATH]; DWORD n = GetEnvironmentVariableW(name, v, 400);
    GetWindowsDirectoryW(root, MAX_PATH);
    if (n > 1 && v[0] == root[0] && v[1] == ':') v[0] = 'C'; /* the system drive has another letter on the live CD */
    if (n) say("env %s=%s\n", u(name), u(v)); else say("env %s: none\n", u(name));
}
static int report(void)
{
    static const WCHAR *const names[] = { L"XSTART", L"PROCESSOR_ARCHITECTURE", L"PROCESSOR_ARCHITEW6432",
        L"ProgramFiles", L"ProgramFiles(x86)", L"ProgramW6432", L"CommonProgramFiles", L"CommonProgramW6432" };
    STARTUPINFOW s; WCHAR p[MAX_PATH]; BOOL wow = 9; int i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    IsWow64Process(GetCurrentProcess(), &wow); say("bits %d wow64 %d\n", BITS, wow);
    say("command line: %s\n", u(wcsstr(GetCommandLineW(), L"report")));
    GetModuleFileNameW(NULL, p, MAX_PATH); say("module: %s\n", u(wcsrchr(p, '\\') + 1));
    GetCurrentDirectoryW(MAX_PATH, p); say("directory: %s\n", u(p));
    GetStartupInfoW(&s);
    say("startup: title '%s' desktop '%s' x %lu y %lu w %lu h %lu fill %lx flags %lx show %u\n", u(s.lpTitle), u(s.lpDesktop),
        s.dwX, s.dwY, s.dwXSize, s.dwYSize, s.dwFillAttribute, s.dwFlags, s.wShowWindow);
    say("std: in %lu out %lu err %lu\n", GetFileType(GetStdHandle(STD_INPUT_HANDLE)), GetFileType(out), GetFileType(GetStdHandle(STD_ERROR_HANDLE)));
    say("error mode %x\n", GetErrorMode());
    for (i = 0; i < (int)(sizeof names / sizeof *names); i++) env(names[i]);
    return 7;
}

/* Starts app (may be NULL) with cmd and prints what the child reports. */
static void run(const char *who, const WCHAR *app, WCHAR *cmd, WCHAR *block)
{
    SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE }; STARTUPINFOW s = { sizeof s }; PROCESS_INFORMATION pi;
    HANDLE rd, wr; char b[4000], *l, *e; DWORD n, len = 0, code = 0, tcode = 0;
    CreatePipe(&rd, &wr, &sa, 0); SetHandleInformation(rd, HANDLE_FLAG_INHERIT, 0);
    s.dwFlags = STARTF_USESTDHANDLES | STARTF_USEPOSITION | STARTF_USESHOWWINDOW | STARTF_USEFILLATTRIBUTE;
    s.lpTitle = L"T\x00e4st"; s.dwX = 11; s.dwY = 22; s.dwFillAttribute = 0x1e; s.wShowWindow = SW_SHOWMINNOACTIVE;
    s.hStdOutput = s.hStdError = wr;
    if (!CreateProcessW(app, cmd, NULL, NULL, TRUE, block ? CREATE_UNICODE_ENVIRONMENT : 0, block, L"C:\\", &s, &pi)) {
        say("[XSTART] %s: CreateProcess fails, %lu\n", who, GetLastError()); CloseHandle(rd); CloseHandle(wr); return;
    }
    CloseHandle(wr);
    while (len < sizeof b - 1 && ReadFile(rd, b + len, sizeof b - 1 - len, &n, NULL) && n) len += n;
    b[len] = 0;
    for (l = b; (e = strchr(l, '\n')); l = e + 1) { *e = 0; say("[XSTART] %s: %s\n", who, l); }
    n = WaitForSingleObject(pi.hProcess, 60000);
    GetExitCodeProcess(pi.hProcess, &code); GetExitCodeThread(pi.hThread, &tcode);
    say("[XSTART] %s: wait %lu exit %lx thread %lx ids %d\n", who, n, code, tcode,
        GetProcessId(pi.hProcess) == pi.dwProcessId && GetThreadId(pi.hThread) == pi.dwThreadId);
    CloseHandle(rd); CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
}
/* The exit code of a child that ends in its own way. */
static void ends(const char *who, const char *how, const WCHAR *exe, const WCHAR *args)
{
    STARTUPINFOW s = { sizeof s }; PROCESS_INFORMATION pi; WCHAR cmd[600]; DWORD code = 0, w, first, early = 0; long was = -1;
    wsprintfW(cmd, L"\"%ls\" %ls", exe, args);
    if (!CreateProcessW(NULL, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &s, &pi)) { say("[XSTART] %s: %s: CreateProcess fails, %lu\n", who, how, GetLastError()); return; }
    first = WaitForSingleObject(pi.hProcess, 200); GetExitCodeProcess(pi.hProcess, &early);
    if (!strcmp(how, "killed before it runs")) TerminateProcess(pi.hProcess, 55); else was = (long)ResumeThread(pi.hThread);
    w = WaitForSingleObject(pi.hProcess, 180000); GetExitCodeProcess(pi.hProcess, &code);
    say("[XSTART] %s: %s: suspended wait %lx exit %lx, was suspended %ld, wait %lx exit %lx\n", who, how, first, early, was, w, code);
    if (w) TerminateProcess(pi.hProcess, 1);
    CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
}
/* Which of the two copies a system path starts. */
static void which(const char *who, const WCHAR *path, BOOL as_app)
{
    STARTUPINFOW s = { sizeof s }; PROCESS_INFORMATION pi; WCHAR cmd[300], full[300]; BOOL wow = 9;
    ExpandEnvironmentStringsW(path, full, 300); wcscpy(cmd, full);
    if (!CreateProcessW(as_app ? full : NULL, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED | CREATE_NO_WINDOW, NULL, NULL, &s, &pi)) {
        say("[XSTART] %s: %s%s: fails, %lu\n", who, u(path), as_app ? " as application" : "", GetLastError()); return;
    }
    IsWow64Process(pi.hProcess, &wow);
    say("[XSTART] %s: %s%s: %d bits\n", who, u(path), as_app ? " as application" : "", wow == 1 ? 32 : 64);
    TerminateProcess(pi.hProcess, 0); CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
}

/* Compares xstart.log with Windows 11's answers, in windows11.txt beside the programs. */
static void grade(const WCHAR *dir)
{
    WCHAR p[MAX_PATH]; char got[700], want[700], *g, *w; FILE *a = fopen("xstart.log", "r"), *b; int n = 0, bad = 0;
    wsprintfW(p, L"%ls\\windows11.txt", dir); b = _wfopen(p, L"r");
    if (!a || !b) { say("[XSTART] cannot open %s\n[XSTART] done FAIL\n", a ? "windows11.txt" : "xstart.log"); return; }
    for (;;) {
        g = fgets(got, sizeof got, a); w = fgets(want, sizeof want, b);
        if (!g && !w) break;
        n++;
        if (!g || !w || strcmp(g, w)) { bad++; OutputDebugStringA("[XSTART] DIFF got  "); OutputDebugStringA(g ? g : "nothing\n"); OutputDebugStringA("[XSTART] DIFF want "); OutputDebugStringA(w ? w : "nothing\n"); }
    }
    fclose(a); fclose(b);
    say("[XSTART] %d lines, %d differ from Windows 11\n[XSTART] done %s\n", n, bad, bad || !n ? "FAIL" : "PASS");
}

int main(int argc, char **argv)
{
    static WCHAR exe[2][MAX_PATH], ret[2][MAX_PATH], cmd[700]; static WCHAR home[MAX_PATH]; WCHAR dir[MAX_PATH]; char who[40]; int i, k;
    static WCHAR block[] = L"SystemRoot=C:\\Windows\0XSTART=own \x00e4\x4e2d\0"; /* Windows needs SystemRoot */
    static const WCHAR *const paths[] = { L"%SystemRoot%\\System32\\cmd.exe", L"%SystemRoot%\\SysWOW64\\cmd.exe",
        L"%SystemRoot%\\Sysnative\\cmd.exe", L"cmd.exe" };

    if (argc > 1 && !strcmp(argv[1], "report")) return report();
    if (argc > 1 && !strcmp(argv[1], "exit")) ExitProcess(0x12345678);
    if (argc > 1 && !strcmp(argv[1], "crash")) { *(volatile int *)16 = 1; return 1; }
    GetWindowsDirectoryW(dir, MAX_PATH); wcscpy(dir + 3, L"xstart");
    if (GetFileAttributesW(dir) == INVALID_FILE_ATTRIBUTES) { GetModuleFileNameW(NULL, dir, MAX_PATH); *wcsrchr(dir, '\\') = 0; }
    for (i = 0; i < 2; i++) { wsprintfW(exe[i], L"%ls\\xstart%d.exe", dir, i ? 32 : 64); wsprintfW(ret[i], L"%ls\\ret%d.exe", dir, i ? 32 : 64); }
    wcscpy(home, dir);
    if (!SetCurrentDirectoryA("C:\\TEMP")) { GetTempPathW(MAX_PATH, dir); SetCurrentDirectoryW(dir); }
    if (BITS == 64) DeleteFileA("xstart.log");
    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    SetEnvironmentVariableW(L"XSTART", L"from the parent \x00e4\x4e2d");
    for (i = 0; i < 2; i++) {
        sprintf(who, "%d-to-%s", BITS, i ? "32" : "64");
        wsprintfW(cmd, L"\"%ls\" report \"two words\" \x00e4\x4e2d", exe[i]);
        run(who, NULL, cmd, NULL);
        strcat(who, " own block"); run(who, exe[i], cmd, block); who[strlen(who) - 10] = 0;
        ends(who, "ExitProcess", exe[i], L"exit");
        ends(who, "crash", exe[i], L"crash");
        ends(who, "entry point returns", ret[i], L"");
        ends(who, "killed before it runs", exe[i], L"exit");
    }
    sprintf(who, "%d", BITS);
    for (k = 0; k < (int)(sizeof paths / sizeof *paths); k++) { which(who, paths[k], FALSE); if (k < 3) which(who, paths[k], TRUE); }
    if (BITS == 64) { ends("64", "the 32-bit parent", exe[1], L""); grade(home); }
    return 0;
}
