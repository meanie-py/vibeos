/* tokengroups: making tokens, filtering them, and switching their groups, from 64-bit and 32-bit programs.
 * NtCreateToken makes a token whose groups can be switched. NtAdjustGroupsToken is called with every buffer length:
 * a short one changes nothing, and the previous groups come back as a list with their SIDs behind it. Then
 * NtFilterToken. The expected answers are Windows 11's. It runs as an administrator and acts as the system, which
 * may make tokens. */
#include <windows.h>
#include <tlhelp32.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

typedef struct { ULONG Length; HANDLE Root; PVOID Name; ULONG Attributes; PVOID Security, Quality; } ATTRIBUTES;
typedef LONG (NTAPI *CREATE)(HANDLE *, ULONG, ATTRIBUTES *, ULONG, LUID *, LARGE_INTEGER *, TOKEN_USER *, TOKEN_GROUPS *, TOKEN_PRIVILEGES *, TOKEN_OWNER *, TOKEN_PRIMARY_GROUP *, TOKEN_DEFAULT_DACL *, TOKEN_SOURCE *);
typedef LONG (NTAPI *ADJUST)(HANDLE, BOOLEAN, TOKEN_GROUPS *, ULONG, TOKEN_GROUPS *, ULONG *);
typedef LONG (NTAPI *FILTER)(HANDLE, ULONG, TOKEN_GROUPS *, TOKEN_PRIVILEGES *, TOKEN_GROUPS *, HANDLE *);
#define ST(x) ((LONG)0x##x)
/* An address where nothing is: reserved and never committed. */
static void *nowhere;
#define NOWHERE nowhere
#define NOT_ALL ST(00000106)

static CREATE create; static ADJUST adjust; static FILTER filter; static int wrong, checks;
static void say(const char *f, ...)
{
    char b[512]; va_list a; int n; DWORD w; HANDLE h = GetStdHandle(STD_OUTPUT_HANDLE);
    n = snprintf(b, sizeof b, "[TOKENGROUPS] %d-bit ", (int)sizeof(void *) * 8);
    va_start(a, f); n += vsnprintf(b + n, sizeof b - n - 2, f, a); va_end(a); if (n > (int)sizeof b - 3) n = sizeof b - 3; b[n++] = '\n'; b[n] = 0;
    if (h && h != INVALID_HANDLE_VALUE) WriteFile(h, b, n, &w, NULL);
    OutputDebugStringA(b);
}
#define ok(c, ...) do { checks++; if (!(c)) { wrong++; say("FAIL " __VA_ARGS__); } } while (0)

enum { ADMINS, USERS, WORLD, BATCH, GUESTS, NETWORK, LABEL, SYSTEM, KINDS };
static BYTE sid[KINDS][SECURITY_MAX_SID_SIZE];
/* The groups of the token under test, and their attributes when it's new. */
static const ULONG fresh[] = { 0xE, 6, 7, 0, 2, 0, 0x60 };
#define GROUPS 7

