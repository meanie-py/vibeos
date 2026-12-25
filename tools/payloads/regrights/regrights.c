/* Who may read and write the registry's sensitive keys, and what a new key inherits. Runs as
 * SYSTEM or an administrator, prints each key's DACL, then tries the keys as an ordinary user:
 * a token with only Users, Everyone, Authenticated Users and Interactive.
 * Verdict: "[REGRIGHTS] done VERDICT=PASS|FAIL". The expectations hold on Windows 11 too. */
#include <windows.h>
#include <sddl.h>
#include <wincred.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) do { DbgPrint("[REGRIGHTS] " __VA_ARGS__); printf("[REGRIGHTS] " __VA_ARGS__); fflush(stdout); } while (0)
static int failures, own_token;
#define CHECK(c, ...) do { if (!(c)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

typedef LONG NTSTATUS;
typedef struct { ULONG Length; HANDLE Root; PVOID Name; ULONG Attributes; PVOID Sd; PVOID Qos; } OA;
NTSTATUS NTAPI NtCreateToken(PHANDLE, ACCESS_MASK, OA *, TOKEN_TYPE, PLUID, PLARGE_INTEGER, PTOKEN_USER,
                             PTOKEN_GROUPS, PTOKEN_PRIVILEGES, PTOKEN_OWNER, PTOKEN_PRIMARY_GROUP,
                             PTOKEN_DEFAULT_DACL, PTOKEN_SOURCE);

NTSTATUS NTAPI NtOpenKey(PHANDLE, ACCESS_MASK, OA *);

enum { NONE = 0, READ = 1, WRITE = 2 };
/* may: what an ordinary user may do. -1: print only, the systems differ or the key is optional. */
static const struct { const char *path; int may; } keys[] = {
    { "SAM", READ }, /* the root may be read; what it holds may not */
    { "SAM\\SAM", NONE },
    { "SAM\\SAM\\Domains", NONE },
    { "SAM\\SAM\\Domains\\Account\\Users", NONE },
    { "SECURITY", NONE },
    { "SECURITY\\Policy", NONE },
    { "SECURITY\\Policy\\Secrets", NONE },
    { "SECURITY\\Policy\\Accounts", NONE },
    { "SOFTWARE", READ },
    { "SOFTWARE\\Microsoft", READ },
    { "SOFTWARE\\Classes", READ },
    { "SOFTWARE\\Policies", READ },
    { "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run", READ },
    { "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon", READ },
    { "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\ProfileList", READ },
    { "SYSTEM", READ },
    { "SYSTEM\\CurrentControlSet\\Control", READ },
    { "SYSTEM\\CurrentControlSet\\Control\\Lsa", READ },
    { "SYSTEM\\CurrentControlSet\\Control\\SecurePipeServers\\winreg", -1 },
    { "SYSTEM\\CurrentControlSet\\Services", READ },
    { "SYSTEM\\CurrentControlSet\\Services\\EventLog", READ },
    { "SYSTEM\\CurrentControlSet\\Services\\EventLog\\Security", NONE },
    { "SYSTEM\\CurrentControlSet\\Services\\RpcSs", READ },
    { "SYSTEM\\CurrentControlSet\\Services\\RpcSs\\Security", -1 },
    { "SYSTEM\\CurrentControlSet\\Services\\Schedule\\Jobs", NONE }, /* Windows: another key */
    { "SYSTEM\\CurrentControlSet\\Enum", READ },
    { "SYSTEM\\Setup", READ },
    { "HARDWARE", READ },
    { "HARDWARE\\DEVICEMAP", READ },
    { "HARDWARE\\DESCRIPTION\\System", READ },
};

static void enable(const char *name)
{
    HANDLE t; TOKEN_PRIVILEGES p = { 1 };
    OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &t);
    if (LookupPrivilegeValueA(NULL, name, &p.Privileges[0].Luid)) {
        p.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
        AdjustTokenPrivileges(t, FALSE, &p, 0, NULL, NULL);
    }
    CloseHandle(t);
}

static PSID sid(const char *s) { PSID p = NULL; ConvertStringSidToSidA(s, &p); return p; }

/* An impersonation token for a made-up ordinary user. NtCreateToken needs SeCreateTokenPrivilege,
 * which SYSTEM has here; on Windows, where even an administrator lacks it, a restricted copy of
 * our own token stands in: Administrators deny-only and no privileges. */
