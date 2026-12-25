/* Renames, hard links and appended writes by a 32-bit program. Every line is a plain fact, to be compared with
 * Windows 11's (windows11.txt). The part about system32 needs a system disk that can be written:
 * not the live CD's. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char logfile[MAX_PATH + 20], windows[MAX_PATH];
static void say(const char *fmt, ...)
{
    char b[900]; va_list v; DWORD n; HANDLE log;
    va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0;
    OutputDebugStringA(b);
    log = CreateFileA(logfile, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, 0, NULL);
    if (log != INVALID_HANDLE_VALUE) { WriteFile(log, b, strlen(b), &n, NULL); CloseHandle(log); }
}
static int put(const char *name, const char *text)
{
    DWORD n; HANDLE h = CreateFileA(name, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) return 0;
    WriteFile(h, text, strlen(text), &n, NULL); CloseHandle(h); return 1;
}
/* What a file holds, or "-". */
static const char *get(const char *name)
{
    static char b[4][20]; static int i; DWORD n = 0; char *p = b[i = (i + 1) % 4];
    HANDLE h = CreateFileA(name, GENERIC_READ, 7, NULL, OPEN_EXISTING, 0, NULL);
    if (h == INVALID_HANDLE_VALUE) return "-";
    ReadFile(h, p, 19, &n, NULL); p[n] = 0; CloseHandle(h); return p;
}
static void result(const char *what, BOOL ok, const char *a, const char *b)
{
    DWORD e = ok ? 0 : GetLastError();
    say("[RENAME32] %s: %d error %lu, now '%s' and '%s'\n", what, ok, e, get(a), get(b));
}
static NTSTATUS set(const char *file, const void *info, ULONG len, int class)
{
    NTSTATUS (NTAPI *f)(HANDLE, IO_STATUS_BLOCK *, void *, ULONG, int) = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtSetInformationFile");
    IO_STATUS_BLOCK io; NTSTATUS st; HANDLE h = CreateFileA(file, DELETE | SYNCHRONIZE, 7, NULL, OPEN_EXISTING, 0, NULL);
    st = f(h, &io, (void *)info, len, class); CloseHandle(h); return st;
}
/* The name, then the whole structure, in a page that can't be read, and a file opened by such a name. */
static void unreadable(const char *file)
{
    NTSTATUS (NTAPI *open)(HANDLE *, ACCESS_MASK, OBJECT_ATTRIBUTES *, IO_STATUS_BLOCK *, ULONG, ULONG) = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtOpenFile");
    char *two = VirtualAlloc(NULL, 0x2000, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE); ULONG *info = (void *)(two + 0x1000 - 12); DWORD old;
    UNICODE_STRING name = { 40, 40, (WCHAR *)(two + 0x1000) }; OBJECT_ATTRIBUTES attributes = { sizeof attributes, NULL, &name, OBJ_CASE_INSENSITIVE }; IO_STATUS_BLOCK io; HANDLE h;
    VirtualProtect(two + 0x1000, 0x1000, PAGE_NOACCESS, &old); info[2] = 10;
    say("[RENAME32] unreadable name %lx", set(file, info, 12 + 10, 10)); say(", structure %lx", set(file, two + 0x1000, 12 + 10, 10)); say(", no structure %lx", set(file, NULL, 12 + 10, 10));
    say(", open by such a name %lx\n", open(&h, SYNCHRONIZE | FILE_READ_ATTRIBUTES, &attributes, &io, 7, 0));
    VirtualFree(two, 0, MEM_RELEASE);
}
/* In place of a line about hard links. The reference is from NTFS. */
static const char no_links[] = "[RENAME32] hard link: refused, as FAT has none\n";
static void here(void)
{
    struct { ULONG replace; HANDLE root; ULONG len; WCHAR name[20]; } info = { 0, NULL, 10, L"c.tmp" };
    char full[MAX_PATH], fs[20] = ""; HANDLE d;
    CreateDirectoryA("sub", NULL); put("a.tmp", "one"); GetFullPathNameA("b.tmp", MAX_PATH, full, NULL);
    result("whole path", MoveFileA("a.tmp", full), "a.tmp", "b.tmp");
    result("no such file", MoveFileA("a.tmp", "x.tmp"), "a.tmp", "x.tmp");
    put("a.tmp", "two"); result("onto a file", MoveFileA("a.tmp", "b.tmp"), "a.tmp", "b.tmp");
    result("MoveFileEx, replace", MoveFileExA("a.tmp", "b.tmp", MOVEFILE_REPLACE_EXISTING), "a.tmp", "b.tmp");
    result("into a folder", MoveFileA("b.tmp", "sub\\b.tmp"), "b.tmp", "sub\\b.tmp");
    result("out of it, new name", MoveFileA("sub\\b.tmp", "a.tmp"), "sub\\b.tmp", "a.tmp");
    result("capitals only", MoveFileA("a.tmp", "A.TMP"), "a.tmp", "A.TMP");
    say("[RENAME32] name alone %lx", set("a.tmp", &info, 12 + 10, 10)); say(", now '%s' and '%s'\n", get("a.tmp"), get("c.tmp"));
    d = CreateFileA("sub", FILE_TRAVERSE | FILE_READ_ATTRIBUTES, 7, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, NULL); info.root = d;
    say("[RENAME32] below a folder handle %lx", set("c.tmp", &info, 12 + 10, 10)); say(", now '%s' and '%s'\n", get("c.tmp"), get("sub\\c.tmp")); CloseHandle(d); info.root = NULL;
    say("[RENAME32] too short %lx", set("sub\\c.tmp", &info, 8, 10)); info.len = 400; say(", name longer than the buffer %lx\n", set("sub\\c.tmp", &info, 12 + 10, 10));
    unreadable("sub\\c.tmp");
    result("a folder", MoveFileA("sub", "sub2"), "sub\\c.tmp", "sub2\\c.tmp");
    GetVolumeInformationA(NULL, NULL, 0, NULL, NULL, NULL, fs, sizeof fs);
    if (!strncmp(fs, "FAT", 3) && !CreateHardLinkA("link.tmp", "sub2\\c.tmp", NULL) && GetLastError() == ERROR_INVALID_FUNCTION)
        say("%s%s", no_links, no_links);
    else {
        result("hard link", CreateHardLinkA("link.tmp", "sub2\\c.tmp", NULL), "sub2\\c.tmp", "link.tmp");
        result("hard link onto a file", CreateHardLinkA("link.tmp", "sub2\\c.tmp", NULL), "sub2\\c.tmp", "link.tmp");
    }
    DeleteFileA("sub2\\c.tmp"); DeleteFileA("link.tmp"); RemoveDirectoryA("sub2");
}
/* What the last call added to the list for the next start. ~ is the Windows folder, . this one. */
static void pending(const char *what, BOOL ok)
{
    static char old[60000], now[60000]; static DWORD had; DWORD n = sizeof now, i; HKEY k; char *p;
    say("[RENAME32] %s: %d", what, ok);
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Control\\Session Manager", 0, KEY_READ, &k)) { say(", no key\n"); return; }
    if (RegQueryValueExA(k, "PendingFileRenameOperations", NULL, NULL, (BYTE *)now, &n)) n = 0;
    RegCloseKey(k);
    for (i = had ? had - 1 : 0; i + 1 < n; i += strlen(now + i) + 1) {
        const char *mark = "";
        p = now + i;
        /* Windows 11 writes a mark of its own first, *1 or *2, which older versions do not have. */
        if (p[0] == '*' && p[1] >= '0' && p[1] <= '9') p += 2;
        if (*p == '!') { mark = "!"; p++; }
        if (!_strnicmp(p, "\\??\\", 4) && !_strnicmp(p + 4, windows, strlen(windows))) say(" [%s\\??\\~%s]", mark, _strlwr(p + 4 + strlen(windows)));
        else if (!strncmp(p, "\\??\\", 4) && strstr(p, "\\rename32\\")) say(" [%s\\??\\.%s]", mark, strstr(p, "\\rename32\\") + 9);
        else say(" [%s%s]", mark, p);
    }
    say("\n"); memcpy(old, now, sizeof old); had = n;
}
static void in_system32(void)
{
    char a[MAX_PATH], b[MAX_PATH], w[MAX_PATH], s[MAX_PATH], drive[4] = "", fs[20] = ""; void *old;
    BOOL (WINAPI *off)(void **) = (void *)GetProcAddress(GetModuleHandleA("kernel32.dll"), "Wow64DisableWow64FsRedirection");
    BOOL (WINAPI *back)(void *) = (void *)GetProcAddress(GetModuleHandleA("kernel32.dll"), "Wow64RevertWow64FsRedirection");
    sprintf(a, "%s\\r32a.tmp", windows); sprintf(b, "%s\\system32\\r32b.tmp", windows); sprintf(w, "%s\\syswow64\\r32b.tmp", windows); sprintf(s, "%s\\system32\\r32c.tmp", windows);
    if (!put(a, "sys")) { say("[RENAME32] system32: the system disk cannot be written, not checked\n"); return; }
    result("to system32", MoveFileA(a, b), a, w);
    result("within system32", MoveFileA(b, s), w, s);
    memcpy(drive, windows, 3); GetVolumeInformationA(drive, NULL, 0, NULL, NULL, NULL, fs, sizeof fs);
    if (!strncmp(fs, "FAT", 3) && !CreateHardLinkA(b, s, NULL) && GetLastError() == ERROR_INVALID_FUNCTION) say("%s", no_links);
    else result("hard link in system32", CreateHardLinkA(b, s, NULL), w, b);
    if (off && off(&old)) { say("[RENAME32] in the 64-bit system32: '%s' and '%s'\n", get(b), get(s)); back(old); }
    pending("out of system32 at the next start", MoveFileExA(s, a, MOVEFILE_DELAY_UNTIL_REBOOT));
    pending("the same, deleting", MoveFileExA(b, NULL, MOVEFILE_DELAY_UNTIL_REBOOT));
}
/* Only the target is in system32 here, and nothing is written there until the next start. */
static void at_next_start(void)
{
    char to[MAX_PATH];
    sprintf(to, "%s\\System32\\r32n.tmp", windows); put("a.tmp", "one");
    pending("into system32 at the next start", MoveFileExA("a.tmp", to, MOVEFILE_DELAY_UNTIL_REBOOT));
    pending("the same, replacing", MoveFileExA("a.tmp", to, MOVEFILE_DELAY_UNTIL_REBOOT | MOVEFILE_REPLACE_EXISTING));
    DeleteFileA("a.tmp");
}
/* With the right to append alone, every write goes to the end. */
static void append(void)
{
    DWORD n; int i; HANDLE h;
    put("a.tmp", "one");
    for (i = 0; i < 2; i++) {
        h = CreateFileA("a.tmp", FILE_APPEND_DATA, 7, NULL, OPEN_EXISTING, 0, NULL);
        WriteFile(h, " two", 4, &n, NULL); SetFilePointer(h, 0, NULL, FILE_BEGIN); WriteFile(h, " 3", 2, &n, NULL); CloseHandle(h);
    }
    say("[RENAME32] appended: '%s'\n", get("a.tmp")); DeleteFileA("a.tmp");
}
static void grade(const char *home)
{
    char p[MAX_PATH + 20], got[900], want[900], *g, *w; FILE *a = fopen(logfile, "r"), *b; int n = 0, bad = 0, skip = 0;
    sprintf(p, "%s\\windows11.txt", home); b = fopen(p, "r");
    if (!a || !b) { say("[RENAME32] cannot open %s\n[RENAME32] done FAIL\n", a ? "windows11.txt" : "rename32.log"); return; }
    for (;;) {
        g = fgets(got, sizeof got, a); w = fgets(want, sizeof want, b);
        if (g && strstr(g, "not checked")) { skip = 1; break; }
        if (!g && !w) break;
        n++;
        if (g && w && !strcmp(g, no_links) && !strncmp(w, no_links, 20)) continue;
        if (!g || !w || strcmp(g, w)) { bad++; OutputDebugStringA("[RENAME32] DIFF got  "); OutputDebugStringA(g ? g : "nothing\n"); OutputDebugStringA("[RENAME32] DIFF want "); OutputDebugStringA(w ? w : "nothing\n"); }
    }
    fclose(a); fclose(b);
    say("[RENAME32] %d lines, %d differ from Windows 11%s\n[RENAME32] done %s\n", n, bad, skip ? ", system32 not checked" : "", bad || !n ? "FAIL" : "PASS");
}
int main(void)
{
    char home[MAX_PATH];
    GetWindowsDirectoryA(windows, MAX_PATH); strcpy(home, windows); strcpy(home + 3, "rename32");
    if (GetFileAttributesA(home) == INVALID_FILE_ATTRIBUTES) { GetModuleFileNameA(NULL, home, MAX_PATH); *strrchr(home, '\\') = 0; }
    if (!SetCurrentDirectoryA("C:\\TEMP")) { GetTempPathA(MAX_PATH, logfile); SetCurrentDirectoryA(logfile); }
    CreateDirectoryA("rename32", NULL); SetCurrentDirectoryA("rename32");
    GetCurrentDirectoryA(MAX_PATH, logfile); strcat(logfile, "\\rename32.log"); DeleteFileA(logfile);
    append(); here(); at_next_start(); in_system32(); grade(home);
    return 0;
}
