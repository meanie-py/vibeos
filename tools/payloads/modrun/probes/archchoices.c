/* Which architecture's programs the system offers and installs (suites/archchoices.yaml).
 *
 *   machines  GetMachineTypeAttributes and IsWow64GuestMachineSupported (Windows 11 answers x86 5, x64 3, 0 otherwise)
 *   msi       a package each with Intel, x64 and Arm64 in its template: installed, or refused as unsupported
 *   rapps     a catalogue of its own: which download each entry offers, and in which registry view an unpacked program
 *             is entered and its values are removed, in which folder it lands and where its shortcut points
 *
 * What an image can run is read from its files, and the checks compare the answers with that; a line says "ok" or "FAIL".
 */
#include <windows.h>
#include <msi.h>
#include <msiquery.h>
#include <shlobj.h>
#include <stdio.h>

#define X86 0x014c
#define X64 0x8664
#define A64 0xaa64
#define UNINSTALL L"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\"

static int failures;
static BOOL runs_x86, runs_x64, native_x64, native_arm64;

static void check(BOOL good, const char *what, const char *got)
{
    printf("%s %s: %s\n", good ? "ok  " : "FAIL", what, got);
    if (!good) failures++;
}

static BOOL exists(const WCHAR *name)
{
    WCHAR path[MAX_PATH];
    GetSystemWindowsDirectoryW(path, MAX_PATH);
    lstrcatW(path, name);
    return GetFileAttributesW(path) != INVALID_FILE_ATTRIBUTES;
}

static void machines(void)
{
    static const USHORT all[] = { X86, X64, A64, 0, 1, 0x1c0, 0x1c4, 0x200, 0xa641, 0x1234 };
    HMODULE k = GetModuleHandleW(L"kernel32.dll");
    HRESULT (WINAPI *attributes)(USHORT, DWORD *) = (void *)GetProcAddress(k, "GetMachineTypeAttributes");
    HRESULT (WINAPI *guest)(USHORT, BOOL *) = (void *)GetProcAddress(k, "IsWow64GuestMachineSupported");
    int i;

    for (i = 0; i < ARRAYSIZE(all); i++)
    {
        DWORD a = 0xcccccccc, want = 0;
        BOOL g = 0xcc;
        HRESULT hr1, hr2;
        char what[40], got[80];

        if (all[i] == X86 && runs_x86) want = 5;
        if (all[i] == X64) want = native_x64 ? 3 : runs_x64 ? 1 : 0;
        if (all[i] == A64 && native_arm64) want = 3;
        SetLastError(0xdead);
        hr1 = attributes(all[i], &a);
        hr2 = guest(all[i], &g);
        sprintf(what, "machine %04x", all[i]);
        sprintf(got, "%lx %lu, %lx %d, error %lx", hr1, a, hr2, g, GetLastError());
        check(!hr1 && !hr2 && a == want && g == (want == 5) && GetLastError() == 0xdead, what, got);
    }
}

/* msi.dll is loaded at run time: the probes link against the same few libraries everywhere. */
#define FUNCTIONS(X) X(MsiOpenDatabaseW) X(MsiGetSummaryInformationW) X(MsiSummaryInfoSetPropertyW) X(MsiSummaryInfoPersist) \
    X(MsiDatabaseCommit) X(MsiInstallProductW) X(MsiSetInternalUI) X(MsiDatabaseOpenViewW) X(MsiViewExecute) X(MsiCloseHandle)
#define DECLARE(name) static __typeof__(name) *p##name;
#define LOAD(name) p##name = (void *)GetProcAddress(m, #name);
FUNCTIONS(DECLARE)

static void run_sql(MSIHANDLE db, const WCHAR *sql)
{
    MSIHANDLE view;
    UINT r = pMsiDatabaseOpenViewW(db, sql, &view);
    if (!r) { r = pMsiViewExecute(view, 0); pMsiCloseHandle(view); }
    if (r) check(FALSE, "query", "failed");
}

/* msi installs from a copy in this folder, which the live CD lets it write on arm64 but not on amd64. */
static BOOL msi_can_copy(void)
{
    WCHAR path[MAX_PATH];
    HANDLE h;
    GetWindowsDirectoryW(path, MAX_PATH);
    lstrcatW(path, L"\\Installer");
    CreateDirectoryW(path, NULL);
    lstrcatW(path, L"\\archchoices.tmp");
    h = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
    if (h == INVALID_HANDLE_VALUE) return FALSE;
    CloseHandle(h);
    return TRUE;
}

