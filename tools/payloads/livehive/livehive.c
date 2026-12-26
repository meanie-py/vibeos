/* The settings of the user a live CD logs on: loaded from a drive that cannot be written, changed
 * in memory, and gone after a logoff. Verdict: "[LIVEHIVE] done VERDICT=PASS|FAIL".
 *
 * Logged on, it runs twice: it checks the settings, logs off, and checks them again after the next
 * logon. Without a logon (VIBEOS_QEMU_NOLOGON=1) nobody uses the hive, so it loads and unloads it.
 * On an installed system, with this CD in the drive, the same load has to fail; there a setting is
 * written, the system restarts, and the setting has to be there still. */
#include <windows.h>
#include <sddl.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) do { DbgPrint("[LIVEHIVE] " __VA_ARGS__); } while (0)
static int failures;
#define CHECK(c, ...) do { if (c) SAY("ok   " __VA_ARGS__); else { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)
#ifndef FILE_READ_ONLY_VOLUME
#define FILE_READ_ONLY_VOLUME 0x80000
#endif
#define MARKER "SOFTWARE\\livehive-test"

static BOOL enable(const char *name)
{
    HANDLE t; TOKEN_PRIVILEGES p = { 1 };
    OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &t);
    LookupPrivilegeValueA(NULL, name, &p.Privileges[0].Luid);
    p.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
    AdjustTokenPrivileges(t, FALSE, &p, 0, NULL, NULL);
    BOOL ok = GetLastError() == ERROR_SUCCESS;
    CloseHandle(t);
    return ok;
}

static LONG read_value(HKEY root, const char *key, const char *value, char out[64])
{
    HKEY k; DWORD n = 64; LONG e;
    out[0] = 0;
    if ((e = RegOpenKeyExA(root, key, 0, KEY_QUERY_VALUE, &k))) return e;
    e = RegQueryValueExA(k, value, NULL, NULL, (BYTE *)out, &n);
    RegCloseKey(k);
    return e;
}

static LONG write_value(HKEY root, const char *key, const char *value, const char *data)
{
    HKEY k; LONG e = RegCreateKeyExA(root, key, 0, NULL, 0, KEY_SET_VALUE, NULL, &k, NULL);
    if (e) return e;
    e = RegSetValueExA(k, value, 0, REG_SZ, (const BYTE *)data, lstrlenA(data) + 1);
    RegCloseKey(k);
    return e;
}

static BOOL exists(HKEY root, const char *key)
{
    HKEY k;
    if (RegOpenKeyExA(root, key, 0, KEY_READ, &k)) return FALSE;
    RegCloseKey(k);
    return TRUE;
}

/* A program must be able to write here, unless the whole drive can't be written, as on a CD. */
static void folder(const char *variable)
{
    char dir[MAX_PATH] = "", file[MAX_PATH + 32];
    if (!GetEnvironmentVariableA(variable, dir, sizeof(dir))) {
        SAY("info %%%s%% is not set\n", variable); /* SYSTEM has no %APPDATA% */
        return;
    }
    snprintf(file, sizeof(file), "%s\\livehive.tmp", dir);
    HANDLE f = CreateFileA(file, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_FLAG_DELETE_ON_CLOSE, NULL);
    DWORD e = f == INVALID_HANDLE_VALUE ? GetLastError() : 0, flags = 0;
    char root[] = "?:\\"; root[0] = dir[0];
    BOOL cd = GetVolumeInformationA(root, NULL, 0, NULL, NULL, &flags, NULL, 0) && (flags & FILE_READ_ONLY_VOLUME);
    CHECK(!e || cd, "%%%s%% = %s: creating a file: %lu%s\n", variable, dir, e, cd ? ", on a CD" : "");
    if (f != INVALID_HANDLE_VALUE) CloseHandle(f);
    snprintf(file, sizeof(file), "%s\\livehive.ini", dir);
    BOOL ok = WritePrivateProfileStringA("a", "b", "c", file);
    e = ok ? 0 : GetLastError();
    CHECK(ok || cd, "%%%s%%: writing an .ini file: %lu\n", variable, e);
    DeleteFileA(file);
}

