/* deskprobe: Chrome's alternate window station + desktop, and children started on it (sandbox
 * quest, step 11). Sandboxed renderers died in user32 start-up: win32k's IntResolveDesktop
 * returned STATUS_ACCESS_DENIED opening `Service-0x0-3e7$\sbox_alternate_desktop_0x...`.
 *
 * The broker (sandbox/win/src/window.cc) creates an unnamed window station with the DACL of
 * its own, and a desktop in it with the DACL of its own plus a DENY ACE for the RESTRICTED
 * SID (S-1-5-12). The target runs on a lockdown PRIMARY token and
 * starts impersonating its INITIAL token (restricting SIDs = user + groups + RESTRICTED),
 * set by the broker on the suspended thread; user32 connects to the desktop under that.
 *
 * Children, each started suspended with lpDesktop = "<winsta>\<desktop>" and linked to
 * user32 (a failed connect is STATUS_DLL_INIT_FAILED, 0xC0000142):
 *   A  our own token                          (the objects themselves)
 *   B  primary = the initial token            (the restricted second pass + the deny ACEs)
 *   C  primary = lockdown, thread = initial   (Chrome's shape: win32k must use the thread's)
 * On Windows all three exit 0. */
#include <windows.h>
#include <aclapi.h>
#include <sddl.h>
#include <stdio.h>
#include <string.h>

static int fails;

static void report(const char *what, BOOL ok)
{
    DWORD e = ok ? 0 : GetLastError();
    printf("[DESKPROBE] %-64s %s (err=%lu)\n", what, ok ? "ok" : "FAILED", e);
    if (!ok)
        fails++;
}

/* NtQueryObject(ObjectBasicInformation).GrantedAccess of a handle. */
static void show_granted(const char *what, HANDLE h)
{
    typedef LONG (WINAPI *nqo_fn)(HANDLE, int, PVOID, ULONG, PULONG);
    nqo_fn nqo = (nqo_fn)GetProcAddress(GetModuleHandleA("ntdll.dll"), "NtQueryObject");
    ULONG obi[14] = { 0 }, got = 0;
    LONG st = nqo ? nqo(h, 0, obi, sizeof obi, &got) : -1;
    printf("[DESKPROBE] %s handle %p granted 0x%lx (status 0x%lx)\n", what, h, obi[1], (unsigned long)st);
}

static void show_token(void)
{
    HANDLE tok;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &tok))
        return;
    BYTE ubuf[256];
    DWORD n = sizeof ubuf;
    LPSTR s = NULL;
    if (GetTokenInformation(tok, TokenUser, ubuf, n, &n))
        ConvertSidToStringSidA(((TOKEN_USER *)ubuf)->User.Sid, &s);
    TOKEN_STATISTICS ts;
    n = sizeof ts;
    GetTokenInformation(tok, TokenStatistics, &ts, n, &n);
    printf("[DESKPROBE] token user %s logon luid 0x%lx:0x%lx restricted=%d\n", s ? s : "?",
           ts.AuthenticationId.HighPart, ts.AuthenticationId.LowPart, IsTokenRestricted(tok));
    if (s)
        LocalFree(s);
    CloseHandle(tok);
}

static void show_dacl(const char *what, HANDLE h)
{
    PACL dacl = NULL;
    PSECURITY_DESCRIPTOR sd = NULL;
    DWORD e = GetSecurityInfo(h, SE_WINDOW_OBJECT, DACL_SECURITY_INFORMATION, NULL, NULL, &dacl, NULL, &sd);
    LPSTR s = NULL;
    if (!e && sd)
        ConvertSecurityDescriptorToStringSecurityDescriptorA(sd, SDDL_REVISION_1, DACL_SECURITY_INFORMATION, &s, NULL);
    printf("[DESKPROBE] %s DACL err=%lu %s aces=%d sddl=%s\n", what, e, dacl ? "present" : "NULL",
           dacl ? dacl->AceCount : -1, s ? s : "?");
    if (s)
        LocalFree(s);
    if (sd)
        LocalFree(sd);
}