static HANDLE ordinary_user(void)
{
    HANDLE t = NULL, own, r;
    enable("SeCreateTokenPrivilege");
    OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &own);
    TOKEN_STATISTICS st; DWORD n;
    GetTokenInformation(own, TokenStatistics, &st, sizeof(st), &n);
    TOKEN_USER user = { { sid("S-1-5-21-11-22-33-1001"), 0 } };
    static const char *g[] = { "S-1-5-32-545", "S-1-1-0", "S-1-5-11", "S-1-5-4" };
    struct { DWORD Count; SID_AND_ATTRIBUTES g[4]; } groups = { 4 };
    for (int i = 0; i < 4; i++) {
        groups.g[i].Sid = sid(g[i]);
        groups.g[i].Attributes = SE_GROUP_MANDATORY | SE_GROUP_ENABLED | SE_GROUP_ENABLED_BY_DEFAULT;
    }
    TOKEN_PRIVILEGES none = { 0 };
    TOKEN_OWNER owner = { user.User.Sid };
    TOKEN_PRIMARY_GROUP pg = { groups.g[0].Sid };
    TOKEN_SOURCE src = { "regright" };
    SECURITY_QUALITY_OF_SERVICE qos = { sizeof(qos), SecurityImpersonation, 0, FALSE };
    OA oa = { sizeof(oa), NULL, NULL, 0, NULL, &qos };
    LARGE_INTEGER never; never.QuadPart = 0x7fffffffffffffffLL;
    NTSTATUS s = NtCreateToken(&t, TOKEN_ALL_ACCESS, &oa, TokenImpersonation, &st.AuthenticationId, &never,
                               &user, (PTOKEN_GROUPS)&groups, &none, &owner, &pg, NULL, &src);
    if (s >= 0) { SAY("ordinary user: a token of its own\n"); own_token = 1; return t; }
    SID_AND_ATTRIBUTES deny = { sid("S-1-5-32-544"), 0 };
    TOKEN_USER *me = (TOKEN_USER *)malloc(256);
    GetTokenInformation(own, TokenUser, me, 256, &n);
    if (EqualSid(me->User.Sid, sid("S-1-5-18"))) { SAY("FAIL NtCreateToken 0x%lx as SYSTEM\n", s); failures++; return NULL; }
    if (!CreateRestrictedToken(own, DISABLE_MAX_PRIVILEGE, 1, &deny, 0, NULL, 0, NULL, &r) ||
        !DuplicateTokenEx(r, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenImpersonation, &t))
        { SAY("FAIL restricted token: %lu\n", GetLastError()); failures++; return NULL; }
    SAY("ordinary user: our own token without Administrators (NtCreateToken 0x%lx)\n", s);
    return t;
}

static void show(const char *path)
{
    HKEY k; LONG e = RegOpenKeyExA(HKEY_LOCAL_MACHINE, path, REG_OPTION_BACKUP_RESTORE, READ_CONTROL, &k);
    if (e) { SAY("%s: open for its rights: %ld\n", path, e); return; }
    static BYTE sd[4096]; DWORD n = sizeof(sd); LPSTR s = NULL;
    e = RegGetKeySecurity(k, DACL_SECURITY_INFORMATION, sd, &n);
    if (e || !ConvertSecurityDescriptorToStringSecurityDescriptorA(sd, SDDL_REVISION_1, DACL_SECURITY_INFORMATION, &s, NULL))
        SAY("%s: reading its rights: %ld %lu\n", path, e, GetLastError());
    else { SAY("%s: %.380s\n", path, s); LocalFree(s); }
    RegCloseKey(k);
}

static int may_in(HKEY root, HANDLE user, const char *path, REGSAM want)
{
    HKEY k = NULL; LONG e;
    SetThreadToken(NULL, user);
    e = RegOpenKeyExA(root, path, 0, want, &k);
    SetThreadToken(NULL, NULL);
    if (!e) RegCloseKey(k);
    return e == ERROR_SUCCESS ? 1 : e == ERROR_ACCESS_DENIED ? 0 : -(int)e;
}

static int may(HANDLE user, const char *path, REGSAM want) { return may_in(HKEY_LOCAL_MACHINE, user, path, want); }

