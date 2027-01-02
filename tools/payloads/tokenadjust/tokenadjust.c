/* tokenadjust: what NtAdjustPrivilegesToken changes, and the previous state it returns. Each case works on a copy of
 * the program's own token. Afterwards the privileges that weren't asked for are there unchanged and in order, those
 * asked for are changed or gone, and the previous state holds what was changed. As on Windows 11 it has room for at
 * least one entry, and removed privileges aren't in it. Passes on Windows 11: start tokenadjust32.exe or 64 alone. */
#include <windows.h>
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

typedef LONG (NTAPI *ADJUST)(HANDLE, BOOLEAN, void *, ULONG, void *, ULONG *);
#define TOO_SMALL ((LONG)0xC0000023)
#define NOT_ALL_ASSIGNED ((LONG)0x00000106)
enum { MOST = 64 };
typedef struct { ULONG PrivilegeCount; LUID_AND_ATTRIBUTES Privileges[MOST]; } PRIVILEGES;

static ADJUST adjust; static int checks, wrong; static const char *name; static ULONG action;
static void say(const char *f, ...)
{
    char b[512]; va_list a; int n; DWORD w; HANDLE h = GetStdHandle(STD_OUTPUT_HANDLE);
    va_start(a, f); n = vsnprintf(b, sizeof b, f, a); va_end(a);
    if (h && h != INVALID_HANDLE_VALUE) WriteFile(h, b, n < (int)sizeof b ? n : (int)sizeof b - 1, &w, NULL);
    OutputDebugStringA(b);
}
#define ok(c, f, ...) do { checks++; if (!(c)) { wrong++; say("[TOKENADJUST] FAIL %d-bit, %s, attributes %lx: " f "\n", (int)sizeof(void *) * 8, name, action, __VA_ARGS__); } } while (0)

static BOOL read(HANDLE t, PRIVILEGES *p) { DWORD n; memset(p, 0, sizeof *p); return GetTokenInformation(t, TokenPrivileges, p, sizeof *p, &n); }

/* `pick` has a bit for each privilege of the token; bit 31 is the last one, bit 30 the one before. */
static void one(HANDLE own, const char *what, ULONG pick, ULONG attributes, int stranger)
{
    HANDLE t; PRIVILEGES before, asked, now; ULONG i, k, got, need, changed = 0; LONG st, want = stranger ? NOT_ALL_ASSIGNED : 0; BYTE prev[sizeof(PRIVILEGES) + 8]; PRIVILEGES *p = (void *)prev;
    int first;
    name = what; action = attributes;
    for (first = 1; first >= 0; first--) {  /* once with the previous state, once without */
        if (!DuplicateTokenEx(own, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &t) || !read(t, &before)) { ok(0, "no token: %lu", GetLastError()); return; }
        ok(before.PrivilegeCount >= 4 && before.PrivilegeCount <= 29, "%lu privileges", before.PrivilegeCount); if (before.PrivilegeCount < 4) return;
        for (changed = asked.PrivilegeCount = i = 0; i < before.PrivilegeCount; i++) {
            if (!(pick >> i & 1) && !(i + 1 == before.PrivilegeCount && pick >> 31) && !(i + 2 == before.PrivilegeCount && (pick >> 30 & 1))) continue;
            asked.Privileges[asked.PrivilegeCount].Luid = before.Privileges[i].Luid; asked.Privileges[asked.PrivilegeCount++].Attributes = attributes;
            if (!(attributes & SE_PRIVILEGE_REMOVED) && (before.Privileges[i].Attributes & SE_PRIVILEGE_ENABLED) != attributes) changed++;
        }
        if (stranger) { asked.Privileges[asked.PrivilegeCount].Luid.LowPart = 0x7777; asked.Privileges[asked.PrivilegeCount].Luid.HighPart = 0; asked.Privileges[asked.PrivilegeCount++].Attributes = attributes; }
        need = 4 + (changed ? changed : 1) * sizeof(LUID_AND_ATTRIBUTES);
        if (first) for (k = 0; k < need; k++) {  /* a buffer that is too short: its length, and no change */
            memset(prev, 0xCC, sizeof prev); got = 0; st = adjust(t, FALSE, &asked, k, prev, &got);
            for (i = 0; i < sizeof prev && prev[i] == 0xCC; i++) ;
            if (st != TOO_SMALL || got != need || i != sizeof prev) { ok(0, "%lu of %lu bytes: %08lx, length %lu", k, need, st, got); break; }
        }
        ok(read(t, &now) && !memcmp(&now, &before, sizeof now), "%s", "a short buffer changes the token");
        memset(prev, 0xCC, sizeof prev); got = 0;
        st = adjust(t, FALSE, &asked, first ? need : 0, first ? prev : NULL, first ? &got : NULL);
        ok(st == want, "%08lx", st);
        if (first) {
            ok(got == need && p->PrivilegeCount == changed, "previous state: %lu in %lu bytes, not %lu in %lu", p->PrivilegeCount, got, changed, need);
            for (i = need; i < sizeof prev && prev[i] == 0xCC; i++) ;
            ok(i == sizeof prev, "byte %lu behind the previous state", i);
        }
        read(t, &now);
        for (changed = k = i = 0; i < before.PrivilegeCount; i++) {
            LUID_AND_ATTRIBUTES *b = &before.Privileges[i], *n = &now.Privileges[k]; ULONG j, expect = b->Attributes;
            for (j = 0; j < asked.PrivilegeCount && memcmp(&asked.Privileges[j].Luid, &b->Luid, sizeof(LUID)); j++) ;
            if (j < asked.PrivilegeCount) {
                if (attributes & SE_PRIVILEGE_REMOVED) continue;
                expect = (expect & ~SE_PRIVILEGE_ENABLED) | attributes;
                if (expect != b->Attributes) { if (first) ok(!memcmp(&p->Privileges[changed], b, sizeof *b), "previous entry %lu", changed); changed++; }
            }
            ok(k < now.PrivilegeCount && !memcmp(&n->Luid, &b->Luid, sizeof(LUID)) && n->Attributes == expect, "privilege %lu (%lx) is %lx with %lx, not %lx", i, b->Luid.LowPart, n->Luid.LowPart, n->Attributes, expect);
            k++;
        }
        ok(now.PrivilegeCount == k, "%lu stay, not %lu", now.PrivilegeCount, k);
        if (first && !(attributes & SE_PRIVILEGE_REMOVED)) {  /* the previous state gives back what was */
            st = adjust(t, FALSE, prev, 0, NULL, NULL); read(t, &now);
            ok(!st && !memcmp(&now, &before, sizeof now), "given back: %08lx", st);
        }
        CloseHandle(t);
    }
}