static void msi(const WCHAR *dir)
{
    static const struct { const WCHAR *name, *template; int version; } all[] =
    {
        { L"intel", L"Intel;0", 200 }, { L"x64", L"x64;0", 200 }, { L"arm64", L"Arm64;0", 500 },
        { L"itanium", L"Intel64;0", 200 },
    };
    HMODULE m = LoadLibraryW(L"msi.dll");
    BOOL copies = msi_can_copy();
    int i;

    FUNCTIONS(LOAD)
    pMsiSetInternalUI(INSTALLUILEVEL_NONE, NULL);
    printf("packages %s\n", copies ? "from files" : "from open databases");
    for (i = 0; i < ARRAYSIZE(all); i++)
    {
        BOOL runs = i == 0 ? runs_x86 : i == 1 ? native_x64 || runs_x64 : i == 2 ? native_arm64 : FALSE;
        MSIHANDLE db = 0, info = 0;
        WCHAR path[MAX_PATH];
        char what[40], got[40];
        UINT r;

        wsprintfW(path, L"%ls\\%ls.msi", dir, all[i].name);
        r = pMsiOpenDatabaseW(path, (LPCWSTR)MSIDBOPEN_CREATEDIRECT, &db);
        if (r) { sprintf(got, "%u", r); check(FALSE, "create package", got); continue; }
        run_sql(db, L"CREATE TABLE `Property` (`Property` CHAR(72) NOT NULL, `Value` CHAR(0) NOT NULL LOCALIZABLE PRIMARY KEY `Property`)");
        run_sql(db, L"INSERT INTO `Property` (`Property`, `Value`) VALUES ('ProductCode', '{7DF88A48-996F-4EC8-A022-BF956F9B2CBB}')");
        run_sql(db, L"INSERT INTO `Property` (`Property`, `Value`) VALUES ('ProductName', 'archchoices')");
        run_sql(db, L"INSERT INTO `Property` (`Property`, `Value`) VALUES ('ProductVersion', '1.0.0')");
        run_sql(db, L"INSERT INTO `Property` (`Property`, `Value`) VALUES ('ProductLanguage', '1033')");
        run_sql(db, L"INSERT INTO `Property` (`Property`, `Value`) VALUES ('Manufacturer', 'vibeos')");
        /* It has nothing to install, and isn't registered either. */
        run_sql(db, L"CREATE TABLE `InstallExecuteSequence` (`Action` CHAR(72) NOT NULL, `Condition` CHAR(255), `Sequence` SHORT PRIMARY KEY `Action`)");
        run_sql(db, L"INSERT INTO `InstallExecuteSequence` (`Action`, `Condition`, `Sequence`) VALUES ('ValidateProductID', NULL, 700)");
        pMsiGetSummaryInformationW(db, NULL, 8, &info);
        pMsiSummaryInfoSetPropertyW(info, 7, VT_LPSTR, 0, NULL, all[i].template);
        pMsiSummaryInfoSetPropertyW(info, 9, VT_LPSTR, 0, NULL, L"{004757CA-5092-49C2-AD20-28E1CE0DF5F2}");
        pMsiSummaryInfoSetPropertyW(info, 14, VT_I4, all[i].version, NULL, NULL);
        pMsiSummaryInfoSetPropertyW(info, 15, VT_I4, 0, NULL, NULL);
        pMsiSummaryInfoPersist(info);
        pMsiCloseHandle(info);
        pMsiDatabaseCommit(db);
        if (copies) pMsiCloseHandle(db);

        /* Windows opens a package for any platform, and checks it when it installs. */
        if (copies) r = pMsiInstallProductW(path, NULL);
        else
        {
            WCHAR number[16];
            wsprintfW(number, L"#%lu", db);
            r = pMsiInstallProductW(number, NULL);
            pMsiCloseHandle(db);
        }
        sprintf(what, "package for %ls", all[i].name);
        sprintf(got, "%u", r);
        check(r == (runs ? ERROR_SUCCESS : ERROR_INSTALL_PLATFORM_UNSUPPORTED), what, got);
        DeleteFileW(path);
    }
}