/* Walks every key, SYSTEM reading, and prints what the ordinary user may do with each key where
 * that differs from its parent: r = read values, w = change it in any way. */
static unsigned long walked;
static void walk(HANDLE user, HKEY parent, const char *name, char *path, size_t len, int above)
{
    static const REGSAM writes[] = { KEY_SET_VALUE, KEY_CREATE_SUB_KEY, KEY_CREATE_LINK, DELETE, WRITE_DAC, WRITE_OWNER };
    HKEY k; DWORD i, n; char sub[260]; int a = 0;
    LONG e = RegOpenKeyExA(parent, name, REG_OPTION_OPEN_LINK, KEY_READ, &k);
    if (e) { SAY("walk ? %s (%ld)\n", path, e); return; }
    walked++;
    HKEY u;
    SetThreadToken(NULL, user);
    if (!RegOpenKeyExA(parent, name, REG_OPTION_OPEN_LINK, KEY_QUERY_VALUE, &u)) { a |= READ; RegCloseKey(u); }
    for (i = 0; i < sizeof(writes) / sizeof(writes[0]); i++)
        if (!RegOpenKeyExA(parent, name, REG_OPTION_OPEN_LINK, writes[i], &u)) { a |= WRITE; RegCloseKey(u); }
    SetThreadToken(NULL, NULL);
    if (a != above) SAY("walk %c%c %s\n", a & READ ? 'r' : '-', a & WRITE ? 'w' : '-', path);
    for (i = 0; ; i++) {
        n = sizeof(sub);
        if (RegEnumKeyExA(k, i, sub, &n, NULL, NULL, NULL, NULL)) break;
        if (len + n + 2 > 2048) { SAY("walk ? %s: path too long\n", path); continue; }
        snprintf(path + len, 2048 - len, "\\%s", sub);
        walk(user, k, sub, path, len + 1 + n, a);
        path[len] = 0;
    }
    RegCloseKey(k);
}

/* A credential that SYSTEM saves stays readable to SYSTEM and to nobody else. Ours are kept in
 * the registry, under HKEY_USERS\.DEFAULT for SYSTEM; Windows has no such key. */
static void credentials(HANDLE user)
{
    static const char KEY[] = ".DEFAULT\\Software\\Wine\\Credential Manager";
    CREDENTIALA c = { 0 }, *back = NULL;
    c.Type = CRED_TYPE_GENERIC;
    c.TargetName = "regrights-test";
    c.UserName = "nobody";
    c.CredentialBlob = (BYTE *)"test";
    c.CredentialBlobSize = 4;
    c.Persist = CRED_PERSIST_LOCAL_MACHINE;
    CHECK(CredWriteA(&c, 0), "CredWrite: %lu\n", GetLastError());
    CHECK(CredReadA(c.TargetName, c.Type, 0, &back) && back->CredentialBlobSize == 4 && !memcmp(back->CredentialBlob, "test", 4),
          "CredRead: %lu\n", GetLastError());
    int r = may_in(HKEY_USERS, user, KEY, KEY_READ);
    SAY("saved credentials: user: read %d\n", r);
    CHECK(r != 1, "%s: an ordinary user can read it\n", KEY);
    CHECK(CredDeleteA(c.TargetName, c.Type, 0), "CredDelete: %lu\n", GetLastError());
}

/* The two roots, opened by name: this program's own HKEY_LOCAL_MACHINE was opened as SYSTEM. */
static void roots(HANDLE user)
{
    static const WCHAR *const names[] = { L"\\Registry\\Machine", L"\\Registry\\User" };
    for (int i = 0; i < 2; i++) {
        struct { USHORT Length, MaximumLength; const WCHAR *Buffer; } name = { wcslen(names[i]) * 2, wcslen(names[i]) * 2, names[i] };
        OA oa = { sizeof(oa), NULL, &name, 0x40 /* OBJ_CASE_INSENSITIVE */, NULL, NULL };
        HANDLE k; NTSTATUS r, w;
        SetThreadToken(NULL, user);
        if ((r = NtOpenKey(&k, KEY_READ, &oa)) >= 0) CloseHandle(k);
        if ((w = NtOpenKey(&k, KEY_CREATE_SUB_KEY, &oa)) >= 0) CloseHandle(k);
        SetThreadToken(NULL, NULL);
        SAY("%ls: user: read 0x%lx create 0x%lx\n", names[i], r, w);
        CHECK(r >= 0 && w < 0, "%ls: read 0x%lx create 0x%lx\n", names[i], r, w);
    }
}