/* window.cc GetSecurityAttributes: the new object gets the DACL of `h`. */
static PSECURITY_DESCRIPTOR dacl_of(HANDLE h)
{
    PACL dacl = NULL;
    PSECURITY_DESCRIPTOR sd = NULL;
    if (GetSecurityInfo(h, SE_WINDOW_OBJECT, DACL_SECURITY_INFORMATION, NULL, NULL, &dacl, NULL, &sd))
        return NULL;
    return sd;
}

/* window.cc AddKnownSidToObject(..., WinRestrictedCodeSid, DENY_ACCESS, mask). */
static BOOL deny_restricted(HANDLE h, DWORD mask)
{
    PACL old = NULL, acl = NULL;
    PSECURITY_DESCRIPTOR sd = NULL;
    BYTE sid[SECURITY_MAX_SID_SIZE];
    DWORD n = sizeof sid;
    if (!CreateWellKnownSid(WinRestrictedCodeSid, NULL, sid, &n))
        return FALSE;
    if (GetSecurityInfo(h, SE_WINDOW_OBJECT, DACL_SECURITY_INFORMATION, NULL, NULL, &old, NULL, &sd))
        return FALSE;
    EXPLICIT_ACCESSW ea;
    memset(&ea, 0, sizeof ea);
    ea.grfAccessPermissions = mask;
    ea.grfAccessMode = DENY_ACCESS;
    ea.grfInheritance = NO_INHERITANCE;
    ea.Trustee.TrusteeForm = TRUSTEE_IS_SID;
    ea.Trustee.TrusteeType = TRUSTEE_IS_WELL_KNOWN_GROUP;
    ea.Trustee.ptstrName = (LPWSTR)sid;
    DWORD e = SetEntriesInAclW(1, &ea, old, &acl);
    if (!e)
        e = SetSecurityInfo(h, SE_WINDOW_OBJECT, DACL_SECURITY_INFORMATION, NULL, NULL, acl, NULL);
    if (acl)
        LocalFree(acl);
    LocalFree(sd);
    SetLastError(e);
    return e == 0;
}

static TOKEN_GROUPS *groups_of(HANDLE tok)
{
    DWORD n = 0;
    GetTokenInformation(tok, TokenGroups, NULL, 0, &n);
    TOKEN_GROUPS *g = (TOKEN_GROUPS *)LocalAlloc(LPTR, n);
    if (g && !GetTokenInformation(tok, TokenGroups, g, n, &n)) {
        LocalFree(g);
        g = NULL;
    }
    return g;
}

/* USER_RESTRICTED_SAME_ACCESS: restricting SIDs = the user, every group but the label and
 * the logon SID handled as Chrome does (it keeps it), and RESTRICTED. */
static HANDLE initial_token(HANDLE tok)
{
    BYTE ubuf[256], rsid[SECURITY_MAX_SID_SIZE];
    DWORD n = sizeof ubuf, rn = sizeof rsid;
    if (!GetTokenInformation(tok, TokenUser, ubuf, n, &n) || !CreateWellKnownSid(WinRestrictedCodeSid, NULL, rsid, &rn))
        return NULL;
    TOKEN_GROUPS *g = groups_of(tok);
    if (!g)
        return NULL;
    SID_AND_ATTRIBUTES r[64];
    DWORD c = 0;
    r[c].Sid = ((TOKEN_USER *)ubuf)->User.Sid;
    r[c++].Attributes = 0;
    for (DWORD i = 0; i < g->GroupCount && c < 62; i++) {
        if (g->Groups[i].Attributes & SE_GROUP_INTEGRITY)
            continue;
        r[c].Sid = g->Groups[i].Sid;
        r[c++].Attributes = 0;
    }
    r[c].Sid = rsid;
    r[c++].Attributes = 0;
    HANDLE out = NULL;
    if (!CreateRestrictedToken(tok, 0, 0, NULL, 0, NULL, c, r, &out))
        out = NULL;
    LocalFree(g);
    return out;
}