static void put(const WCHAR *dir, const WCHAR *name, const void *data, DWORD size)
{
    WCHAR path[MAX_PATH];
    DWORD n = 0;
    HANDLE f;
    wsprintfW(path, L"%ls\\%ls", dir, name);
    f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (f == INVALID_HANDLE_VALUE || !WriteFile(f, data, size, &n, NULL)) check(FALSE, "write", "failed");
    CloseHandle(f);
}

/* Runs a command line and returns what it prints; its exit code goes to *code. A program that still runs after a minute,
 * say with a message box, is ended. */
static char *run(WCHAR *line, DWORD *code)
{
    static char out[65536];
    SECURITY_ATTRIBUTES sa = { sizeof(sa), NULL, TRUE };
    STARTUPINFOW si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    HANDLE r, w;
    DWORD n, all = 0, waited, ended;

    out[0] = 0;
    *code = ~0u;
    CreatePipe(&r, &w, &sa, 0);
    SetHandleInformation(r, HANDLE_FLAG_INHERIT, 0);
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdOutput = si.hStdError = w;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    if (!CreateProcessW(NULL, line, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi))
    {
        check(FALSE, "start", "failed");
        CloseHandle(r);
        CloseHandle(w);
        return out;
    }
    CloseHandle(w);
    for (waited = 0;; waited += 50)
    {
        ended = WaitForSingleObject(pi.hProcess, 50) == WAIT_OBJECT_0;
        while (all < sizeof(out) - 1 && PeekNamedPipe(r, NULL, 0, NULL, &n, NULL) && n &&
               ReadFile(r, out + all, min(n, sizeof(out) - 1 - all), &n, NULL)) all += n;
        if (ended) break;
        if (waited >= 60000)
        {
            check(FALSE, "program", "still running after a minute");
            TerminateProcess(pi.hProcess, ~0u);
            WaitForSingleObject(pi.hProcess, 5000);
            break;
        }
    }
    out[all] = 0;
    GetExitCodeProcess(pi.hProcess, code);
    CloseHandle(pi.hProcess);
    CloseHandle(pi.hThread);
    CloseHandle(r);
    return out;
}

static DWORD crc32(const BYTE *p, DWORD n)
{
    DWORD c = ~0u, i;
    while (n--) for (c ^= *p++, i = 0; i < 8; i++) c = (c >> 1) ^ (0xEDB88320 & -(c & 1));
    return ~c;
}

/* A zip archive with one stored file. */
static void put_zip(const WCHAR *dir, const WCHAR *name, const char *file, const char *text)
{
#pragma pack(push, 1)
    struct { DWORD sig; WORD need, flags, method, time, date; DWORD crc, packed, size; WORD name, extra; } local =
        { 0x04034b50, 10, 0, 0, 0, 0x5A21 };
    struct { DWORD sig; WORD made, need, flags, method, time, date; DWORD crc, packed, size; WORD name, extra, comment, disk,
             internal; DWORD external, offset; } central = { 0x02014b50, 20, 10, 0, 0, 0, 0x5A21 };
    struct { DWORD sig; WORD disk, start, here, all; DWORD size, offset; WORD comment; } end = { 0x06054b50, 0, 0, 1, 1 };
#pragma pack(pop)
    BYTE buf[1024], *p = buf;
    DWORD n = strlen(text), l = strlen(file);
#define ADD(data, size) (memcpy(p, data, size), p += size)
    local.crc = central.crc = crc32((const BYTE *)text, n);
    local.packed = local.size = central.packed = central.size = n;
    local.name = central.name = l;
    ADD(&local, sizeof(local)); ADD(file, l); ADD(text, n);
    end.offset = p - buf;
    ADD(&central, sizeof(central)); ADD(file, l);
    end.size = p - buf - end.offset;
    ADD(&end, sizeof(end));
    put(dir, name, buf, p - buf);
}

NTSYSAPI NTSTATUS NTAPI NtQueryKey(HANDLE key, int class, void *info, ULONG size, ULONG *needed);