/* A new key gets its parent's inheritable ACEs; one made with a descriptor keeps that one, and
 * passes its own on. */
static void inheritance(HANDLE user)
{
    static const char ROOT[] = "SOFTWARE\\regrights-test";
    static const struct { const char *name, *sddl; int read, write; } made[] = {
        { "", "D:P(A;CI;KA;;;SY)(A;CI;KA;;;BA)(A;CI;KR;;;BU)(A;;KA;;;S-1-5-4)", 1, 1 },
        { "\\plain", NULL, 1, 0 },          /* Users' KR is inheritable, Interactive's KA is not */
        { "\\plain\\deeper", NULL, 1, 0 },
        { "\\closed", "D:P(A;CI;KA;;;SY)(A;CI;KA;;;BA)", 0, 0 },
        { "\\closed\\inside", NULL, 0, 0 },
        { "\\closed\\open", "D:P(A;;KA;;;SY)(A;;KA;;;BA)(A;;KR;;;WD)", 1, 0 },
    };
    char path[128]; int i, n = sizeof(made) / sizeof(made[0]);
    for (i = 0; i < n; i++) {
        SECURITY_ATTRIBUTES sa = { sizeof(sa) }; HKEY k; LONG e;
        snprintf(path, sizeof(path), "%s%s", ROOT, made[i].name);
        if (made[i].sddl && !ConvertStringSecurityDescriptorToSecurityDescriptorA(made[i].sddl, SDDL_REVISION_1, &sa.lpSecurityDescriptor, NULL))
            { SAY("FAIL sddl %d: %lu\n", i, GetLastError()); failures++; }
        e = RegCreateKeyExA(HKEY_LOCAL_MACHINE, path, 0, NULL, 0, KEY_ALL_ACCESS, made[i].sddl ? &sa : NULL, &k, NULL);
        CHECK(e == 0, "creating %s: %ld\n", path, e);
        if (!e) RegCloseKey(k);
    }
    for (i = 0; i < n; i++) {
        snprintf(path, sizeof(path), "%s%s", ROOT, made[i].name);
        show(path);
        int r = may(user, path, KEY_READ), w = may(user, path, KEY_SET_VALUE);
        CHECK(r == made[i].read && w == made[i].write, "%s: read %d write %d, expected %d %d\n", path, r, w, made[i].read, made[i].write);
    }
    while (n--) { snprintf(path, sizeof(path), "%s%s", ROOT, made[n].name); RegDeleteKeyA(HKEY_LOCAL_MACHINE, path); }
}

int main(void)
{
    enable("SeBackupPrivilege");
    HANDLE user = ordinary_user();
    if (user) {
        for (int i = 0; i < (int)(sizeof(keys) / sizeof(keys[0])); i++) {
            int r = may(user, keys[i].path, KEY_READ), v = may(user, keys[i].path, KEY_QUERY_VALUE), w = may(user, keys[i].path, KEY_SET_VALUE), c = may(user, keys[i].path, KEY_CREATE_SUB_KEY);
            show(keys[i].path);
            SAY("  user: read %d query %d set %d create %d\n", r, v, w, c);
            if (keys[i].may < 0) continue;
            CHECK(w != 1 && c != 1, "%s: an ordinary user can write it\n", keys[i].path);
            if (keys[i].may == NONE) CHECK(r != 1 && v != 1, "%s: an ordinary user can read it\n", keys[i].path);
            else CHECK(r == 1, "%s: an ordinary user cannot read it (%d)\n", keys[i].path, r);
        }
        roots(user);
        inheritance(user);
        credentials(user);
    }
    if (own_token) { /* not on Windows: hundreds of thousands of keys */
        static char path[2048];
        strcpy(path, "HKLM"); walk(user, HKEY_LOCAL_MACHINE, "", path, 4, -1);
        strcpy(path, "HKU"); walk(user, HKEY_USERS, "", path, 3, -1);
        SAY("walk done: %lu keys\n", walked);
    } else SAY("INFO registry walk: NOT RUN as this user, only in the boot without a logon\n");
    SAY("done VERDICT=%s (%d failures)\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
