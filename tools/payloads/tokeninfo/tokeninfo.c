/* tokeninfo: what NtQueryInformationToken gives a 32-bit program, and what NtSetInformationToken takes from it.
 * The 64-bit program makes three tokens (a restricted one, one with a single restricting SID, one of an ordinary
 * user) and hands them to the 32-bit one, which has its own as well. That checks each answer against the layout of 32-bit Windows: the fixed part, each list
 * followed by its SIDs in the same order, nothing between them; and with every buffer length from 0 up that a
 * short one gets the length and nothing else. It passes on Windows 11 too:
 * tokeninfo32.exe goes into %SystemRoot%\\bin, or runs alone without the user's token. */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>
#ifdef _WIN64
#include <lm.h>
#endif

typedef LONG (NTAPI *QUERY)(HANDLE, ULONG, void *, ULONG, ULONG *);
typedef LONG (NTAPI *SET)(HANDLE, ULONG, void *, ULONG);
#define TOO_SMALL ((LONG)0xC0000023)
#define BAD_ADDRESS ((LONG)0xC0000005)
#define BAD_HANDLE ((LONG)0xC0000008)

static QUERY query; static SET set; static int wrong, checks;
static void say(const char *f, ...)
{
    char b[512]; va_list a; int n; DWORD w; HANDLE h = GetStdHandle(STD_OUTPUT_HANDLE);
    va_start(a, f); n = vsnprintf(b, sizeof b, f, a); va_end(a);
    if (h && h != INVALID_HANDLE_VALUE) WriteFile(h, b, n < (int)sizeof b ? n : (int)sizeof b - 1, &w, NULL);
    OutputDebugStringA(b);
}
#define ok(c, f, ...) do { checks++; if (!(c)) { wrong++; say("[TOKENINFO] FAIL %s class %lu: " f "\n", who, cls, __VA_ARGS__); } } while (0)