static BOOL enable(HANDLE t, const char *name)
{
    TOKEN_PRIVILEGES p = { 1 }; p.Privileges[0].Attributes = SE_PRIVILEGE_ENABLED;
    return LookupPrivilegeValueA(NULL, name, &p.Privileges[0].Luid) && AdjustTokenPrivileges(t, FALSE, &p, 0, NULL, NULL) && !GetLastError();
}
/* Acts as a process of that name whose token has the privilege. */
static BOOL become(const char *exe, const char *privilege)
{
    PROCESSENTRY32 e = { sizeof e }; HANDLE s = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0), p, t, d; BOOL done = FALSE, more;
    for (more = Process32First(s, &e); more && !done; more = Process32Next(s, &e)) if (!lstrcmpiA(e.szExeFile, exe) && (p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, e.th32ProcessID))) {
        if (OpenProcessToken(p, TOKEN_DUPLICATE | TOKEN_QUERY, &t)) {
            if (DuplicateTokenEx(t, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenImpersonation, &d)) { done = enable(d, privilege) && SetThreadToken(NULL, d); CloseHandle(d); }
            CloseHandle(t);
        }
        CloseHandle(p);
    }
    CloseHandle(s); return done;
}
/* Whether the token's groups have these attributes. */
static BOOL groups_are(HANDLE t, const ULONG *attributes)
{
    static ULONG_PTR room[512]; TOKEN_GROUPS *g = (void *)room; DWORD n; ULONG i;
    if (!GetTokenInformation(t, TokenGroups, g, sizeof room, &n) || g->GroupCount != GROUPS) return FALSE;
    for (i = 0; i < GROUPS; i++) if (!EqualSid(g->Groups[i].Sid, sid[i]) || g->Groups[i].Attributes != attributes[i]) { say("group %lu is %08lx, not %08lx", i, g->Groups[i].Attributes, attributes[i]); return FALSE; }
    return TRUE;
}
/* A list of the groups in `which`, a digit each, all with `attributes`. */
static TOKEN_GROUPS *list(const char *which, ULONG attributes)
{
    static ULONG_PTR room[2][40]; static int turn; TOKEN_GROUPS *g = (void *)room[turn ^= 1]; SID_AND_ATTRIBUTES *s = g->Groups;
    for (g->GroupCount = 0; *which; which++, g->GroupCount++) { s[g->GroupCount].Sid = sid[*which - '0']; s[g->GroupCount].Attributes = attributes; }
    return g;
}
static ULONG_PTR previous[128]; static ULONG length;
static BOOL untouched(ULONG from) { for (; from < sizeof previous; from++) if (((BYTE *)previous)[from] != 0xCC) return FALSE; return TRUE; }
/* The bytes of `n` groups with their 16-byte SIDs, for this program and for the kernel. */
static ULONG bytes(ULONG n) { return sizeof(void *) + n * (sizeof(SID_AND_ATTRIBUTES) + 16); }
static ULONG kernel_bytes(ULONG n) { return 8 + n * 32; }
static LONG go(HANDLE t, BOOLEAN reset, TOKEN_GROUPS *l, ULONG room)
{
    memset(previous, 0xCC, sizeof previous); length = 0xDDDD;
    return adjust(t, reset, l, room, (void *)previous, &length);
}
/* The previous state holds the groups in `which`, which were `was`. */
static void came_back(const char *what, const char *which, const ULONG *was)
{
    TOKEN_GROUPS *g = (void *)previous; SID_AND_ATTRIBUTES *s = g->Groups; ULONG i, n = strlen(which), at = bytes(n) - 16 * n;
    ok(length == bytes(n), "%s: %lu bytes, not %lu", what, length, bytes(n)); ok(g->GroupCount == n, "%s: %lu groups, not %lu", what, g->GroupCount, n);
    ok(untouched(n ? bytes(n) : 8), "%s: bytes that aren't the answer's", what);
    if (g->GroupCount == n) for (i = 0; i < n; i++, at += 16) {
        int k = which[i] - '0'; BOOL there = (BYTE *)s[i].Sid == (BYTE *)previous + at;
        ok(there, "%s: SID %lu at %p, not %p", what, i, s[i].Sid, (BYTE *)previous + at); ok(there && EqualSid(s[i].Sid, sid[k]), "%s: SID %lu is another", what, i); ok(s[i].Attributes == was[k], "%s: group %lu was %08lx, not %08lx", what, i, s[i].Attributes, was[k]);
    }
}
static void groups(HANDLE t)
{
    static const ULONG off[] = { 0xA, 2, 7, 0, 2, 0, 0x60 }, all[] = { 0xE, 6, 7, 0, 6, 0, 0x60 }, one_off[] = { 0xE, 2, 7, 0, 6, 0, 0x60 };
    HANDLE c; ULONG room, need = kernel_bytes(2); LONG st;
    for (room = 0; room <= need + 40; room++) { /* each on a copy that is as new */
        if (!DuplicateTokenEx(t, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &c)) { ok(0, "no copy: %lu", GetLastError()); return; }
        st = go(c, FALSE, list("401", 0), room); /* Guests is off already */
        ok(st == (room < need ? ST(C0000023) : 0), "off, %lu bytes: %08lx", room, st);
        if (room < need) { ok(length == need, "off, %lu bytes: %lu needed, not %lu", room, length, need); ok(untouched(0), "off, %lu bytes: written", room); } else came_back("off", "01", fresh);
        ok(groups_are(c, room < need ? fresh : off), "off, %lu bytes: wrong groups after it", room); CloseHandle(c);
    }
    st = go(t, FALSE, list("4", 0), 400); ok(!st, "nothing to do: %08lx", st); came_back("nothing to do", "", fresh);
    st = go(t, FALSE, list("401", 0), 400); ok(!st, "off: %08lx", st); came_back("off", "01", fresh); ok(groups_are(t, off), "off: wrong groups");
    st = go(t, FALSE, list("401", SE_GROUP_ENABLED), 400); ok(!st, "on: %08lx", st); came_back("on", "014", off); ok(groups_are(t, all), "on: wrong groups");
    st = go(t, FALSE, list("2", 0), 400); ok(st == ST(C000005D), "a mandatory group off: %08lx", st); ok(!length && untouched(0), "a mandatory group off: %lu bytes", length);
    st = go(t, FALSE, list("12", 0), 400); ok(st == ST(C000005D), "one that is mandatory: %08lx", st); ok(!length && untouched(0), "one that is mandatory: %lu bytes", length); ok(groups_are(t, all), "one that is mandatory: wrong groups");
    st = go(t, FALSE, list("17", 0), 400); ok(st == NOT_ALL, "one that isn't there: %08lx", st); came_back("one that isn't there", "1", all); ok(groups_are(t, one_off), "one that isn't there: wrong groups");
    st = go(t, FALSE, list("11", 0), 400); ok(st == NOT_ALL, "one twice: %08lx", st); came_back("one twice", "", fresh);
    st = go(t, TRUE, NULL, 400); ok(!st, "reset: %08lx", st); came_back("reset", "1", one_off); ok(groups_are(t, all), "reset: wrong groups");
    /* Windows' 32-bit ntdll reads the list even then. */
    st = go(t, TRUE, NOWHERE, 400); if (sizeof(void *) == 8 || st != ST(C0000005)) { ok(!st, "reset with a bad list: %08lx", st); came_back("reset with a bad list", "", fresh); }
    st = go(t, FALSE, NULL, 400); ok(st == ST(C000000D), "no list: %08lx", st); ok(untouched(0), "no list: written");
    st = go(t, FALSE, NOWHERE, 400); ok(st == ST(C0000005), "a bad list: %08lx", st);
    st = go(t, FALSE, list("", 0), 400); ok(!st, "an empty list: %08lx", st); came_back("an empty list", "", fresh);
    st = adjust(t, FALSE, list("01", 0), 400, (void *)previous, NULL); ok(st == ST(C0000005), "no length pointer: %08lx", st); ok(groups_are(t, all), "no length pointer: wrong groups");
    st = adjust(t, FALSE, list("01", 0), 400, NOWHERE, &length); ok(st == ST(C0000005), "a bad buffer: %08lx", st);
    if (sizeof(void *) == 8) ok(groups_are(t, all), "a bad buffer: wrong groups"); else adjust(t, TRUE, NULL, 0, NULL, NULL); /* a 32-bit program's groups have changed on Windows */
    length = 0xDDDD; st = adjust(t, FALSE, list("1", 0), 0, NULL, &length); ok(!st && length == 0xDDDD, "no buffer: %08lx, %lu", st, length); ok(groups_are(t, one_off), "no buffer: wrong groups");
    st = adjust(t, TRUE, NULL, 0, NULL, NULL); ok(!st && groups_are(t, all), "reset without a buffer: %08lx", st);
    st = go((HANDLE)0x1234560, FALSE, list("1", 0), 400); ok(st == ST(C0000008), "a bad handle: %08lx", st);
}
static ULONG count_of(HANDLE t, TOKEN_INFORMATION_CLASS c) { static ULONG_PTR b[512]; DWORD n; return GetTokenInformation(t, c, b, sizeof b, &n) ? *(ULONG *)b : ~0u; }
static void filters(HANDLE t)
{
    static const ULONG denied[] = { 0x10, 6, 7, 0, 0x10, 0, 0x60 }; static ULONG_PTR b[512]; TOKEN_GROUPS *g = (void *)b; SID_AND_ATTRIBUTES *s = g->Groups;
    TOKEN_PRIVILEGES p = { 1, { { { 23 }, 0 } } }; HANDLE r = NULL; LONG st; DWORD n;
    st = filter(t, 0, list("40", 0), &p, list("12", 0), &r); ok(!st, "filter: %08lx", st);
    if (!st) {
        ok(groups_are(r, denied), "filter: wrong groups"); ok(count_of(r, TokenPrivileges) == 2, "filter: %lu privileges", count_of(r, TokenPrivileges));
        ok(GetTokenInformation(r, TokenRestrictedSids, g, sizeof b, &n) && g->GroupCount == 2 && EqualSid(s[0].Sid, sid[1]) && EqualSid(s[1].Sid, sid[2]) && s[0].Attributes == 7 && s[1].Attributes == 7, "filter: %lu limits, error %lu", g->GroupCount, GetLastError());
        CloseHandle(r);
    }
    st = filter(t, 0, list("2", 0), NULL, NULL, &r); ok(!st, "filter a mandatory group: %08lx", st);
    if (!st) { ok(GetTokenInformation(r, TokenGroups, g, sizeof b, &n) && g->GroupCount > 2 && s[2].Attributes == 0x10, "a mandatory group filtered: %08lx", s[2].Attributes); CloseHandle(r); }
    st = filter(t, 0, NULL, NULL, NULL, &r); ok(!st && groups_are(r, fresh), "filter nothing: %08lx", st); if (!st) CloseHandle(r);
    st = filter(t, DISABLE_MAX_PRIVILEGE, NULL, NULL, NULL, &r); ok(!st && count_of(r, TokenPrivileges) == 1, "filter all privileges: %08lx", st); if (!st) CloseHandle(r);
    st = filter(t, 0, list("0", SE_GROUP_ENABLED), NULL, NULL, &r); ok(!st, "a group with attributes: %08lx", st); if (!st) CloseHandle(r);
    st = filter(t, 0, NULL, NULL, list("1", SE_GROUP_ENABLED), &r); ok(st == ST(C000000D), "a limit with attributes: %08lx", st); if (!st) CloseHandle(r);
    st = filter(t, 0, NOWHERE, NULL, NULL, &r); ok(st == ST(C0000005), "bad groups: %08lx", st);
    st = filter(t, 0, NULL, NOWHERE, NULL, &r); ok(st == ST(C0000005), "bad privileges: %08lx", st);
    st = filter(t, 0, NULL, NULL, NOWHERE, &r); ok(st == ST(C0000005), "bad limits: %08lx", st);
    st = filter(t, 0, NULL, NULL, NULL, NOWHERE); ok(st == ST(C0000005), "a bad place for the handle: %08lx", st);
}
static LONG make(HANDLE *t, TOKEN_GROUPS *g, int owner, int primary, int dacl)
{
    static BYTE acl[200]; LUID session = { 0x3e7 }; LARGE_INTEGER never; SECURITY_QUALITY_OF_SERVICE q = { sizeof q, SecurityImpersonation, 0, FALSE }; ATTRIBUTES a = { sizeof a, 0, 0, 0, 0, &q };
    TOKEN_USER u = { { sid[SYSTEM], 0 } }; TOKEN_OWNER o = { sid[ADMINS] }; TOKEN_PRIMARY_GROUP p = { sid[primary] }; TOKEN_SOURCE from = { "test" }; TOKEN_DEFAULT_DACL d = { (ACL *)acl };
    struct { ULONG n; LUID_AND_ATTRIBUTES p[3]; } may = { 3, { { { 23 }, 3 }, { { 20 }, 0 }, { { 19 }, 2 } } };
    never.QuadPart = 0x7fffffffffffffffLL; AllocateLocallyUniqueId(&from.SourceIdentifier); InitializeAcl(d.DefaultDacl, sizeof acl, ACL_REVISION); AddAccessAllowedAce(d.DefaultDacl, ACL_REVISION, GENERIC_ALL, sid[SYSTEM]);
    *t = NULL; return create(t, TOKEN_ALL_ACCESS, &a, TokenPrimary, &session, &never, &u, g, (void *)&may, owner ? &o : NULL, &p, dacl ? &d : NULL, &from);
}
static void creates(TOKEN_GROUPS *g)
{
    HANDLE t; LONG st; ULONG_PTR b[64]; DWORD n; TOKEN_GROUPS none = { 0 }; SID_AND_ATTRIBUTES *s = g->Groups;
    st = make(&t, g, 1, USERS, 1); ok(!st, "make: %08lx", st);
    if (!st) { ok(GetTokenInformation(t, TokenOwner, b, sizeof b, &n) && EqualSid((PSID)b[0], sid[ADMINS]), "make: another owner"); ok(GetTokenInformation(t, TokenPrimaryGroup, b, sizeof b, &n) && EqualSid((PSID)b[0], sid[USERS]), "make: another primary group");
        ok(GetTokenInformation(t, TokenUser, b, sizeof b, &n) && EqualSid((PSID)b[0], sid[SYSTEM]), "make: another user"); ok(GetTokenInformation(t, TokenDefaultDacl, b, sizeof b, &n) && b[0] && ((ACL *)b[0])->AceCount == 1, "make: another DACL"); ok(count_of(t, TokenPrivileges) == 3, "make: %lu privileges", count_of(t, TokenPrivileges)); CloseHandle(t); }
    st = make(&t, g, 0, USERS, 0); ok(!st, "make without owner and DACL: %08lx", st);
    if (!st) { ok(GetTokenInformation(t, TokenOwner, b, sizeof b, &n) && EqualSid((PSID)b[0], sid[SYSTEM]), "without an owner: not the user"); ok(GetTokenInformation(t, TokenDefaultDacl, b, sizeof b, &n) && !b[0], "without a DACL: one"); CloseHandle(t); }
    st = make(&t, &none, 0, SYSTEM, 1); ok(!st, "make without groups: %08lx", st); if (!st) CloseHandle(t);
    st = make(&t, NOWHERE, 1, USERS, 1); ok(st == ST(C0000005), "make with bad groups: %08lx", st);
    s[1].Sid = NOWHERE; st = make(&t, g, 1, USERS, 1); ok(st == ST(C0000005), "make with a bad SID: %08lx", st); s[1].Sid = sid[1];
}
/* The right that a handle needs for its token to be opened: the limited query is enough. */
static void rights(void)
{
    HANDLE h, t;
    h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, GetCurrentProcessId()); ok(OpenProcessToken(h, TOKEN_QUERY, &t), "a process's token with the limited query: %lu", GetLastError()); CloseHandle(t); CloseHandle(h);
    h = OpenProcess(PROCESS_VM_READ, FALSE, GetCurrentProcessId()); ok(!OpenProcessToken(h, TOKEN_QUERY, &t) && GetLastError() == ERROR_ACCESS_DENIED, "a process's token with another right: %lu", GetLastError()); CloseHandle(h);
    h = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, FALSE, GetCurrentThreadId()); ok(OpenThreadToken(h, TOKEN_QUERY, TRUE, &t), "a thread's token with the limited query: %lu", GetLastError()); CloseHandle(t); CloseHandle(h);
}
static int test(void)
{
    static const WELL_KNOWN_SID_TYPE kind[] = { WinBuiltinAdministratorsSid, WinBuiltinUsersSid, WinWorldSid, WinBatchSid, WinBuiltinGuestsSid, WinNetworkSid, WinMediumLabelSid, WinLocalSystemSid };
    ULONG_PTR room[40]; TOKEN_GROUPS *g = (void *)room; SID_AND_ATTRIBUTES *s = g->Groups; HANDLE own, t; LONG st; DWORD n; int i; HMODULE ntdll = GetModuleHandleA("ntdll.dll");
    create = (CREATE)(void *)GetProcAddress(ntdll, "NtCreateToken"); adjust = (ADJUST)(void *)GetProcAddress(ntdll, "NtAdjustGroupsToken"); filter = (FILTER)(void *)GetProcAddress(ntdll, "NtFilterToken");
    for (i = 0; i < KINDS; i++) { n = sizeof sid[i]; CreateWellKnownSid(kind[i], NULL, sid[i], &n); }
    nowhere = VirtualAlloc(NULL, 0x10000, MEM_RESERVE, PAGE_NOACCESS);
    OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &own); enable(own, SE_DEBUG_NAME);
    /* lsass's token lets in only the system. */
    if (!become("winlogon.exe", SE_TCB_NAME)) { say("FAIL can't act as the system: %lu", GetLastError()); return 1; }
    if (!become("lsass.exe", SE_CREATE_TOKEN_NAME) && !become("winlogon.exe", SE_CREATE_TOKEN_NAME)) { say("FAIL may not make tokens: %lu", GetLastError()); return 1; }
    for (i = 0, g->GroupCount = GROUPS; i < GROUPS; i++) { s[i].Sid = sid[i]; s[i].Attributes = fresh[i]; }
    rights();
    creates(g);
    st = make(&t, g, 1, USERS, 1); ok(!st && groups_are(t, fresh), "make: %08lx or wrong groups", st);
    if (!st) { filters(t); groups(t); }
    SetThreadToken(NULL, NULL); say("%d checks, %d wrong", checks, wrong); return wrong != 0;
}
int main(int argc, char **argv)
{
    int bad = test();
    if (sizeof(void *) == 8 && argc < 2) {
        STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; char cmd[MAX_PATH]; DWORD code = ~0u;
        ExpandEnvironmentStringsA("%SystemRoot%\\bin\\tokengroups32.exe", cmd, sizeof cmd);
        if (!CreateProcessA(NULL, cmd, NULL, NULL, TRUE, 0, NULL, NULL, &si, &pi)) say("FAIL the 32-bit program doesn't start: %lu", GetLastError());
        else if (WaitForSingleObject(pi.hProcess, 200000) != WAIT_OBJECT_0) TerminateProcess(pi.hProcess, 98);
        else GetExitCodeProcess(pi.hProcess, &code);
        say("32-bit program: %lu", code); say("done %s", bad || code ? "FAIL" : "PASS"); bad = bad || code;
    }
    (void)argv; return bad;
}