/* Whether the view has a key of its own: our 32-bit view answers with the 64-bit key where it has none (config-rust cmwow64.rs). */
static BOOL has_key(const WCHAR *path, REGSAM view, HKEY *out)
{
    struct { ULONG size; WCHAR name[512]; } info;
    ULONG needed;
    HKEY key;
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, path, 0, KEY_READ | view, &key)) return FALSE;
    memset(&info, 0, sizeof(info));
    if (NtQueryKey(key, 3 /* KeyNameInformation */, &info, sizeof(info) - sizeof(WCHAR), &needed)) check(FALSE, "key", "no name");
    CharUpperW(info.name);
    if (!wcsstr(info.name, L"\\WOW6432NODE\\") != (view == KEY_WOW64_64KEY)) { RegCloseKey(key); return FALSE; }
    if (out) *out = key; else RegCloseKey(key);
    return TRUE;
}

static void make_key(const WCHAR *path, REGSAM view)
{
    HKEY key;
    if (!RegCreateKeyExW(HKEY_LOCAL_MACHINE, path, 0, NULL, 0, KEY_WRITE | view, NULL, &key, NULL)) RegCloseKey(key);
}

/* Folders of the system that the live CD can't write to, and ours for them meanwhile. */
static const struct { const WCHAR *key, *value, *ours; } moved[] =
{
    { L"Software\\Microsoft\\Windows\\CurrentVersion", L"ProgramFilesDir", L"own" },
    { L"Software\\Microsoft\\Windows\\CurrentVersion", L"ProgramFilesDir (x86)", L"x86" },
    { L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders", L"Common Programs", L"programs" },
};
static struct { WCHAR data[MAX_PATH]; DWORD size, type; BOOL had; } before[ARRAYSIZE(moved)];

static void move_folders(const WCHAR *dir, BOOL back)
{
    int i;
    for (i = 0; i < ARRAYSIZE(moved); i++)
    {
        WCHAR path[MAX_PATH];
        HKEY key;
        if (RegCreateKeyExW(HKEY_LOCAL_MACHINE, moved[i].key, 0, NULL, 0, KEY_READ | KEY_WRITE | KEY_WOW64_64KEY, NULL, &key, NULL))
        {
            check(FALSE, "folder", "no key");
            continue;
        }
        if (!back)
        {
            before[i].size = sizeof(before[i].data);
            before[i].had = !RegQueryValueExW(key, moved[i].value, NULL, &before[i].type, (BYTE *)before[i].data, &before[i].size);
            wsprintfW(path, L"%ls\\%ls", dir, moved[i].ours);
            CreateDirectoryW(path, NULL);
            RegSetValueExW(key, moved[i].value, 0, REG_SZ, (const BYTE *)path, (lstrlenW(path) + 1) * sizeof(WCHAR));
        }
        else if (before[i].had)
            RegSetValueExW(key, moved[i].value, 0, before[i].type, (const BYTE *)before[i].data, before[i].size);
        else
            RegDeleteValueW(key, moved[i].value);
        RegCloseKey(key);
    }
}

static void link_target(const WCHAR *path, WCHAR *target)
{
    IShellLinkW *link;
    IPersistFile *file;
    target[0] = 0;
    if (CoCreateInstance(&CLSID_ShellLink, NULL, CLSCTX_INPROC_SERVER, &IID_IShellLinkW, (void **)&link)) return;
    if (!link->lpVtbl->QueryInterface(link, &IID_IPersistFile, (void **)&file))
    {
        if (!file->lpVtbl->Load(file, path, STGM_READ)) link->lpVtbl->GetPath(link, target, MAX_PATH, NULL, SLGP_RAWPATH);
        file->lpVtbl->Release(file);
    }
    link->lpVtbl->Release(link);
}

/* Unpacks an entry, looks for its uninstall entry, its file and its shortcut, and uninstalls it with the command that the entry
 * holds. OLD: the file was unpacked into Program Files, as rapps did with every program before. BY_NAME: the command names
 * no view, so rapps looks the entry up as its list of programs does. */
enum how { NEW, OLD, BY_NAME };

static void unpack(const WCHAR *rapps, const WCHAR *dir, const WCHAR *entry, const WCHAR *display, BOOL in32, enum how how)
{
    static const WCHAR value[] = L"Software\\archchoices\\removed";
    WCHAR line[1024], path[MAX_PATH], folder[MAX_PATH], file[MAX_PATH], shortcut[MAX_PATH], target[MAX_PATH], at[MAX_PATH] = L"";
    REGSAM view = in32 ? KEY_WOW64_32KEY : KEY_WOW64_64KEY;
    char what[64], got[3 * MAX_PATH];
    HKEY key;
    BOOL in[2];
    DWORD code, size;

    make_key(value, KEY_WOW64_32KEY);
    make_key(value, KEY_WOW64_64KEY);
    wsprintfW(line, L"\"%ls\" /GENINST /S %ls \"%ls\\one.zip\"", rapps, entry, dir);
    run(line, &code);
    wsprintfW(path, L"%ls%ls", UNINSTALL, display);
    in[0] = has_key(path, KEY_WOW64_32KEY, NULL);
    in[1] = has_key(path, KEY_WOW64_64KEY, NULL);
    sprintf(what, "unpack %ls", entry);
    sprintf(got, "exit %lu, 32-bit view %d, 64-bit view %d", code, in[0], in[1]);
    check(in[0] == in32 && in[1] == !in32, what, got);
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, path, 0, KEY_READ | KEY_WRITE | view, &key)) return;

    wsprintfW(folder, L"%ls\\%ls\\archchoices-%ls", dir, in32 ? L"x86" : L"own", entry + 3);
    wsprintfW(file, L"%ls\\one.exe", folder);
    wsprintfW(shortcut, L"%ls\\programs\\archchoices-%ls.lnk", dir, entry + 3);
    size = sizeof(at);
    RegQueryValueExW(key, L"InstallLocation", NULL, NULL, (BYTE *)at, &size);
    link_target(shortcut, target);
    sprintf(what, "folder of %ls", entry);
    sprintf(got, "%ls, shortcut to %ls", at + min(lstrlenW(dir), lstrlenW(at)), target + min(lstrlenW(dir), lstrlenW(target)));
    check(!lstrcmpiW(at, folder) && !lstrcmpiW(target, file) && GetFileAttributesW(file) != INVALID_FILE_ATTRIBUTES, what, got);

    if (how == OLD)
    {
        WCHAR to[MAX_PATH];
        wsprintfW(to, L"%ls\\own\\archchoices-%ls", dir, entry + 3);
        if (!MoveFileW(folder, to)) check(FALSE, what, "not moved");
        RegSetValueExW(key, L"InstallLocation", 0, REG_SZ, (const BYTE *)to, (lstrlenW(to) + 1) * sizeof(WCHAR));
        lstrcpyW(folder, to);
        wsprintfW(file, L"%ls\\one.exe", folder);
    }

    line[0] = 0;
    size = sizeof(line);
    RegQueryValueExW(key, L"QuietUninstallString", NULL, NULL, (BYTE *)line, &size);
    RegCloseKey(key);
    printf("     %ls\n", wcsstr(line, L"/UNINSTALL") ? wcsstr(line, L"/UNINSTALL") : L"(none)");
    if (!line[0]) { check(FALSE, what, "no uninstall command"); return; }
    if (how == BY_NAME) wsprintfW(line, L"\"%ls\" /UNINSTALL /K /S \"%ls\"", rapps, display);
    run(line, &code);
    in[0] = has_key(path, KEY_WOW64_32KEY, NULL);
    in[1] = has_key(path, KEY_WOW64_64KEY, NULL);
    sprintf(what, "uninstall %ls%s", entry, how == OLD ? " from Program Files" : how == BY_NAME ? " by its name" : "");
    sprintf(got, "exit %lu, 32-bit view %d, 64-bit view %d, file %d, shortcut %d", code, in[0], in[1],
            GetFileAttributesW(file) != INVALID_FILE_ATTRIBUTES, GetFileAttributesW(shortcut) != INVALID_FILE_ATTRIBUTES);
    check(!in[0] && !in[1] && GetFileAttributesW(file) == INVALID_FILE_ATTRIBUTES &&
          GetFileAttributesW(shortcut) == INVALID_FILE_ATTRIBUTES, what, got);
    in[0] = has_key(value, KEY_WOW64_32KEY, NULL);
    in[1] = has_key(value, KEY_WOW64_64KEY, NULL);
    sprintf(what, "values of %ls", entry);
    sprintf(got, "left in the 32-bit view %d, in the 64-bit view %d", in[0], in[1]);
    check(in[0] == !in32 && in[1] == in32, what, got);
}