static ULONG_PTR store[4096];
static const char *who; static ULONG cls;
/* where the next part of the answer has to start */
static ULONG next;
static ULONG at(const void *p) { return (ULONG)((ULONG_PTR)p - (ULONG_PTR)store); }
static void sid_next(const void *p, ULONG room)
{
    ok(at(p) == next, "a SID at %lu, not %lu", at(p), next);
    if (at(p) >= room || !IsValidSid((PSID)p)) { ok(0, "no SID at %lu", at(p)); return; }
    next += GetLengthSid((PSID)p);
}
static void list_next(const SID_AND_ATTRIBUTES *s, ULONG n, ULONG room)
{
    ULONG i;
    ok(at(s) == next, "a list at %lu, not %lu", at(s), next);
    if (n > 200 || next + n * sizeof *s > room) { ok(0, "a list of %lu", n); return; }
    next += n * sizeof *s;
    for (i = 0; i < n; i++) sid_next(s[i].Sid, room);
}
static void layout(ULONG room)
{
    TOKEN_GROUPS *g = (void *)store; TOKEN_GROUPS_AND_PRIVILEGES *p = (void *)store; ULONG from;
    next = 0;
    switch (cls) {
    case TokenUser: case TokenIntegrityLevel: list_next((void *)store, 1, room); break;
    case TokenGroups: case TokenRestrictedSids: case TokenLogonSid: next = 4; list_next(g->Groups, g->GroupCount, room); break;
    case TokenOwner: case TokenPrimaryGroup: next = 4; sid_next(*(void **)store, room); break;
    case TokenDefaultDacl: { ACL *a = *(ACL **)store; next = 4; if (!a) break;
        ok(at(a) == 4 && IsValidAcl(a), "no ACL at %lu", at(a)); next += at(a) == 4 ? a->AclSize : 0; break; }
    case TokenGroupsAndPrivileges:
        next = from = sizeof *p; list_next(p->Sids, p->SidCount, room); ok(p->SidLength == next - from, "%lu bytes of SIDs, not %lu", p->SidLength, next - from);
        from = next;
        if (p->RestrictedSidCount) list_next(p->RestrictedSids, p->RestrictedSidCount, room); else ok(!p->RestrictedSids, "a list without entries at %p", p->RestrictedSids);
        ok(p->RestrictedSidLength == next - from, "%lu bytes of restricting SIDs, not %lu", p->RestrictedSidLength, next - from);
        ok(at(p->Privileges) == next && p->PrivilegeLength == p->PrivilegeCount * sizeof(LUID_AND_ATTRIBUTES), "privileges at %lu (%lu), %lu bytes", at(p->Privileges), next, p->PrivilegeLength);
        next += p->PrivilegeLength; break;
    }
    /* for TokenGroupsAndPrivileges Windows 11 asks for the 64-bit program's length */
    ok(cls == TokenGroupsAndPrivileges ? next <= room : next == room, "the parts end at %lu of %lu", next, room);
}
static void read_class(HANDLE t)
{
    ULONG need = 0, got, i, k; LONG st = query(t, cls, NULL, 0, &need); int clean = 1, lengths = 1;
    ok(st == TOO_SMALL && need && need < sizeof store - 64, "asked for the length: %08lx/%lu", st, need);
    if (st != TOO_SMALL || !need || need >= sizeof store - 64) return;
    for (i = 0; i <= need + 8; i++) {
        memset(store, 0xCC, sizeof store); got = 0; st = query(t, cls, store, i, &got);
        if (st != (i < need ? TOO_SMALL : 0)) { ok(0, "length %lu of %lu: %08lx", i, need, st); return; }
        /* Windows 11 gives another length with a whole TokenGroupsAndPrivileges */
        if (got != need && !(cls == TokenGroupsAndPrivileges && i >= need)) lengths = 0;
        for (k = i < need ? 0 : need; k < need + 64; k++) if (((BYTE *)store)[k] != 0xCC) clean = 0;
    }
    ok(lengths, "a length other than %lu", need); ok(clean, "bytes that aren't the answer's (%lu)", need);
    memset(store, 0xCC, sizeof store); st = query(t, cls, store, need, &got);
    ok(st == 0, "%08lx", st); if (!st) layout(need);
}
static void bad_arguments(HANDLE t)
{
    ULONG got = 0; LONG st; int list = cls == TokenGroups || cls == TokenRestrictedSids || cls == TokenLogonSid; BYTE *b = (BYTE *)store;
    st = query(t, cls, store, sizeof store, NULL); ok(st == (list ? BAD_ADDRESS : 0), "no length pointer: %08lx", st);
    st = query(t, cls, (void *)0x10000, 2048, &got); ok(st == BAD_ADDRESS, "a bad buffer: %08lx", st);
    st = query(t, cls, b + 1, 2048, &got); ok(st == 0, "an odd address: %08lx", st);
    st = query((HANDLE)0x1234560, cls, store, sizeof store, &got); ok(st == BAD_HANDLE, "a bad handle: %08lx", st);
}
/* The first entry of a list of SIDs, as the caller finds it. */
static int has(HANDLE t, ULONG c, PSID sid, ULONG attributes, ULONG mask)
{
    TOKEN_GROUPS *g = (void *)store; ULONG i, got; cls = c;
    if (query(t, c, store, sizeof store, &got) || g->GroupCount > 200) return 0;
    for (i = 0; i < g->GroupCount; i++) if (IsValidSid(g->Groups[i].Sid) && EqualSid(g->Groups[i].Sid, sid)) return (g->Groups[i].Attributes & mask) == attributes;
    return 0;
}
static void sets(HANDLE own)
{
    HANDLE t; BYTE users[SECURITY_MAX_SID_SIZE], low[SECURITY_MAX_SID_SIZE], user[512], acl[256]; DWORD n = sizeof users, got; LONG st; void *none = NULL;
    TOKEN_MANDATORY_LABEL label; TOKEN_DEFAULT_DACL dacl = { (ACL *)acl }; TOKEN_USER *u = (void *)user; TOKEN_OWNER owner; TOKEN_PRIMARY_GROUP group;
    who = "set"; cls = 0;
    if (!DuplicateTokenEx(own, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &t)) { ok(0, "no token of its own: %lu", GetLastError()); return; }
    CreateWellKnownSid(WinBuiltinUsersSid, NULL, users, &n); n = sizeof low; CreateWellKnownSid(WinLowLabelSid, NULL, low, &n);
    cls = TokenUser; st = query(t, cls, u, sizeof user, &got); ok(!st, "%08lx", st); if (st) return;
    cls = TokenDefaultDacl; InitializeAcl(dacl.DefaultDacl, sizeof acl, ACL_REVISION); AddAccessAllowedAce(dacl.DefaultDacl, ACL_REVISION, GENERIC_ALL, users);
    st = set(t, cls, &dacl, sizeof dacl); ok(!st, "%08lx", st);
    st = query(t, cls, store, sizeof store, &got); ok(!st && *(ACL **)store && (*(ACL **)store)->AceCount == 1 && IsValidAcl(*(ACL **)store), "read back: %08lx", st);
    st = set(t, cls, &none, sizeof none); ok(!st, "no DACL: %08lx", st);
    st = query(t, cls, store, sizeof store, &got); ok(!st && got == 4 && !*(void **)store, "none read back: %08lx/%lu", st, got);
    cls = TokenOwner; owner.Owner = u->User.Sid; st = set(t, cls, &owner, sizeof owner); ok(!st, "%08lx", st);
    st = query(t, cls, store, sizeof store, &got); ok(!st && EqualSid(*(PSID *)store, u->User.Sid), "read back: %08lx", st);
    cls = TokenPrimaryGroup; group.PrimaryGroup = users; st = set(t, cls, &group, sizeof group); ok(!st, "%08lx", st);
    st = query(t, cls, store, sizeof store, &got); ok(!st && EqualSid(*(PSID *)store, users), "read back: %08lx", st);
    st = set(t, cls, (void *)0x10000, sizeof group); ok(st == BAD_ADDRESS, "a bad address: %08lx", st);
    st = set(t, cls, &group, 3); ok(st < 0, "a length of 3: %08lx", st);
    cls = TokenIntegrityLevel; label.Label.Sid = low; label.Label.Attributes = SE_GROUP_INTEGRITY; st = set(t, cls, &label, sizeof label + GetLengthSid(low)); ok(!st, "%08lx", st);
    st = query(t, cls, store, sizeof store, &got);
    ok(!st && EqualSid(*(PSID *)store, low) && ((ULONG *)store)[1] == (SE_GROUP_INTEGRITY | SE_GROUP_INTEGRITY_ENABLED), "read back: %08lx, attributes %lx", st, ((ULONG *)store)[1]);
    CloseHandle(t);
}
static BOOL restricted(HANDLE own, int which, HANDLE *out)
{
    BYTE users[SECURITY_MAX_SID_SIZE], world[SECURITY_MAX_SID_SIZE]; DWORD n = sizeof users; SID_AND_ATTRIBUTES limit[2] = { { 0 } }, off = { 0 };
    CreateWellKnownSid(WinBuiltinUsersSid, NULL, users, &n); n = sizeof world; CreateWellKnownSid(WinWorldSid, NULL, world, &n);
    limit[0].Sid = users; limit[1].Sid = world; off.Sid = users;
    return which ? CreateRestrictedToken(own, 0, 0, NULL, 0, NULL, 1, limit, out) : CreateRestrictedToken(own, DISABLE_MAX_PRIVILEGE, 1, &off, 0, NULL, 2, limit, out);
}
#ifdef _WIN64
static WCHAR name[] = L"tokeninfo1", password[] = L"Made-Up-4-Test!";
/* An ordinary user, a member of Users only. */
static HANDLE user(void)
{
    USER_INFO_1 info = { name, password, 0, USER_PRIV_USER, NULL, NULL, UF_SCRIPT | UF_DONT_EXPIRE_PASSWD, NULL };
    LOCALGROUP_MEMBERS_INFO_3 member = { name }; WCHAR group[100], domain[100]; BYTE users[SECURITY_MAX_SID_SIZE];
    DWORD n = sizeof users, g = ARRAYSIZE(group), d = ARRAYSIZE(domain), e; SID_NAME_USE use; HANDLE t = NULL;
    NetUserDel(NULL, name);
    if ((e = NetUserAdd(NULL, 1, (BYTE *)&info, NULL))) { say("[TOKENINFO] no user: %lu\n", e); return NULL; }
    CreateWellKnownSid(WinBuiltinUsersSid, NULL, users, &n);
    if (LookupAccountSidW(NULL, users, group, &g, domain, &d, &use)) NetLocalGroupAddMembers(NULL, group, 3, (BYTE *)&member, 1);
    if (!LogonUserW(name, L".", password, LOGON32_LOGON_INTERACTIVE, LOGON32_PROVIDER_DEFAULT, &t)) say("[TOKENINFO] no logon: %lu\n", GetLastError());
    NetUserDel(NULL, name);
    return t;
}
#else
static HANDLE user(void) { return NULL; }
#endif
static ULONG number(const char *s) { ULONG v = 0; while (*s >= '0' && *s <= '9') v = v * 10 + *s++ - '0'; return v; }