static void settings(const char *sid, int round)
{
    char a[64], b[64], path[256], dir[MAX_PATH] = "";
    LONG e;

    CHECK(exists(HKEY_USERS, sid), "round %d: HKEY_USERS\\%s is there\n", round, sid);
    GetEnvironmentVariableA("USERPROFILE", dir, sizeof(dir));
    CHECK(dir[0] && GetFileAttributesA(dir) != INVALID_FILE_ATTRIBUTES, "round %d: USERPROFILE=%s\n", round, dir);

    /* A RAM disk keeps the settings, a CD cannot. */
    char root[] = "?:\\"; DWORD flags = 0; root[0] = dir[0];
    GetVolumeInformationA(root, NULL, 0, NULL, NULL, &flags, NULL, 0);
    BOOL kept = round > 1 && !(flags & FILE_READ_ONLY_VOLUME);
    e = read_value(HKEY_CURRENT_USER, "Software\\livehive-test", "v", a);
    CHECK(kept ? !e && !lstrcmpA(a, "plain") : e == ERROR_FILE_NOT_FOUND, "round %d: %s kept from an earlier logon (%ld)\n", round, kept ? "settings are" : "nothing is", e);
    e = read_value(HKEY_CURRENT_USER, "Control Panel\\Mouse", "DoubleClickSpeed", a);
    CHECK(!e && (!lstrcmpA(a, "432")) == kept, "round %d: DoubleClickSpeed starts as %ld '%s'\n", round, e, a);
    e = write_value(HKEY_CURRENT_USER, "Software\\livehive-test", "v", "by HKCU");
    snprintf(path, sizeof(path), "%s\\Software\\livehive-test", sid);
    LONG e2 = read_value(HKEY_USERS, path, "v", b);
    CHECK(!e && !e2 && !lstrcmpA(b, "by HKCU"), "round %d: HKCU write %ld, HKEY_USERS read %ld '%s'\n", round, e, e2, b);
    e = write_value(HKEY_USERS, path, "v", "by HKU");
    e2 = read_value(HKEY_CURRENT_USER, "Software\\livehive-test", "v", a);
    CHECK(!e && !e2 && !lstrcmpA(a, "by HKU"), "round %d: HKEY_USERS write %ld, HKCU read %ld '%s'\n", round, e, e2, a);

    /* win32k's way in: it writes under \Registry\User\<SID> itself. */
    CHECK(SystemParametersInfoA(SPI_SETDOUBLECLICKTIME, 432, NULL, SPIF_UPDATEINIFILE), "round %d: SPI_SETDOUBLECLICKTIME\n", round);
    e = read_value(HKEY_CURRENT_USER, "Control Panel\\Mouse", "DoubleClickSpeed", a);
    CHECK(!e && !lstrcmpA(a, "432"), "round %d: DoubleClickSpeed %ld '%s'\n", round, e, a);

    e = RegFlushKey(HKEY_CURRENT_USER);
    CHECK(!e, "round %d: RegFlushKey %ld\n", round, e);

    /* The rights are the user's own, not only those of Administrators. */
    HANDLE own, r, t; HKEY k;
    PSID admins; ConvertStringSidToSidA("S-1-5-32-544", &admins);
    SID_AND_ATTRIBUTES deny = { admins, 0 };
    OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &own);
    if (CreateRestrictedToken(own, DISABLE_MAX_PRIVILEGE, 1, &deny, 0, NULL, 0, NULL, &r) &&
        DuplicateTokenEx(r, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenImpersonation, &t)) {
        SetThreadToken(NULL, t);
        e = RegOpenKeyExA(HKEY_USERS, sid, 0, KEY_ALL_ACCESS, &k);
        e2 = write_value(HKEY_USERS, path, "v", "plain");
        SetThreadToken(NULL, NULL);
        if (!e) RegCloseKey(k);
        CHECK(!e && !e2, "round %d: without Administrators: open %ld, write %ld\n", round, e, e2);
    } else CHECK(0, "restricted token: %lu\n", GetLastError());
    folder("TEMP"); folder("APPDATA"); folder("USERPROFILE");
}

/* Loads and unloads the CD's hive twice. */
static void load_twice(void)
{
    char file[MAX_PATH], v[64];
    GetWindowsDirectoryA(file, sizeof(file));
    lstrcpyA(file + 2, "\\Users\\Default\\ntuser.dat");
    char root[] = "?:\\"; DWORD flags = 0; root[0] = file[0];
    GetVolumeInformationA(root, NULL, 0, NULL, NULL, &flags, NULL, 0);
    for (int round = 1; round <= 2; round++) {
        LONG e = RegLoadKeyA(HKEY_USERS, "livehive", file);
        CHECK(!e, "load %d of %s: %ld\n", round, file, e);
        if (e) return;
        e = read_value(HKEY_USERS, "livehive\\Software\\livehive-test", "v", v);
        CHECK(round > 1 && !(flags & FILE_READ_ONLY_VOLUME) ? !e : e == ERROR_FILE_NOT_FOUND, "load %d: a value from an earlier load: %ld\n", round, e);
        CHECK(exists(HKEY_USERS, "livehive\\Control Panel\\Desktop"), "load %d: holds the default settings\n", round);
        LONG w = write_value(HKEY_USERS, "livehive\\Software\\livehive-test", "v", "x");
        e = read_value(HKEY_USERS, "livehive\\Software\\livehive-test", "v", v);
        CHECK(!w && !e && !lstrcmpA(v, "x"), "load %d: write %ld, read %ld '%s'\n", round, w, e, v);
        HKEY k = NULL;
        RegOpenKeyExA(HKEY_USERS, "livehive\\Control Panel\\Desktop", 0, KEY_READ, &k);
        e = RegFlushKey(k);
        CHECK(!e, "load %d: RegFlushKey %ld\n", round, e);
        e = RegUnLoadKeyA(HKEY_USERS, "livehive");
        CHECK(e == ERROR_ACCESS_DENIED, "load %d: unload with a key open: %ld\n", round, e);
        /* The kernel drops a closed key's last reference seconds later; unloading must not wait. */
        DWORD start = GetTickCount();
        RegCloseKey(k);
        e = RegUnLoadKeyA(HKEY_USERS, "livehive");
        CHECK(!e, "load %d: unload right after the last close: %ld (%lu ms)\n", round, e, GetTickCount() - start);
    }
}