/* One call removes a privilege and changes the two behind it: only those two are in the previous state. */
static void mixed(HANDLE own)
{
    HANDLE t; PRIVILEGES before, asked = { 3 }, prev, now; ULONG i, got = 0, need = 4 + 2 * sizeof(LUID_AND_ATTRIBUTES); LONG st;
    name = "one goes, two change"; action = 0;
    if (!DuplicateTokenEx(own, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenPrimary, &t) || !read(t, &before) || before.PrivilegeCount < 4) { ok(0, "no token: %lu", GetLastError()); return; }
    for (i = 0; i < 3; i++) { asked.Privileges[i].Luid = before.Privileges[i].Luid; asked.Privileges[i].Attributes = i ? ~before.Privileges[i].Attributes & SE_PRIVILEGE_ENABLED : SE_PRIVILEGE_REMOVED; }
    memset(&prev, 0xCC, sizeof prev); st = adjust(t, FALSE, &asked, need, &prev, &got);
    ok(!st && got == need && prev.PrivilegeCount == 2 && !memcmp(prev.Privileges, before.Privileges + 1, need - 4), "%08lx, previous state: %lu in %lu bytes", st, prev.PrivilegeCount, got);
    for (i = 1; i < 3; i++) before.Privileges[i].Attributes ^= SE_PRIVILEGE_ENABLED;
    read(t, &now); ok(now.PrivilegeCount == before.PrivilegeCount - 1 && !memcmp(now.Privileges, before.Privileges + 1, now.PrivilegeCount * sizeof(LUID_AND_ATTRIBUTES)), "%lu stay, or not as they should", now.PrivilegeCount);
    CloseHandle(t);
}

int main(int argc, char **argv)
{
    static const ULONG actions[] = { SE_PRIVILEGE_REMOVED, SE_PRIVILEGE_ENABLED, 0 };
    HANDLE own; ULONG a; (void)argv;
    adjust = (ADJUST)(void *)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtAdjustPrivilegesToken");
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &own);
    for (a = 0; a < ARRAYSIZE(actions); a++) {
        one(own, "the first", 1, actions[a], 0); one(own, "the last", 1u << 31, actions[a], 0);
        one(own, "two neighbours", 6, actions[a], 0); one(own, "the last two", 3u << 30, actions[a], 0);
        one(own, "the first and the last", 1 | 1u << 31, actions[a], 0); one(own, "every other one", 0x15555555, actions[a], 0);
        one(own, "all", ~0u, actions[a], 0); one(own, "none", 0, actions[a], 0); one(own, "one and a strange one", 2, actions[a], 1);
    }
    mixed(own);
    say("[TOKENADJUST] %d-bit: %d checks, %d wrong\n", (int)sizeof(void *) * 8, checks, wrong);
    if (sizeof(void *) == 8 && argc == 1) {
        STARTUPINFOA si = { sizeof si }; PROCESS_INFORMATION pi; char path[MAX_PATH]; DWORD code = ~0u;
        ExpandEnvironmentStringsA("%SystemRoot%\\bin\\tokenadjust32.exe", path, sizeof path);
        if (!CreateProcessA(NULL, path, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) say("[TOKENADJUST] the 32-bit program doesn't start: %lu\n", GetLastError());
        else if (WaitForSingleObject(pi.hProcess, 60000) != WAIT_OBJECT_0) TerminateProcess(pi.hProcess, 98);
        else GetExitCodeProcess(pi.hProcess, &code);
        say("[TOKENADJUST] done %s\n", code || wrong ? "FAIL" : "PASS");
        return code || wrong;
    }
    return wrong != 0;
}