int main(int argc, char **argv)
{
    static const ULONG classes[] = { TokenUser, TokenGroups, TokenOwner, TokenPrimaryGroup, TokenDefaultDacl, TokenRestrictedSids, TokenGroupsAndPrivileges, TokenIntegrityLevel, TokenLogonSid };
    static const char *const names[] = { "own", "restricted", "one-sid", "user" };
    HANDLE t[4] = { 0 }; ULONG i, k; BYTE users[SECURITY_MAX_SID_SIZE], admins[SECURITY_MAX_SID_SIZE]; DWORD n = sizeof users, m = sizeof admins;
    HMODULE ntdll = GetModuleHandleA("ntdll.dll");
    query = (QUERY)(void *)GetProcAddress(ntdll, "NtQueryInformationToken"); set = (SET)(void *)GetProcAddress(ntdll, "NtSetInformationToken");
    OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &t[0]);
    if (sizeof(void *) == 8 || argc < 4) for (i = 1; i < 3; i++) if (!restricted(t[0], i - 1, &t[i])) { say("[TOKENINFO] done FAIL: no restricted token, error %lu\n", GetLastError()); return 1; }
    if (sizeof(void *) == 8) {
        STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; char path[MAX_PATH], cmd[MAX_PATH + 40]; DWORD code = ~0u;
        if (!(t[3] = user())) { say("[TOKENINFO] done FAIL: no token of an ordinary user\n"); return 1; }
        for (i = 1; i < 4; i++) SetHandleInformation(t[i], HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
        ExpandEnvironmentStringsA("%SystemRoot%\\bin\\tokeninfo32.exe", path, sizeof path);
        snprintf(cmd, sizeof cmd, "%s %lu %lu %lu", path, (ULONG)(ULONG_PTR)t[1], (ULONG)(ULONG_PTR)t[2], (ULONG)(ULONG_PTR)t[3]);
        if (!CreateProcessA(NULL, cmd, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) say("[TOKENINFO] the 32-bit program doesn't start: %lu\n", GetLastError());
        else if (WaitForSingleObject(pi.hProcess, 200000) != WAIT_OBJECT_0) TerminateProcess(pi.hProcess, 98);
        else GetExitCodeProcess(pi.hProcess, &code);
        say("[TOKENINFO] done %s\n", code ? "FAIL" : "PASS");
        return code != 0;
    }
    for (i = 1; argc == 4 && i < 4; i++) t[i] = (HANDLE)(ULONG_PTR)number(argv[i]);
    for (k = 0; k < 4; k++) for (i = 0; i < ARRAYSIZE(classes); i++) {
        ULONG need; if (!t[k]) break;
        who = names[k]; cls = classes[i];
        if (cls == TokenLogonSid && query(t[k], cls, NULL, 0, &need) == (LONG)0xC0000225) { say("[TOKENINFO] %s: no logon SID\n", who); continue; }
        read_class(t[k]); if (!k) bad_arguments(t[k]);
    }
    CreateWellKnownSid(WinBuiltinUsersSid, NULL, users, &n);
    who = "own"; ok(has(t[0], TokenGroups, users, SE_GROUP_ENABLED, SE_GROUP_ENABLED | SE_GROUP_USE_FOR_DENY_ONLY), "%s", "Users isn't an enabled group");
    who = "restricted"; ok(has(t[1], TokenGroups, users, SE_GROUP_USE_FOR_DENY_ONLY, SE_GROUP_ENABLED | SE_GROUP_USE_FOR_DENY_ONLY), "%s", "Users isn't for denying only");
    ok(has(t[1], TokenRestrictedSids, users, SE_GROUP_ENABLED, SE_GROUP_ENABLED), "%s", "Users doesn't restrict");
    if (t[3]) {
        CreateWellKnownSid(WinBuiltinAdministratorsSid, NULL, admins, &m);
        who = "user"; ok(has(t[3], TokenGroups, users, SE_GROUP_ENABLED, SE_GROUP_ENABLED | SE_GROUP_USE_FOR_DENY_ONLY), "%s", "Users isn't an enabled group");
        ok(!has(t[3], TokenGroups, admins, 0, 0), "%s", "an administrator");
    }
    sets(t[0]);
    say("[TOKENINFO] 32-bit: %d checks, %d wrong\n", checks, wrong);
    return wrong != 0;
}