/* USER_LOCKDOWN: every group deny-only, no privileges, restricting SIDs = the NULL SID. */
static HANDLE lockdown_token(HANDLE tok)
{
    BYTE nsid[SECURITY_MAX_SID_SIZE];
    DWORD nn = sizeof nsid;
    if (!CreateWellKnownSid(WinNullSid, NULL, nsid, &nn))
        return NULL;
    TOKEN_GROUPS *g = groups_of(tok);
    if (!g)
        return NULL;
    SID_AND_ATTRIBUTES d[64];
    DWORD c = 0;
    for (DWORD i = 0; i < g->GroupCount && c < 64; i++) {
        if (g->Groups[i].Attributes & (SE_GROUP_INTEGRITY | SE_GROUP_LOGON_ID))
            continue;
        d[c].Sid = g->Groups[i].Sid;
        d[c++].Attributes = 0;
    }
    SID_AND_ATTRIBUTES r = { nsid, 0 };
    HANDLE out = NULL;
    if (!CreateRestrictedToken(tok, DISABLE_MAX_PRIVILEGE, c, d, 0, NULL, 1, &r, &out))
        out = NULL;
    LocalFree(g);
    return out;
}

static void child(const char *tag, HANDLE primary, HANDLE thread_token, WCHAR *desktop)
{
    WCHAR self[MAX_PATH], cmd[MAX_PATH + 16];
    GetModuleFileNameW(NULL, self, MAX_PATH);
    _snwprintf(cmd, MAX_PATH + 16, L"\"%s\" child", self);
    STARTUPINFOW si;
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    si.lpDesktop = desktop;
    PROCESS_INFORMATION pi;
    memset(&pi, 0, sizeof pi);
    char what[96];
    BOOL ok = primary
        ? CreateProcessAsUserW(primary, NULL, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &si, &pi)
        : CreateProcessW(NULL, cmd, NULL, NULL, FALSE, CREATE_SUSPENDED, NULL, NULL, &si, &pi);
    snprintf(what, sizeof what, "%s: CreateProcess%s(suspended, alternate desktop)", tag, primary ? "AsUser" : "");
    report(what, ok);
    if (!ok)
        return;
    if (thread_token) {
        snprintf(what, sizeof what, "%s: SetThreadToken(child thread, initial token)", tag);
        report(what, SetThreadToken(&pi.hThread, thread_token));
    }
    ResumeThread(pi.hThread);
    DWORD w = WaitForSingleObject(pi.hProcess, 60000), code = 0xdead;
    GetExitCodeProcess(pi.hProcess, &code);
    snprintf(what, sizeof what, "%s: child connected, GlobalMemoryStatusEx ok (exit 0x%lx%s)", tag, code,
             code >> 28 == 5 ? ": variant fail bits<<21 | dup access"
             : code >> 28 == 4 ? ": no query failed; own process access"
             : code >> 28 ? ": failing query, its status" : "");
    report(what, w == WAIT_OBJECT_0 && code == 0);
    if (w != WAIT_OBJECT_0)
        TerminateProcess(pi.hProcess, 1);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
}

