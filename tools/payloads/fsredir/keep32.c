/* A 32-bit program writes to system32 on an installed system, restarts it, and looks again: the
 * file, and one renamed at the restart, are in SysWOW64 and nowhere else. The live CD's system
 * disk cannot be written, so this runs only from an installed disk's Startup folder. */
#include <windows.h>
#include <stdio.h>
#include <string.h>

static BOOL (WINAPI *off)(void **), (WINAPI *back)(void *);
static int bad;
static void say(const char *fmt, ...)
{
    char b[600]; va_list v;
    va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0; OutputDebugStringA(b);
}
static const char *path(const char *folder, const char *name)
{
    static char p[4][MAX_PATH + 40]; static int i; char *to = p[i = (i + 1) % 4];
    GetWindowsDirectoryA(to, MAX_PATH); strcat(to, folder); return strcat(to, name);
}
static void put(const char *name, const char *text)
{
    FILE *f = fopen(path("\\system32\\", name), "w");
    if (!f) { say("[KEEP32] cannot write %s, error %lu\n", name, GetLastError()); bad++; return; }
    fputs(text, f); fclose(f);
}
static void expect(const char *name, const char *text)
{
    void *old; char got[40] = "nothing"; BOOL in64, in32; FILE *f = fopen(path("\\system32\\", name), "r");
    if (f) { got[0] = 0; fgets(got, sizeof got, f); fclose(f); }
    if (!off(&old)) { say("[KEEP32] redirection stays on\n"); bad++; return; }
    in64 = GetFileAttributesA(path("\\system32\\", name)) != INVALID_FILE_ATTRIBUTES;
    in32 = GetFileAttributesA(path("\\syswow64\\", name)) != INVALID_FILE_ATTRIBUTES;
    back(old);
    if (strcmp(got, text ? text : "nothing") || in64 || in32 != !!text) bad++;
    say("[KEEP32] %s: '%s', in system32 %d, in syswow64 %d\n", name, got, in64, in32);
}
static void restart(void)
{
    HANDLE t; TOKEN_PRIVILEGES p = { 1, { { { 0, 0 }, SE_PRIVILEGE_ENABLED } } };
    OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &t);
    LookupPrivilegeValueA(NULL, "SeShutdownPrivilege", &p.Privileges[0].Luid);
    AdjustTokenPrivileges(t, FALSE, &p, 0, NULL, NULL);
    if (!ExitWindowsEx(EWX_REBOOT | EWX_FORCE, 0)) say("[KEEP32] no restart, error %lu\n[KEEP32] done FAIL\n", GetLastError());
}

int main(void)
{
    HMODULE k = GetModuleHandleA("kernel32.dll");
    off = (void *)GetProcAddress(k, "Wow64DisableWow64FsRedirection"); back = (void *)GetProcAddress(k, "Wow64RevertWow64FsRedirection");
    if (GetFileAttributesA(path("\\system32\\", "keep32a.txt")) == INVALID_FILE_ATTRIBUTES) {
        put("keep32a.txt", "one"); put("keep32b.txt", "two");
        if (!MoveFileExA(path("\\system32\\", "keep32b.txt"), path("\\system32\\", "keep32c.txt"), MOVEFILE_DELAY_UNTIL_REBOOT)) { say("[KEEP32] MoveFileEx: error %lu\n", GetLastError()); bad++; }
        expect("keep32a.txt", "one"); expect("keep32b.txt", "two"); expect("keep32c.txt", NULL);
        if (bad) say("[KEEP32] done FAIL\n"); else { say("[KEEP32] restarting\n"); restart(); }
        return 0;
    }
    say("[KEEP32] after the restart\n");
    expect("keep32a.txt", "one"); expect("keep32b.txt", NULL); expect("keep32c.txt", "two");
    say("[KEEP32] done %s\n", bad ? "FAIL" : "PASS");
    return 0;
}
