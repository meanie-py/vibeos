/* Which files a 32-bit program's paths name under WoW64: system32, sysnative, with redirection on
 * and off. Every line is a plain fact, to be compared with Windows 11's (windows11.txt). With the
 * argument "windows" it also writes to system32 and lists the folders there that are not
 * redirected; that is for a Windows whose changes are thrown away. */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>

static char logfile[MAX_PATH + 20];
static void say(const char *fmt, ...)
{
    char b[1500]; va_list v; DWORD n; HANDLE log;
    va_start(v, fmt); _vsnprintf(b, sizeof b - 1, fmt, v); va_end(v); b[sizeof b - 1] = 0;
    OutputDebugStringA(b);
    log = CreateFileA(logfile, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, 0, NULL);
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
/* Which file a native path opens in a 32-bit program. ~ is the Windows folder. */
static void put(WCHAR *to, const WCHAR *from, const WCHAR *windows)
{
    for (; *from; from++) if (*from == '~') { wcscpy(to, windows); to += wcslen(to); } else *to++ = *from;
    *to = 0;
}
static NTSTATUS open_(HANDLE *h, HANDLE root, const WCHAR *path)
{
    static NTSTATUS (NTAPI *open)(HANDLE *, ACCESS_MASK, OBJECT_ATTRIBUTES *, IO_STATUS_BLOCK *, ULONG, ULONG);
    OBJECT_ATTRIBUTES oa = { sizeof oa }; UNICODE_STRING name; IO_STATUS_BLOCK io;
    if (!open) open = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtOpenFile");
    name.Buffer = (WCHAR *)path; name.Length = name.MaximumLength = (USHORT)(wcslen(path) * 2);
    oa.RootDirectory = root; oa.ObjectName = &name; oa.Attributes = OBJ_CASE_INSENSITIVE; *h = NULL;
    return open(h, FILE_READ_ATTRIBUTES | SYNCHRONIZE, &oa, &io, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, FILE_SYNCHRONOUS_IO_NONALERT);
}
static void where(const char *who, const WCHAR *root, const WCHAR *path)
{
    static struct { ULONG len; WCHAR name[600]; } info; static WCHAR windows[MAX_PATH], full[1000]; int n;
    NTSTATUS (NTAPI *query)(HANDLE, IO_STATUS_BLOCK *, void *, ULONG, int) = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQueryInformationFile");
    IO_STATUS_BLOCK io; HANDLE r = NULL, h; NTSTATUS st; const WCHAR *got = L"";
    GetWindowsDirectoryW(windows, MAX_PATH);
    if (root) { put(full, root, windows); st = open_(&r, NULL, full); if (st) { say("[FSREDIR] %s: root %s: %lx\n", who, u(root), st); return; } }
    put(full, path, windows); st = open_(&h, r, full);
    if (!st) {
        memset(&info, 0, sizeof info); query(h, &io, &info, sizeof info - 2, 9 /* FileNameInformation */); CloseHandle(h);
        n = (int)wcslen(windows + 2); CharLowerW(info.name); CharLowerW(windows); got = info.name;
        if (!wcsncmp(got, windows + 2, n)) { info.name[n - 1] = '~'; got += n - 1; }
    }
    say("[FSREDIR] %s: %s%s%s -> %lx %s\n", who, root ? u(root) : "", root ? " + " : "", u(path), st, u(got));
    if (r) CloseHandle(r);
}
static void table(const char *who)
{
    static const WCHAR *const rows[][2] = {
        { 0, L"\\??\\~\\system32\\kernel32.dll" }, { 0, L"\\??\\~\\SysTem32\\KERNEL32.dll" }, { 0, L"\\??\\~\\system32" }, { 0, L"\\??\\~\\system32\\" },
        { 0, L"\\??\\~\\system32\\drivers\\etc" }, { 0, L"\\??\\~\\system32\\drivers\\etc\\hosts" }, { 0, L"\\??\\~\\system32\\drivers\\ntfs.sys" },
        { 0, L"\\??\\~\\syswow64\\kernel32.dll" }, { 0, L"\\??\\~\\sysnative\\kernel32.dll" }, { 0, L"\\??\\~\\SysNative\\kernel32.dll" },
        { 0, L"\\??\\~\\sysnative" }, { 0, L"\\??\\~\\sysnative\\" }, { 0, L"\\??\\~\\sysnative\\drivers\\etc\\hosts" }, { 0, L"\\??\\~\\sysnativex" },
        { 0, L"\\??\\~\\system32x" }, { 0, L"\\??\\~\\regedit.exe" }, { 0, L"\\??\\~\\explorer.exe" }, { 0, L"\\??\\~\\notepad.exe" }, { 0, L"\\??\\~\\fonts\\system32\\x" },
        { 0, L"\\DosDevices\\~\\system32\\kernel32.dll" }, { 0, L"\\DosDevices\\~\\sysnative\\kernel32.dll" }, { 0, L"\\SystemRoot\\system32\\kernel32.dll" },
        { 0, L"\\??\\GLOBALROOT\\SystemRoot\\system32\\kernel32.dll" }, { 0, L"\\GLOBAL\?\?\\~\\system32\\kernel32.dll" },
        { L"\\??\\~", L"system32\\kernel32.dll" }, { L"\\??\\~", L"system32" }, { L"\\??\\~", L"sysnative\\kernel32.dll" }, { L"\\??\\~", L"sysnative" },
        { L"\\??\\~", L"system32\\drivers\\etc\\hosts" }, { L"\\??\\~", L"regedit.exe" }, { L"\\??\\~\\system32", L"kernel32.dll" }, { L"\\??\\~\\sysnative", L"kernel32.dll" },
        { L"\\??\\~\\fonts", L"system32\\kernel32.dll" },
    };
    int i;
    for (i = 0; i < (int)(sizeof rows / sizeof *rows); i++) where(who, rows[i][0], rows[i][1]);
}

static BOOL (WINAPI *off)(void **), (WINAPI *back)(void *);
static WCHAR windows[MAX_PATH];

/* The file behind a handle, below the Windows folder or whole. */
static const char *named(HANDLE h)
{
    static struct { ULONG len; WCHAR name[600]; } info; IO_STATUS_BLOCK io; int n = (int)wcslen(windows + 2); static WCHAR w[MAX_PATH]; WCHAR *got = info.name;
    NTSTATUS (NTAPI *query)(HANDLE, IO_STATUS_BLOCK *, void *, ULONG, int) = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQueryInformationFile");
    memset(&info, 0, sizeof info); query(h, &io, &info, sizeof info - 2, 9); CharLowerW(got); CharLowerW(wcscpy(w, windows));
    if (!wcsncmp(got, w + 2, n)) { got += n - 1; *got = '~'; }
    return u(got);
}
/* A path as programs write it. ~ is the Windows folder. */
static void win32(const char *who, const WCHAR *path)
{
    WCHAR full[600]; HANDLE h; WIN32_FIND_DATAW d;
    put(full, path, windows);
    h = CreateFileW(full, 0, 7, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, NULL);
    if (h == INVALID_HANDLE_VALUE) say("[FSREDIR] %s: %s: error %lu", who, u(path), GetLastError()); else { say("[FSREDIR] %s: %s: %s", who, u(path), named(h)); CloseHandle(h); }
    say(", attributes %s", GetFileAttributesW(full) == INVALID_FILE_ATTRIBUTES ? "none" : "found");
    h = FindFirstFileW(full, &d); if (h == INVALID_HANDLE_VALUE) say(", listed: error %lu\n", GetLastError()); else { FindClose(h); say(", listed\n"); }
}
static void programs(const char *who)
{
    static const WCHAR *const paths[] = { L"~\\system32\\kernel32.dll", L"~\\system32", L"\\\\?\\~\\system32\\kernel32.dll", L"\\\\.\\~\\system32\\kernel32.dll",
        L"~/SYSTEM32/kernel32.dll", L"~\\fonts\\..\\system32\\\\kernel32.dll", L"~\\sysnative", L"~\\sysnative\\kernel32.dll", L"\\\\?\\~\\sysnative\\kernel32.dll" };
    WIN32_FIND_DATAW d; HANDLE h; WCHAR p[MAX_PATH], old[MAX_PATH]; int i;
    for (i = 0; i < (int)(sizeof paths / sizeof *paths); i++) win32(who, paths[i]);
    GetCurrentDirectoryW(MAX_PATH, old);
    SetCurrentDirectoryW(windows); win32(who, L"system32\\kernel32.dll"); win32(who, L"sysnative\\kernel32.dll");
    put(p, L"~\\system32", windows); SetCurrentDirectoryW(p); win32(who, L"kernel32.dll");
    put(p, L"~\\sysnative", windows); i = SetCurrentDirectoryW(p); if (i) win32(who, L"kernel32.dll");
    SetCurrentDirectoryW(old); say("[FSREDIR] %s: sysnative as current directory: %d\n", who, i);
    put(p, L"~\\sys*", windows); h = FindFirstFileW(p, &d); i = 0;
    if (h != INVALID_HANDLE_VALUE) { do if (!_wcsicmp(d.cFileName, L"sysnative")) i++; while (FindNextFileW(h, &d)); FindClose(h); }
    say("[FSREDIR] %s: a listing of the Windows folder shows sysnative: %d\n", who, i);
}
static void load(const char *who, const WCHAR *path)
{
    WCHAR full[MAX_PATH], got[MAX_PATH]; HMODULE m;
    put(full, path, windows); m = LoadLibraryW(full);
    if (!m) { say("[FSREDIR] %s: LoadLibrary %s: error %lu\n", who, u(path), GetLastError()); return; }
    GetModuleFileNameW(m, got, MAX_PATH); CharLowerW(got);
    say("[FSREDIR] %s: LoadLibrary %s: loaded as %s\n", who, u(path), !_wcsnicmp(got, windows, wcslen(windows)) ? u(got + wcslen(windows)) : u(got)); FreeLibrary(m);
}
static DWORD WINAPI other(void *arg) { where("another thread", NULL, L"\\??\\~\\system32\\kernel32.dll"); return 0; }

/* Renames in the current directory: with a whole path, with a name alone, over another file. */
static void renames(void)
{
    static const char *const names[] = { "fsr1.tmp", "fsr2.tmp", "fsr3.tmp", "fsrd.tmp\\fsr1.tmp" }; FILE *f; int i; char full[MAX_PATH]; HANDLE h;
    struct { ULONG replace; HANDLE root; ULONG len; WCHAR name[20]; } info = { 0, NULL, 16, L"fsr3.tmp" }; IO_STATUS_BLOCK io;
    NTSTATUS (NTAPI *set)(HANDLE, IO_STATUS_BLOCK *, void *, ULONG, int) = (void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtSetInformationFile");
    for (i = 0; i < 4; i++) DeleteFileA(names[i]);
    RemoveDirectoryA("fsrd.tmp"); CreateDirectoryA("fsrd.tmp", NULL);
    if ((f = fopen("fsr1.tmp", "w"))) { fputs("one", f); fclose(f); }
    GetFullPathNameA("fsr2.tmp", MAX_PATH, full, NULL);
    say("[FSREDIR] rename: MoveFile %d", MoveFileA("fsr1.tmp", full)); say(", missing source %d", MoveFileA("fsr1.tmp", full)); say(" error %lu\n", GetLastError());
    if ((f = fopen("fsr1.tmp", "w"))) { fputs("two", f); fclose(f); }
    SetLastError(0); i = MoveFileA("fsr1.tmp", "fsr2.tmp"); say("[FSREDIR] rename: onto a file %d error %lu", i, GetLastError()); say(", replacing it %d\n", MoveFileExA("fsr1.tmp", "fsr2.tmp", MOVEFILE_REPLACE_EXISTING));
    h = CreateFileA("fsr2.tmp", DELETE | SYNCHRONIZE, 7, NULL, OPEN_EXISTING, 0, NULL);
    say("[FSREDIR] rename: a name alone %lx", set(h, &io, &info, 12 + 16, 10)); say(", too short %lx", set(h, &io, &info, 8, 10)); info.len = 400; say(", longer than its buffer %lx\n", set(h, &io, &info, 12 + 16, 10)); CloseHandle(h);
    say("[FSREDIR] rename: into a folder %d", MoveFileA("fsr3.tmp", "fsrd.tmp\\fsr1.tmp")); say(", a folder %d\n", MoveFileA("fsrd.tmp", "fsre.tmp"));
    if ((f = fopen("fsre.tmp\\fsr1.tmp", "r"))) { char b[9] = ""; fgets(b, 9, f); fclose(f); say("[FSREDIR] rename: ends as '%s'\n", b); } else say("[FSREDIR] rename: lost\n");
    DeleteFileA("fsre.tmp\\fsr1.tmp"); RemoveDirectoryA("fsre.tmp");
}

/* Only on a Windows whose changes are thrown away. */
static void created(const char *what, const WCHAR *name)
{
    static const WCHAR *const in[] = { L"system32", L"syswow64" }; WCHAR p[MAX_PATH]; void *old; int i;
    off(&old);
    for (i = 0; i < 2; i++) { wsprintfW(p, L"%ls\\%ls\\%ls", windows, in[i], name); if (GetFileAttributesW(p) != INVALID_FILE_ATTRIBUTES) say("[FSREDIR] %s: in %s\n", what, u(in[i])); }
    back(old);
}
static void unredirected(const WCHAR *sub, int depth)
{
    WCHAR p[600], n[600]; WIN32_FIND_DATAW d; HANDLE h, f; void *old; static int shown;
    off(&old); wsprintfW(p, L"%ls\\system32\\%ls*", windows, sub); h = FindFirstFileW(p, &d); back(old);
    if (h == INVALID_HANDLE_VALUE) return;
    for (;;) {
        BOOL more;
        if ((d.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) && d.cFileName[0] != '.') {
            wsprintfW(n, L"%ls\\system32\\%ls%ls", windows, sub, d.cFileName);
            f = CreateFileW(n, 0, 7, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, NULL);
            if (f != INVALID_HANDLE_VALUE) {
                if (!strncmp(named(f), "~\\system32", 10) && shown++ < 100) say("[FSREDIR] not redirected: %s\n", named(f));
                else if (depth < 2) { wsprintfW(n, L"%ls%ls\\", sub, d.cFileName); unredirected(n, depth + 1); }
                CloseHandle(f);
            } else if (depth < 2) { wsprintfW(n, L"%ls%ls\\", sub, d.cFileName); unredirected(n, depth + 1); }
        }
        off(&old); more = FindNextFileW(h, &d); back(old); if (!more) break;
    }
    FindClose(h);
}
static void on_windows(void)
{
    static const WCHAR *const names[] = { L"catroot", L"catroot2", L"driverstore", L"drivers\\etc", L"logfiles", L"spool", L"config", L"tasks", L"wbem", L"drivers", L"inetsrv", L"com", L"winevt", L"sru" };
    WCHAR a[MAX_PATH], b[MAX_PATH]; int i; HANDLE h;
    unredirected(L"", 0);
    for (i = 0; i < (int)(sizeof names / sizeof *names); i++) { wsprintfW(a, L"~\\system32\\%ls", names[i]); win32("folder", a); }
    wsprintfW(a, L"%ls\\system32\\zz1.tmp", windows); h = CreateFileW(a, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL); CloseHandle(h); created("CreateFile", L"zz1.tmp");
    wsprintfW(b, L"%ls\\zz2.tmp", windows); CopyFileW(a, b, FALSE);
    wsprintfW(b, L"%ls\\system32\\zz3.tmp", windows); wsprintfW(a, L"%ls\\zz2.tmp", windows);
    CreateHardLinkW(b, a, NULL); created("CreateHardLink", L"zz3.tmp");
    wsprintfW(b, L"%ls\\system32\\zz4.tmp", windows); MoveFileW(a, b); created("MoveFile", L"zz4.tmp");
    wsprintfW(b, L"%ls\\system32\\zz5", windows); CreateDirectoryW(b, NULL); created("CreateDirectory", L"zz5");
    wsprintfW(b, L"%ls\\system32\\zz1.tmp", windows); say("[FSREDIR] DeleteFile: %d\n", DeleteFileW(b)); created("after DeleteFile", L"zz1.tmp");
}

/* Compares fsredir.log with Windows 11's answers, in windows11.txt beside the programs. */
static void grade(const WCHAR *dir)
{
    WCHAR p[MAX_PATH]; char got[700], want[700], *g, *w; FILE *a = fopen(logfile, "r"), *b; int n = 0, bad = 0;
    wsprintfW(p, L"%ls\\windows11.txt", dir); b = _wfopen(p, L"r");
    if (!a || !b) { say("[FSREDIR] cannot open %s\n[FSREDIR] done FAIL\n", a ? "windows11.txt" : "fsredir.log"); return; }
    for (;;) {
        g = fgets(got, sizeof got, a); w = fgets(want, sizeof want, b);
        if (!g && !w) break;
        n++;
        if (!g || !w || strcmp(g, w)) { bad++; OutputDebugStringA("[FSREDIR] DIFF got  "); OutputDebugStringA(g ? g : "nothing\n"); OutputDebugStringA("[FSREDIR] DIFF want "); OutputDebugStringA(w ? w : "nothing\n"); }
    }
    fclose(a); fclose(b);
    say("[FSREDIR] %d lines, %d differ from Windows 11\n[FSREDIR] done %s\n", n, bad, bad || !n ? "FAIL" : "PASS");
}

int main(int argc, char **argv)
{
    static WCHAR home[MAX_PATH]; char dir[MAX_PATH]; void *old = NULL, *old2 = NULL; HANDLE t; HMODULE k = GetModuleHandleA("kernel32.dll");
    GetWindowsDirectoryW(windows, MAX_PATH); wcscpy(home, windows); wcscpy(home + 3, L"fsredir");
    if (GetFileAttributesW(home) == INVALID_FILE_ATTRIBUTES) { GetModuleFileNameW(NULL, home, MAX_PATH); *wcsrchr(home, '\\') = 0; }
    if (!SetCurrentDirectoryA("C:\\TEMP")) { GetTempPathA(sizeof dir, dir); SetCurrentDirectoryA(dir); }
    GetCurrentDirectoryA(MAX_PATH, logfile); strcat(logfile, logfile[strlen(logfile) - 1] == '\\' ? "fsredir.log" : "\\fsredir.log"); DeleteFileA(logfile);
    off = (void *)GetProcAddress(k, "Wow64DisableWow64FsRedirection"); back = (void *)GetProcAddress(k, "Wow64RevertWow64FsRedirection");
    table("on"); programs("on");
    say("[FSREDIR] disable: %d", off(&old)); say(", was %p", old); say(", again: %d", off(&old2)); say(", was %p\n", old2);
    table("off"); programs("off");
    t = CreateThread(NULL, 0, other, NULL, 0, NULL); WaitForSingleObject(t, 60000); CloseHandle(t);
    say("[FSREDIR] loaded before: %d %d\n", GetModuleHandleA("version.dll") != NULL, GetModuleHandleA("lz32.dll") != NULL);
    load("off", L"version.dll"); load("off", L"~\\system32\\lz32.dll"); load("off", L"~\\sysnative\\lz32.dll");
    where("off, after loading", NULL, L"\\??\\~\\system32\\kernel32.dll");
    say("[FSREDIR] revert: %d\n", back(old));
    where("on again", NULL, L"\\??\\~\\system32\\kernel32.dll");
    load("on", L"version.dll"); load("on", L"~\\system32\\lz32.dll"); load("on", L"~\\sysnative\\lz32.dll");
    renames();
    if (argc > 1 && !strcmp(argv[1], "windows")) on_windows(); else grade(home);
    return 0;
}
