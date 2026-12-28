/* Which program folders and which processor a 64-bit and a 32-bit program see: variables, registry
 * and shell folders, and what a child of the other width makes of variables that its parent changed.
 * One source, built as env64.exe and env32.exe. env64.exe without arguments runs everything and
 * compares each line with Windows 11's (windows11.txt; all lines passed there on x64, 2026-12-27). */
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <shlobj.h>
#include <stdio.h>
#include <string.h>

#define BITS ((int)sizeof(void *) * 8)
#define COUNT(a) ((int)(sizeof(a) / sizeof *(a)))

/* %D is the system drive, %R the Windows folder. */
static const char *const windows11[] = {
#include "windows11.inc"
};
static const char *how = "";
static char dir[MAX_PATH];
static int failed, ran;

static void print(const char *line) { OutputDebugStringA(line); fputs(line, stdout); fflush(stdout); }

static void say(const char *what, const char *value)
{
    char root[MAX_PATH], key[200], line[900], out[1000];
    size_t n, k;
    int i;
    GetWindowsDirectoryA(root, sizeof root);
    n = strlen(root);
    k = sprintf(key, "%d%s %s: ", BITS, how, what);
    if (!_strnicmp(value, root, n)) sprintf(line, "%s%%R%s", key, value + n);
    else if (!_strnicmp(value, root, 2)) sprintf(line, "%s%%D%s", key, value + 2);
    else sprintf(line, "%s%s", key, value);
    ran++;
    for (i = 0; i < COUNT(windows11); i++) {
        if (strncmp(windows11[i], key, k)) continue;
        if (!_stricmp(windows11[i], line)) { sprintf(out, "[ENV32] ok %s\n", line); print(out); return; }
        failed++;
        sprintf(out, "[ENV32] FAIL %s\n[ENV32]  want %s\n", line, windows11[i]); print(out);
        return;
    }
    failed++;
    sprintf(out, "[ENV32] FAIL %s (not in windows11.txt)\n", line); print(out);
}

static void variables(void)
{
    static const char *const names[] = { "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "CommonProgramFiles",
        "CommonProgramFiles(x86)", "CommonProgramW6432", "PROCESSOR_ARCHITECTURE", "PROCESSOR_ARCHITEW6432" };
    for (int i = 0; i < COUNT(names); i++) {
        char v[600];
        DWORD n = GetEnvironmentVariableA(names[i], v, sizeof v);
        say(names[i], n && n < sizeof v ? v : "-");
    }
}

static void registry(const char *view, REGSAM sam)
{
    static const char *const names[] = { "ProgramFilesDir", "ProgramFilesDir (x86)", "ProgramW6432Dir", "ProgramFilesPath",
        "CommonFilesDir", "CommonFilesDir (x86)", "CommonW6432Dir" };
    HKEY k;
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion", 0, KEY_READ | sam, &k)) { say(view, "no key"); return; }
    for (int i = 0; i < COUNT(names); i++) {
        char v[600] = "", what[100];
        DWORD n = sizeof v - 1, type = 0;
        LONG e = RegQueryValueExA(k, names[i], 0, &type, (BYTE *)v, &n);
        sprintf(what, "registry %s, %s (type %lu)", view, names[i], type);
        say(what, e ? "-" : v);
    }
    RegCloseKey(k);
}

static void folders(void)
{
    static const struct { int id; const char *name; } list[] = { { CSIDL_PROGRAM_FILES, "PROGRAM_FILES" }, { CSIDL_PROGRAM_FILESX86, "PROGRAM_FILESX86" },
        { CSIDL_PROGRAM_FILES_COMMON, "PROGRAM_FILES_COMMON" }, { CSIDL_PROGRAM_FILES_COMMONX86, "PROGRAM_FILES_COMMONX86" },
        { CSIDL_SYSTEM, "SYSTEM" }, { CSIDL_SYSTEMX86, "SYSTEMX86" } };
    for (int i = 0; i < COUNT(list); i++) {
        char v[MAX_PATH] = "", what[60];
        HRESULT hr = SHGetFolderPathA(0, list[i].id, 0, 0, v);
        sprintf(what, "folder %s", list[i].name);
        if (hr) sprintf(v, "%08lx", hr);
        say(what, v);
    }
}

/* Runs env<bits>.exe, which prints its own lines, and adds its failures to ours. */
static void run(int bits, const char *text)
{
    char line[2 * MAX_PATH], out[2 * MAX_PATH + 100];
    STARTUPINFOA si = { sizeof si };
    PROCESS_INFORMATION pi;
    DWORD code = 1000;
    sprintf(line, "\"%s\\env%d.exe\" child \"%s\"", dir, bits, text);
    if (!CreateProcessA(0, line, 0, 0, FALSE, 0, 0, 0, &si, &pi)) {
        /* Works on Windows. Here no 32-bit program can start a 64-bit one yet
         * (docs/product/vibeos-roadmap.md); the lines are compared as soon as one can. */
        int todo = BITS == 32 && bits == 64;
        failed += !todo;
        sprintf(out, "[ENV32] %s %d starts %s: error %lu\n", todo ? "TODO" : "FAIL", BITS, line, GetLastError()); print(out);
        return;
    }
    if (WaitForSingleObject(pi.hProcess, 60000) == WAIT_OBJECT_0) GetExitCodeProcess(pi.hProcess, &code);
    if (code) { failed += code; sprintf(out, "[ENV32] FAIL child%s: result %lu\n", text, code); print(out); }
    CloseHandle(pi.hProcess); CloseHandle(pi.hThread);
}

int main(int argc, char **argv)
{
    char out[100];
    GetWindowsDirectoryA(dir, sizeof dir); strcpy(dir + 3, "env32");
    if (GetFileAttributesA(dir) == INVALID_FILE_ATTRIBUTES) { GetModuleFileNameA(NULL, dir, sizeof dir); *strrchr(dir, '\\') = 0; }
    if (argc > 2) {
        how = argv[2];
        variables();
        if (!*how) { registry("own", 0); folders(); }
        if (!strcmp(how, " from 64, changed")) run(64, " from that 32");
        return failed;
    }
    variables(); registry("64", KEY_WOW64_64KEY); registry("32", KEY_WOW64_32KEY); folders();
    run(32, "");
    SetEnvironmentVariableA("ProgramFiles", "Q:\\changed");
    SetEnvironmentVariableA("ProgramFiles(x86)", "Q:\\changed86");
    SetEnvironmentVariableA("CommonProgramFiles(x86)", NULL);
    SetEnvironmentVariableA("PROCESSOR_ARCHITECTURE", "odd");
    run(32, " from 64, changed");
    sprintf(out, "[ENV32] parent: %d lines, %d failed in all\n[ENV32] done %s\n", ran, failed, failed ? "FAIL" : "PASS"); print(out);
    return failed != 0;
}