static void rapps(const WCHAR *dir)
{
#define GENERATE(n) "[Generate]\r\nDir=archchoices-" n "\r\nLnk=archchoices-" n ".lnk\r\nDelReg=HKLM\\Software\\archchoices\\removed\r\n"
    static const struct { const WCHAR *name; const char *text; } all[] =
    {
        { L"ac-x86", "[Section]\r\nName=AC x86\r\nCategory=1\r\n[Section.x86]\r\nURLDownload=http://a.invalid/x86\r\n" },
        { L"ac-amd64", "[Section]\r\nName=AC amd64\r\nCategory=1\r\n[Section.amd64]\r\nURLDownload=http://a.invalid/amd64\r\n" },
        { L"ac-arm64", "[Section]\r\nName=AC arm64\r\nCategory=1\r\n[Section.arm64]\r\nURLDownload=http://a.invalid/arm64\r\n" },
        { L"ac-both", "[Section]\r\nName=AC both\r\nCategory=1\r\nScope=Machine\r\nInstaller=Generate\r\nURLDownload=http://a.invalid/general\r\nSizeBytes=1\r\n"
                      "[Section.amd64]\r\nURLDownload=http://a.invalid/amd64\r\n[Section.arm64]\r\nURLDownload=http://a.invalid/arm64\r\n"
                      "[Section.x86]\r\nURLDownload=http://a.invalid/x86\r\n" GENERATE("both") },
        { L"ac-general", "[Section]\r\nName=AC general\r\nCategory=1\r\nScope=Machine\r\nInstaller=Generate\r\nURLDownload=http://a.invalid/general\r\n"
                         GENERATE("general") },
    };
    static const WCHAR settings[] = L"Software\\ReactOS\\RApps";
    static const WCHAR folders[] = L"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders";
    const char *own = native_arm64 ? "arm64" : "amd64";
    WCHAR program[MAX_PATH], path[MAX_PATH], line[1024], old[MAX_PATH] = L"";
    DWORD zero = 0, size = sizeof(old), type = REG_EXPAND_SZ, code;
    BOOL had;
    HKEY key;
    int i;

    GetSystemDirectoryW(program, MAX_PATH);
    lstrcatW(program, L"\\rapps.exe");
    if (GetFileAttributesW(program) == INVALID_FILE_ATTRIBUTES) { printf("no rapps here\n"); return; }

    /* The catalogue is in the user's local folder; point that at ours meanwhile. */
    RegCreateKeyExW(HKEY_CURRENT_USER, folders, 0, NULL, 0, KEY_READ | KEY_WRITE, NULL, &key, NULL);
    had = !RegQueryValueExW(key, L"Local AppData", NULL, &type, (BYTE *)old, &size);
    RegSetValueExW(key, L"Local AppData", 0, REG_SZ, (const BYTE *)dir, (lstrlenW(dir) + 1) * sizeof(WCHAR));
    RegCloseKey(key);
    RegCreateKeyExW(HKEY_CURRENT_USER, settings, 0, NULL, 0, KEY_WRITE, NULL, &key, NULL);
    RegSetValueExW(key, L"bUpdateAtStart", 0, REG_DWORD, (const BYTE *)&zero, sizeof(zero));
    RegCloseKey(key);
    wsprintfW(path, L"%ls\\RApps", dir);
    CreateDirectoryW(path, NULL);
    lstrcatW(path, L"\\appdb");
    CreateDirectoryW(path, NULL);
    for (i = 0; i < ARRAYSIZE(all); i++)
    {
        WCHAR name[40];
        wsprintfW(name, L"%ls.txt", all[i].name);
        put(path, name, all[i].text, strlen(all[i].text));
    }
    put_zip(dir, L"one.zip", "one.exe", "not a program");

    for (i = 0; i < ARRAYSIZE(all); i++)
    {
        static const char *const names[] = { "AC x86", "AC amd64", "AC arm64", "AC both", "AC general" };
        const char *want = i == 0 ? (runs_x86 ? "x86" : NULL) : i == 1 ? (native_x64 ? "amd64" : NULL) :
                           i == 2 ? (native_arm64 ? "arm64" : NULL) : i == 3 ? own : runs_x86 ? "general" : NULL;
        BOOL marked = i == 0 || i == 4;
        char what[40], got[200], url[60], name[40], *out, *u, *m;

        wsprintfW(line, L"\"%ls\" /INFO %ls", program, all[i].name);
        out = run(line, &code);
        sprintf(what, "entry %ls", all[i].name);
        u = strstr(out, "http://");
        m = strstr(out, names[i]);
        sprintf(got, "%.60s from %.60s", m ? m : "-", u ? u : "-");
        for (u = got; *u; u++) if (*u == '\r' || *u == '\n') *u = ' ';
        sprintf(url, "http://a.invalid/%s\r", want ? want : "");
        sprintf(name, "%s%s\r", names[i], marked ? " (32-bit)" : "");
        check(want ? strstr(out, url) && strstr(out, name) : !strstr(out, "http://"), what, got);
    }
    move_folders(dir, FALSE);
    CoInitialize(NULL);
    lstrcpyW(path, UNINSTALL);
    path[lstrlenW(path) - 1] = 0;
    printf("32-bit list of programs at the start: %d\n", has_key(path, KEY_WOW64_32KEY, NULL));
    unpack(program, dir, L"ac-both", L"AC both", FALSE, BY_NAME);
    if (runs_x86)
    {
        unpack(program, dir, L"ac-general", L"AC general", TRUE, NEW);
        unpack(program, dir, L"ac-general", L"AC general", TRUE, OLD);
    }
    unpack(program, dir, L"ac-both", L"AC both", FALSE, NEW);
    CoUninitialize();
    move_folders(dir, TRUE);

    RegOpenKeyExW(HKEY_CURRENT_USER, folders, 0, KEY_WRITE, &key);
    if (had) RegSetValueExW(key, L"Local AppData", 0, type, (BYTE *)old, size);
    else RegDeleteValueW(key, L"Local AppData");
    RegCloseKey(key);
}