/* A hive that cannot be written still does not load on an installed system. */
static void installed(void)
{
    char root[] = "A:\\", file[64]; int tried = 0;
    for (; root[0] <= 'Z'; root[0]++) {
        if (GetDriveTypeA(root) != DRIVE_CDROM) continue;
        snprintf(file, sizeof(file), "%sUsers\\Default\\ntuser.dat", root);
        if (GetFileAttributesA(file) == INVALID_FILE_ATTRIBUTES) continue;
        LONG e = RegLoadKeyA(HKEY_USERS, "livehive", file);
        CHECK(e, "installed: loading %s is refused (%ld)\n", file, e);
        if (!e) RegUnLoadKeyA(HKEY_USERS, "livehive");
        tried++;
    }
    CHECK(tried, "installed: %d hives on CDs tried\n", tried);
}

/* TRUE if the system is restarting. */
static BOOL installed_setting(void)
{
    char v[64], dir[MAX_PATH] = "";
    GetEnvironmentVariableA("USERPROFILE", dir, sizeof(dir));
    CHECK(dir[0] && !strstr(dir, "Default"), "installed: a profile of the user's own: %s\n", dir);
    if (exists(HKEY_LOCAL_MACHINE, MARKER)) {
        LONG e = read_value(HKEY_CURRENT_USER, "Software\\livehive-test", "v", v);
        CHECK(!e && !lstrcmpA(v, "kept"), "installed: after a restart the setting reads %ld '%s'\n", e, v);
        read_value(HKEY_LOCAL_MACHINE, MARKER, "failures", v);
        failures += atoi(v);
        return FALSE;
    }
    LONG e = write_value(HKEY_CURRENT_USER, "Software\\livehive-test", "v", "kept");
    CHECK(!e, "installed: writing a setting: %ld\n", e);
    snprintf(v, sizeof(v), "%d", failures);
    write_value(HKEY_LOCAL_MACHINE, MARKER, "failures", v);
    /* Whatever started this program only does so once. */
    GetModuleFileNameA(NULL, dir, sizeof(dir));
    e = write_value(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce", "livehive", dir);
    CHECK(!e, "installed: starting again after the restart: %ld\n", e);
    enable("SeShutdownPrivilege");
    SAY("restarting, %d failures so far\n", failures);
    if (ExitWindowsEx(EWX_REBOOT | EWX_FORCE, 0)) return TRUE;
    CHECK(0, "restart: %lu\n", GetLastError());
    return FALSE;
}

int main(void)
{
    HANDLE t; DWORD n; char *sid; TOKEN_USER *me = (TOKEN_USER *)malloc(256);
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &t);
    GetTokenInformation(t, TokenUser, me, 256, &n);
    ConvertSidToStringSidA(me->User.Sid, &sid);
    BOOL live = exists(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Control\\MiniNT");
    SAY("runs as %s, %s\n", sid, live ? "live CD" : "installed");
    TOKEN_PRIVILEGES *p = (TOKEN_PRIVILEGES *)malloc(4096);
    GetTokenInformation(t, TokenPrivileges, p, 4096, &n);
    for (DWORD i = 0; i < p->PrivilegeCount; i++) {
        char name[64]; n = sizeof(name);
        if (LookupPrivilegeNameA(NULL, &p->Privileges[i].Luid, name, &n)) SAY("info holds %s, %s\n", name, p->Privileges[i].Attributes & SE_PRIVILEGE_ENABLED ? "enabled" : "disabled");
    }
    BOOL can_load = enable("SeRestorePrivilege") && enable("SeBackupPrivilege");
    CHECK(can_load, "may load hives\n");

    if (!live) {
        installed();
        if (installed_setting()) return 0;
    }
    else if (!lstrcmpA(sid, "S-1-5-18")) {
        load_twice();
        folder("TEMP"); folder("APPDATA"); folder("USERPROFILE");
    }
    else if (!exists(HKEY_LOCAL_MACHINE, MARKER)) {
        settings(sid, 1);
        char count[16]; snprintf(count, sizeof(count), "%d", failures);
        write_value(HKEY_LOCAL_MACHINE, MARKER, "failures", count);
        /* Without it, somebody has to log on by hand for the second round. */
        write_value(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon", "ForceAutoLogon", "1");
        SAY("logging off, %d failures so far\n", failures);
        if (ExitWindowsEx(EWX_LOGOFF | EWX_FORCE, 0)) return 0;
        CHECK(0, "logoff: %lu\n", GetLastError());
    } else {
        char count[64]; read_value(HKEY_LOCAL_MACHINE, MARKER, "failures", count);
        failures += atoi(count);
        settings(sid, 2);
    }
    SAY("done VERDICT=%s (%d failures)\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
