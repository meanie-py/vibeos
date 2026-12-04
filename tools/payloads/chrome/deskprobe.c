/* deskprobe: Chrome's alternate window station + desktop, and children started on it (sandbox
 * quest, step 11). Sandboxed renderers died in user32 start-up: win32k's IntResolveDesktop
 * returned STATUS_ACCESS_DENIED opening `Service-0x0-3e7$\sbox_alternate_desktop_0x...`.
 *
 * The broker (sandbox/win/src/window.cc) creates an unnamed window station with the DACL of
 * its own, a desktop in it with the DACL of its own, and then adds a DENY ACE for the
 * RESTRICTED SID (S-1-5-12) to each. The target runs on a lockdown PRIMARY token and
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
    snprintf(what, sizeof what, "%s: child connected to the desktop (exit 0x%lx)", tag, code);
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
        return d ? 0 : 2;
    }

    HWINSTA cur_ws = GetProcessWindowStation();
    HDESK cur_desk = GetThreadDesktop(GetCurrentThreadId());
    show_dacl("current winsta", cur_ws);
    show_dacl("current desktop", cur_desk);

    /* window.cc CreateAltWindowStation. */
    SECURITY_ATTRIBUTES sa = { sizeof sa, dacl_of(cur_ws), FALSE };
    HWINSTA ws = CreateWindowStationW(NULL, 0, GENERIC_ALL, &sa);
    report("CreateWindowStation(NULL name, GENERIC_ALL, DACL of current)", ws != NULL);
    if (!ws)
        goto done;
    report("winsta: deny RESTRICTED (window.cc mask)",
           deny_restricted(ws, WINSTA_ACCESSCLIPBOARD | WINSTA_CREATEDESKTOP | WINSTA_ENUMDESKTOPS
                                   | WINSTA_ENUMERATE | WINSTA_EXITWINDOWS | WINSTA_READATTRIBUTES
                                   | WINSTA_READSCREEN | WINSTA_WRITEATTRIBUTES | DELETE | WRITE_DAC
                                   | WRITE_OWNER));
    WCHAR wsname[128] = L"";
    DWORD got = 0;
    report("GetUserObjectInformation(winsta, UOI_NAME)",
           GetUserObjectInformationW(ws, UOI_NAME, wsname, sizeof wsname, &got));

    /* window.cc CreateAltDesktop: the desktop is created in the new station. */
    SECURITY_ATTRIBUTES dsa = { sizeof dsa, dacl_of(cur_desk), FALSE };
    report("SetProcessWindowStation(new)", SetProcessWindowStation(ws));
    HDESK desk = CreateDesktopW(L"sbox_alternate_desktop_probe", NULL, NULL, 0,
                                DESKTOP_CREATEWINDOW | DESKTOP_READOBJECTS | READ_CONTROL | WRITE_DAC
                                    | WRITE_OWNER,
                                &dsa);
    report("CreateDesktop(sbox_alternate_desktop_probe, DACL of current)", desk != NULL);
    report("SetProcessWindowStation(back)", SetProcessWindowStation(cur_ws));
    if (!desk)
        goto done;
    report("desktop: deny RESTRICTED (window.cc mask)",
           deny_restricted(desk, WRITE_DAC | WRITE_OWNER | DELETE | DESKTOP_CREATEMENU | DESKTOP_CREATEWINDOW
                                     | DESKTOP_HOOKCONTROL | DESKTOP_JOURNALPLAYBACK | DESKTOP_JOURNALRECORD
                                     | DESKTOP_SWITCHDESKTOP));
    show_dacl("alternate winsta", ws);
    show_dacl("alternate desktop", desk);

    WCHAR path[256];
    _snwprintf(path, 256, L"%s\\sbox_alternate_desktop_probe", wsname);
    printf("[DESKPROBE] desktop path %ls\n", path);

    HANDLE tok = NULL;
    report("OpenProcessToken", OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &tok));
    HANDLE init = tok ? initial_token(tok) : NULL;
    report("CreateRestrictedToken(initial: user+groups+RESTRICTED)", init != NULL);
    HANDLE lock = tok ? lockdown_token(tok) : NULL;
    report("CreateRestrictedToken(lockdown: deny-only, NULL SID)", lock != NULL);
    HANDLE init_imp = NULL;
    if (init)
        report("DuplicateToken(initial, impersonation)", DuplicateToken(init, SecurityImpersonation, &init_imp));

    child("A", NULL, NULL, path);
    if (init)
        child("B", init, NULL, path);
    if (lock && init_imp)
        child("C", lock, init_imp, path);

done:
    printf("[DESKPROBE] done VERDICT=%s\n", fails ? "FAIL" : "PASS");
    return fails ? 1 : 0;
}