/* A folder that takes a file: on the live CD that is %TEMP% on arm64 and the test disk C: on amd64. msi and rapps
 * write temporary files of their own, so it becomes %TEMP% for them too. */
static BOOL work_folder(WCHAR *dir)
{
    WCHAR file[MAX_PATH];
    HANDLE h;
    int i;

    for (i = 0; i < 2; i++)
    {
        if (i == 0) GetTempPathW(MAX_PATH, dir); else lstrcpyW(dir, L"C:\\");
        lstrcatW(dir, L"archchoices");
        CreateDirectoryW(dir, NULL);
        wsprintfW(file, L"%ls\\probe.tmp", dir);
        h = CreateFileW(file, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
        if (h == INVALID_HANDLE_VALUE) continue;
        CloseHandle(h);
        SetEnvironmentVariableW(L"TEMP", dir);
        SetEnvironmentVariableW(L"TMP", dir);
        printf("folder %ls\n", i ? L"on C:" : L"in TEMP");
        return TRUE;
    }
    return FALSE;
}

int main(void)
{
    SYSTEM_INFO info;
    WCHAR dir[MAX_PATH];

    setvbuf(stdout, NULL, _IONBF, 0);
    GetNativeSystemInfo(&info);
    native_x64 = info.wProcessorArchitecture == PROCESSOR_ARCHITECTURE_AMD64;
    native_arm64 = info.wProcessorArchitecture == PROCESSOR_ARCHITECTURE_ARM64;
    runs_x86 = exists(L"\\SysWOW64\\ntdll.dll") && (!native_arm64 || exists(L"\\System32\\libwow64fex.dll"));
    runs_x64 = native_arm64 && exists(L"\\sysamd64\\ntdll.dll") && exists(L"\\System32\\libwowx64fex.dll");
    printf("native %s, x86 programs %d, x64 programs under emulation %d\n", native_arm64 ? "arm64" : "x64", runs_x86, runs_x64);

    if (!work_folder(dir)) { check(FALSE, "folder", "not writable"); return failures; }
    machines();
    msi(dir);
    rapps(dir);
    printf("archchoices: %d failures\n", failures);
    return failures;
}