int main(int argc, char **argv)
{
    if (argc > 1 && !strcmp(argv[1], "child")) {
        /* user32 is connected by now; a desktop handle and a window prove it is usable. */
        HDESK d = GetThreadDesktop(GetCurrentThreadId());
        if (!d)
            return 2;
        /* Every sandboxed Chrome child calls this at start-up and CHECKs it (step 12): it
         * queries NtCurrentProcess(), whose access a lockdown token's first thread used to
         * strip. Exit 0x1000 | the error if it fails. */
        MEMORYSTATUSEX ms = { sizeof ms };
        if (GlobalMemoryStatusEx(&ms))
            return 0;
        /* Which of its three queries failed (step 1-3) and its NTSTATUS, as
         * 0x<step>0000000 | (status & 0x0fffffff); step 4: none of them did, and the low
         * bits are the access our own pseudo-handle carries (a duplicate gets the same). */
        typedef LONG (WINAPI *nqsi_fn)(int, PVOID, ULONG, PULONG);
        typedef LONG (WINAPI *nqip_fn)(HANDLE, int, PVOID, ULONG, PULONG);
        typedef LONG (WINAPI *nqo_fn)(HANDLE, int, PVOID, ULONG, PULONG);
        HMODULE nt = GetModuleHandleA("ntdll.dll");
        nqsi_fn nqsi = (nqsi_fn)GetProcAddress(nt, "NtQuerySystemInformation");
        nqip_fn nqip = (nqip_fn)GetProcAddress(nt, "NtQueryInformationProcess");
        nqo_fn nqo = (nqo_fn)GetProcAddress(nt, "NtQueryObject");
        static ULONGLONG buf[128]; /* 8-byte aligned, as the queries require */
        DWORD step = 4;
        LONG st;
        if ((st = nqsi(2 /* SystemPerformanceInformation */, buf, sizeof buf, NULL)) < 0)
            step = 1;
        else if ((st = nqip(GetCurrentProcess(), 1 /* ProcessQuotaLimits */, buf, 48, NULL)) < 0)
            step = 2;
        else if ((st = nqip(GetCurrentProcess(), 3 /* ProcessVmCounters */, buf, 88, NULL)) < 0)
            step = 3;
        if (step != 2)
            return (step << 28) | ((DWORD)st & 0x0fffffff);
        /* ProcessQuotaLimits on NtCurrentProcess() is the one refused (0xC0000022), though the
         * pseudo-handle's access holds the query right. Which variants also fail, one bit each:
         * 0 ProcessBasicInformation on the pseudo-handle, 1 a duplicate of it, 2 a real
         * OpenProcess handle, 3 the pseudo-handle again after RevertToSelf. Reported as
         * 0x5<bits:5 at bit 21><the duplicate's granted access:21>. */
        HANDLE dup = NULL;
        ULONG obi[14] = { 0 };
        DWORD bits = 0;
        if (nqip(GetCurrentProcess(), 0, buf, 48, NULL) < 0)
            bits |= 1;
        if (DuplicateHandle(GetCurrentProcess(), GetCurrentProcess(), GetCurrentProcess(), &dup, 0, FALSE,
                            DUPLICATE_SAME_ACCESS)) {
            nqo(dup, 0, obi, sizeof obi, NULL);
            if (nqip(dup, 1, buf, 48, NULL) < 0)
                bits |= 2;
        } else
            bits |= 2;
        HANDLE real = OpenProcess(PROCESS_QUERY_INFORMATION, FALSE, GetCurrentProcessId());
        if (!real || nqip(real, 1, buf, 48, NULL) < 0)
            bits |= 4;
        RevertToSelf();
        if (nqip(GetCurrentProcess(), 1, buf, 48, NULL) < 0)
            bits |= 8;
        return 0x50000000 | (bits << 21) | (obi[1] & 0x1fffff);
    }

    HWINSTA cur_ws = GetProcessWindowStation();
    HDESK cur_desk = GetThreadDesktop(GetCurrentThreadId());
    show_token();
    show_dacl("current winsta", cur_ws);
    show_dacl("current desktop", cur_desk);
    show_granted("current winsta", cur_ws);
    show_granted("current desktop", cur_desk);
    /* Everything here runs as SYSTEM, so CreateWindowStation(NULL)'s per-logon name is the
     * services' own station, which may already exist: then "create" is an open of it. */
    HWINSTA svc = OpenWindowStationW(L"Service-0x0-3e7$", FALSE, READ_CONTROL);
    printf("[DESKPROBE] OpenWindowStation(Service-0x0-3e7$, READ_CONTROL) %s (err=%lu)\n", svc ? "ok" : "FAILED",
           svc ? 0 : GetLastError());
    if (svc) {
        show_dacl("services' winsta", svc);
        CloseWindowStation(svc);
    }
    static const struct { const char *name; DWORD mask; } masks[] = {
        { "GENERIC_READ|WINSTA_CREATEDESKTOP", GENERIC_READ | WINSTA_CREATEDESKTOP },
        { "WINSTA_READATTRIBUTES|WINSTA_CREATEDESKTOP", WINSTA_READATTRIBUTES | WINSTA_CREATEDESKTOP },
        { "MAXIMUM_ALLOWED", MAXIMUM_ALLOWED },
    };
    for (int i = 0; i < 3; i++) {
        HWINSTA o = OpenWindowStationW(L"Service-0x0-3e7$", FALSE, masks[i].mask);
        printf("[DESKPROBE] OpenWindowStation(Service-0x0-3e7$, %s) %s (err=%lu)\n", masks[i].name,
               o ? "ok" : "FAILED", o ? 0 : GetLastError());
        if (o) {
            show_granted("  opened", o);
            CloseWindowStation(o);
        }
    }

    /* window.cc CreateAltWindowStation. */
    SECURITY_ATTRIBUTES sa = { sizeof sa, dacl_of(cur_ws), FALSE };
    /* Chrome's masks, with its fallback. */
    HWINSTA ws = CreateWindowStationW(NULL, 0, GENERIC_READ | WINSTA_CREATEDESKTOP, &sa);
    if (!ws) {
        printf("[DESKPROBE] CreateWindowStation(GENERIC_READ|CREATEDESKTOP) err=%lu, retrying as Chrome does\n", GetLastError());
        ws = CreateWindowStationW(NULL, 0, WINSTA_READATTRIBUTES | WINSTA_CREATEDESKTOP, &sa);
    }
    report("CreateWindowStation(NULL name, Chrome's masks, DACL of current)", ws != NULL);
    HDESK desk = NULL;
    WCHAR path[256], *child_desktop = NULL;
    /* Per process, as Chrome names it (sbox_alternate_desktop_0x<pid>): the sweep runs this
     * probe twice (an enumeration pass, then again with its output on the serial), and as SYSTEM
     * the "new" station is the services' own, so a fixed name would meet the first pass's desktop. */
    WCHAR dname[64];
    _snwprintf(dname, 64, L"sbox_alternate_desktop_0x%08lX", GetCurrentProcessId());
    if (!ws)
        goto tokens;
    WCHAR wsname[128] = L"";
    DWORD got = 0;
    report("GetUserObjectInformation(winsta, UOI_NAME)",
           GetUserObjectInformationW(ws, UOI_NAME, wsname, sizeof wsname, &got));

    /* window.cc CreateAltDesktop: the desktop is created in the new station. */
    SECURITY_ATTRIBUTES dsa = { sizeof dsa, dacl_of(cur_desk), FALSE };
    report("SetProcessWindowStation(new)", SetProcessWindowStation(ws));
    /* Does the name already exist in this station? As SYSTEM the "new" station is the services'
     * own, so a desktop from an earlier creator may still be there, and CreateDesktop then OPENS
     * it against its own DACL instead of creating one with ours. */
    {
        HDESK pre = OpenDesktopW(dname, 0, FALSE, READ_CONTROL);
        printf("[DESKPROBE] before create: OpenDesktop(%ls, READ_CONTROL) %s (err=%lu)\n", dname,
               pre ? "opened" : (GetLastError() == ERROR_FILE_NOT_FOUND ? "absent" : "FAILED"), pre ? 0 : GetLastError());
        if (pre) {
            show_dacl("pre-existing desktop", pre);
            CloseDesktop(pre);
        }
    }
    desk = CreateDesktopW(dname, NULL, NULL, 0,
                                DESKTOP_CREATEWINDOW | DESKTOP_READOBJECTS | READ_CONTROL | WRITE_DAC
                                    | WRITE_OWNER,
                                &dsa);
    report("CreateDesktop(alternate, DACL of current)", desk != NULL);
    /* Control for the last-close check below: a desktop no child ever runs on. If THIS one
     * survives its only close, desktop close itself leaks; if only the alternate does, the
     * reference is one a child took when it connected to it. */
    {
        WCHAR cname[64];
        _snwprintf(cname, 64, L"sbox_control_desktop_0x%08lX", GetCurrentProcessId());
        HDESK ctl = CreateDesktopW(cname, NULL, NULL, 0, DESKTOP_READOBJECTS | READ_CONTROL, &dsa);
        report("CreateDesktop(control, never used)", ctl != NULL);
        if (ctl) {
            CloseDesktop(ctl);
            HDESK again = OpenDesktopW(cname, 0, FALSE, READ_CONTROL);
            DWORD e = again ? 0 : GetLastError();
            printf("[DESKPROBE] control after its only close: %s (err=%lu)\n", again ? "STILL THERE" : "gone", e);
            report("control desktop freed on its only close", again == NULL && e == ERROR_FILE_NOT_FOUND);
            if (again)
                CloseDesktop(again);
        }
    }
    report("SetProcessWindowStation(back)", SetProcessWindowStation(cur_ws));
    if (!desk)
        goto tokens;
    report("desktop: deny RESTRICTED (window.cc mask)",
           deny_restricted(desk, WRITE_DAC | WRITE_OWNER | DELETE | DESKTOP_CREATEMENU | DESKTOP_CREATEWINDOW
                                     | DESKTOP_HOOKCONTROL | DESKTOP_JOURNALPLAYBACK | DESKTOP_JOURNALRECORD
                                     | DESKTOP_SWITCHDESKTOP));
    show_dacl("alternate winsta", ws);
    show_dacl("alternate desktop", desk);

    _snwprintf(path, 256, L"%s\\%s", wsname, dname);
    child_desktop = path;

tokens:
    /* Without the alternate desktop the children still run, on ours: the tokens' own
     * checks (GlobalMemoryStatusEx) do not depend on it. */
    printf("[DESKPROBE] children's desktop %ls\n", child_desktop ? child_desktop : L"(inherited)");

    HANDLE tok = NULL;
    report("OpenProcessToken", OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &tok));
    HANDLE init = tok ? initial_token(tok) : NULL;
    report("CreateRestrictedToken(initial: user+groups+RESTRICTED)", init != NULL);
    HANDLE lock = tok ? lockdown_token(tok) : NULL;
    report("CreateRestrictedToken(lockdown: deny-only, NULL SID)", lock != NULL);
    HANDLE init_imp = NULL;
    if (init)
        report("DuplicateToken(initial, impersonation)", DuplicateToken(init, SecurityImpersonation, &init_imp));

    child("A", NULL, NULL, child_desktop);
    if (init)
        child("B", init, NULL, child_desktop);
    if (lock && init_imp)
        child("C", lock, init_imp, child_desktop);

    /* A desktop dies with its last handle. Every child on it has exited, so once ours is closed
     * the name must be gone from the station; a desktop that outlives this is a leaked
     * reference, and the next creator of that name meets its DACL instead of making its own. */
    if (desk) {
        report("CloseDesktop(alternate)", CloseDesktop(desk));
        if (SetProcessWindowStation(ws)) {
            HDESK again = OpenDesktopW(dname, 0, FALSE, READ_CONTROL);
            DWORD e = again ? 0 : GetLastError();
            printf("[DESKPROBE] after last close: OpenDesktop(alternate) %s (err=%lu)\n",
                   again ? "STILL THERE" : "gone", e);
            report("alternate desktop freed on its last close", again == NULL && e == ERROR_FILE_NOT_FOUND);
            if (again)
                CloseDesktop(again);
            SetProcessWindowStation(cur_ws);
        }
    }

done:
    printf("[DESKPROBE] done VERDICT=%s\n", fails ? "FAIL" : "PASS");
    return fails ? 1 : 0;
}
